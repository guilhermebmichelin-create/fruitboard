//! Device-local Phase 7 export association suggestion storage (issue #504).
//!
//! Rust is the sole writer. Matcher recomputation creates or updates only
//! `suggested` rows. Confirmed and rejected manual decisions are authoritative
//! and are never overwritten or deleted by matching, rescans, restarts, or
//! algorithm-version changes. Every suggestion persists explicit bounded
//! text evidence, score, and rule/algorithm version. No audio is read, hashed,
//! sniffed, played, or mutated here.

use super::{Database, Result, StorageError};
use fruitboard_export_matcher::{
    EXPORT_MATCH_ALGORITHM_VERSION, ExportMatcher, MAX_EVIDENCE_JSON_BYTES, MatchCandidate,
    MatchEvidence, MatchLimits, MatchOutcome, MatchProject, validate_project_display_text,
};
use fruitboard_media_enumeration::validate_display_filename;
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize, Serializer};
use std::collections::BTreeSet;

fn serialize_i64_string<S>(value: &i64, serializer: S) -> std::result::Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serializer.serialize_str(&value.to_string())
}

pub const MAX_EXPORT_ASSOCIATION_PAGE_SIZE: usize = 100;
const MAX_CURSOR_BYTES: usize = 32;
const MAX_CURSOR_OFFSET: usize = 1_000_000;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportAssociationState {
    Suggested,
    Confirmed,
    Rejected,
}

impl ExportAssociationState {
    fn parse(value: &str) -> Result<Self> {
        match value {
            "suggested" => Ok(Self::Suggested),
            "confirmed" => Ok(Self::Confirmed),
            "rejected" => Ok(Self::Rejected),
            _ => Err(StorageError::InvalidSchema),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Suggested => "suggested",
            Self::Confirmed => "confirmed",
            Self::Rejected => "rejected",
        }
    }
}

/// Fixed out-of-band outcome summary for one matcher recomputation. No path,
/// filename, score, or evidence text is included.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportAssociationApplySummary {
    pub outcome: MatchOutcome,
    pub authoritative: bool,
    pub algorithm_version: String,
    pub comparisons: u64,
    pub created: usize,
    pub updated: usize,
    pub unchanged: usize,
    pub preserved_manual: usize,
}

/// Path-free, bounded suggestion/decision read model for the later
/// confirmation/override slice. Labels are approved display text only; no
/// locator, root identity, folder, score input, or raw OS/parser data is
/// exposed.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportAssociationSummary {
    pub id: String,
    pub project_file_id: String,
    pub exported_audio_id: String,
    pub project_display_filename: String,
    pub export_display_filename: String,
    pub state: ExportAssociationState,
    pub score: u8,
    pub algorithm_version: String,
    pub evidence: MatchEvidence,
    pub manual_override_at_ms: Option<i64>,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportAssociationPage {
    pub items: Vec<ExportAssociationSummary>,
    pub next_cursor: Option<String>,
    pub has_more: bool,
}

/// Future sync projection approved for Phase 11 planning only: decision
/// identity/state metadata, never paths, labels, audio, tokens, or raw
/// evidence. Only manually decided confirmed/rejected rows are projected;
/// recomputable suggestions are excluded as required by SYNC.md.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportAssociationDecisionProjection {
    pub decision_id: String,
    pub state: ExportAssociationState,
    #[serde(serialize_with = "serialize_i64_string")]
    pub decided_at_ms: i64,
}

struct PreparedSuggestion {
    project_file_id: String,
    exported_audio_id: String,
    score: u8,
    algorithm_version: String,
    evidence_json: String,
}

fn decode_cursor(cursor: &str) -> Result<usize> {
    if cursor.is_empty() || cursor.len() > MAX_CURSOR_BYTES {
        return Err(StorageError::InvalidCursor);
    }
    let Some(rest) = cursor.strip_prefix("v1:") else {
        return Err(StorageError::InvalidCursor);
    };
    if rest.is_empty()
        || rest.len() > 7
        || !rest.bytes().all(|byte| byte.is_ascii_digit())
        || (rest.len() > 1 && rest.starts_with('0'))
    {
        return Err(StorageError::InvalidCursor);
    }
    let offset = rest
        .parse::<usize>()
        .map_err(|_| StorageError::InvalidCursor)?;
    if offset > MAX_CURSOR_OFFSET {
        return Err(StorageError::InvalidCursor);
    }
    Ok(offset)
}

