//! Semantic activity events and the per-project timeline (migration 018).
//!
//! Only meaningful user/history events are stored here: board stage/progress
//! changes and completed-scan file transitions (`discovered`, `scan_missing`,
//! `scan_restored`). Scanner diagnostics, watcher bursts, and technical
//! retries never create timeline entries; watcher hints only schedule
//! reconciliation and only a completed publication may emit scan-derived
//! events. Journal entries and tasks/checklists are separate Phase 5 items
//! and are never stored in this table.
//!
//! Rows are keyed by `project_file_id`, the smallest honest identity the
//! shipped schema owns (the same interim convention as `project_board_state`).
//! Deleting the file row cascades its timeline; detached history is not
//! retained because there is no Phase 4 project entity yet.

use crate::{Database, Result, StorageError};
use rusqlite::{Transaction, params};
use serde::{Deserialize, Serialize};

/// Hard ceiling for a serialized event payload. Payloads carry only small
/// closed vocabularies (stage IDs, progress numbers, version markers) and
/// never paths, filenames, or extracted facts.
pub const MAX_ACTIVITY_PAYLOAD_BYTES: usize = 4096;

/// Hard ceiling for one timeline page. Totals are always exact; older entries
/// stay reachable through the stable keyset cursor.
pub const MAX_ACTIVITY_PAGE_SIZE: usize = 50;

/// Maximum UTF-8 size for an opaque activity identifier or reference.
const MAX_ACTIVITY_REFERENCE_BYTES: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActivityEventType {
    Discovered,
    ScanMissing,
    ScanRestored,
    StageChanged,
    ProgressChanged,
}

impl ActivityEventType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Discovered => "discovered",
            Self::ScanMissing => "scan_missing",
            Self::ScanRestored => "scan_restored",
            Self::StageChanged => "stage_changed",
            Self::ProgressChanged => "progress_changed",
        }
    }

    fn parse(value: &str) -> Result<Self> {
        match value {
            "discovered" => Ok(Self::Discovered),
            "scan_missing" => Ok(Self::ScanMissing),
            "scan_restored" => Ok(Self::ScanRestored),
            "stage_changed" => Ok(Self::StageChanged),
            "progress_changed" => Ok(Self::ProgressChanged),
            _ => Err(StorageError::InvalidSchema),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActivityActor {
    LocalUser,
    Scanner,
}

impl ActivityActor {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::LocalUser => "local_user",
            Self::Scanner => "scanner",
        }
    }

    fn parse(value: &str) -> Result<Self> {
        match value {
            "local_user" => Ok(Self::LocalUser),
            "scanner" => Ok(Self::Scanner),
            _ => Err(StorageError::InvalidSchema),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityEvent {
    pub id: String,
    pub project_file_id: String,
    pub event_type: ActivityEventType,
    pub occurred_at_ms: i64,
    pub actor: ActivityActor,
    /// Concise versioned JSON object; validated on write and re-validated
    /// on read (stored rows fail closed), opaque to SQL.
    pub payload_json: String,
    pub source_entity_id: Option<String>,
}

/// A new event to record inside the caller's transaction. `dedupe_key` makes
/// repeatable scanner emissions idempotent: a repeated key keeps the first
/// row instead of duplicating history. Manual board mutations pass `None`
/// because every confirmed change is history.
pub(crate) struct NewActivityEvent<'a> {
    pub(crate) project_file_id: &'a str,
    pub(crate) event_type: ActivityEventType,
    pub(crate) occurred_at_ms: i64,
    pub(crate) actor: ActivityActor,
    pub(crate) payload_json: &'a str,
    pub(crate) source_entity_id: Option<&'a str>,
    pub(crate) dedupe_key: Option<String>,
}

/// Stable keyset cursor: the last entry of the previous page. Both halves are
/// required; a half cursor cannot address the `(occurred_at_ms, id)` order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActivityCursor {
    pub occurred_at_ms: i64,
    pub id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActivityPage {
    pub events: Vec<ActivityEvent>,
    pub total_count: i64,
    pub has_more: bool,
}

/// Version marker shared by scan-derived payloads, which carry no extra data.
/// The publication run that produced them is stored in `source_entity_id`.
pub(crate) fn scan_payload() -> String {
    String::from("{\"v\":1}")
}

/// Stage transitions carry the confirmed from/to lane IDs, both already
/// exposed to the client through the Board read model.
pub(crate) fn stage_changed_payload(from_stage_id: &str, to_stage_id: &str) -> Result<String> {
    for stage_id in [from_stage_id, to_stage_id] {
        if stage_id.is_empty() || stage_id.contains('\0') {
            return Err(StorageError::InvalidSchema);
        }
    }
    Ok(format!(
        "{{\"v\":1,\"from\":\"{from_stage_id}\",\"to\":\"{to_stage_id}\"}}",
        from_stage_id = escape_json_string(from_stage_id),
        to_stage_id = escape_json_string(to_stage_id),
    ))
}

/// Progress transitions carry the confirmed from/to percentages. `None` is
/// the unset manual cell, not an inferred zero; clearing a value is history
/// too.
pub(crate) fn progress_changed_payload(from: Option<i64>, to: Option<i64>) -> Result<String> {
    for value in from.iter().chain(to.iter()) {
        if !(0..=100).contains(value) {
            return Err(StorageError::InvalidSchema);
        }
    }
    let render = |value: Option<i64>| value.map_or(String::from("null"), |v| v.to_string());
    Ok(format!(
        "{{\"v\":1,\"from\":{},\"to\":{}}}",
        render(from),
        render(to)
    ))
}

fn escape_json_string(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            character if (character as u32) < 0x20 => {
                escaped.push_str(&format!("\\u{:04x}", character as u32));
            }
            character => escaped.push(character),
        }
    }
    escaped
}