fn load_match_candidates(connection: &rusqlite::Connection) -> Result<Vec<MatchCandidate>> {
    let mut statement = connection.prepare(
        "SELECT el.exported_audio_id, ea.display_filename, ea.byte_size,
                ea.modified_at_ns, el.ambiguous_hardlink, el.locator, sr.id
         FROM export_location AS el
         JOIN exported_audio AS ea ON ea.id = el.exported_audio_id
         JOIN scan_root AS sr ON sr.id = el.scan_root_id
         WHERE el.retired_at_ms IS NULL
           AND el.presence = 'present'
           AND sr.enabled = 1
           AND sr.mode = 'local_ntfs'
         ORDER BY el.id COLLATE BINARY",
    )?;
    let rows = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, i64>(3)?,
                row.get::<_, i64>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, String>(6)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut seen = BTreeSet::new();
    let mut candidates = Vec::new();
    for (audio_id, display_filename, byte_size, modified_at_ns, ambiguous, locator, root_id) in rows
    {
        if !seen.insert(audio_id.clone()) {
            continue;
        }
        let byte_size = u64::try_from(byte_size).map_err(|_| StorageError::InvalidSchema)?;
        if ambiguous != 0 && ambiguous != 1 {
            return Err(StorageError::InvalidSchema);
        }
        let components: Vec<&str> = locator.split('\\').collect();
        if components.is_empty() || components.len() > 65 {
            return Err(StorageError::Conflict);
        }
        let folder = components[..components.len() - 1]
            .iter()
            .map(|component| (*component).to_owned())
            .collect::<Vec<_>>();
        let candidate = MatchCandidate::new(
            &audio_id,
            &display_filename,
            byte_size,
            modified_at_ns,
            ambiguous == 1,
            &root_id,
            folder,
        )
        .map_err(|_| StorageError::Conflict)?;
        candidates.push(candidate);
    }
    Ok(candidates)
}

fn load_match_projects(connection: &rusqlite::Connection) -> Result<Vec<MatchProject>> {
    let mut statement = connection.prepare(
        "SELECT pf.id, pf.display_filename, pf.modified_at_ms, fl.relative_path, sr.id
         FROM project_file AS pf
         JOIN file_location AS fl ON fl.project_file_id = pf.id
         JOIN scan_root AS sr ON sr.id = fl.scan_root_id
         WHERE fl.presence = 'present'
           AND sr.enabled = 1
           AND sr.mode = 'local_ntfs'
         ORDER BY pf.id COLLATE BINARY, fl.locator_key COLLATE BINARY, fl.id COLLATE BINARY",
    )?;
    let rows = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut seen = BTreeSet::new();
    let mut projects = Vec::new();
    for (project_id, display_filename, modified_at_ms, relative_path, root_id) in rows {
        if !seen.insert(project_id.clone()) {
            continue;
        }
        let components: Vec<&str> = relative_path.split(['\\', '/']).collect();
        if components.is_empty() || components.len() > 65 {
            return Err(StorageError::Conflict);
        }
        let folder = components[..components.len() - 1]
            .iter()
            .map(|component| (*component).to_owned())
            .collect::<Vec<_>>();
        let project = MatchProject::new(
            &project_id,
            &display_filename,
            modified_at_ms,
            &root_id,
            folder,
        )
        .map_err(|_| StorageError::Conflict)?;
        projects.push(project);
    }
    Ok(projects)
}

impl Database {
    /// Recompute suggestion-only export associations with the current v1
    /// algorithm. Creates/updates `suggested` rows only; confirmed/rejected
    /// manual decisions are never touched and nothing is ever deleted.
    pub fn recompute_export_associations(
        &mut self,
        now_ms: i64,
    ) -> Result<ExportAssociationApplySummary> {
        let matcher = ExportMatcher::v1();
        self.recompute_export_associations_with_matcher(&matcher, now_ms)
    }

    pub fn recompute_export_associations_with_matcher(
        &mut self,
        matcher: &ExportMatcher,
        now_ms: i64,
    ) -> Result<ExportAssociationApplySummary> {
        self.recompute_export_associations_with_limits(matcher, &MatchLimits::default(), now_ms)
    }

    /// Bounded recomputation variant used by deterministic limit tests and
    /// future callers that lower matcher limits. Raising limits is rejected by
    /// [`MatchLimits::validate`] and returns the fixed `invalid` outcome.
    pub fn recompute_export_associations_with_limits(
        &mut self,
        matcher: &ExportMatcher,
        limits: &MatchLimits,
        now_ms: i64,
    ) -> Result<ExportAssociationApplySummary> {
        if now_ms <= 0 {
            return Err(StorageError::Conflict);
        }
        let candidates = load_match_candidates(&self.connection)?;
        let projects = load_match_projects(&self.connection)?;
        let evaluation = matcher.evaluate_with_limits(&candidates, &projects, limits);
        let outcome = evaluation.outcome();
        if !evaluation.is_authoritative() {
            return Ok(ExportAssociationApplySummary {
                outcome,
                authoritative: false,
                algorithm_version: evaluation.algorithm_version().to_owned(),
                comparisons: evaluation.comparisons(),
                created: 0,
                updated: 0,
                unchanged: 0,
                preserved_manual: 0,
            });
        }
        let mut prepared = Vec::with_capacity(evaluation.suggestions().len());
        for suggestion in evaluation.suggestions() {
            if !suggestion.evidence.validate(matcher.algorithm_version()) {
                return Err(StorageError::InvalidSchema);
            }
            let evidence_json = serde_json::to_string(&suggestion.evidence)
                .map_err(|_| StorageError::InvalidSchema)?;
            if evidence_json.len() > MAX_EVIDENCE_JSON_BYTES {
                return Err(StorageError::InvalidSchema);
            }
            prepared.push(PreparedSuggestion {
                project_file_id: suggestion.project_file_id.clone(),
                exported_audio_id: suggestion.exported_audio_id.clone(),
                score: suggestion.score,
                algorithm_version: suggestion.algorithm_version.clone(),
                evidence_json,
            });
        }
        let mut summary = ExportAssociationApplySummary {
            outcome,
            authoritative: true,
            algorithm_version: matcher.algorithm_version().to_owned(),
            comparisons: evaluation.comparisons(),
            created: 0,
            updated: 0,
            unchanged: 0,
            preserved_manual: 0,
        };
        let matcher_version = matcher.algorithm_version().to_owned();
        self.transaction(|transaction| {
            for suggestion in &prepared {
                if suggestion.score > 100
                    || suggestion.algorithm_version != matcher_version
                    || suggestion.project_file_id.is_empty()
                    || suggestion.exported_audio_id.is_empty()
                {
                    return Err(StorageError::InvalidSchema);
                }
                let existing = transaction
                    .query_row(
                        "SELECT id, state, score, algorithm_version, evidence_json
                         FROM export_association
                         WHERE project_file_id = ?1 AND exported_audio_id = ?2",
                        params![&suggestion.project_file_id, &suggestion.exported_audio_id],
                        |row| {
                            Ok((
                                row.get::<_, String>(0)?,
                                row.get::<_, String>(1)?,
                                row.get::<_, i64>(2)?,
                                row.get::<_, String>(3)?,
                                row.get::<_, String>(4)?,
                            ))
                        },
                    )
                    .optional()?;
                match existing {
                    None => {
                        transaction.execute(
                            "INSERT INTO export_association
                             (id, project_file_id, exported_audio_id, state, score,
                              algorithm_version, evidence_json, manual_override_at_ms,
                              created_at_ms, updated_at_ms)
                             VALUES (?1, ?2, ?3, 'suggested', ?4, ?5, ?6, NULL, ?7, ?7)",
                            params![
                                uuid::Uuid::now_v7().to_string(),
                                &suggestion.project_file_id,
                                &suggestion.exported_audio_id,
                                i64::from(suggestion.score),
                                &suggestion.algorithm_version,
                                &suggestion.evidence_json,
                                now_ms,
                            ],
                        )?;
                        summary.created += 1;
                    }
                    Some((id, state_text, old_score, old_version, old_evidence)) => {
                        let state = ExportAssociationState::parse(&state_text)?;
                        if state != ExportAssociationState::Suggested {
                            // Manual confirmed/rejected decisions are
                            // authoritative. Never update their score,
                            // evidence, version, state, or manual timestamp.
                            summary.preserved_manual += 1;
                            continue;
                        }
                        if old_score == i64::from(suggestion.score)
                            && old_version == suggestion.algorithm_version
                            && old_evidence == suggestion.evidence_json
                        {
                            summary.unchanged += 1;
                            continue;
                        }
                        let changed = transaction.execute(
                            "UPDATE export_association
                             SET score = ?1, algorithm_version = ?2,
                                 evidence_json = ?3, updated_at_ms = ?4
                             WHERE id = ?5 AND state = 'suggested'",
                            params![
                                i64::from(suggestion.score),
                                &suggestion.algorithm_version,
                                &suggestion.evidence_json,
                                now_ms,
                                &id,
                            ],
                        )?;
                        if changed != 1 {
                            return Err(StorageError::Conflict);
                        }
                        summary.updated += 1;
                    }
                }
            }
            Ok(())
        })?;
        Ok(summary)
    }