/// Dedupe scope for first-publication events: one per logical file. The row
/// cascades with the file, so a genuinely new file may emit `discovered`
/// again after the old record is gone.
pub(crate) fn discovered_dedupe_key(project_file_id: &str) -> String {
    format!("discovered:{project_file_id}")
}

/// Dedupe scope for presence transitions: one per run and location, so a
/// retried or re-driven publication cannot duplicate the same transition.
pub(crate) fn scan_transition_dedupe_key(
    event_type: ActivityEventType,
    run_id: &str,
    location_id: &str,
) -> String {
    format!("{}:{run_id}:{location_id}", event_type.as_str())
}

fn validate_event_payload(payload_json: &str) -> Result<()> {
    if payload_json.is_empty() || payload_json.len() > MAX_ACTIVITY_PAYLOAD_BYTES {
        return Err(StorageError::InvalidSchema);
    }
    let value: serde_json::Value =
        serde_json::from_str(payload_json).map_err(|_| StorageError::InvalidSchema)?;
    if !value.is_object() {
        return Err(StorageError::InvalidSchema);
    }
    Ok(())
}

fn validate_event_reference(value: &str) -> Result<()> {
    if value.is_empty() || value.len() > MAX_ACTIVITY_REFERENCE_BYTES || value.contains('\0') {
        return Err(StorageError::InvalidSchema);
    }
    Ok(())
}

pub(crate) fn insert_activity_event_tx(
    transaction: &Transaction<'_>,
    event: &NewActivityEvent<'_>,
) -> Result<()> {
    // The ledger may not exist yet when this runs against a pre-018 schema
    // during a forward-upgrade test: fixtures legitimately exercise older
    // code paths before the migration applies. Production always migrates
    // before serving commands, so a missing ledger means history is not
    // enabled yet — never silent loss on a current schema. Emitted events
    // resume with the first post-upgrade mutation.
    let ledger: i64 = transaction.query_row(
        "SELECT count(*) FROM sqlite_schema WHERE name = 'activity_event'",
        [],
        |row| row.get(0),
    )?;
    if ledger != 1 {
        return Ok(());
    }
    validate_event_reference(event.project_file_id)?;
    if event.occurred_at_ms <= 0 {
        return Err(StorageError::InvalidSchema);
    }
    validate_event_payload(event.payload_json)?;
    if let Some(source) = event.source_entity_id {
        validate_event_reference(source)?;
    }
    if let Some(dedupe) = &event.dedupe_key {
        validate_event_reference(dedupe)?;
    }
    let exists: i64 = transaction.query_row(
        "SELECT count(*) FROM project_file WHERE id = ?1",
        [event.project_file_id],
        |row| row.get(0),
    )?;
    if exists != 1 {
        return Err(StorageError::NotFound);
    }
    let id = uuid::Uuid::now_v7().to_string();
    if event.dedupe_key.is_some() {
        transaction.execute(
            "INSERT OR IGNORE INTO activity_event
              (id, project_file_id, event_type, occurred_at_ms, actor,
               payload_json, source_entity_id, dedupe_key)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                &id,
                event.project_file_id,
                event.event_type.as_str(),
                event.occurred_at_ms,
                event.actor.as_str(),
                event.payload_json,
                event.source_entity_id,
                event.dedupe_key,
            ],
        )?;
    } else {
        transaction.execute(
            "INSERT INTO activity_event
              (id, project_file_id, event_type, occurred_at_ms, actor,
               payload_json, source_entity_id, dedupe_key)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, NULL)",
            params![
                &id,
                event.project_file_id,
                event.event_type.as_str(),
                event.occurred_at_ms,
                event.actor.as_str(),
                event.payload_json,
                event.source_entity_id,
            ],
        )?;
    }
    Ok(())
}