    /// Bounded, path-free page of stored suggestions and manual decisions.
    pub fn list_export_associations(
        &self,
        page_size: usize,
        cursor: Option<&str>,
    ) -> Result<ExportAssociationPage> {
        if page_size == 0 || page_size > MAX_EXPORT_ASSOCIATION_PAGE_SIZE {
            return Err(StorageError::InvalidSchema);
        }
        let offset = match cursor {
            Some(value) => decode_cursor(value)?,
            None => 0,
        };
        let mut statement = self.connection.prepare(
            "SELECT a.id, a.project_file_id, a.exported_audio_id,
                    pf.display_filename, ea.display_filename,
                    a.state, a.score, a.algorithm_version, a.evidence_json,
                    a.manual_override_at_ms, a.created_at_ms, a.updated_at_ms
             FROM export_association AS a
             JOIN project_file AS pf ON pf.id = a.project_file_id
             JOIN exported_audio AS ea ON ea.id = a.exported_audio_id
             ORDER BY a.id COLLATE BINARY
             LIMIT ?1 OFFSET ?2",
        )?;
        let fetch_limit = i64::try_from(page_size + 1).map_err(|_| StorageError::InvalidSchema)?;
        let offset_i64 = i64::try_from(offset).map_err(|_| StorageError::InvalidSchema)?;
        let rows = statement
            .query_map(params![fetch_limit, offset_i64], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, i64>(6)?,
                    row.get::<_, String>(7)?,
                    row.get::<_, String>(8)?,
                    row.get::<_, Option<i64>>(9)?,
                    row.get::<_, i64>(10)?,
                    row.get::<_, i64>(11)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let has_more = rows.len() > page_size;
        let mut items = Vec::with_capacity(rows.len().min(page_size));
        for row in rows.into_iter().take(page_size) {
            let (
                id,
                project_file_id,
                exported_audio_id,
                project_display_filename,
                export_display_filename,
                state,
                score,
                algorithm_version,
                evidence_json,
                manual_override_at_ms,
                created_at_ms,
                updated_at_ms,
            ) = row;
            let state = ExportAssociationState::parse(&state)?;
            let score = u8::try_from(score).map_err(|_| StorageError::InvalidSchema)?;
            if score > 100 {
                return Err(StorageError::InvalidSchema);
            }
            if !validate_display_filename(&export_display_filename).is_ok()
                || !validate_project_display_text(&project_display_filename)
            {
                return Err(StorageError::InvalidSchema);
            }
            if evidence_json.len() > MAX_EVIDENCE_JSON_BYTES {
                return Err(StorageError::InvalidSchema);
            }
            let evidence: MatchEvidence =
                serde_json::from_str(&evidence_json).map_err(|_| StorageError::InvalidSchema)?;
            if !evidence.validate(&algorithm_version) {
                return Err(StorageError::InvalidSchema);
            }
            match (state, manual_override_at_ms) {
                (ExportAssociationState::Suggested, None) => {}
                (ExportAssociationState::Confirmed | ExportAssociationState::Rejected, Some(_)) => {
                }
                _ => return Err(StorageError::InvalidSchema),
            }
            items.push(ExportAssociationSummary {
                id,
                project_file_id,
                exported_audio_id,
                project_display_filename,
                export_display_filename,
                state,
                score,
                algorithm_version,
                evidence,
                manual_override_at_ms,
                created_at_ms,
                updated_at_ms,
            });
        }
        let next_cursor = has_more.then(|| format!("v1:{}", offset + items.len()));
        Ok(ExportAssociationPage {
            items,
            next_cursor,
            has_more,
        })
    }

    /// Bounded decision-only projection prepared for the future Phase 11 sync
    /// design. Never includes paths, labels, audio, tokens, scores, or raw
    /// evidence; suggestions are recomputable and excluded.
    pub fn list_export_association_decision_projection(
        &self,
    ) -> Result<Vec<ExportAssociationDecisionProjection>> {
        let mut statement = self.connection.prepare(
            "SELECT id, state, manual_override_at_ms
             FROM export_association
             WHERE state IN ('confirmed', 'rejected')
             ORDER BY id COLLATE BINARY",
        )?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<i64>>(2)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let mut projection = Vec::with_capacity(rows.len());
        for (decision_id, state, decided_at_ms) in rows {
            let state = ExportAssociationState::parse(&state)?;
            if !matches!(
                state,
                ExportAssociationState::Confirmed | ExportAssociationState::Rejected
            ) {
                return Err(StorageError::InvalidSchema);
            }
            let decided_at_ms = decided_at_ms.ok_or(StorageError::InvalidSchema)?;
            projection.push(ExportAssociationDecisionProjection {
                decision_id,
                state,
                decided_at_ms,
            });
        }
        Ok(projection)
    }
}

/// Re-exported for callers that build a fixed algorithm-version test matcher.
pub const CURRENT_EXPORT_MATCH_ALGORITHM_VERSION: &str = EXPORT_MATCH_ALGORITHM_VERSION;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exports::{ExportFormat, ExportObservation};
    use crate::migrations::{MIGRATIONS, Migration};
    use crate::{ExportPresence, ScanRoot};
    use fruitboard_export_matcher::{
        EXPORT_MATCH_ALGORITHM_VERSION, ExportMatcher, MatchAmbiguity, MatchLimits,
        MatchNameClassification, MatchOutcome, MatchPresentation, MatchReviewState,
    };
    use std::fs;
    use std::path::{Path, PathBuf};