/// The write boundary validates payloads and references, but the schema
/// CHECKs cannot express JSON validity/object-ness or NUL-free text, so a
/// stored row that bypassed the writer (raw SQL, tampered backup) must be
/// re-checked on read and fail closed instead of being trusted.
fn validate_stored_event(event: &ActivityEvent) -> Result<()> {
    validate_event_reference(&event.id)?;
    validate_event_reference(&event.project_file_id)?;
    if event.occurred_at_ms <= 0 {
        return Err(StorageError::InvalidSchema);
    }
    validate_event_payload(&event.payload_json)?;
    if let Some(source) = &event.source_entity_id {
        validate_event_reference(source)?;
    }
    Ok(())
}

fn event_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ActivityEvent> {
    Ok(ActivityEvent {
        id: row.get(0)?,
        project_file_id: row.get(1)?,
        event_type: ActivityEventType::parse(&row.get::<_, String>(2)?).map_err(|_| {
            rusqlite::Error::InvalidColumnType(2, "event_type".into(), rusqlite::types::Type::Text)
        })?,
        occurred_at_ms: row.get(3)?,
        actor: ActivityActor::parse(&row.get::<_, String>(4)?).map_err(|_| {
            rusqlite::Error::InvalidColumnType(4, "actor".into(), rusqlite::types::Type::Text)
        })?,
        payload_json: row.get(5)?,
        source_entity_id: row.get(6)?,
    })
}

const ACTIVITY_COLUMNS: &str = "SELECT id, project_file_id, event_type, occurred_at_ms,
        actor, payload_json, source_entity_id
    FROM activity_event";

impl Database {
    fn require_activity_file(&self, project_file_id: &str) -> Result<()> {
        if project_file_id.is_empty()
            || project_file_id.len() > MAX_ACTIVITY_REFERENCE_BYTES
            || project_file_id.contains('\0')
        {
            return Err(StorageError::NotFound);
        }
        let exists: i64 = self.connection.query_row(
            "SELECT count(*) FROM project_file WHERE id = ?1",
            [project_file_id],
            |row| row.get(0),
        )?;
        if exists == 1 {
            Ok(())
        } else {
            Err(StorageError::NotFound)
        }
    }

    /// Per-project timeline, newest first, with a stable keyset cursor over
    /// `(occurred_at_ms, id)`. `limit` is clamped to
    /// [`MAX_ACTIVITY_PAGE_SIZE`]; `total_count` is always exact.
    pub fn list_activity_events(
        &self,
        project_file_id: &str,
        cursor: Option<&ActivityCursor>,
        limit: usize,
    ) -> Result<ActivityPage> {
        self.require_activity_file(project_file_id)?;
        if let Some(cursor) = cursor
            && (cursor.occurred_at_ms <= 0
                || cursor.id.is_empty()
                || cursor.id.len() > MAX_ACTIVITY_REFERENCE_BYTES
                || cursor.id.contains('\0'))
        {
            return Err(StorageError::InvalidCursor);
        }
        let take = limit.clamp(1, MAX_ACTIVITY_PAGE_SIZE);
        let fetch = take.saturating_add(1);
        let fetched = match cursor {
            None => {
                let mut statement = self.connection.prepare(&format!(
                    "{ACTIVITY_COLUMNS}
                     WHERE project_file_id = ?1
                     ORDER BY occurred_at_ms DESC, id DESC
                     LIMIT ?2"
                ))?;
                statement
                    .query_map(params![project_file_id, fetch as i64], event_from_row)?
                    .collect::<rusqlite::Result<Vec<_>>>()?
            }
            Some(cursor) => {
                let mut statement = self.connection.prepare(&format!(
                    "{ACTIVITY_COLUMNS}
                     WHERE project_file_id = ?1
                       AND (occurred_at_ms < ?2
                            OR (occurred_at_ms = ?2 AND id < ?3))
                     ORDER BY occurred_at_ms DESC, id DESC
                     LIMIT ?4"
                ))?;
                statement
                    .query_map(
                        params![
                            project_file_id,
                            cursor.occurred_at_ms,
                            cursor.id,
                            fetch as i64
                        ],
                        event_from_row,
                    )?
                    .collect::<rusqlite::Result<Vec<_>>>()?
            }
        };
        let total_count: i64 = self.connection.query_row(
            "SELECT count(*) FROM activity_event WHERE project_file_id = ?1",
            [project_file_id],
            |row| row.get(0),
        )?;
        for event in &fetched {
            validate_stored_event(event)?;
        }
        let has_more = fetched.len() > take;
        let mut events = fetched;
        events.truncate(take);
        Ok(ActivityPage {
            events,
            total_count,
            has_more,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::publication::ScanObservation;
    use crate::{ScanKind, StartupView};
    use std::path::{Path, PathBuf};

    struct ActivityTestDirectory(PathBuf);
    impl ActivityTestDirectory {
        fn new() -> Self {
            let directory =
                std::env::temp_dir().join(format!("fruitboard-activity-{}", uuid::Uuid::now_v7()));
            std::fs::create_dir(&directory).unwrap();
            Self(directory)
        }
        fn path(&self) -> &Path {
            &self.0
        }
    }
    impl Drop for ActivityTestDirectory {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn v1_key(path: &str) -> String {
        let segments = path
            .replace('\\', "/")
            .split('/')
            .map(|segment| format!("i:{segment}"))
            .collect::<Vec<_>>();
        format!("v1:{}", segments.join("/"))
    }

    fn stage_scan(database: &mut Database, root_id: &str, files: &[(&str, u64, i64)], at_ms: i64) {
        // Each publication runs under its own process session: repeating the
        // helper re-enacts a fresh scan rather than resuming an old session.
        let session = format!("activity-session-{at_ms}");
        database.begin_scan_session(&session, at_ms).unwrap();
        database
            .enqueue_scan(root_id, ScanKind::Manual, at_ms + 1)
            .unwrap();
        let lease = database
            .lease_next_scan(&session, at_ms + 2, 100)
            .unwrap()
            .unwrap();
        database
            .begin_scan_staging(
                &lease.run.id,
                &lease.run.session_id,
                &lease.run.lease_token,
                at_ms + 3,
            )
            .unwrap();
        let observations = files
            .iter()
            .map(|(path, size, modified)| ScanObservation {
                locator_key: v1_key(path),
                relative_path: (*path).to_owned(),
                byte_size: *size,
                modified_at_ns: *modified as i128,
                identity: None,
            })
            .collect::<Vec<_>>();
        database
            .stage_scan_observations(
                &lease.run.id,
                &lease.run.session_id,
                &lease.run.lease_token,
                at_ms + 4,
                &observations,
            )
            .unwrap();
        database
            .publish_scan_run(
                &lease.run.id,
                &lease.run.session_id,
                &lease.run.lease_token,
                at_ms + 5,
            )
            .unwrap();
    }

    fn file_id_for(database: &Database, relative_path: &str) -> String {
        database
            .connection
            .query_row(
                "SELECT project_file_id FROM file_location WHERE relative_path = ?1",
                [relative_path],
                |row| row.get(0),
            )
            .unwrap()
    }

    fn database_with_one_activity() -> (ActivityTestDirectory, Database, String) {
        let directory = ActivityTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        stage_scan(&mut database, &root.id, &[("song.flp", 10, 10)], 100);
        let project_file_id = file_id_for(&database, "song.flp");
        (directory, database, project_file_id)
    }

    #[test]
    fn migration_018_upgrades_v12_preserving_rows_with_empty_timeline() {
        use crate::migrations::MIGRATIONS;
        let directory = ActivityTestDirectory::new();
        {
            let mut fixture =
                Database::open_with_migrations(directory.path(), &MIGRATIONS[..12]).unwrap();
            fixture.set_startup_view(StartupView::Board).unwrap();
            fixture
                .add_scan_root("Projects", "C:\\Music\\Projects")
                .unwrap();
            assert_eq!(fixture.schema_version().unwrap(), 12);
        }
        let database = Database::open(directory.path()).unwrap();
        assert_eq!(database.schema_version().unwrap(), MIGRATIONS.len());
        assert_eq!(database.startup_view().unwrap(), StartupView::Board);
        assert_eq!(database.list_scan_roots().unwrap().len(), 1);
        assert_eq!(database.list_workflow_stages().unwrap().len(), 5);
    }

    #[test]
    fn board_mutations_emit_events_only_on_change() {
        let directory = ActivityTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        stage_scan(&mut database, &root.id, &[("song.flp", 10, 10)], 100);
        let project_file_id = file_id_for(&database, "song.flp");

        // The completed first publication discovers the file.
        let discovered = database
            .list_activity_events(&project_file_id, None, MAX_ACTIVITY_PAGE_SIZE)
            .unwrap();
        assert_eq!(discovered.total_count, 1);
        assert!(!discovered.has_more);
        assert_eq!(
            discovered.events[0].event_type,
            ActivityEventType::Discovered
        );
        assert_eq!(discovered.events[0].actor, ActivityActor::Scanner);
        assert_eq!(discovered.events[0].payload_json, "{\"v\":1}");
        assert!(discovered.events[0].source_entity_id.is_some());

        database
            .set_project_stage(&project_file_id, "ws_mix", 200, ActivityActor::LocalUser)
            .unwrap();
        // Repeating the same stage is a no-op: committed state is unchanged
        // and no duplicate history is recorded.
        database
            .set_project_stage(&project_file_id, "ws_mix", 201, ActivityActor::LocalUser)
            .unwrap();
        database
            .set_project_progress(&project_file_id, Some(40), 202, ActivityActor::LocalUser)
            .unwrap();
        database
            .set_project_progress(&project_file_id, Some(40), 203, ActivityActor::LocalUser)
            .unwrap();

        let page = database
            .list_activity_events(&project_file_id, None, MAX_ACTIVITY_PAGE_SIZE)
            .unwrap();
        assert_eq!(page.total_count, 3);
        assert!(!page.has_more);
        assert_eq!(
            page.events[0].event_type,
            ActivityEventType::ProgressChanged
        );
        assert_eq!(
            page.events[0].payload_json,
            "{\"v\":1,\"from\":null,\"to\":40}"
        );
        assert_eq!(page.events[0].actor, ActivityActor::LocalUser);
        assert_eq!(page.events[1].event_type, ActivityEventType::StageChanged);
        assert_eq!(
            page.events[1].payload_json,
            "{\"v\":1,\"from\":\"ws_idea\",\"to\":\"ws_mix\"}"
        );
        assert_eq!(page.events[2].event_type, ActivityEventType::Discovered);

        // Progress edits record the previous manual value, including clearing.
        database
            .set_project_progress(&project_file_id, Some(60), 204, ActivityActor::LocalUser)
            .unwrap();
        let page = database
            .list_activity_events(&project_file_id, None, MAX_ACTIVITY_PAGE_SIZE)
            .unwrap();
        assert_eq!(page.total_count, 4);
        assert_eq!(
            page.events[0].payload_json,
            "{\"v\":1,\"from\":40,\"to\":60}"
        );
    }

    #[test]
    fn scan_transitions_emit_discovered_missing_restored_without_duplicates() {
        let directory = ActivityTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        stage_scan(
            &mut database,
            &root.id,
            &[("a.flp", 10, 10), ("b.flp", 11, 11)],
            100,
        );
        let a = file_id_for(&database, "a.flp");
        let b = file_id_for(&database, "b.flp");
        assert_eq!(
            database
                .list_activity_events(&a, None, MAX_ACTIVITY_PAGE_SIZE)
                .unwrap()
                .total_count,
            1
        );

        // The second publication observes only a.flp: b.flp flips to missing
        // while a.flp gains no duplicate history.
        stage_scan(&mut database, &root.id, &[("a.flp", 10, 10)], 200);
        assert_eq!(
            database
                .list_activity_events(&a, None, MAX_ACTIVITY_PAGE_SIZE)
                .unwrap()
                .total_count,
            1
        );
        let b_page = database
            .list_activity_events(&b, None, MAX_ACTIVITY_PAGE_SIZE)
            .unwrap();
        assert_eq!(b_page.total_count, 2);
        assert_eq!(b_page.events[0].event_type, ActivityEventType::ScanMissing);
        assert_eq!(b_page.events[0].actor, ActivityActor::Scanner);

        // Restoring b.flp records the return without duplicating discovery.
        stage_scan(
            &mut database,
            &root.id,
            &[("a.flp", 10, 10), ("b.flp", 11, 11)],
            300,
        );
        let b_page = database
            .list_activity_events(&b, None, MAX_ACTIVITY_PAGE_SIZE)
            .unwrap();
        assert_eq!(b_page.total_count, 3);
        assert_eq!(b_page.events[0].event_type, ActivityEventType::ScanRestored);
        assert_eq!(b_page.events[1].event_type, ActivityEventType::ScanMissing);
        assert_eq!(b_page.events[2].event_type, ActivityEventType::Discovered);
        assert_eq!(
            database
                .list_activity_events(&a, None, MAX_ACTIVITY_PAGE_SIZE)
                .unwrap()
                .total_count,
            1
        );
    }

    #[test]
    fn timeline_pages_newest_first_with_stable_cursor() {
        let directory = ActivityTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        stage_scan(&mut database, &root.id, &[("song.flp", 10, 10)], 100);
        let project_file_id = file_id_for(&database, "song.flp");
        for (index, progress) in (0..60).map(|index| (index, (index % 2) * 100)) {
            let occurred_at_ms = 200 + index;
            database
                .set_project_progress(
                    &project_file_id,
                    Some(progress),
                    occurred_at_ms,
                    ActivityActor::LocalUser,
                )
                .unwrap();
        }
        let first = database
            .list_activity_events(&project_file_id, None, MAX_ACTIVITY_PAGE_SIZE)
            .unwrap();
        assert_eq!(first.total_count, 61);
        assert_eq!(first.events.len(), MAX_ACTIVITY_PAGE_SIZE);
        assert!(first.has_more);
        let boundary = first.events.last().expect("first page is not empty");
        let second = database
            .list_activity_events(
                &project_file_id,
                Some(&ActivityCursor {
                    occurred_at_ms: boundary.occurred_at_ms,
                    id: boundary.id.clone(),
                }),
                MAX_ACTIVITY_PAGE_SIZE,
            )
            .unwrap();
        assert_eq!(second.total_count, 61);
        assert!(!second.has_more);
        assert_eq!(second.events.len(), 11);
        // Pages are disjoint and jointly cover the whole timeline.
        let first_ids: std::collections::BTreeSet<_> =
            first.events.iter().map(|event| &event.id).collect();
        for event in &second.events {
            assert!(!first_ids.contains(&event.id));
        }
        // Strict newest-first order across the page boundary.
        let joined = first.events.iter().chain(second.events.iter());
        let mut previous: Option<(i64, &str)> = None;
        for event in joined {
            if let Some((at_ms, id)) = previous {
                assert!(
                    (event.occurred_at_ms, event.id.as_str()) < (at_ms, id),
                    "timeline order must be strictly decreasing"
                );
            }
            previous = Some((event.occurred_at_ms, event.id.as_str()));
        }
    }

    #[test]
    fn timeline_rejects_unknown_files_malformed_events_and_cursors() {
        let directory = ActivityTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        stage_scan(&mut database, &root.id, &[("song.flp", 10, 10)], 100);
        let project_file_id = file_id_for(&database, "song.flp");

        assert!(matches!(
            database.list_activity_events("missing-file", None, MAX_ACTIVITY_PAGE_SIZE),
            Err(StorageError::NotFound)
        ));
        assert!(matches!(
            database.list_activity_events("", None, MAX_ACTIVITY_PAGE_SIZE),
            Err(StorageError::NotFound)
        ));
        for cursor in [
            ActivityCursor {
                occurred_at_ms: 0,
                id: "event".to_owned(),
            },
            ActivityCursor {
                occurred_at_ms: 10,
                id: String::new(),
            },
            ActivityCursor {
                occurred_at_ms: 10,
                id: "bad\0id".to_owned(),
            },
        ] {
            assert!(matches!(
                database.list_activity_events(&project_file_id, Some(&cursor), 10),
                Err(StorageError::InvalidCursor)
            ));
        }

        for (file, stage, at_ms) in [
            ("", "ws_mix", 200),
            (project_file_id.as_str(), "", 200),
            (project_file_id.as_str(), "ws_mix", 0),
            (project_file_id.as_str(), "ws_mix", -7),
        ] {
            assert!(matches!(
                database.set_project_stage(file, stage, at_ms, ActivityActor::LocalUser),
                Err(StorageError::NotFound | StorageError::InvalidSchema)
            ));
        }
        assert!(matches!(
            database.set_project_progress(&project_file_id, Some(40), 0, ActivityActor::LocalUser),
            Err(StorageError::InvalidSchema)
        ));
        assert!(matches!(
            database.set_project_progress(
                &project_file_id,
                Some(101),
                200,
                ActivityActor::LocalUser
            ),
            Err(StorageError::Conflict)
        ));

        // Oversize and non-object payloads fail closed at the write boundary.
        let oversized = format!(
            "{{\"v\":1,\"pad\":\"{}\"}}",
            "x".repeat(MAX_ACTIVITY_PAYLOAD_BYTES)
        );
        assert!(matches!(
            insert_activity_event_tx(
                &database.connection.transaction().unwrap(),
                &NewActivityEvent {
                    project_file_id: &project_file_id,
                    event_type: ActivityEventType::Discovered,
                    occurred_at_ms: 200,
                    actor: ActivityActor::Scanner,
                    payload_json: &oversized,
                    source_entity_id: None,
                    dedupe_key: None,
                },
            ),
            Err(StorageError::InvalidSchema)
        ));
    }

    #[test]
    fn pre_upgrade_mutations_skip_history_and_post_upgrade_mutations_record() {
        use crate::migrations::MIGRATIONS;
        let directory = ActivityTestDirectory::new();
        {
            let mut fixture =
                Database::open_with_migrations(directory.path(), &MIGRATIONS[..12]).unwrap();
            let root = fixture
                .add_scan_root("Projects", "C:\\Music\\Projects")
                .unwrap();
            stage_scan(&mut fixture, &root.id, &[("song.flp", 10, 10)], 100);
            let project_file_id = file_id_for(&fixture, "song.flp");
            // No ledger exists yet: the mutation succeeds and history is
            // simply not recorded, instead of failing the old code path.
            fixture
                .set_project_stage(&project_file_id, "ws_mix", 200, ActivityActor::LocalUser)
                .unwrap();
            let tables: i64 = fixture
                .connection
                .query_row(
                    "SELECT count(*) FROM sqlite_schema WHERE name = 'activity_event'",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(tables, 0);
        }
        let mut database = Database::open(directory.path()).unwrap();
        assert_eq!(database.schema_version().unwrap(), MIGRATIONS.len());
        let project_file_id = file_id_for(&database, "song.flp");
        database
            .set_project_stage(&project_file_id, "ws_sketch", 300, ActivityActor::LocalUser)
            .unwrap();
        let page = database
            .list_activity_events(&project_file_id, None, MAX_ACTIVITY_PAGE_SIZE)
            .unwrap();
        assert_eq!(page.total_count, 1);
        assert_eq!(page.events[0].event_type, ActivityEventType::StageChanged);
    }

    #[test]
    fn timeline_cascades_with_its_project_file() {
        let directory = ActivityTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        stage_scan(&mut database, &root.id, &[("song.flp", 10, 10)], 100);
        let project_file_id = file_id_for(&database, "song.flp");
        database
            .set_project_stage(&project_file_id, "ws_mix", 200, ActivityActor::LocalUser)
            .unwrap();
        assert_eq!(
            database
                .list_activity_events(&project_file_id, None, MAX_ACTIVITY_PAGE_SIZE)
                .unwrap()
                .total_count,
            2
        );
        database
            .connection
            .execute(
                "DELETE FROM file_location WHERE project_file_id = ?1",
                [&project_file_id],
            )
            .unwrap();
        database
            .connection
            .execute("DELETE FROM project_file WHERE id = ?1", [&project_file_id])
            .unwrap();
        assert!(matches!(
            database.list_activity_events(&project_file_id, None, MAX_ACTIVITY_PAGE_SIZE),
            Err(StorageError::NotFound)
        ));
    }

    #[test]
    fn stored_rows_with_malformed_payloads_and_references_fail_closed() {
        let directory = ActivityTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        stage_scan(&mut database, &root.id, &[("song.flp", 10, 10)], 100);
        let project_file_id = file_id_for(&database, "song.flp");

        // The schema CHECKs bound payload length but cannot express JSON
        // validity or object-ness, and nothing in the read path re-checks
        // the write-time rules. Raw rows below satisfy every CHECK yet
        // violate rules the write boundary enforces; reading them back
        // must fail closed instead of returning them as trustworthy.
        let insert_raw = |database: &Database,
                          id: &str,
                          payload_json: &str,
                          source_entity_id: Option<&str>,
                          occurred_at_ms: i64| {
            database
                .connection
                .execute(
                    "INSERT INTO activity_event
                      (id, project_file_id, event_type, occurred_at_ms, actor,
                       payload_json, source_entity_id, dedupe_key)
                     VALUES (?1, ?2, 'discovered', ?3, 'scanner', ?4, ?5, NULL)",
                    rusqlite::params![
                        id,
                        project_file_id,
                        occurred_at_ms,
                        payload_json,
                        source_entity_id,
                    ],
                )
                .unwrap();
        };
        let delete_raw = |database: &Database, id: &str| {
            database
                .connection
                .execute("DELETE FROM activity_event WHERE id = ?1", [id])
                .unwrap();
        };

        // Control: a well-formed raw row still reads back fine.
        insert_raw(&database, "raw-valid", "{\"v\":1}", None, 500);
        let page = database
            .list_activity_events(&project_file_id, None, MAX_ACTIVITY_PAGE_SIZE)
            .unwrap();
        assert!(page.events.iter().any(|event| event.id == "raw-valid"));
        delete_raw(&database, "raw-valid");

        for (label, id, payload, source) in [
            ("non-object payload", "raw-array", "[1,2]", None),
            ("invalid JSON payload", "raw-text", "not json", None),
            ("scalar payload", "raw-scalar", "42", None),
            ("truncated payload", "raw-truncated", "{\"v\":1", None),
            (
                "NUL in source reference",
                "raw-nul-source",
                "{\"v\":1}",
                Some("run\0id"),
            ),
            ("NUL in event id", "raw\0id", "{\"v\":1}", None),
        ] {
            insert_raw(&database, id, payload, source, 600);
            assert!(
                matches!(
                    database.list_activity_events(&project_file_id, None, MAX_ACTIVITY_PAGE_SIZE),
                    Err(StorageError::InvalidSchema)
                ),
                "{label} must fail closed on read"
            );
            delete_raw(&database, id);
        }

        // With every malformed row gone the legitimate row reads again.
        let page = database
            .list_activity_events(&project_file_id, None, MAX_ACTIVITY_PAGE_SIZE)
            .unwrap();
        assert_eq!(page.total_count, 1);
    }

    #[test]
    fn activity_reference_write_rejects_oversized_source_ids() {
        let (_directory, mut database, project_file_id) = database_with_one_activity();
        let source_entity_id = "x".repeat(MAX_ACTIVITY_REFERENCE_BYTES + 1);
        let event = NewActivityEvent {
            project_file_id: &project_file_id,
            event_type: ActivityEventType::Discovered,
            occurred_at_ms: 700,
            actor: ActivityActor::Scanner,
            payload_json: "{\"v\":1}",
            source_entity_id: Some(&source_entity_id),
            dedupe_key: None,
        };
        let transaction = database.connection.transaction().unwrap();
        assert!(matches!(
            insert_activity_event_tx(&transaction, &event),
            Err(StorageError::InvalidSchema)
        ));
    }

    #[test]
    fn activity_reference_read_rejects_oversized_stored_fields() {
        let (_directory, database, project_file_id) = database_with_one_activity();
        let oversized_reference = "x".repeat(MAX_ACTIVITY_REFERENCE_BYTES + 1);
        let insert_raw = |id: &str, source_entity_id: Option<&str>| {
            database
                .connection
                .execute(
                    "INSERT INTO activity_event
                      (id, project_file_id, event_type, occurred_at_ms, actor,
                       payload_json, source_entity_id, dedupe_key)
                     VALUES (?1, ?2, 'discovered', 700, 'scanner', '{\"v\":1}', ?3, NULL)",
                    rusqlite::params![id, project_file_id, source_entity_id],
                )
                .unwrap();
        };
        let delete_raw = |id: &str| {
            database
                .connection
                .execute("DELETE FROM activity_event WHERE id = ?1", [id])
                .unwrap();
        };

        for (id, source_entity_id) in [
            (oversized_reference.as_str(), None),
            ("raw-overlong-source", Some(oversized_reference.as_str())),
        ] {
            insert_raw(id, source_entity_id);
            assert!(matches!(
                database.list_activity_events(&project_file_id, None, MAX_ACTIVITY_PAGE_SIZE),
                Err(StorageError::InvalidSchema)
            ));
            delete_raw(id);
        }
    }

    #[test]
    fn activity_reference_cursor_rejects_oversized_ids() {
        let (_directory, database, project_file_id) = database_with_one_activity();
        let cursor = ActivityCursor {
            occurred_at_ms: 700,
            id: "x".repeat(MAX_ACTIVITY_REFERENCE_BYTES + 1),
        };
        assert!(matches!(
            database.list_activity_events(&project_file_id, Some(&cursor), 10),
            Err(StorageError::InvalidCursor)
        ));
    }
}