    struct TestDirectory(PathBuf);
    impl TestDirectory {
        fn new() -> Self {
            let directory = std::env::temp_dir()
                .join(format!("fruitboard-associations-{}", uuid::Uuid::now_v7()));
            fs::create_dir(&directory).unwrap();
            Self(directory)
        }
        fn path(&self) -> &Path {
            &self.0
        }
        fn database(&self) -> PathBuf {
            self.0.join("storage/fruitboard.db")
        }
    }
    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn v1_key(locator: &str) -> String {
        let mut encoded = String::from("v1:");
        for (index, component) in locator.split('\\').enumerate() {
            if index > 0 {
                encoded.push('/');
            }
            encoded.push_str("s:");
            for byte in component.as_bytes() {
                if matches!(byte, b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~')
                {
                    encoded.push(*byte as char);
                } else {
                    encoded.push_str(&format!("%{byte:02X}"));
                }
            }
        }
        encoded
    }

    fn observation(locator: &str, file_id: &str, size: u64) -> ExportObservation {
        let display_filename = locator.rsplit('\\').next().unwrap().to_owned();
        let extension = display_filename
            .rsplit_once('.')
            .map(|(_, extension)| extension)
            .unwrap_or_default();
        let format = match extension.to_ascii_lowercase().as_str() {
            "wav" => ExportFormat::Wav,
            "mp3" => ExportFormat::Mp3,
            "flac" => ExportFormat::Flac,
            _ => ExportFormat::Wav,
        };
        ExportObservation {
            locator: locator.to_owned(),
            locator_key: v1_key(locator),
            display_filename,
            format,
            byte_size: size,
            modified_at_ns: 2_000_000_000_000,
            identity_volume_serial: "7".to_owned(),
            identity_file_id: file_id.to_owned(),
            hardlink_count: Some(1),
            ambiguous_hardlink: false,
        }
    }

    fn seed_project(database: &Database, root: &ScanRoot, id: &str, relative_path: &str) {
        let display_filename = relative_path
            .rsplit(['\\', '/'])
            .next()
            .unwrap_or(relative_path);
        let locator_key = v1_key(relative_path);
        database
            .connection
            .execute(
                "INSERT INTO project_file
                 (id, display_filename, extension, byte_size, modified_at_ms,
                  created_at_ms, updated_at_ms, modified_at_ns)
                 VALUES (?1, ?2, '.flp', 10, 1000, 1, 1, 1000000000)",
                params![id, display_filename],
            )
            .unwrap();
        database
            .connection
            .execute(
                "INSERT INTO file_location
                 (id, project_file_id, scan_root_id, normalized_path, relative_path,
                  byte_size, modified_at_ms, volume_id, filesystem_file_id, presence,
                  created_at_ms, updated_at_ms, locator_key, modified_at_ns)
                 VALUES (?1, ?2, ?3, ?4, ?4, 10, 1000, 1, '1', 'present', 1, 1, ?5, 1000000000)",
                params![
                    format!("loc-{id}"),
                    id,
                    &root.id,
                    relative_path,
                    &locator_key
                ],
            )
            .unwrap();
    }

    fn setup() -> (TestDirectory, Database, ScanRoot) {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        seed_project(&database, &root, "project-a", r"Albums\Song.flp");
        (directory, database, root)
    }

    fn set_manual(database: &Database, id: &str, state: &str, manual_ms: i64) {
        let changed = database
            .connection
            .execute(
                "UPDATE export_association
                 SET state = ?1, manual_override_at_ms = ?2, updated_at_ms = ?2
                 WHERE id = ?3 AND state = 'suggested'",
                params![state, manual_ms, id],
            )
            .unwrap();
        assert_eq!(changed, 1);
    }

    #[test]
    fn recomputation_creates_only_suggestions_is_deterministic_and_preserves_manual_rows() {
        let (_directory, mut database, root) = setup();
        let exports = [
            observation(r"Albums\Exports\Song.wav", "11", 2_000_000),
            observation(r"Exports\Song.flac", "12", 2_000_000),
        ];
        database
            .apply_export_enumeration(&root.id, &exports, 1_000)
            .unwrap();
        let summary = database.recompute_export_associations(2_000).unwrap();
        assert_eq!(summary.outcome, MatchOutcome::Complete);
        assert!(summary.authoritative);
        assert_eq!(summary.algorithm_version, EXPORT_MATCH_ALGORITHM_VERSION);
        assert_eq!(summary.created, 2);
        assert_eq!(summary.comparisons, 2);

        let page = database.list_export_associations(100, None).unwrap();
        assert_eq!(page.items.len(), 2);
        assert!(
            page.items
                .iter()
                .all(|item| item.state == ExportAssociationState::Suggested)
        );
        assert!(
            page.items
                .iter()
                .all(|item| item.manual_override_at_ms.is_none())
        );
        assert!(page.items.iter().all(|item| {
            item.evidence.review_state == MatchReviewState::UnreviewedSuggestion
                && item.evidence.presentation == MatchPresentation::Likely
                && item.evidence.requires_explicit_confirmation
                && item.evidence.ambiguity == MatchAmbiguity::MultipleCandidates
                && item.evidence.validate(EXPORT_MATCH_ALGORITHM_VERSION)
        }));
        let serialized = serde_json::to_value(&page).unwrap();
        assert!(serialized.get("locator").is_none());
        let text = serde_json::to_string(&page).unwrap();
        assert!(!text.contains("C:\\\\Music"));
        assert!(!text.contains("Albums\\\\Exports"));
        assert!(!text.contains("confirmed"));
        assert!(!text.contains("rejected"));

        // Deterministic replay: same inputs return identical rows, IDs, and
        // timestamps without rewriting anything.
        let replay = database.recompute_export_associations(9_000).unwrap();
        assert_eq!(replay.outcome, MatchOutcome::Complete);
        assert_eq!(replay.created, 0);
        assert_eq!(replay.updated, 0);
        assert_eq!(replay.unchanged, 2);
        assert_eq!(database.list_export_associations(100, None).unwrap(), page);

        // Manual decisions are authoritative and rejection memory survives
        // rescans and a deterministic algorithm-version change.
        let rejected_id = page
            .items
            .iter()
            .find(|item| item.export_display_filename == "Song.wav")
            .unwrap()
            .id
            .clone();
        let confirmed_id = page
            .items
            .iter()
            .find(|item| item.export_display_filename == "Song.flac")
            .unwrap()
            .id
            .clone();
        set_manual(&database, &rejected_id, "rejected", 3_000);
        set_manual(&database, &confirmed_id, "confirmed", 3_500);
        let manual_before = database.list_export_associations(100, None).unwrap();

        // Rescan (enumeration + matcher) does not auto-confirm or overwrite.
        database
            .apply_export_enumeration(&root.id, &exports, 4_000)
            .unwrap();
        let summary = database.recompute_export_associations(4_100).unwrap();
        assert_eq!(summary.preserved_manual, 2);
        assert_eq!(summary.created, 0);
        assert_eq!(summary.updated, 0);

        // Algorithm-version change updates only suggestions; manual decisions
        // keep their original version, evidence, state, and timestamp.
        let v2 = ExportMatcher::with_algorithm_version("export-match-v2").unwrap();
        let summary = database
            .recompute_export_associations_with_matcher(&v2, 5_000)
            .unwrap();
        assert_eq!(summary.preserved_manual, 2);
        let after = database.list_export_associations(100, None).unwrap();
        for item in &after.items {
            let before = manual_before
                .items
                .iter()
                .find(|candidate| candidate.id == item.id)
                .unwrap();
            if item.state == ExportAssociationState::Suggested {
                assert_eq!(item.algorithm_version, "export-match-v2");
            } else {
                assert_eq!(item, before);
            }
        }
        assert_eq!(
            after
                .items
                .iter()
                .filter(|item| item.state == ExportAssociationState::Rejected)
                .count(),
            1
        );
        assert_eq!(
            after
                .items
                .iter()
                .filter(|item| item.state == ExportAssociationState::Confirmed)
                .count(),
            1
        );

        // Missing/rescan keeps rows and manual decisions; the stale suggestion
        // is preserved (never deleted) when its file is missing.
        database
            .apply_export_enumeration(&root.id, &[], 6_000)
            .unwrap();
        assert!(
            database
                .list_export_candidates(&root.id, 10, None)
                .unwrap()
                .items
                .iter()
                .all(|item| item.presence == ExportPresence::Missing)
        );
        let summary = database.recompute_export_associations(6_100).unwrap();
        assert_eq!(summary.created, 0);
        assert_eq!(summary.preserved_manual, 0);
        assert_eq!(
            database
                .list_export_associations(100, None)
                .unwrap()
                .items
                .len(),
            2
        );

        // Future sync projection contains only decision identity/state/time
        // metadata for confirmed/rejected rows; no labels, paths, evidence, or
        // suggestions.
        let projection = database
            .list_export_association_decision_projection()
            .unwrap();
        assert_eq!(projection.len(), 2);
        let projection_json = serde_json::to_value(&projection).unwrap();
        for entry in projection_json.as_array().unwrap() {
            let object = entry.as_object().unwrap();
            let keys: Vec<&str> = object.keys().map(String::as_str).collect();
            assert_eq!(keys.len(), 3);
            assert!(object.contains_key("decisionId"));
            assert!(object.contains_key("state"));
            assert!(object.contains_key("decidedAtMs"));
            assert!(!object.values().any(|value| {
                value
                    .as_str()
                    .is_some_and(|text| text.contains("Song") || text.contains("Music"))
            }));
        }
    }

    #[test]
    fn limit_breach_and_manual_verified_before_writes_have_fixed_outcomes() {
        let (_directory, mut database, root) = setup();
        let exports = [
            observation(r"Albums\Exports\Song.wav", "21", 2_000_000),
            observation(r"Exports\Song.mp3", "22", 2_000_000),
        ];
        database
            .apply_export_enumeration(&root.id, &exports, 1_000)
            .unwrap();
        let limits = MatchLimits {
            max_comparisons: 1,
            ..Default::default()
        };
        let summary = database
            .recompute_export_associations_with_limits(&ExportMatcher::v1(), &limits, 2_000)
            .unwrap();
        assert_eq!(summary.outcome, MatchOutcome::ResourceLimit);
        assert!(!summary.authoritative);
        assert_eq!(summary.created + summary.updated + summary.unchanged, 0);
        assert!(
            database
                .list_export_associations(100, None)
                .unwrap()
                .items
                .is_empty()
        );
        assert_eq!(
            database.recompute_export_associations(0),
            Err(StorageError::Conflict)
        );
        let created = database.recompute_export_associations(3_000).unwrap();
        assert_eq!(created.created, 2);
        let page = database.list_export_associations(1, None).unwrap();
        assert_eq!(page.items.len(), 1);
        assert!(page.has_more);
        let cursor = page.next_cursor.clone().unwrap();
        let second = database.list_export_associations(1, Some(&cursor)).unwrap();
        assert_eq!(second.items.len(), 1);
        assert!(!second.has_more);
        for bad in ["", "v1:", "v2:0", "v1:01", "v1:not-a-number", "v1:1000001"] {
            assert_eq!(
                database.list_export_associations(10, Some(bad)),
                Err(StorageError::InvalidCursor)
            );
        }
        assert_eq!(
            database.list_export_associations(0, None),
            Err(StorageError::InvalidSchema)
        );
        assert_eq!(
            database.list_export_associations(MAX_EXPORT_ASSOCIATION_PAGE_SIZE + 1, None),
            Err(StorageError::InvalidSchema)
        );
    }

    #[test]
    fn planted_saved_strings_are_not_matched_and_do_not_probe_or_alter_files() {
        let (directory, mut database, root) = setup();
        let outside_file = directory.path().join("outside-sentinel.wav");
        fs::write(&outside_file, b"synthetic outside sentinel bytes").unwrap();
        let sentinel_before = fs::read(&outside_file).unwrap();
        let planted = format!(
            r#"{{"projectionVersion":1,"sampleReferences":{{"status":"extracted","items":[{{"status":"inferred","value":{:?},"method":"sampler-label-for-known-build","confidence":"high"}}]}}}}"#,
            outside_file.to_string_lossy()
        );
        database
            .connection
            .execute(
                "INSERT INTO metadata_snapshot
                 (id, project_file_id, input_root_id, input_location_id,
                  input_root_revision, input_file_revision, input_location_revision,
                  input_byte_size, input_modified_at_ns, input_content_sha256,
                  adapter_id, adapter_version, protocol_version, parser_schema_version,
                  projection_version, outcome, payload_json, parsed_at_ms)
                 VALUES ('snap-planted', 'project-a', ?1, 'loc-project-a', 0, 0, 0,
                         10, 1000000000, ?2, 'rust-flp-parser', '0.1.0', 1, 1, 1,
                         'complete', ?3, 100)",
                params![&root.id, "a".repeat(64), planted],
            )
            .unwrap();
        database
            .connection
            .execute(
                "UPDATE project_file SET current_metadata_snapshot_id = 'snap-planted'
                 WHERE id = 'project-a'",
                [],
            )
            .unwrap();
        let summary = database.recompute_export_associations(2_000).unwrap();
        assert_eq!(summary.outcome, MatchOutcome::Complete);
        assert_eq!(summary.created, 0);
        assert_eq!(fs::read(&outside_file).unwrap(), sentinel_before);

        // A genuine in-root export matches the validated project display
        // metadata; the planted outside saved string is never used or exposed.
        let genuine = observation(r"Albums\Song.wav", "31", 2_000_000);
        database
            .apply_export_enumeration(&root.id, &[genuine], 3_000)
            .unwrap();
        let summary = database.recompute_export_associations(3_100).unwrap();
        assert_eq!(summary.created, 1);
        let page = database.list_export_associations(10, None).unwrap();
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.items[0].project_display_filename, "Song.flp");
        assert_eq!(page.items[0].export_display_filename, "Song.wav");
        let serialized = serde_json::to_string(&page).unwrap();
        assert!(!serialized.contains("outside-sentinel"));
        assert!(!serialized.contains(&directory.path().to_string_lossy().to_string()));
        assert_eq!(
            page.items[0].evidence.name_classification,
            MatchNameClassification::Unclassified
        );
        assert_eq!(fs::read(&outside_file).unwrap(), sentinel_before);
    }

    #[test]
    fn restart_and_recomputation_never_auto_confirm_or_auto_play() {
        let directory = TestDirectory::new();
        let root_id = {
            let mut database = Database::open(directory.path()).unwrap();
            let root = database
                .add_scan_root("Projects", "C:\\Music\\Projects")
                .unwrap();
            seed_project(&database, &root, "project-restart", r"Albums\Song.flp");
            let exports = [observation(r"Albums\Song.wav", "51", 2_000_000)];
            database
                .apply_export_enumeration(&root.id, &exports, 1_000)
                .unwrap();
            database.recompute_export_associations(2_000).unwrap();
            root.id
        };
        let mut reopened = Database::open(directory.path()).unwrap();
        let page = reopened.list_export_associations(10, None).unwrap();
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.items[0].state, ExportAssociationState::Suggested);
        assert!(page.items[0].manual_override_at_ms.is_none());
        assert!(
            reopened
                .list_export_association_decision_projection()
                .unwrap()
                .is_empty()
        );
        let summary = reopened.recompute_export_associations(3_000).unwrap();
        assert_eq!(summary.created, 0);
        assert_eq!(summary.updated, 0);
        assert_eq!(summary.unchanged, 1);
        let page = reopened.list_export_associations(10, None).unwrap();
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.items[0].state, ExportAssociationState::Suggested);
        assert!(page.items[0].manual_override_at_ms.is_none());
        assert!(
            reopened
                .list_export_association_decision_projection()
                .unwrap()
                .is_empty()
        );
        // The same export row continues to refuse media reads; matching
        // minted no capability or playback state.
        let mut candidate_page = reopened.list_export_candidates(&root_id, 10, None).unwrap();
        let candidate = candidate_page.items.remove(0);
        assert_eq!(
            candidate.content_read_policy,
            crate::ExportContentReadPolicy::RefusedMediaReadGrantRequired
        );
        assert!(
            reopened
                .connection
                .query_row(
                    "SELECT count(*) FROM sqlite_schema
                     WHERE type = 'table' AND name IN ('playback_session', 'media_session', 'export_capability')",
                    [],
                    |row| row.get::<_, i64>(0),
                )
                .unwrap()
                == 0
        );
    }

    #[test]
    fn association_migration_rolls_back_and_backup_recovery_preserves_decisions() {
        let directory = TestDirectory::new();
        {
            let fixture =
                Database::open_with_migrations(directory.path(), &MIGRATIONS[..20]).unwrap();
            fixture
                .connection
                .execute(
                    "INSERT INTO scan_root
                     (id, display_name, canonical_path, enabled, availability, last_error_code)
                     VALUES ('legacy-root', 'Projects', 'C:\\Music\\Projects', 1, 'available', NULL)",
                    [],
                )
                .unwrap();
        }
        let failing_sql: &'static str = Box::leak(
            format!(
                "{}\nINSERT INTO missing_table_rollback_probe VALUES (1);",
                MIGRATIONS[20].sql
            )
            .into_boxed_str(),
        );
        let mut failing = MIGRATIONS[..20].to_vec();
        failing.push(Migration {
            name: MIGRATIONS[20].name,
            sql: failing_sql,
        });
        assert!(matches!(
            Database::open_with_migrations(directory.path(), &failing),
            Err(StorageError::MigrationFailed)
        ));
        let raw = rusqlite::Connection::open(directory.database()).unwrap();
        let version: i64 = raw
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(version, 20);
        let ledger: i64 = raw
            .query_row("SELECT count(*) FROM schema_migration", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(ledger, 20);
        let association_tables: i64 = raw
            .query_row(
                "SELECT count(*) FROM sqlite_schema
                 WHERE type = 'table' AND name = 'export_association'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(association_tables, 0);
        drop(raw);

        let mut database = Database::open(directory.path()).unwrap();
        assert_eq!(database.schema_version().unwrap(), MIGRATIONS.len());
        let backups: Vec<_> = fs::read_dir(directory.path().join("storage/backups"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        assert!(!backups.is_empty(), "pre-migration backup is retained");
        let recovered_directory = TestDirectory::new();
        let recovered = Database::recover_to(&backups[0], recovered_directory.path()).unwrap();
        assert_eq!(recovered.schema_version().unwrap(), MIGRATIONS.len());
        assert!(
            recovered
                .list_scan_roots()
                .unwrap()
                .iter()
                .any(|root| root.id == "legacy-root")
        );
        assert_eq!(
            recovered
                .connection
                .query_row(
                    "SELECT count(*) FROM sqlite_schema
                     WHERE type = 'index' AND name = 'export_association_pair'",
                    [],
                    |row| row.get::<_, i64>(0),
                )
                .unwrap(),
            1
        );
        let root = database.list_scan_roots().unwrap().remove(0);
        seed_project(&database, &root, "project-recovery", r"Albums\Song.flp");
        let exports = [observation(r"Albums\Song.wav", "41", 2_000_000)];
        database
            .apply_export_enumeration(&root.id, &exports, 1_000)
            .unwrap();
        database.recompute_export_associations(2_000).unwrap();
        let id = database.list_export_associations(10, None).unwrap().items[0]
            .id
            .clone();
        set_manual(&database, &id, "rejected", 2_500);
        let backup = database.create_backup().unwrap();
        let recovered_directory = TestDirectory::new();
        let recovered = Database::recover_to(&backup, recovered_directory.path()).unwrap();
        assert_eq!(recovered.schema_version().unwrap(), MIGRATIONS.len());
        let recovered_page = recovered.list_export_associations(10, None).unwrap();
        assert_eq!(recovered_page.items.len(), 1);
        assert_eq!(
            recovered_page.items[0].state,
            ExportAssociationState::Rejected
        );
        assert_eq!(recovered_page.items[0].manual_override_at_ms, Some(2_500));
    }
}
