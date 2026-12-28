//! Board workflow state (migrations 012-014 slice, 017 quick-fields cell,
//! plus the persistent project note): lanes, stage configuration, the
//! file-scoped manual cells and tags, and the per-file note.
//!
//! `workflow_stage` holds the five seeded sequencer lanes plus any custom
//! stages added later. Manual stage/progress/rating/priority/favorite/
//! disposition live in `project_board_state`, keyed by `project_file_id`
//! (the smallest honest identity the shipped schema owns for a discovered
//! file). File-level tags live in `tag` + `project_file_tag` for the same
//! reason until logical project grouping (Phase 4) lands. Extracted facts
//! stay in immutable `metadata_snapshot` payloads;
//! this module only reads display scalars (base tempo, FL time counter and
//! the bounded compact-facts projection) for the Board cards and never
//! writes them. The project note is
//! user-authored text (heading plus body), so it lives here beside the
//! other manual cells and is never derived from parsed facts.

use crate::{
    Database, Result, StorageError,
    activity::{
        ActivityActor, ActivityEventType, NewActivityEvent, insert_activity_event_tx,
        progress_changed_payload, stage_changed_payload,
    },
    publication::{SavedCompactFacts, saved_compact_facts_from_row},
    saved_facts,
};
use rusqlite::OptionalExtension;
use serde::{Deserialize, Serialize};

pub const BOARD_STAGE_IDEA: &str = "ws_idea";
/// Maximum tags stored per project file (writer-enforced bound).
pub const MAX_TAGS_PER_FILE: usize = 24;
/// Maximum tag display/normalized length in characters.
pub const MAX_TAG_DISPLAY_LEN: usize = 40;

/// Hard ceiling for cards returned from one workflow lane in a single Board
/// read. The Board is a bounded read model: totals still report the exact lane
/// count, but the IPC payload never materializes an unbounded project list.
pub const BOARD_CARDS_PER_COLUMN_LIMIT: i64 = 100;

/// Upper bound for a user-authored stage name, in characters. The desktop
/// command layer and the client enforce the same bound before storage does.
pub const MAX_BOARD_STAGE_NAME_CHARS: usize = 80;

/// Upper bound on the number of board stages. Enforced at create time so a
/// reorder request (a full permutation of stage ids) stays bounded.
pub const MAX_BOARD_STAGES: usize = 256;
/// Upper bound for one album/release selection in a Board read.
pub const MAX_BOARD_ALBUM_FILTER_VALUES: usize = 64;
/// Upper bound for one Genre selection in a Board or Library read. The
/// desktop command layer enforces the same bound before storage does.
pub const MAX_BOARD_GENRE_FILTER_VALUES: usize = 64;
/// Upper bound for one wanted Genre value in a filter, in characters after
/// trimming. Matches the desktop Board/Library filter text bound; manual
/// Genre choices are shorter (80), but a saved file Genre may be longer.
pub const MAX_BOARD_GENRE_FILTER_CHARS: usize = 160;

/// Bounds for the project note (migrations 014, 026, and 028). The SQL
/// checks repeat them so a tampered writer cannot store more than the
/// desktop command and the client accept. The v2 stored-body bound is
/// 40,000 characters: document v2 stores the Markdown-subset source text,
/// and 40,000 guarantees that every 20,000-character v1 body (the v1
/// bound) escapes losslessly to v2
/// literal text without truncation, because escaping at most doubles the
/// stored length (see `escape_v1_project_note_body`). Authored v2 bodies
/// use the same stored bound; the derived `plain_text` projection (title
/// plus visible body text) is therefore at most 200 + 2 + 40,000
/// characters.
pub const MAX_PROJECT_NOTE_TITLE_CHARS: usize = 200;
pub const MAX_PROJECT_NOTE_BODY_CHARS: usize = 40_000;
/// Upper bound for the derived `plain_text` projection: maximum title,
/// the blank-line separator, and the maximum visible v2 body.
pub const MAX_PROJECT_NOTE_PLAIN_TEXT_CHARS: usize =
    MAX_PROJECT_NOTE_TITLE_CHARS + 2 + MAX_PROJECT_NOTE_BODY_CHARS;
/// Document version 2: separate plain-text heading (`title`, unchanged
/// from v1) plus a body holding the bounded Markdown subset defined in
/// DATA_MODEL.md (migration 028). Version 1 snapshots remain readable and
/// restore as literal v2 text.
pub const PROJECT_NOTE_DOCUMENT_VERSION: i64 = 2;
/// Per-read page ceiling for project note revision history. This bounds one
/// response only; it is **not** a cap on stored or accessible history. Older
/// pages stay reachable by passing the previous page's `next_before_revision`
/// cursor, and every revision is retained for the life of the project file.
pub const MAX_PROJECT_NOTE_REVISIONS_PER_READ: i64 = 500;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowStage {
    pub id: String,
    pub name: String,
    pub rank_key: i64,
    /// Stable key for the five seeded stages; `None` for custom stages.
    pub built_in_key: Option<String>,
    pub is_terminal: bool,
    pub is_archived_stage: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoardEntry {
    pub location_id: String,
    pub project_file_id: String,
    pub scan_root_id: String,
    pub root_display_name: String,
    pub root_canonical_path: String,
    pub relative_path: String,
    pub file_name: String,
    pub byte_size: u64,
    pub modified_at_ns: i64,
    pub presence: String,
    pub stage_id: String,
    pub progress_percent: Option<i64>,
    pub rating: Option<i64>,
    pub priority: String,
    pub is_favorite: bool,
    pub disposition: String,
    pub tags: Vec<String>,
    pub bpm: Option<f64>,
    pub fl_time_ms: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compact: Option<SavedCompactFacts>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoardColumnCount {
    pub stage_id: String,
    pub total_count: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoardRead {
    pub entries: Vec<BoardEntry>,
    pub columns: Vec<BoardColumnCount>,
    pub total_projects: i64,
    pub truncated: bool,
}

/// Board and Library browse active projects by default.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ArchiveScope {
    #[default]
    Active,
    Archived,
}

impl ArchiveScope {
    pub(crate) fn predicate(self) -> &'static str {
        match self {
            Self::Active => "bs.archived_at_ms IS NULL",
            Self::Archived => "bs.archived_at_ms IS NOT NULL",
        }
    }
}

/// Filter values supplied by the Board. Categories compose with AND.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct BoardFilters {
    pub archive_scope: ArchiveScope,
    pub search: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub note_search: String,
    pub query: String,
    pub presence: Option<String>,
    pub stage_id: Option<String>,
    pub favorites_only: bool,
    pub tags: Vec<String>,
    pub tag_mode: String,
    pub rating: Option<i64>,
    pub priority: Option<String>,
    pub disposition: Option<String>,
    pub albums: Vec<String>,
    pub album_mode: String,
    pub genres: Vec<String>,
    pub genre_mode: String,
}

/// Parse a conjunction of quoted or unquoted terms and field:value clauses.
/// Quoted values can contain whitespace; malformed and unknown fields fail.
pub fn parse_board_query(query: &str) -> Option<Vec<(String, String)>> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    for ch in query.chars() {
        match ch {
            '"' => quoted = !quoted,
            c if c.is_whitespace() && !quoted => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
            }
            c if c.is_control() => return None,
            c => current.push(c),
        }
    }
    if quoted {
        return None;
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    let mut clauses = Vec::new();
    for token in tokens {
        let (field, value) = token.split_once(':').unwrap_or(("", &token));
        if value.is_empty() {
            return None;
        }
        match field {
            "" | "name" | "path" | "tag" | "stage" => {}
            "presence" if matches!(value, "present" | "missing") => {}
            "rating" if matches!(value, "1" | "2" | "3" | "4" | "5") => {}
            "priority" if valid_priority(value) => {}
            "disposition" if valid_disposition(value) => {}
            "favorite" if matches!(value, "true" | "false") => {}
            _ => return None,
        }
        clauses.push((field.to_owned(), value.to_lowercase()));
    }
    Some(clauses)
}

/// Validate the original input before trimming so surrounding controls are rejected.
pub fn valid_note_search(search: &str) -> bool {
    search.chars().count() <= 160 && !search.chars().any(char::is_control)
}

/// Bind cursors to the note filter without storing the input in the cursor.
pub fn note_search_fingerprint(search: &str) -> Option<[u8; 32]> {
    use sha2::{Digest, Sha256};
    let search = search.trim();
    (!search.is_empty()).then(|| Sha256::digest(search).into())
}

fn note_search_match(search: &str) -> Result<Option<String>> {
    // Use the same tokenizer as the index. The scratch index is in memory
    // and isolated from the on-disk database and the Library read transaction.
    let connection = rusqlite::Connection::open_in_memory()?;
    connection.execute_batch(
        "CREATE VIRTUAL TABLE input USING fts5(text, tokenize = 'unicode61');
         CREATE VIRTUAL TABLE words USING fts5vocab(input, 'row');",
    )?;
    connection.execute("INSERT INTO input (text) VALUES (?1)", [search])?;
    let mut vocabulary = connection.prepare("SELECT term FROM words ORDER BY term")?;
    let expression = vocabulary
        .query_map([], |row| row.get::<_, String>(0))?
        .map(|word| word.map(|word| format!("\"{}\"", word.replace('"', "\"\""))))
        .collect::<rusqlite::Result<Vec<_>>>()?
        .join(" AND ");
    Ok((!expression.is_empty()).then_some(expression))
}

/// SQL predicate shared by Board and Library; both queries use fl/bs/ws aliases.
pub(crate) fn board_filter_predicate(
    filters: &BoardFilters,
    placeholder: &str,
) -> Result<(String, Vec<rusqlite::types::Value>)> {
    // Bind all user values. Filtering belongs inside the ranked query so
    // a matching card beyond the per-lane limit remains visible.
    let mut conditions = Vec::<String>::new();
    let mut values = Vec::<rusqlite::types::Value>::new();
    if !valid_note_search(&filters.note_search) {
        return Err(StorageError::InvalidSchema);
    }
    let note_search = filters.note_search.trim();
    if !note_search.is_empty() {
        if let Some(expression) = note_search_match(note_search)? {
            conditions.push(
                "EXISTS (SELECT 1 FROM project_note AS note
                 JOIN project_note_fts ON project_note_fts.rowid = note.rowid
                 WHERE note.project_file_id = fl.project_file_id AND project_note_fts MATCH ?)"
                    .into(),
            );
            values.push(expression.into());
        } else {
            conditions.push("0".into());
        }
    }
    let term = filters.search.trim().replace('\\', "/").to_lowercase();
    if !term.is_empty() {
        conditions.push("instr(fb_search_path(fl.relative_path), ?) > 0".into());
        values.push(term.into());
    }
    for (field, value) in parse_board_query(&filters.query).ok_or(StorageError::InvalidCursor)? {
        let expression = match field.as_str() {
        "" | "path" => "instr(fb_search_path(fl.relative_path), ?) > 0".to_owned(),
        "name" => "instr(fb_file_name(fl.relative_path), ?) > 0".to_owned(),
        "tag" => "EXISTS (SELECT 1 FROM project_file_tag ft JOIN tag t ON t.id = ft.tag_id WHERE ft.project_file_id = fl.project_file_id AND t.normalized_name = ?)".to_owned(),
        "stage" => "fb_lower(ws.name) = ?".to_owned(),
        "presence" => "fl.presence = ?".to_owned(),
        "rating" => "bs.rating = CAST(? AS INTEGER)".to_owned(),
        "priority" => "COALESCE(bs.priority, 'none') = ?".to_owned(),
        "disposition" => "COALESCE(bs.disposition, 'normal') = ?".to_owned(),
        "favorite" => "COALESCE(bs.is_favorite, 0) = CASE ? WHEN 'true' THEN 1 ELSE 0 END".to_owned(),
        _ => unreachable!(),
        };
        conditions.push(expression);
        values.push(value.replace('\\', "/").into());
    }
    if let Some(presence) = &filters.presence {
        conditions.push("fl.presence = ?".into());
        values.push(presence.clone().into());
    }
    if let Some(stage) = &filters.stage_id {
        conditions.push(format!("{placeholder} = ?"));
        values.push(stage.clone().into());
    }
    if filters.favorites_only {
        conditions.push("COALESCE(bs.is_favorite, 0) = 1".into());
    }
    if let Some(rating) = filters.rating {
        conditions.push("bs.rating = ?".into());
        values.push(rating.into());
    }
    if let Some(priority) = &filters.priority {
        conditions.push("COALESCE(bs.priority, 'none') = ?".into());
        values.push(priority.clone().into());
    }
    if let Some(disposition) = &filters.disposition {
        conditions.push("COALESCE(bs.disposition, 'normal') = ?".into());
        values.push(disposition.clone().into());
    }
    let tags: Vec<_> = filters
        .tags
        .iter()
        .map(|tag| normalize_tag_name(tag).unwrap_or_else(|| tag.trim().to_lowercase()))
        .collect();
    if !tags.is_empty() {
        let mut clauses = Vec::new();
        for tag in tags {
            clauses.push("EXISTS (SELECT 1 FROM project_file_tag ft JOIN tag t ON t.id = ft.tag_id WHERE ft.project_file_id = fl.project_file_id AND t.normalized_name = ?)");
            values.push(tag.into());
        }
        conditions.push(format!(
            "({})",
            clauses.join(if filters.tag_mode == "or" {
                " OR "
            } else {
                " AND "
            })
        ));
    }
    if !matches!(filters.album_mode.as_str(), "" | "and" | "or")
        || filters.albums.len() > MAX_BOARD_ALBUM_FILTER_VALUES
        || filters.albums.iter().any(|album_id| {
            album_id.is_empty() || album_id.len() > 128 || album_id.chars().any(char::is_control)
        })
    {
        return Err(StorageError::InvalidSchema);
    }
    if !filters.albums.is_empty() {
        let mut clauses = Vec::with_capacity(filters.albums.len());
        for release_id in &filters.albums {
            clauses.push(
                "EXISTS (
                    SELECT 1
                    FROM release_track AS rt
                    JOIN project_file AS pf ON pf.project_id = rt.project_id
                    JOIN \"release\" AS r ON r.id = rt.release_id
                    WHERE rt.release_id = ? AND pf.id = fl.project_file_id
                        AND r.archived_at_ms IS NULL
                )",
            );
            values.push(release_id.clone().into());
        }
        conditions.push(format!(
            "({})",
            clauses.join(if filters.album_mode == "or" {
                " OR "
            } else {
                " AND "
            })
        ));
    }
    if !matches!(filters.genre_mode.as_str(), "" | "and" | "or")
        || filters.genres.len() > MAX_BOARD_GENRE_FILTER_VALUES
    {
        return Err(StorageError::InvalidSchema);
    }
    let mut wanted_genres = Vec::with_capacity(filters.genres.len());
    for genre in &filters.genres {
        if genre.chars().any(char::is_control) {
            return Err(StorageError::InvalidSchema);
        }
        let trimmed = genre.trim();
        let normalized = trimmed.to_lowercase();
        if trimmed.is_empty()
            || trimmed.chars().count() > MAX_BOARD_GENRE_FILTER_CHARS
            || normalized.chars().count() > MAX_BOARD_GENRE_FILTER_CHARS
        {
            return Err(StorageError::InvalidSchema);
        }
        wanted_genres.push(normalized);
    }
    if !wanted_genres.is_empty() {
        // Effective Genre per logical project (owner answer Q8/D13): the
        // current file's saved Genre wins while present; manual choices
        // match only while no saved Genre is present (confirmed-empty or
        // unknown analysis). The subquery resolves the current file the
        // same way genre.rs does: the explicit current pick, else the
        // project's only file. fb_genre_present shares that classification.
        let present_genre = "(SELECT fb_genre_present(gms.payload_json) \
             FROM project_file AS gpf \
             JOIN project_file AS cpf ON cpf.id = COALESCE( \
                 (SELECT pvs.current_project_file_id \
                  FROM project_version_selection AS pvs \
                  WHERE pvs.project_id = gpf.project_id), \
                 (SELECT sole.id FROM project_file AS sole \
                  WHERE sole.project_id = gpf.project_id \
                    AND (SELECT count(*) FROM project_file AS cnt \
                         WHERE cnt.project_id = gpf.project_id) = 1)) \
             JOIN metadata_snapshot AS gms \
               ON gms.id = cpf.current_metadata_snapshot_id \
             WHERE gpf.id = fl.project_file_id)";
        let mut clauses = Vec::with_capacity(wanted_genres.len());
        for wanted in &wanted_genres {
            clauses.push(format!(
                "({present_genre} = ? OR ({present_genre} IS NULL \
                 AND EXISTS (SELECT 1 FROM project_file AS gpf \
                     JOIN project_manual_genre AS pmg \
                       ON pmg.project_id = gpf.project_id \
                     WHERE gpf.id = fl.project_file_id \
                       AND pmg.normalized_name = ?)))"
            ));
            values.push(wanted.clone().into());
            values.push(wanted.clone().into());
        }
        conditions.push(format!(
            "({})",
            clauses.join(if filters.genre_mode == "or" {
                " OR "
            } else {
                " AND "
            })
        ));
    }
    let predicate = if conditions.is_empty() {
        String::new()
    } else {
        format!(" AND {}", conditions.join(" AND "))
    };
    Ok((predicate, values))
}

/// Latest successful publication reflected by the committed read model. When
/// several roots have been scanned, the newest successful root wins; ties are
/// resolved by root ID so the marker is deterministic.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoardScanFreshness {
    pub last_successful_at_ms: Option<i64>,
    pub last_successful_generation: Option<i64>,
    pub scanned_roots: i64,
    pub total_roots: i64,
}

/// The current structured note for a project file (migration 014, revision
/// history in migration 026).
///
/// `revision_number` is `0` exactly when the note was never saved (no
/// revision exists) and the latest revision number otherwise. A cleared note
/// keeps its clear revision: it reads as empty title/body with
/// `revision_number >= 1` and `updated_at_ms` set to the clear time. Thus
/// "never saved" (`revision_number == 0`, `updated_at_ms == None`) and
/// "cleared" (`revision_number >= 1`, empty content) stay distinguishable.
/// `updated_at_ms` is the latest revision's save time. An unknown file is
/// `NotFound`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectNote {
    pub project_file_id: String,
    pub title: String,
    pub body: String,
    pub updated_at_ms: Option<i64>,
    pub revision_number: i64,
    pub document_version: i64,
}

impl ProjectNote {
    fn empty(project_file_id: &str) -> Self {
        Self {
            project_file_id: project_file_id.to_owned(),
            title: String::new(),
            body: String::new(),
            updated_at_ms: None,
            revision_number: 0,
            document_version: PROJECT_NOTE_DOCUMENT_VERSION,
        }
    }

    /// Derived plain text kept beside the document for future search
    /// (DATA_MODEL.md `project_note`): heading, blank line, visible body.
    /// Version 1 bodies are plain text, so the visible body is the body
    /// itself. Version 2 bodies store Markdown-subset source, so the
    /// visible body is derived by the one native version-aware routine
    /// (`visible_project_note_body`); the client never writes
    /// `plain_text`. The visible body is never longer than the stored
    /// body, so the projection stays within
    /// `MAX_PROJECT_NOTE_PLAIN_TEXT_CHARS`.
    fn plain_text(title: &str, body: &str, document_version: i64) -> String {
        let visible = if document_version == 2 {
            visible_project_note_body(body)
        } else {
            body.to_owned()
        };
        if title.is_empty() {
            visible
        } else if visible.is_empty() {
            title.to_owned()
        } else {
            format!("{title}\n\n{visible}")
        }
    }
}

/// Characters that lose their special meaning after a backslash in a v2
/// body. The set is closed and shared with the client renderer: backslash,
/// asterisk, hash, hyphen, dot, and ASCII digits (digits cover migrated
/// digit-leading lines such as `\12. item`, whose first digit is escaped).
fn note_inline_escapable(character: char) -> bool {
    matches!(character, '\\' | '*' | '#' | '-' | '.' | '0'..='9')
}

/// Resolves backslash escapes in `characters` to their literal characters.
/// A backslash before any other character (or at end of input) stays a
/// literal backslash.
fn resolve_note_escapes(characters: &[char]) -> String {
    let mut resolved = String::with_capacity(characters.len());
    let mut index = 0;
    while index < characters.len() {
        let character = characters[index];
        if character == '\\'
            && index + 1 < characters.len()
            && note_inline_escapable(characters[index + 1])
        {
            resolved.push(characters[index + 1]);
            index += 2;
        } else {
            resolved.push(character);
            index += 1;
        }
    }
    resolved
}

/// Finds the closing `**` for a bold span whose content starts at `from`.
/// Escaped pairs are skipped, an immediately empty candidate is skipped,
/// and a candidate directly preceded by whitespace does not close. The
/// client parser implements this same scan.
fn find_note_bold_close(characters: &[char], from: usize) -> Option<usize> {
    let mut index = from;
    while index < characters.len() {
        if characters[index] == '\\'
            && index + 1 < characters.len()
            && note_inline_escapable(characters[index + 1])
        {
            index += 2;
            continue;
        }
        if characters[index] == '*' && characters.get(index + 1) == Some(&'*') {
            if index > from && !characters[index - 1].is_whitespace() {
                return Some(index);
            }
            index += 2;
            continue;
        }
        index += 1;
    }
    None
}

/// Finds the closing single `*` for an italic span whose content starts
/// at `from`. Escaped asterisks are skipped, `**` pairs inside the span
/// stay literal content, an immediately empty candidate is skipped, and
/// a candidate directly preceded by whitespace does not close. The
/// client parser implements this same scan.
fn find_note_italic_close(characters: &[char], from: usize) -> Option<usize> {
    let mut index = from;
    while index < characters.len() {
        if characters[index] == '\\'
            && index + 1 < characters.len()
            && note_inline_escapable(characters[index + 1])
        {
            index += 2;
            continue;
        }
        if characters[index] == '*' {
            if characters.get(index + 1) == Some(&'*') {
                index += 2;
                continue;
            }
            if index > from && !characters[index - 1].is_whitespace() {
                return Some(index);
            }
        }
        index += 1;
    }
    None
}

/// Visible text of one v2 body line: emphasis markers are removed (their
/// content stays, with escapes resolved, never nested) and unmatched or
/// whitespace-bound markers stay literal, so `2 * 3 * 4` keeps its
/// asterisks while `**bold**` reads as `bold`.
fn visible_note_inline(text: &str) -> String {
    let characters: Vec<char> = text.chars().collect();
    let mut visible = String::with_capacity(text.len());
    let mut index = 0;
    while index < characters.len() {
        let character = characters[index];
        if character == '\\'
            && index + 1 < characters.len()
            && note_inline_escapable(characters[index + 1])
        {
            visible.push(characters[index + 1]);
            index += 2;
            continue;
        }
        if character == '*'
            && characters.get(index + 1) == Some(&'*')
            && index + 2 < characters.len()
            && !characters[index + 2].is_whitespace()
        {
            if let Some(close) = find_note_bold_close(&characters, index + 2) {
                visible.push_str(&resolve_note_escapes(&characters[index + 2..close]));
                index = close + 2;
                continue;
            }
            visible.push_str("**");
            index += 2;
            continue;
        }
        if character == '*'
            && characters.get(index + 1).is_some_and(|next| *next != '*')
            && index + 1 < characters.len()
            && !characters[index + 1].is_whitespace()
            && let Some(close) = find_note_italic_close(&characters, index + 1)
        {
            visible.push_str(&resolve_note_escapes(&characters[index + 1..close]));
            index = close + 1;
            continue;
        }
        visible.push(character);
        index += 1;
    }
    visible
}

/// The content of one v2 line after removing its block marker: `## `
/// headings, `- ` bullets, and numbered-list markers (`<digits>. `).
/// Every other line is paragraph content, including lines starting with
/// `#`, `###`, `>`, backticks, indentation (no nested lists), or links.
fn note_line_content(line: &str) -> &str {
    if let Some(content) = line.strip_prefix("## ") {
        return content;
    }
    if let Some(content) = line.strip_prefix("- ") {
        return content;
    }
    let bytes = line.as_bytes();
    let mut digits = 0;
    while digits < bytes.len() && bytes[digits].is_ascii_digit() {
        digits += 1;
    }
    if digits > 0 && bytes.get(digits) == Some(&b'.') && bytes.get(digits + 1) == Some(&b' ') {
        return &line[digits + 2..];
    }
    line
}

/// Visible text of a whole v2 body: block markers removed line by line
/// and inline syntax resolved per line, with line breaks preserved.
/// CRLF line endings normalize to LF (the stored body is unchanged).
/// This is the single native derivation behind `plain_text`; the client
/// renderer parses the same subset to React elements.
fn visible_project_note_body(body: &str) -> String {
    body.split('\n')
        .map(|raw_line| {
            let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
            visible_note_inline(note_line_content(line))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Escapes a v1 plain-text body into literal v2 source text, so the v2
/// parser renders exactly the original characters. The algorithm is,
/// in order: double every backslash, escape every asterisk, then insert
/// a backslash before the first character of any line that starts a
/// heading (`## `), a bullet (`- `), or a digit (numbered-list risk).
/// Migration 028 implements this same algorithm in SQL
/// (`028_project_note_rich_format.sql`); the migration test pins the two
/// together. Escaping at most doubles the length — each original
/// character contributes at most two characters and each inserted
/// line-start escape is offset by the non-doubled trigger character —
/// so any v1 body within the old 20,000-character bound fits the v2
/// 40,000-character stored bound without truncation.
fn escape_v1_project_note_body(body: &str) -> String {
    let doubled: Vec<char> = body
        .replace('\\', "\\\\")
        .replace('*', "\\*")
        .chars()
        .collect();
    let mut escaped = String::with_capacity(doubled.len());
    let mut at_line_start = true;
    for (index, character) in doubled.iter().enumerate() {
        if at_line_start {
            let starts_heading = *character == '#'
                && doubled.get(index + 1) == Some(&'#')
                && doubled.get(index + 2) == Some(&' ');
            let starts_bullet = *character == '-' && doubled.get(index + 1) == Some(&' ');
            if starts_heading || starts_bullet || character.is_ascii_digit() {
                escaped.push('\\');
            }
        }
        escaped.push(*character);
        at_line_start = *character == '\n';
    }
    escaped
}

/// One immutable full snapshot of a project note (migration 026). Revision 1
/// is the initial save (or the migration backfill of an existing note); every
/// later content-changing save, clear, or restore appends the next number.
/// `document_version` is stored with each snapshot so restore can convert a
/// v1 plain-text body literally into v2 text without rewriting earlier
/// snapshots.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectNoteRevision {
    pub id: String,
    pub project_file_id: String,
    pub revision_number: i64,
    pub title: String,
    pub body: String,
    pub document_version: i64,
    pub created_at_ms: i64,
}

/// One newest-first page of project note revision history with the current
/// note state and exact totals. `MAX_PROJECT_NOTE_REVISIONS_PER_READ` bounds
/// only this page; `next_before_revision` continues to older pages so every
/// retained revision stays reachable.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectNoteHistory {
    pub note: ProjectNote,
    pub revisions: Vec<ProjectNoteRevision>,
    pub total_revisions: i64,
    pub has_more: bool,
    pub next_before_revision: Option<i64>,
}

/// Partial manual-field update. Every field is optional; at least one must
/// be `Some`. `rating: Some(None)` clears the rating.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BoardFieldUpdate {
    pub rating: Option<Option<i64>>,
    pub priority: Option<String>,
    pub is_favorite: Option<bool>,
    pub disposition: Option<String>,
}

/// Manual quick fields read back with [`Database::get_project_board_fields`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoardQuickFields {
    pub rating: Option<i64>,
    pub priority: String,
    pub is_favorite: bool,
    pub disposition: String,
    pub tags: Vec<String>,
}

fn valid_priority(value: &str) -> bool {
    matches!(value, "none" | "low" | "medium" | "high")
}

fn valid_disposition(value: &str) -> bool {
    matches!(value, "normal" | "abandoned" | "deprecated")
}

/// Normalized tag identity: trimmed and lowercased. Returns `None` when the
/// input is empty after trimming, too long, or contains control/NUL bytes.
pub fn normalize_tag_name(input: &str) -> Option<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.chars().count() > MAX_TAG_DISPLAY_LEN {
        return None;
    }
    if trimmed.chars().any(|c| c.is_control()) {
        return None;
    }
    let normalized = trimmed.to_lowercase();
    if normalized.chars().count() > MAX_TAG_DISPLAY_LEN {
        return None;
    }
    Some(normalized)
}

fn stage_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<WorkflowStage> {
    Ok(WorkflowStage {
        id: row.get(0)?,
        name: row.get(1)?,
        rank_key: row.get(2)?,
        built_in_key: row.get(3)?,
        is_terminal: row.get::<_, i64>(4)? == 1,
        is_archived_stage: row.get::<_, i64>(5)? == 1,
    })
}

/// Ordering contract: stages sort by `rank_key` ascending, then `id`. Ranks
/// are unique, so the id tiebreak only keeps a tampered ledger deterministic.
/// Reorder renumbers densely to `0..n`; create appends at `max + 1`; delete
/// may leave gaps, which do not affect the order.
fn validated_stage_name(name: &str) -> Result<String> {
    let trimmed = name.trim();
    if trimmed.is_empty()
        || trimmed.chars().count() > MAX_BOARD_STAGE_NAME_CHARS
        || trimmed.chars().any(char::is_control)
    {
        return Err(StorageError::InvalidSchema);
    }
    Ok(trimmed.to_owned())
}

fn file_name_of(relative_path: &str) -> String {
    relative_path
        .rsplit(['\\', '/'])
        .next()
        .filter(|name| !name.is_empty())
        .unwrap_or(relative_path)
        .to_owned()
}

impl Database {
    pub fn list_workflow_stages(&self) -> Result<Vec<WorkflowStage>> {
        let mut statement = self.connection.prepare(
            "SELECT id, name, rank_key, built_in_key, is_terminal, is_archived_stage
             FROM workflow_stage ORDER BY rank_key, id",
        )?;
        let stages = statement
            .query_map([], stage_from_row)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(stages)
    }

    pub(crate) fn require_project_file(
        connection: &rusqlite::Connection,
        project_file_id: &str,
    ) -> Result<()> {
        if project_file_id.is_empty() || project_file_id.contains('\0') {
            return Err(StorageError::NotFound);
        }
        let exists: i64 = connection.query_row(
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

    fn validate_stage_id(stage_id: &str) -> Result<()> {
        if stage_id.is_empty() || stage_id.contains('\0') {
            return Err(StorageError::NotFound);
        }
        Ok(())
    }

    fn require_stage(connection: &rusqlite::Connection, stage_id: &str) -> Result<()> {
        Self::validate_stage_id(stage_id)?;
        let exists: i64 = connection.query_row(
            "SELECT count(*) FROM workflow_stage WHERE id = ?1",
            [stage_id],
            |row| row.get(0),
        )?;
        if exists == 1 {
            Ok(())
        } else {
            Err(StorageError::NotFound)
        }
    }

    fn select_stage(connection: &rusqlite::Connection, stage_id: &str) -> Result<WorkflowStage> {
        Self::validate_stage_id(stage_id)?;
        connection
            .query_row(
                "SELECT id, name, rank_key, built_in_key, is_terminal, is_archived_stage
                 FROM workflow_stage WHERE id = ?1",
                [stage_id],
                stage_from_row,
            )
            .map_err(|error| match error {
                rusqlite::Error::QueryReturnedNoRows => StorageError::NotFound,
                other => other.into(),
            })
    }

    /// Adds a custom stage at the end of the board. Custom stages carry no
    /// built-in key and are neither terminal nor archived.
    pub fn create_workflow_stage(&mut self, name: &str) -> Result<WorkflowStage> {
        let name = validated_stage_name(name)?;
        self.transaction(|transaction| {
            let stage_count: i64 =
                transaction
                    .query_row("SELECT count(*) FROM workflow_stage", [], |row| row.get(0))?;
            if stage_count >= MAX_BOARD_STAGES as i64 {
                return Err(StorageError::Conflict);
            }
            let max_rank: Option<i64> =
                transaction.query_row("SELECT MAX(rank_key) FROM workflow_stage", [], |row| {
                    row.get(0)
                })?;
            let rank_key = match max_rank {
                None => 0,
                Some(maximum) => maximum.checked_add(1).ok_or(StorageError::Conflict)?,
            };
            let id = format!("ws_{}", uuid::Uuid::now_v7());
            transaction.execute(
                "INSERT INTO workflow_stage
                     (id, name, rank_key, built_in_key, is_terminal, is_archived_stage)
                 VALUES (?1, ?2, ?3, NULL, 0, 0)",
                rusqlite::params![id, name, rank_key],
            )?;
            Self::select_stage(transaction, &id)
        })
    }

    /// Renames a stage. Only the name changes: the id, rank, built-in key,
    /// and flags are untouched, so renaming a seeded stage cannot disturb
    /// its identity.
    pub fn rename_workflow_stage(&mut self, stage_id: &str, name: &str) -> Result<WorkflowStage> {
        let name = validated_stage_name(name)?;
        self.transaction(|transaction| {
            Self::require_stage(transaction, stage_id)?;
            transaction.execute(
                "UPDATE workflow_stage SET name = ?1 WHERE id = ?2",
                rusqlite::params![name, stage_id],
            )?;
            Self::select_stage(transaction, stage_id)
        })
    }

    /// Reorders stages from a full permutation of the current stage ids.
    /// Ranks are renumbered densely inside one transaction: every rank is
    /// first shifted by a temporary offset above the current maximum (so no
    /// intermediate value collides under the UNIQUE constraint), then each
    /// stage receives its new index.
    pub fn reorder_workflow_stages(
        &mut self,
        ordered_stage_ids: &[String],
    ) -> Result<Vec<WorkflowStage>> {
        self.transaction(|transaction| {
            let mut current_statement = transaction
                .prepare("SELECT id, rank_key FROM workflow_stage ORDER BY rank_key, id")?;
            let current = current_statement
                .query_map([], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            drop(current_statement);

            let current_ids: std::collections::BTreeSet<&str> =
                current.iter().map(|(id, _)| id.as_str()).collect();
            if ordered_stage_ids
                .iter()
                .any(|id| !current_ids.contains(id.as_str()))
            {
                return Err(StorageError::NotFound);
            }
            let requested: std::collections::BTreeSet<&str> =
                ordered_stage_ids.iter().map(String::as_str).collect();
            if requested.len() != ordered_stage_ids.len() || requested.len() != current.len() {
                return Err(StorageError::Conflict);
            }

            let max_rank = current
                .iter()
                .map(|(_, rank_key)| *rank_key)
                .max()
                .unwrap_or(0);
            let offset = max_rank.checked_add(1).ok_or(StorageError::Conflict)?;
            if max_rank.checked_add(offset).is_none() {
                return Err(StorageError::Conflict);
            }
            transaction.execute(
                "UPDATE workflow_stage SET rank_key = rank_key + ?1",
                [offset],
            )?;
            for (index, stage_id) in ordered_stage_ids.iter().enumerate() {
                transaction.execute(
                    "UPDATE workflow_stage SET rank_key = ?1 WHERE id = ?2",
                    rusqlite::params![index as i64, stage_id],
                )?;
            }
            let mut statement = transaction.prepare(
                "SELECT id, name, rank_key, built_in_key, is_terminal, is_archived_stage
                 FROM workflow_stage ORDER BY rank_key, id",
            )?;
            let stages = statement
                .query_map([], stage_from_row)?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(stages)
        })
    }

    /// Deletes a stage in one transaction. When projects still reference the
    /// stage, a replacement must be supplied: every referencing row is moved
    /// to it before the stage row is deleted, so a failure cannot leave
    /// projects pointing at a missing stage. Each moved project records a
    /// `stage_changed` timeline event in the same transaction, so the bulk
    /// move stays as visible as a single-card move. The board must always
    /// keep at least one stage. The built-in Finalized stage is protected
    /// even when renamed, empty, or supplied with a replacement.
    pub fn delete_workflow_stage(
        &mut self,
        stage_id: &str,
        replacement_stage_id: Option<&str>,
        occurred_at_ms: i64,
        actor: ActivityActor,
    ) -> Result<()> {
        if occurred_at_ms <= 0 {
            return Err(StorageError::InvalidSchema);
        }
        self.transaction(|transaction| {
            let stage = Self::select_stage(transaction, stage_id)?;
            if stage.built_in_key.as_deref() == Some("finished") {
                return Err(StorageError::Conflict);
            }
            if let Some(replacement) = replacement_stage_id {
                if replacement == stage_id {
                    return Err(StorageError::Conflict);
                }
                Self::require_stage(transaction, replacement)?;
            }
            let stage_count: i64 =
                transaction
                    .query_row("SELECT count(*) FROM workflow_stage", [], |row| row.get(0))?;
            if stage_count <= 1 {
                return Err(StorageError::Conflict);
            }
            let referenced: i64 = transaction.query_row(
                "SELECT count(*) FROM project_board_state WHERE workflow_stage_id = ?1",
                [stage_id],
                |row| row.get(0),
            )?;
            if referenced > 0 && replacement_stage_id.is_none() {
                return Err(StorageError::StageInUse);
            }
            if let Some(replacement) = replacement_stage_id {
                let moved: Vec<String> = transaction
                    .prepare(
                        "SELECT project_file_id FROM project_board_state
                         WHERE workflow_stage_id = ?1",
                    )?
                    .query_map([stage_id], |row| row.get(0))?
                    .collect::<rusqlite::Result<Vec<_>>>()?;
                transaction.execute(
                    "UPDATE project_board_state SET workflow_stage_id = ?1
                     WHERE workflow_stage_id = ?2",
                    rusqlite::params![replacement, stage_id],
                )?;
                let payload = stage_changed_payload(stage_id, replacement)?;
                for project_file_id in &moved {
                    insert_activity_event_tx(
                        transaction,
                        &NewActivityEvent {
                            project_file_id,
                            event_type: ActivityEventType::StageChanged,
                            occurred_at_ms,
                            actor,
                            payload_json: &payload,
                            source_entity_id: None,
                            dedupe_key: None,
                        },
                    )?;
                }
            }
            transaction.execute("DELETE FROM workflow_stage WHERE id = ?1", [stage_id])?;
            Ok(())
        })
    }

    /// Moves a project to a workflow stage. A confirmed change records a
    /// `stage_changed` timeline event in the same transaction; repeating the
    /// current stage leaves the committed state untouched and emits nothing.
    /// `occurred_at_ms` is caller wall-clock time (Unix milliseconds, > 0).
    pub fn set_project_stage(
        &mut self,
        project_file_id: &str,
        stage_id: &str,
        occurred_at_ms: i64,
        actor: ActivityActor,
    ) -> Result<()> {
        if occurred_at_ms <= 0 {
            return Err(StorageError::InvalidSchema);
        }
        self.transaction(|transaction| {
            Self::require_project_file(transaction, project_file_id)?;
            Self::require_stage(transaction, stage_id)?;
            let current: Option<String> = transaction
                .query_row(
                    "SELECT workflow_stage_id FROM project_board_state WHERE project_file_id = ?1",
                    [project_file_id],
                    |row| row.get::<_, String>(0),
                )
                .optional()?;
            let previous: String = match current {
                Some(stage) => stage,
                None => transaction.query_row(
                    "SELECT COALESCE(
                         (SELECT id FROM workflow_stage WHERE id = 'ws_idea'),
                         (SELECT id FROM workflow_stage ORDER BY rank_key, id LIMIT 1))",
                    [],
                    |row| row.get(0),
                )?,
            };
            transaction.execute(
                "INSERT INTO project_board_state (project_file_id, workflow_stage_id)
                 VALUES (?1, ?2)
                 ON CONFLICT (project_file_id)
                 DO UPDATE SET workflow_stage_id = excluded.workflow_stage_id",
                rusqlite::params![project_file_id, stage_id],
            )?;
            if previous != stage_id {
                let payload = stage_changed_payload(&previous, stage_id)?;
                insert_activity_event_tx(
                    transaction,
                    &NewActivityEvent {
                        project_file_id,
                        event_type: ActivityEventType::StageChanged,
                        occurred_at_ms,
                        actor,
                        payload_json: &payload,
                        source_entity_id: None,
                        dedupe_key: None,
                    },
                )?;
            }
            Ok(())
        })
    }

    /// Sets the manual progress cell. A confirmed change records a
    /// `progress_changed` timeline event in the same transaction; repeating
    /// the current value emits nothing. Progress is never inferred from
    /// extracted facts: only this explicit write produces the event.
    pub fn set_project_progress(
        &mut self,
        project_file_id: &str,
        progress_percent: Option<i64>,
        occurred_at_ms: i64,
        actor: ActivityActor,
    ) -> Result<()> {
        if let Some(value) = progress_percent
            && !(0..=100).contains(&value)
        {
            return Err(StorageError::Conflict);
        }
        if occurred_at_ms <= 0 {
            return Err(StorageError::InvalidSchema);
        }
        self.transaction(|transaction| {
            Self::require_project_file(transaction, project_file_id)?;
            // A missing manual cell reads as the unset default, matching
            // `get_project_board_state`; `optional` covers the missing row
            // while the inner `Option` covers a stored NULL.
            let previous: Option<Option<i64>> = transaction
                .query_row(
                    "SELECT progress_percent FROM project_board_state WHERE project_file_id = ?1",
                    [project_file_id],
                    |row| row.get::<_, Option<i64>>(0),
                )
                .optional()?;
            let previous = previous.flatten();
            transaction.execute(
                "INSERT INTO project_board_state
                     (project_file_id, workflow_stage_id, progress_percent)
                 VALUES (?1,
                         COALESCE(
                             (SELECT workflow_stage_id FROM project_board_state
                              WHERE project_file_id = ?1),
                             (SELECT id FROM workflow_stage WHERE id = 'ws_idea'),
                             (SELECT id FROM workflow_stage
                              ORDER BY rank_key, id LIMIT 1)),
                         ?2)
                 ON CONFLICT (project_file_id)
                 DO UPDATE SET progress_percent = excluded.progress_percent",
                rusqlite::params![project_file_id, progress_percent],
            )?;
            // The default stage must exist; a tampered ledger fails closed.
            Self::require_stage(
                transaction,
                &transaction.query_row(
                    "SELECT workflow_stage_id FROM project_board_state WHERE project_file_id = ?1",
                    [project_file_id],
                    |row| row.get::<_, String>(0),
                )?,
            )?;
            if previous != progress_percent {
                let payload = progress_changed_payload(previous, progress_percent)?;
                insert_activity_event_tx(
                    transaction,
                    &NewActivityEvent {
                        project_file_id,
                        event_type: ActivityEventType::ProgressChanged,
                        occurred_at_ms,
                        actor,
                        payload_json: &payload,
                        source_entity_id: None,
                        dedupe_key: None,
                    },
                )?;
            }
            Ok(())
        })
    }

    pub fn get_project_board_state(&self, project_file_id: &str) -> Result<(String, Option<i64>)> {
        // workflow_stage_id is NOT NULL, so a committed row always names its
        // stage; there is no implicit-default fallback to apply here.
        self.connection
            .query_row(
                "SELECT workflow_stage_id, progress_percent FROM project_board_state
                 WHERE project_file_id = ?1",
                [project_file_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .map_err(|error| match error {
                rusqlite::Error::QueryReturnedNoRows => StorageError::NotFound,
                other => other.into(),
            })
    }

    pub fn get_project_board_fields(&self, project_file_id: &str) -> Result<BoardQuickFields> {
        Self::require_project_file(&self.connection, project_file_id)?;
        let row: (Option<i64>, Option<String>, Option<i64>, Option<String>) = self
            .connection
            .query_row(
                "SELECT rating, priority, is_favorite, disposition FROM project_board_state
                 WHERE project_file_id = ?1",
                [project_file_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .map_err(|error| match error {
                rusqlite::Error::QueryReturnedNoRows => StorageError::NotFound,
                other => other.into(),
            })?;
        Ok(BoardQuickFields {
            rating: row.0,
            priority: row.1.unwrap_or_else(|| "none".to_owned()),
            is_favorite: row.2.unwrap_or(0) == 1,
            disposition: row.3.unwrap_or_else(|| "normal".to_owned()),
            tags: self.project_file_tags(project_file_id)?,
        })
    }

    fn ensure_board_row(
        transaction: &rusqlite::Transaction<'_>,
        project_file_id: &str,
    ) -> Result<()> {
        transaction.execute(
            "INSERT INTO project_board_state (project_file_id, workflow_stage_id)
             VALUES (?1, COALESCE(
                 (SELECT workflow_stage_id FROM project_board_state
                  WHERE project_file_id = ?1),
                 (SELECT id FROM workflow_stage WHERE id = 'ws_idea'),
                 (SELECT id FROM workflow_stage
                  ORDER BY rank_key, id LIMIT 1)))
             ON CONFLICT (project_file_id) DO NOTHING",
            rusqlite::params![project_file_id],
        )?;
        Self::require_stage(
            transaction,
            &transaction.query_row(
                "SELECT workflow_stage_id FROM project_board_state WHERE project_file_id = ?1",
                [project_file_id],
                |row| row.get::<_, String>(0),
            )?,
        )?;
        Ok(())
    }

    /// Atomic partial update of rating/priority/favorite/disposition. At
    /// least one field must be `Some`; `rating: Some(None)` clears it.
    pub fn set_project_fields(
        &mut self,
        project_file_id: &str,
        update: &BoardFieldUpdate,
    ) -> Result<()> {
        if update.rating.is_none()
            && update.priority.is_none()
            && update.is_favorite.is_none()
            && update.disposition.is_none()
        {
            return Err(StorageError::Conflict);
        }
        if let Some(Some(value)) = update.rating
            && !(1..=5).contains(&value)
        {
            return Err(StorageError::Conflict);
        }
        if let Some(priority) = update.priority.as_deref()
            && !valid_priority(priority)
        {
            return Err(StorageError::Conflict);
        }
        if let Some(disposition) = update.disposition.as_deref()
            && !valid_disposition(disposition)
        {
            return Err(StorageError::Conflict);
        }
        self.transaction(|transaction| {
            Self::require_project_file(transaction, project_file_id)?;
            Self::ensure_board_row(transaction, project_file_id)?;
            if let Some(rating) = update.rating {
                transaction.execute(
                    "UPDATE project_board_state SET rating = ?2 WHERE project_file_id = ?1",
                    rusqlite::params![project_file_id, rating],
                )?;
            }
            if let Some(priority) = update.priority.as_deref() {
                transaction.execute(
                    "UPDATE project_board_state SET priority = ?2 WHERE project_file_id = ?1",
                    rusqlite::params![project_file_id, priority],
                )?;
            }
            if let Some(favorite) = update.is_favorite {
                transaction.execute(
                    "UPDATE project_board_state SET is_favorite = ?2 WHERE project_file_id = ?1",
                    rusqlite::params![project_file_id, i64::from(favorite)],
                )?;
            }
            if let Some(disposition) = update.disposition.as_deref() {
                transaction.execute(
                    "UPDATE project_board_state SET disposition = ?2 WHERE project_file_id = ?1",
                    rusqlite::params![project_file_id, disposition],
                )?;
            }
            Ok(())
        })
    }

    pub fn set_project_rating(&mut self, project_file_id: &str, rating: Option<i64>) -> Result<()> {
        self.set_project_fields(
            project_file_id,
            &BoardFieldUpdate {
                rating: Some(rating),
                ..BoardFieldUpdate::default()
            },
        )
    }

    pub fn set_project_priority(&mut self, project_file_id: &str, priority: &str) -> Result<()> {
        self.set_project_fields(
            project_file_id,
            &BoardFieldUpdate {
                priority: Some(priority.to_owned()),
                ..BoardFieldUpdate::default()
            },
        )
    }

    pub fn set_project_favorite(&mut self, project_file_id: &str, favorite: bool) -> Result<()> {
        self.set_project_fields(
            project_file_id,
            &BoardFieldUpdate {
                is_favorite: Some(favorite),
                ..BoardFieldUpdate::default()
            },
        )
    }

    pub fn set_project_disposition(
        &mut self,
        project_file_id: &str,
        disposition: &str,
    ) -> Result<()> {
        self.set_project_fields(
            project_file_id,
            &BoardFieldUpdate {
                disposition: Some(disposition.to_owned()),
                ..BoardFieldUpdate::default()
            },
        )
    }

    fn project_file_tags(&self, project_file_id: &str) -> Result<Vec<String>> {
        let mut statement = self.connection.prepare(
            "SELECT t.display_name FROM tag AS t
             JOIN project_file_tag AS ft ON ft.tag_id = t.id
             WHERE ft.project_file_id = ?1
             ORDER BY t.normalized_name, t.display_name",
        )?;
        let rows = statement
            .query_map([project_file_id], |row| row.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    /// Replace the file's tag list. Names are trimmed/lowercased for
    /// identity; the first-seen display spelling wins. Bounded to
    /// `MAX_TAGS_PER_FILE` names of `MAX_TAG_DISPLAY_LEN` characters.
    pub fn set_project_tags(&mut self, project_file_id: &str, tags: &[String]) -> Result<()> {
        let mut normalized: Vec<(String, String)> = Vec::new();
        for raw in tags {
            let Some(key) = normalize_tag_name(raw) else {
                return Err(StorageError::Conflict);
            };
            if normalized.iter().any(|(existing, _)| existing == &key) {
                continue;
            }
            normalized.push((key, raw.trim().to_owned()));
        }
        if normalized.len() > MAX_TAGS_PER_FILE {
            return Err(StorageError::Conflict);
        }
        self.transaction(|transaction| {
            Self::require_project_file(transaction, project_file_id)?;
            let mut keep_ids: Vec<String> = Vec::with_capacity(normalized.len());
            for (key, display) in &normalized {
                let tag_id: Option<String> = transaction
                    .query_row(
                        "SELECT id FROM tag WHERE normalized_name = ?1",
                        [key.as_str()],
                        |row| row.get(0),
                    )
                    .map(Some)
                    .or_else(|error| match error {
                        rusqlite::Error::QueryReturnedNoRows => Ok(None),
                        other => Err(other),
                    })?;
                let tag_id = match tag_id {
                    Some(id) => id,
                    None => {
                        let id = uuid::Uuid::now_v7().to_string();
                        transaction.execute(
                            "INSERT INTO tag (id, display_name, normalized_name)
                             VALUES (?1, ?2, ?3)",
                            rusqlite::params![id, display.as_str(), key.as_str()],
                        )?;
                        id
                    }
                };
                transaction.execute(
                    "INSERT OR IGNORE INTO project_file_tag (project_file_id, tag_id)
                     VALUES (?1, ?2)",
                    rusqlite::params![project_file_id, tag_id],
                )?;
                keep_ids.push(tag_id);
            }
            // Remove joins that are no longer wanted, one checked row at a
            // time instead of interpolated SQL.
            let stale_ids: Vec<String> = {
                let mut statement = transaction
                    .prepare("SELECT tag_id FROM project_file_tag WHERE project_file_id = ?1")?;
                statement
                    .query_map([project_file_id], |row| row.get(0))?
                    .collect::<rusqlite::Result<Vec<_>>>()?
            };
            for stale_id in stale_ids {
                if !keep_ids.contains(&stale_id) {
                    transaction.execute(
                        "DELETE FROM project_file_tag
                         WHERE project_file_id = ?1 AND tag_id = ?2",
                        rusqlite::params![project_file_id, stale_id],
                    )?;
                }
            }
            // Drop tags that no longer tag any file.
            transaction.execute(
                "DELETE FROM tag WHERE id NOT IN (SELECT tag_id FROM project_file_tag)",
                [],
            )?;
            Ok(())
        })
    }

    /// Bounded Board read model: at most
    /// [`BOARD_CARDS_PER_COLUMN_LIMIT`] tracked locations per effective
    /// workflow lane (present and missing) with file-level manual
    /// stage/progress/quick fields (defaulting to
    /// ideia/unset/none/not-favorite/normal) and the current snapshot's
    /// display scalars when available, plus exact per-lane totals. A
    /// missing manual cell defaults to the idea lane (or to the first stage
    /// if that lane was deleted); an unknown stage (only possible through a
    /// tampered
    /// ledger) falls back to the first stage by rank instead, so a card is
    /// never hidden.
    /// Detached history (root removed) is excluded, mirroring the
    /// Library per-root read model.
    pub fn read_board(&self) -> Result<BoardRead> {
        self.read_board_filtered(&BoardFilters::default())
    }

    pub fn read_board_filtered(&self, filters: &BoardFilters) -> Result<BoardRead> {
        let archive_predicate = filters.archive_scope.predicate();
        let placeholder = "CASE WHEN ws.id IS NULL THEN \
             (SELECT id FROM workflow_stage ORDER BY rank_key, id LIMIT 1) \
             ELSE ws.id END";
        let (predicate, values) = board_filter_predicate(filters, placeholder)?;
        let entries_sql = format!(
            "WITH ranked AS (
                 SELECT fl.id AS location_id, fl.project_file_id, fl.scan_root_id,
                        sr.display_name, sr.canonical_path,
                        fl.relative_path, fl.byte_size, fl.modified_at_ns, fl.presence,
                        {placeholder} AS stage_id,
                        bs.progress_percent,
                        bs.rating,
                        COALESCE(bs.priority, 'none') AS priority,
                        COALESCE(bs.is_favorite, 0) AS is_favorite,
                        COALESCE(bs.disposition, 'normal') AS disposition,
                        {tempo} AS bpm,
                        {time} AS fl_time_ms,
                        {compact},
                        ROW_NUMBER() OVER (
                            PARTITION BY {placeholder}
                            ORDER BY fl.relative_path COLLATE BINARY, fl.id
                        ) AS column_rank
                 FROM file_location AS fl
                 JOIN scan_root AS sr ON sr.id = fl.scan_root_id
                 JOIN project_file AS pf ON pf.id = fl.project_file_id
                 LEFT JOIN project_board_state AS bs ON bs.project_file_id = fl.project_file_id
                 LEFT JOIN workflow_stage AS ws
                        ON ws.id = COALESCE(
                            bs.workflow_stage_id,
                            (SELECT id FROM workflow_stage WHERE id = 'ws_idea'),
                            (SELECT id FROM workflow_stage ORDER BY rank_key, id LIMIT 1))
                 LEFT JOIN metadata_snapshot AS ms
                        ON ms.id = pf.current_metadata_snapshot_id
                 WHERE fl.scan_root_id IS NOT NULL AND {archive_predicate} {predicate}
             )
             SELECT location_id, project_file_id, scan_root_id,
                    display_name, canonical_path, relative_path, byte_size,
                    modified_at_ns, presence, stage_id, progress_percent,
                    rating, priority, is_favorite, disposition,
                    bpm, fl_time_ms,
                     compact_outcome, compact_tempo, compact_tempo_status,
                     compact_channels, compact_patterns, compact_patterns_status,
                     compact_mixer, compact_mixer_status, compact_provenance
             FROM ranked
             WHERE column_rank <= {BOARD_CARDS_PER_COLUMN_LIMIT}
             ORDER BY stage_id, relative_path COLLATE BINARY, location_id",
            compact = saved_facts::compact_columns(),
            tempo = saved_facts::board_tempo(),
            time = saved_facts::board_time(),
        );
        let mut statement = self.connection.prepare(&entries_sql)?;
        let rows = statement.query_map(rusqlite::params_from_iter(values.iter()), |row| {
            let relative_path: String = row.get(5)?;
            Ok(BoardEntry {
                location_id: row.get(0)?,
                project_file_id: row.get(1)?,
                scan_root_id: row.get(2)?,
                root_display_name: row.get(3)?,
                root_canonical_path: row.get(4)?,
                file_name: file_name_of(&relative_path),
                relative_path,
                byte_size: row.get::<_, i64>(6).map(|value| value as u64)?,
                modified_at_ns: row.get(7)?,
                presence: row.get(8)?,
                stage_id: row.get(9)?,
                progress_percent: row.get(10)?,
                rating: row.get(11)?,
                priority: row.get(12)?,
                is_favorite: row.get::<_, i64>(13)? == 1,
                disposition: row.get(14)?,
                tags: Vec::new(),
                bpm: row.get::<_, Option<f64>>(15)?,
                fl_time_ms: row.get::<_, Option<i64>>(16)?,
                compact: saved_compact_facts_from_row(row, 17)?,
            })
        })?;
        let mut entries = rows.collect::<rusqlite::Result<Vec<_>>>()?;
        // Tags are a second bounded lookup per file (at most
        // BOARD_CARDS_PER_COLUMN_LIMIT cards per lane, so this stays small).
        for entry in &mut entries {
            entry.tags = self.project_file_tags(&entry.project_file_id)?;
        }

        let counts_sql = format!(
            "SELECT {placeholder} AS stage_id, count(*)
             FROM file_location AS fl
             JOIN scan_root AS sr ON sr.id = fl.scan_root_id
             JOIN project_file AS pf ON pf.id = fl.project_file_id
             LEFT JOIN project_board_state AS bs ON bs.project_file_id = fl.project_file_id
             LEFT JOIN workflow_stage AS ws
                    ON ws.id = COALESCE(
                            bs.workflow_stage_id,
                            (SELECT id FROM workflow_stage WHERE id = 'ws_idea'),
                            (SELECT id FROM workflow_stage ORDER BY rank_key, id LIMIT 1))
             WHERE fl.scan_root_id IS NOT NULL AND {archive_predicate} {predicate}
             GROUP BY stage_id
             ORDER BY stage_id"
        );
        let mut statement = self.connection.prepare(&counts_sql)?;
        let columns = statement
            .query_map(rusqlite::params_from_iter(values.iter()), |row| {
                Ok(BoardColumnCount {
                    stage_id: row.get(0)?,
                    total_count: row.get(1)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let total_projects = columns.iter().fold(0_i64, |total, column| {
            total.saturating_add(column.total_count)
        });
        let truncated = columns
            .iter()
            .any(|column| column.total_count > BOARD_CARDS_PER_COLUMN_LIMIT);
        Ok(BoardRead {
            entries,
            columns,
            total_projects,
            truncated,
        })
    }

    /// Counts attached locations in the requested scope, matching Board cards.
    pub fn board_scope_total(&self, scope: ArchiveScope) -> Result<i64> {
        Ok(self.connection.query_row(
            &format!(
                "SELECT count(*) FROM file_location AS fl
                 LEFT JOIN project_board_state AS bs ON bs.project_file_id = fl.project_file_id
                 WHERE fl.scan_root_id IS NOT NULL AND {}",
                scope.predicate()
            ),
            [],
            |row| row.get(0),
        )?)
    }

    /// Change one shared project file's archive status. Retried operations
    /// preserve the original timestamp and do not invalidate more cursors.
    pub fn set_project_archived(
        &mut self,
        project_file_id: &str,
        archived: bool,
        now_ms: i64,
    ) -> Result<()> {
        if now_ms < 0 {
            return Err(StorageError::Conflict);
        }
        self.transaction(|transaction| {
            Self::require_project_file(transaction, project_file_id)?;
            let changed = if archived {
                transaction.execute(
                    "INSERT INTO project_board_state
                         (project_file_id, workflow_stage_id, archived_at_ms)
                     VALUES (?1, COALESCE(
                         (SELECT id FROM workflow_stage WHERE id = 'ws_idea'),
                         (SELECT id FROM workflow_stage ORDER BY rank_key, id LIMIT 1)
                     ), ?2)
                     ON CONFLICT (project_file_id) DO UPDATE
                     SET archived_at_ms = excluded.archived_at_ms
                     WHERE project_board_state.archived_at_ms IS NULL",
                    rusqlite::params![project_file_id, now_ms],
                )?
            } else {
                transaction.execute(
                    "UPDATE project_board_state SET archived_at_ms = NULL
                     WHERE project_file_id = ?1 AND archived_at_ms IS NOT NULL",
                    [project_file_id],
                )?
            };
            if changed != 0 {
                transaction.execute(
                    "UPDATE project_archive_revision SET revision = revision + 1
                     WHERE singleton = 1",
                    [],
                )?;
            }
            Ok(())
        })
    }

    /// Single committed Board card for a project file. Mutation replies use
    /// this instead of scanning the bounded Board page, so a card beyond the
    /// per-lane limit still returns after a stage/progress write.
    pub fn get_board_entry(&self, project_file_id: &str) -> Result<BoardEntry> {
        if project_file_id.is_empty() || project_file_id.contains('\0') {
            return Err(StorageError::NotFound);
        }
        let mut entry = self
            .connection
            .query_row(
                &format!(
                    "SELECT fl.id, fl.project_file_id, fl.scan_root_id,
                        sr.display_name, sr.canonical_path,
                        fl.relative_path, fl.byte_size, fl.modified_at_ns, fl.presence,
                        CASE WHEN ws.id IS NULL THEN
                             (SELECT id FROM workflow_stage ORDER BY rank_key, id LIMIT 1)
                             ELSE ws.id END,
                        bs.progress_percent,
                        bs.rating,
                        COALESCE(bs.priority, 'none'),
                        COALESCE(bs.is_favorite, 0),
                        COALESCE(bs.disposition, 'normal'),
                        {tempo},
                        {time},
                        {compact}
                 FROM file_location AS fl
                 JOIN scan_root AS sr ON sr.id = fl.scan_root_id
                 JOIN project_file AS pf ON pf.id = fl.project_file_id
                 LEFT JOIN project_board_state AS bs ON bs.project_file_id = fl.project_file_id
                 LEFT JOIN workflow_stage AS ws
                        ON ws.id = COALESCE(
                            bs.workflow_stage_id,
                            (SELECT id FROM workflow_stage WHERE id = 'ws_idea'),
                            (SELECT id FROM workflow_stage ORDER BY rank_key, id LIMIT 1))
                 LEFT JOIN metadata_snapshot AS ms
                        ON ms.id = pf.current_metadata_snapshot_id
                 WHERE fl.scan_root_id IS NOT NULL AND fl.project_file_id = ?1
                 ORDER BY fl.relative_path COLLATE BINARY, fl.id
                 LIMIT 1",
                    compact = saved_facts::compact_columns(),
                    tempo = saved_facts::board_tempo(),
                    time = saved_facts::board_time(),
                ),
                [project_file_id],
                |row| {
                    let relative_path: String = row.get(5)?;
                    Ok(BoardEntry {
                        location_id: row.get(0)?,
                        project_file_id: row.get(1)?,
                        scan_root_id: row.get(2)?,
                        root_display_name: row.get(3)?,
                        root_canonical_path: row.get(4)?,
                        file_name: file_name_of(&relative_path),
                        relative_path,
                        byte_size: row.get::<_, i64>(6).map(|value| value as u64)?,
                        modified_at_ns: row.get(7)?,
                        presence: row.get(8)?,
                        stage_id: row.get(9)?,
                        progress_percent: row.get(10)?,
                        rating: row.get(11)?,
                        priority: row.get(12)?,
                        is_favorite: row.get::<_, i64>(13)? == 1,
                        disposition: row.get(14)?,
                        tags: Vec::new(),
                        bpm: row.get::<_, Option<f64>>(15)?,
                        fl_time_ms: row.get::<_, Option<i64>>(16)?,
                        compact: saved_compact_facts_from_row(row, 17)?,
                    })
                },
            )
            .map_err(|error| match error {
                rusqlite::Error::QueryReturnedNoRows => StorageError::NotFound,
                other => other.into(),
            })?;
        entry.tags = self.project_file_tags(&entry.project_file_id)?;
        Ok(entry)
    }

    /// Every committed location for one project file, in the same stable
    /// order `get_board_entry` uses to pick the current card (relative path,
    /// then location id). Project Detail presents these as the file family:
    /// the first row is the current location and the rest are alternate
    /// locations of the same discovered file. Unknown files yield an empty
    /// vec; callers distinguish that through `get_board_entry`.
    pub fn list_project_board_entries(&self, project_file_id: &str) -> Result<Vec<BoardEntry>> {
        if project_file_id.is_empty() || project_file_id.contains('\0') {
            return Err(StorageError::NotFound);
        }
        let mut statement = self.connection.prepare(&format!(
            "SELECT fl.id, fl.project_file_id, fl.scan_root_id,
                    sr.display_name, sr.canonical_path,
                    fl.relative_path, fl.byte_size, fl.modified_at_ns, fl.presence,
                    CASE WHEN ws.id IS NULL THEN
                         (SELECT id FROM workflow_stage ORDER BY rank_key, id LIMIT 1)
                         ELSE ws.id END,
                    bs.progress_percent,
                    bs.rating,
                    COALESCE(bs.priority, 'none'),
                    COALESCE(bs.is_favorite, 0),
                    COALESCE(bs.disposition, 'normal'),
                    {tempo},
                    {time},
                    {compact}
             FROM file_location AS fl
             JOIN scan_root AS sr ON sr.id = fl.scan_root_id
             JOIN project_file AS pf ON pf.id = fl.project_file_id
             LEFT JOIN project_board_state AS bs ON bs.project_file_id = fl.project_file_id
             LEFT JOIN workflow_stage AS ws
                    ON ws.id = COALESCE(
                        bs.workflow_stage_id,
                        (SELECT id FROM workflow_stage WHERE id = 'ws_idea'),
                        (SELECT id FROM workflow_stage ORDER BY rank_key, id LIMIT 1))
             LEFT JOIN metadata_snapshot AS ms
                    ON ms.id = pf.current_metadata_snapshot_id
             WHERE fl.scan_root_id IS NOT NULL AND fl.project_file_id = ?1
             ORDER BY fl.relative_path COLLATE BINARY, fl.id",
            compact = saved_facts::compact_columns(),
            tempo = saved_facts::board_tempo(),
            time = saved_facts::board_time(),
        ))?;
        let rows = statement.query_map([project_file_id], |row| {
            let relative_path: String = row.get(5)?;
            Ok(BoardEntry {
                location_id: row.get(0)?,
                project_file_id: row.get(1)?,
                scan_root_id: row.get(2)?,
                root_display_name: row.get(3)?,
                root_canonical_path: row.get(4)?,
                file_name: file_name_of(&relative_path),
                relative_path,
                byte_size: row.get::<_, i64>(6).map(|value| value as u64)?,
                modified_at_ns: row.get(7)?,
                presence: row.get(8)?,
                stage_id: row.get(9)?,
                progress_percent: row.get(10)?,
                rating: row.get(11)?,
                priority: row.get(12)?,
                is_favorite: row.get::<_, i64>(13)? == 1,
                disposition: row.get(14)?,
                tags: Vec::new(),
                bpm: row.get::<_, Option<f64>>(15)?,
                fl_time_ms: row.get::<_, Option<i64>>(16)?,
                compact: saved_compact_facts_from_row(row, 17)?,
            })
        })?;
        let mut entries = rows
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(StorageError::from)?;
        for entry in &mut entries {
            entry.tags = self.project_file_tags(&entry.project_file_id)?;
        }
        Ok(entries)
    }

    /// Freshness marker for the committed Board projection. `scanned_roots`
    /// counts roots that have at least one successful publication; the latest
    /// one supplies the reported generation. No filesystem probing happens
    /// here: this is database freshness, not proof of current disk contents.
    pub fn board_scan_freshness(&self) -> Result<BoardScanFreshness> {
        let (scanned_roots, total_roots): (i64, i64) = self.connection.query_row(
            "SELECT count(CASE WHEN last_successful_at_ms IS NOT NULL THEN 1 END),
                    count(*)
             FROM scan_root",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        let latest = self
            .connection
            .query_row(
                "SELECT last_successful_at_ms, last_successful_generation
                 FROM scan_root
                 WHERE last_successful_at_ms IS NOT NULL
                 ORDER BY last_successful_at_ms DESC, id ASC
                 LIMIT 1",
                [],
                |row| Ok((row.get::<_, Option<i64>>(0)?, row.get::<_, Option<i64>>(1)?)),
            )
            .optional()?;
        let (last_successful_at_ms, last_successful_generation) = latest.unwrap_or((None, None));
        Ok(BoardScanFreshness {
            last_successful_at_ms,
            last_successful_generation,
            scanned_roots,
            total_roots,
        })
    }

    fn project_note_revision_from_row(
        row: &rusqlite::Row<'_>,
    ) -> rusqlite::Result<ProjectNoteRevision> {
        Ok(ProjectNoteRevision {
            id: row.get(0)?,
            project_file_id: row.get(1)?,
            revision_number: row.get(2)?,
            title: row.get(3)?,
            body: row.get(4)?,
            document_version: row.get(5)?,
            created_at_ms: row.get(6)?,
        })
    }

    /// Current note state derived from the latest revision snapshot and, for
    /// populated notes, the matching `project_note` row. A missing revision
    /// history means the note was never saved; a latest empty snapshot is a
    /// saved cleared state and keeps its clear revision number and timestamp.
    fn current_project_note(
        connection: &rusqlite::Connection,
        project_file_id: &str,
    ) -> Result<ProjectNote> {
        let latest = connection
            .query_row(
                "SELECT revision_number, document_version, created_at_ms
                 FROM project_note_revision
                 WHERE project_file_id = ?1
                 ORDER BY revision_number DESC
                 LIMIT 1",
                [project_file_id],
                |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, i64>(1)?,
                        row.get::<_, i64>(2)?,
                    ))
                },
            )
            .optional()?;
        let Some((revision_number, document_version, created_at_ms)) = latest else {
            return Ok(ProjectNote::empty(project_file_id));
        };
        let current = connection
            .query_row(
                "SELECT title, body, document_version, updated_at_ms FROM project_note
                 WHERE project_file_id = ?1",
                [project_file_id],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, i64>(2)?,
                        row.get::<_, i64>(3)?,
                    ))
                },
            )
            .optional()?;
        Ok(match current {
            Some((title, body, current_version, updated_at_ms)) => ProjectNote {
                project_file_id: project_file_id.to_owned(),
                title,
                body,
                updated_at_ms: Some(updated_at_ms),
                revision_number,
                document_version: current_version,
            },
            None => ProjectNote {
                project_file_id: project_file_id.to_owned(),
                title: String::new(),
                body: String::new(),
                updated_at_ms: Some(created_at_ms),
                revision_number,
                document_version,
            },
        })
    }

    fn append_project_note_revision(
        transaction: &rusqlite::Transaction<'_>,
        project_file_id: &str,
        revision_number: i64,
        title: &str,
        body: &str,
        document_version: i64,
        created_at_ms: i64,
    ) -> Result<()> {
        let plain_text = ProjectNote::plain_text(title, body, document_version);
        transaction.execute(
            "INSERT INTO project_note_revision
                 (id, project_file_id, revision_number, title, body, plain_text,
                  document_version, created_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            rusqlite::params![
                uuid::Uuid::now_v7().to_string(),
                project_file_id,
                revision_number,
                title,
                body,
                plain_text,
                document_version,
                created_at_ms
            ],
        )?;
        Ok(())
    }

    fn write_project_note_current(
        transaction: &rusqlite::Transaction<'_>,
        project_file_id: &str,
        title: &str,
        body: &str,
        document_version: i64,
        updated_at_ms: i64,
    ) -> Result<()> {
        if title.is_empty() && body.trim().is_empty() {
            // Clearing removes the current row and with it the derived
            // `plain_text` search projection; the cleared snapshot remains
            // appended in `project_note_revision`.
            transaction.execute(
                "DELETE FROM project_note WHERE project_file_id = ?1",
                [project_file_id],
            )?;
            return Ok(());
        }
        let plain_text = ProjectNote::plain_text(title, body, document_version);
        transaction.execute(
            "INSERT INTO project_note
                 (project_file_id, title, body, plain_text, document_version, updated_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT (project_file_id)
             DO UPDATE SET title = excluded.title,
                           body = excluded.body,
                           plain_text = excluded.plain_text,
                           document_version = excluded.document_version,
                           updated_at_ms = excluded.updated_at_ms",
            rusqlite::params![
                project_file_id,
                title,
                body,
                plain_text,
                document_version,
                updated_at_ms
            ],
        )?;
        Ok(())
    }

    /// The persisted note for one project file, or an empty note when the
    /// file is known but has none yet. Unknown files are `NotFound`, the
    /// same fixed diagnostic the Board stage/progress writes use.
    pub fn get_project_note(&self, project_file_id: &str) -> Result<ProjectNote> {
        Self::require_project_file(&self.connection, project_file_id)?;
        Self::current_project_note(&self.connection, project_file_id)
    }

    /// Replace the note for one project file in one IMMEDIATE transaction,
    /// checking `base_revision` against the latest stored revision first.
    ///
    /// A stale base revision is rejected atomically with `StaleRevision` and
    /// changes nothing. Otherwise saving a title and body that are both blank
    /// (after trimming) appends a cleared snapshot and deletes the current
    /// row, removing the search projection while keeping the clear revision;
    /// saving populated content stores the heading trimmed and the body as
    /// written. An identical save appends nothing and returns the existing
    /// state unchanged. Every changed save (including formatting-only body
    /// changes) appends the next full snapshot. Rescans publish the same
    /// `project_file` row and never write these tables; deleting the file row
    /// cascades the note and all revisions away.
    pub fn set_project_note(
        &mut self,
        project_file_id: &str,
        title: &str,
        body: &str,
        base_revision: i64,
        updated_at_ms: i64,
    ) -> Result<ProjectNote> {
        if title.contains('\0')
            || body.contains('\0')
            || title.chars().count() > MAX_PROJECT_NOTE_TITLE_CHARS
            || body.chars().count() > MAX_PROJECT_NOTE_BODY_CHARS
            || base_revision < 0
            || updated_at_ms < 0
        {
            return Err(StorageError::Conflict);
        }
        let title = title.trim();
        self.transaction(|transaction| {
            Self::require_project_file(transaction, project_file_id)?;
            let current = Self::current_project_note(transaction, project_file_id)?;
            if base_revision != current.revision_number {
                return Err(StorageError::StaleRevision);
            }
            let is_clear = title.is_empty() && body.trim().is_empty();
            let next_title = if is_clear { "" } else { title };
            let next_body = if is_clear { "" } else { body };
            if current.title == next_title && current.body == next_body {
                return Ok(current);
            }
            let next_number = current
                .revision_number
                .checked_add(1)
                .ok_or(StorageError::InvalidSchema)?;
            Self::append_project_note_revision(
                transaction,
                project_file_id,
                next_number,
                next_title,
                next_body,
                PROJECT_NOTE_DOCUMENT_VERSION,
                updated_at_ms,
            )?;
            Self::write_project_note_current(
                transaction,
                project_file_id,
                next_title,
                next_body,
                PROJECT_NOTE_DOCUMENT_VERSION,
                updated_at_ms,
            )?;
            Ok(ProjectNote {
                project_file_id: project_file_id.to_owned(),
                title: next_title.to_owned(),
                body: next_body.to_owned(),
                updated_at_ms: Some(updated_at_ms),
                revision_number: next_number,
                document_version: PROJECT_NOTE_DOCUMENT_VERSION,
            })
        })
    }

    /// Restore one stored revision snapshot by appending it as a new
    /// revision; earlier snapshots are never rewritten.
    ///
    /// `base_revision` is checked against the latest revision first so a
    /// stale restore is rejected atomically with `StaleRevision`. An unknown
    /// revision for a known file is `RevisionNotFound`. Restoring content
    /// identical to the current state is a no-op that appends nothing. A
    /// restored v1 plain-text body is converted to literal v2 text with
    /// `escape_v1_project_note_body` (the same escaping migration 028
    /// applies), so a literal `##` or `*` in the v1 text stays visible
    /// instead of becoming formatting; the v1 snapshot itself is never
    /// rewritten. A v2 snapshot restores verbatim.
    pub fn restore_project_note_revision(
        &mut self,
        project_file_id: &str,
        revision_number: i64,
        base_revision: i64,
        updated_at_ms: i64,
    ) -> Result<ProjectNote> {
        if revision_number < 1 || base_revision < 0 || updated_at_ms < 0 {
            return Err(StorageError::Conflict);
        }
        self.transaction(|transaction| {
            Self::require_project_file(transaction, project_file_id)?;
            let current = Self::current_project_note(transaction, project_file_id)?;
            if base_revision != current.revision_number {
                return Err(StorageError::StaleRevision);
            }
            let snapshot = transaction
                .query_row(
                    "SELECT title, body, document_version FROM project_note_revision
                     WHERE project_file_id = ?1 AND revision_number = ?2",
                    rusqlite::params![project_file_id, revision_number],
                    |row| {
                        Ok((
                            row.get::<_, String>(0)?,
                            row.get::<_, String>(1)?,
                            row.get::<_, i64>(2)?,
                        ))
                    },
                )
                .optional()?
                .ok_or(StorageError::RevisionNotFound)?;
            let (title, body, snapshot_version) = snapshot;
            // The conversion boundary: v1 snapshots restore as literal v2
            // text, v2 snapshots verbatim, anything else is rejected.
            let restored_version = PROJECT_NOTE_DOCUMENT_VERSION;
            let restored_title = title;
            let restored_body = match snapshot_version {
                1 => escape_v1_project_note_body(&body),
                2 => body,
                _ => return Err(StorageError::Conflict),
            };
            if restored_body.chars().count() > MAX_PROJECT_NOTE_BODY_CHARS {
                // Unreachable for stored snapshots (a v1 body is at most
                // 20,000 characters and escaping at most doubles it), but
                // fail closed instead of surfacing a SQL check error.
                return Err(StorageError::Conflict);
            }
            // Restoring unchanged content is a no-op. A legacy cleared v1
            // snapshot has an empty state and no markup; restoring it onto
            // the same cleared state also changes nothing even though its
            // stored version predates the v2 upgrade.
            let unchanged = current.title == restored_title
                && current.body == restored_body
                && (current.document_version == restored_version
                    || (restored_title.is_empty() && restored_body.is_empty()));
            if unchanged {
                return Ok(current);
            }
            let next_number = current
                .revision_number
                .checked_add(1)
                .ok_or(StorageError::InvalidSchema)?;
            Self::append_project_note_revision(
                transaction,
                project_file_id,
                next_number,
                &restored_title,
                &restored_body,
                restored_version,
                updated_at_ms,
            )?;
            Self::write_project_note_current(
                transaction,
                project_file_id,
                &restored_title,
                &restored_body,
                restored_version,
                updated_at_ms,
            )?;
            Ok(ProjectNote {
                project_file_id: project_file_id.to_owned(),
                title: restored_title,
                body: restored_body,
                updated_at_ms: Some(updated_at_ms),
                revision_number: next_number,
                document_version: restored_version,
            })
        })
    }

    /// One newest-first page of note revision history with the current note
    /// state and exact total. `before_revision` pages strictly older than
    /// that revision number; `MAX_PROJECT_NOTE_REVISIONS_PER_READ` caps only
    /// a single page, and `next_before_revision` continues until every
    /// retained revision has been read. Unknown files are `NotFound`.
    pub fn get_project_note_history(
        &self,
        project_file_id: &str,
        before_revision: Option<i64>,
    ) -> Result<ProjectNoteHistory> {
        if before_revision.is_some_and(|before| before < 1) {
            return Err(StorageError::Conflict);
        }
        Self::require_project_file(&self.connection, project_file_id)?;
        let note = Self::current_project_note(&self.connection, project_file_id)?;
        let total_revisions: i64 = self.connection.query_row(
            "SELECT count(*) FROM project_note_revision WHERE project_file_id = ?1",
            [project_file_id],
            |row| row.get(0),
        )?;
        let mut statement = self.connection.prepare(
            "SELECT id, project_file_id, revision_number, title, body,
                    document_version, created_at_ms
             FROM project_note_revision
             WHERE project_file_id = ?1
               AND (?2 IS NULL OR revision_number < ?2)
             ORDER BY revision_number DESC
             LIMIT ?3",
        )?;
        let page_limit = MAX_PROJECT_NOTE_REVISIONS_PER_READ + 1;
        let mut revisions = statement
            .query_map(
                rusqlite::params![project_file_id, before_revision, page_limit],
                Self::project_note_revision_from_row,
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let has_more = revisions.len() as i64 > MAX_PROJECT_NOTE_REVISIONS_PER_READ;
        if has_more {
            revisions.pop();
        }
        let next_before_revision = if has_more {
            revisions.last().map(|revision| revision.revision_number)
        } else {
            None
        };
        Ok(ProjectNoteHistory {
            note,
            revisions,
            total_revisions,
            has_more,
            next_before_revision,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ScanKind;
    use crate::publication::ScanObservation;
    use std::path::{Path, PathBuf};

    struct BoardTestDirectory(PathBuf);
    impl BoardTestDirectory {
        fn new() -> Self {
            let directory =
                std::env::temp_dir().join(format!("fruitboard-board-{}", uuid::Uuid::now_v7()));
            std::fs::create_dir(&directory).unwrap();
            Self(directory)
        }
        fn path(&self) -> &Path {
            &self.0
        }
    }
    impl Drop for BoardTestDirectory {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn v1_key(path: &str) -> String {
        let segments = path
            .replace('\\', "/")
            .split('/')
            .map(|segment| {
                let encoded = segment
                    .bytes()
                    .map(|byte| {
                        if byte.is_ascii() {
                            char::from(byte).to_string()
                        } else {
                            format!("%{byte:02X}")
                        }
                    })
                    .collect::<String>();
                format!("i:{encoded}")
            })
            .collect::<Vec<_>>();
        format!("v1:{}", segments.join("/"))
    }

    fn stage_scan(database: &mut Database, root_id: &str, files: &[(&str, u64, i64)]) {
        stage_scan_with_session(database, root_id, files, "board-session", 1);
    }

    fn stage_scan_with_session(
        database: &mut Database,
        root_id: &str,
        files: &[(&str, u64, i64)],
        session_id: &str,
        base_ms: i64,
    ) {
        database.begin_scan_session(session_id, base_ms).unwrap();
        database
            .enqueue_scan(root_id, ScanKind::Manual, base_ms + 1)
            .unwrap();
        let lease = database
            .lease_next_scan(session_id, base_ms + 2, base_ms + 100)
            .unwrap()
            .unwrap();
        database
            .begin_scan_staging(
                &lease.run.id,
                &lease.run.session_id,
                &lease.run.lease_token,
                base_ms + 3,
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
                base_ms + 4,
                &observations,
            )
            .unwrap();
        database
            .publish_scan_run(
                &lease.run.id,
                &lease.run.session_id,
                &lease.run.lease_token,
                base_ms + 5,
            )
            .unwrap();
    }

    #[test]
    fn seeds_five_stable_stages_idempotently() {
        let directory = BoardTestDirectory::new();
        let database = Database::open(directory.path()).unwrap();
        let stages = database.list_workflow_stages().unwrap();
        assert_eq!(stages.len(), 5);
        assert_eq!(
            stages
                .iter()
                .map(|stage| stage.id.as_str())
                .collect::<Vec<_>>(),
            vec![
                "ws_idea",
                "ws_sketch",
                "ws_arrangement",
                "ws_mix",
                "ws_finished"
            ]
        );
        assert_eq!(
            stages
                .iter()
                .map(|stage| stage.name.as_str())
                .collect::<Vec<_>>(),
            vec!["Idea", "Sketch", "Arrangement", "Mix", "Finalized"]
        );
        assert_eq!(
            stages
                .iter()
                .map(|stage| stage.rank_key)
                .collect::<Vec<_>>(),
            vec![0, 1, 2, 3, 4]
        );
        assert_eq!(
            stages
                .iter()
                .map(|stage| stage.built_in_key.as_deref())
                .collect::<Vec<_>>(),
            vec![
                Some("idea"),
                Some("sketch"),
                Some("arrangement"),
                Some("mix"),
                Some("finished")
            ]
        );
        assert_eq!(
            stages
                .iter()
                .map(|stage| stage.is_terminal)
                .collect::<Vec<_>>(),
            vec![false, false, false, false, true]
        );
        assert!(stages.iter().all(|stage| !stage.is_archived_stage));
        // Re-running the seed inserts must not duplicate rows.
        database
            .connection
            .execute(
                "INSERT OR IGNORE INTO workflow_stage
                    (id, name, rank_key, built_in_key, is_terminal, is_archived_stage)
                 VALUES ('ws_idea', 'ideia', 0, 'idea', 0, 0)",
                [],
            )
            .unwrap();
        database
            .connection
            .execute(
                "INSERT OR IGNORE INTO workflow_stage
                    (id, name, rank_key, built_in_key, is_terminal, is_archived_stage)
                 VALUES ('ws_finished', 'finalizada', 4, 'finished', 1, 0)",
                [],
            )
            .unwrap();
        assert_eq!(database.list_workflow_stages().unwrap().len(), 5);
        assert_eq!(
            database
                .list_workflow_stages()
                .unwrap()
                .iter()
                .map(|stage| stage.name.as_str())
                .collect::<Vec<_>>(),
            vec!["Idea", "Sketch", "Arrangement", "Mix", "Finalized"],
            "re-running the legacy seed inserts must not revert English names"
        );
    }

    #[test]
    fn upgrades_v18_renaming_legacy_portuguese_seed_names() {
        use crate::migrations::MIGRATIONS;
        let directory = BoardTestDirectory::new();
        {
            let fixture =
                Database::open_with_migrations(directory.path(), &MIGRATIONS[..18]).unwrap();
            let stages = fixture.list_workflow_stages().unwrap();
            assert_eq!(
                stages
                    .iter()
                    .map(|stage| stage.name.as_str())
                    .collect::<Vec<_>>(),
                vec!["ideia", "esboço", "arranjo", "mix", "finalizada"],
                "the v18 fixture must still carry the legacy stored seed names"
            );
        }
        let database = Database::open(directory.path()).unwrap();
        assert_eq!(database.schema_version().unwrap(), MIGRATIONS.len());
        let stages = database.list_workflow_stages().unwrap();
        assert_eq!(
            stages
                .iter()
                .map(|stage| {
                    (
                        stage.id.as_str(),
                        stage.name.as_str(),
                        stage.rank_key,
                        stage.built_in_key.as_deref(),
                        stage.is_terminal,
                        stage.is_archived_stage,
                    )
                })
                .collect::<Vec<_>>(),
            vec![
                ("ws_idea", "Idea", 0, Some("idea"), false, false),
                ("ws_sketch", "Sketch", 1, Some("sketch"), false, false),
                (
                    "ws_arrangement",
                    "Arrangement",
                    2,
                    Some("arrangement"),
                    false,
                    false
                ),
                ("ws_mix", "Mix", 3, Some("mix"), false, false),
                ("ws_finished", "Finalized", 4, Some("finished"), true, false),
            ]
        );
    }

    #[test]
    fn upgrade_preserves_user_renamed_built_in_stages_and_custom_stages() {
        use crate::migrations::MIGRATIONS;
        let directory = BoardTestDirectory::new();
        let project_file_id = {
            let mut fixture =
                Database::open_with_migrations(directory.path(), &MIGRATIONS[..18]).unwrap();
            let root = fixture
                .add_scan_root("Projects", "C:\\Music\\Projects")
                .unwrap();
            stage_scan(&mut fixture, &root.id, &[("song.flp", 10, 10)]);
            let id: String = fixture
                .connection
                .query_row("SELECT id FROM project_file LIMIT 1", [], |row| row.get(0))
                .unwrap();
            fixture
                .set_project_stage(&id, "ws_mix", 10, ActivityActor::LocalUser)
                .unwrap();
            // Explicit user renames use custom labels that differ from both
            // the legacy seed names and the English defaults.
            fixture
                .connection
                .execute(
                    "UPDATE workflow_stage SET name = 'mixagem' WHERE id = 'ws_mix'",
                    [],
                )
                .unwrap();
            fixture
                .connection
                .execute(
                    "UPDATE workflow_stage SET name = 'My sketches' WHERE id = 'ws_sketch'",
                    [],
                )
                .unwrap();
            // A custom stage may even reuse a legacy name; it has no built-in
            // key, so it must never be touched by the seed rename.
            fixture
                .connection
                .execute(
                    "INSERT INTO workflow_stage
                        (id, name, rank_key, built_in_key, is_terminal, is_archived_stage)
                     VALUES ('ws_custom', 'ideia', 5, NULL, 0, 0)",
                    [],
                )
                .unwrap();
            id
        };
        let mut database = Database::open(directory.path()).unwrap();
        assert_eq!(database.schema_version().unwrap(), MIGRATIONS.len());
        let stages = database.list_workflow_stages().unwrap();
        let by_id = |id: &str| stages.iter().find(|stage| stage.id == id).unwrap();
        assert_eq!(by_id("ws_idea").name, "Idea");
        assert_eq!(by_id("ws_sketch").name, "My sketches");
        assert_eq!(by_id("ws_sketch").built_in_key.as_deref(), Some("sketch"));
        assert_eq!(by_id("ws_arrangement").name, "Arrangement");
        assert_eq!(by_id("ws_mix").name, "mixagem");
        assert_eq!(by_id("ws_mix").built_in_key.as_deref(), Some("mix"));
        assert_eq!(by_id("ws_finished").name, "Finalized");
        let custom = by_id("ws_custom");
        assert_eq!(custom.name, "ideia");
        assert_eq!(custom.built_in_key, None);
        assert_eq!(
            database.get_project_board_state(&project_file_id).unwrap(),
            ("ws_mix".to_owned(), None)
        );
        let custom_again = database.create_workflow_stage("extra").unwrap();
        assert_eq!(custom_again.built_in_key, None);
    }

    #[test]
    fn upgrades_v11_to_v12_preserving_rows_and_seeding_stages() {
        use crate::migrations::MIGRATIONS;
        let directory = BoardTestDirectory::new();
        {
            let mut fixture =
                Database::open_with_migrations(directory.path(), &MIGRATIONS[..11]).unwrap();
            fixture.set_startup_view(crate::StartupView::Board).unwrap();
            fixture
                .add_scan_root("Projects", "C:\\Music\\Projects")
                .unwrap();
        }
        let database = Database::open(directory.path()).unwrap();
        assert_eq!(database.schema_version().unwrap(), MIGRATIONS.len());
        assert_eq!(database.startup_view().unwrap(), crate::StartupView::Board);
        assert_eq!(database.list_scan_roots().unwrap().len(), 1);
        assert_eq!(database.list_workflow_stages().unwrap().len(), 5);
    }

    #[test]
    fn upgrades_v12_to_latest_with_quick_field_defaults() {
        use crate::migrations::MIGRATIONS;
        let directory = BoardTestDirectory::new();
        let project_file_id = {
            let mut fixture =
                Database::open_with_migrations(directory.path(), &MIGRATIONS[..12]).unwrap();
            let root = fixture
                .add_scan_root("Projects", "C:\\Music\\Projects")
                .unwrap();
            stage_scan(&mut fixture, &root.id, &[("song.flp", 10, 10)]);
            // The v12 schema has no quick-field columns, so the new
            // `read_board` reader cannot run until after the upgrade.
            // Read the single file id with plain SQL that is valid on v12.
            let id: String = fixture
                .connection
                .query_row("SELECT id FROM project_file LIMIT 1", [], |row| row.get(0))
                .unwrap();
            fixture
                .set_project_progress(&id, Some(40), 42, ActivityActor::LocalUser)
                .unwrap();
            id
        };
        let mut database = Database::open(directory.path()).unwrap();
        assert_eq!(database.schema_version().unwrap(), MIGRATIONS.len());
        let read = database.read_board().unwrap();
        assert_eq!(read.entries.len(), 1);
        assert_eq!(read.entries[0].project_file_id, project_file_id);
        // Progress survives; new quick fields take safe defaults.
        assert_eq!(read.entries[0].progress_percent, Some(40));
        assert_eq!(read.entries[0].rating, None);
        assert_eq!(read.entries[0].priority, "none");
        assert!(!read.entries[0].is_favorite);
        assert_eq!(read.entries[0].disposition, "normal");
        assert!(read.entries[0].tags.is_empty());
        // New writers work on the migrated row.
        database
            .set_project_fields(
                &project_file_id,
                &BoardFieldUpdate {
                    rating: Some(Some(5)),
                    priority: Some("high".to_owned()),
                    is_favorite: Some(true),
                    disposition: Some("normal".to_owned()),
                },
            )
            .unwrap();
        database
            .set_project_tags(&project_file_id, &["Demo".to_owned()])
            .unwrap();
        let again = database.get_board_entry(&project_file_id).unwrap();
        assert_eq!(again.rating, Some(5));
        assert_eq!(again.tags, vec!["Demo".to_owned()]);
    }

    #[test]
    fn board_defaults_to_idea_and_validates_stage_progress_and_keys() {
        let directory = BoardTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        stage_scan(&mut database, &root.id, &[("song.flp", 10, 10)]);

        let read = database.read_board().unwrap();
        assert_eq!(read.entries.len(), 1);
        let entries = &read.entries;
        assert_eq!(entries[0].stage_id, "ws_idea");
        assert_eq!(entries[0].progress_percent, None);
        assert_eq!(entries[0].rating, None);
        assert_eq!(entries[0].priority, "none");
        assert!(!entries[0].is_favorite);
        assert_eq!(entries[0].disposition, "normal");
        assert!(entries[0].tags.is_empty());
        assert_eq!(entries[0].presence, "present");
        assert_eq!(entries[0].file_name, "song.flp");
        assert_eq!(read.total_projects, 1);
        assert_eq!(
            read.columns,
            vec![BoardColumnCount {
                stage_id: "ws_idea".to_owned(),
                total_count: 1,
            }]
        );
        assert!(!read.truncated);
        let freshness = database.board_scan_freshness().unwrap();
        assert_eq!(freshness.last_successful_at_ms, Some(6));
        assert_eq!(freshness.last_successful_generation, Some(1));
        assert_eq!(freshness.scanned_roots, 1);
        assert_eq!(freshness.total_roots, 1);

        let project_file_id = entries[0].project_file_id.clone();
        database
            .set_project_stage(&project_file_id, "ws_mix", 10, ActivityActor::LocalUser)
            .unwrap();
        assert_eq!(
            database.get_project_board_state(&project_file_id).unwrap(),
            ("ws_mix".to_owned(), None)
        );
        // The stage move is history, alongside the scan discovery.
        assert_eq!(
            database
                .list_activity_events(&project_file_id, None, crate::MAX_ACTIVITY_PAGE_SIZE)
                .unwrap()
                .total_count,
            2
        );
        database
            .set_project_progress(&project_file_id, Some(40), 11, ActivityActor::LocalUser)
            .unwrap();
        assert_eq!(
            database.get_project_board_state(&project_file_id).unwrap(),
            ("ws_mix".to_owned(), Some(40))
        );
        // Advancing the stage preserves the manual progress.
        database
            .set_project_stage(
                &project_file_id,
                "ws_finished",
                12,
                ActivityActor::LocalUser,
            )
            .unwrap();
        assert_eq!(
            database.get_project_board_state(&project_file_id).unwrap(),
            ("ws_finished".to_owned(), Some(40))
        );

        // Progress bounds are rejected; invalid keys are not found.
        assert!(matches!(
            database.set_project_progress(
                &project_file_id,
                Some(101),
                13,
                ActivityActor::LocalUser
            ),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.set_project_progress(&project_file_id, Some(-1), 13, ActivityActor::LocalUser),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.set_project_stage(
                &project_file_id,
                "ws_unknown",
                13,
                ActivityActor::LocalUser
            ),
            Err(StorageError::NotFound)
        ));
        assert!(matches!(
            database.set_project_stage("missing-file", "ws_idea", 13, ActivityActor::LocalUser),
            Err(StorageError::NotFound)
        ));
        assert!(matches!(
            database.set_project_progress("missing-file", Some(10), 13, ActivityActor::LocalUser),
            Err(StorageError::NotFound)
        ));
        // The rejected writes left the committed state untouched.
        assert_eq!(
            database.get_project_board_state(&project_file_id).unwrap(),
            ("ws_finished".to_owned(), Some(40))
        );
    }

    #[test]
    fn board_search_matches_unicode_capitals_in_names_paths_and_stages() {
        let directory = BoardTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        stage_scan(
            &mut database,
            &root.id,
            &[
                ("PASTAS/M\u{00DA}SICA/A\u{00C7}\u{00C3}O.flp", 10, 1),
                ("outros/song.flp", 10, 2),
            ],
        );
        let accent_file = database
            .read_board()
            .unwrap()
            .entries
            .into_iter()
            .find(|entry| entry.file_name == "A\u{00C7}\u{00C3}O.flp")
            .unwrap();
        let custom_stage = database
            .create_workflow_stage("A\u{00C7}\u{00C3}O")
            .unwrap();
        database
            .set_project_stage(
                &accent_file.project_file_id,
                &custom_stage.id,
                100,
                ActivityActor::LocalUser,
            )
            .unwrap();

        for filters in [
            BoardFilters {
                search: "a\u{00E7}\u{00E3}o".into(),
                ..BoardFilters::default()
            },
            BoardFilters {
                query: "a\u{00E7}\u{00E3}o".into(),
                ..BoardFilters::default()
            },
            BoardFilters {
                query: "name:a\u{00E7}\u{00E3}o".into(),
                ..BoardFilters::default()
            },
            BoardFilters {
                query: "path:pastas".into(),
                ..BoardFilters::default()
            },
            BoardFilters {
                query: "path:a\u{00E7}\u{00E3}o".into(),
                ..BoardFilters::default()
            },
            BoardFilters {
                query: "path:m\u{00FA}sica".into(),
                ..BoardFilters::default()
            },
            BoardFilters {
                query: "stage:a\u{00E7}\u{00E3}o".into(),
                ..BoardFilters::default()
            },
        ] {
            let read = database.read_board_filtered(&filters).unwrap();
            assert_eq!(read.total_projects, 1, "{filters:?}");
            assert_eq!(read.entries[0].file_name, "A\u{00C7}\u{00C3}O.flp");
        }
        let name_only = BoardFilters {
            query: "name:pastas".into(),
            ..BoardFilters::default()
        };
        assert_eq!(
            database
                .read_board_filtered(&name_only)
                .unwrap()
                .total_projects,
            0
        );
    }

    #[test]
    fn board_read_is_bounded_per_column_and_reports_exact_totals() {
        let directory = BoardTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        let files = (0..=BOARD_CARDS_PER_COLUMN_LIMIT)
            .map(|index| (format!("song-{index:03}.flp"), 10_u64, index))
            .collect::<Vec<_>>();
        let observations = files
            .iter()
            .map(|(path, size, modified)| (path.as_str(), *size, *modified))
            .collect::<Vec<_>>();
        stage_scan(&mut database, &root.id, &observations);

        let read = database.read_board().unwrap();
        assert_eq!(
            read.entries.len(),
            usize::try_from(BOARD_CARDS_PER_COLUMN_LIMIT).unwrap()
        );
        assert_eq!(read.total_projects, BOARD_CARDS_PER_COLUMN_LIMIT + 1);
        assert!(read.truncated);
        assert_eq!(
            read.columns,
            vec![BoardColumnCount {
                stage_id: "ws_idea".to_owned(),
                total_count: BOARD_CARDS_PER_COLUMN_LIMIT + 1,
            }]
        );
        // The last path sorts beyond the bounded page but remains addressable
        // for a mutation reply.
        let project_file_id: String = database
            .connection
            .query_row(
                "SELECT project_file_id FROM file_location WHERE relative_path = 'song-100.flp'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(
            read.entries
                .iter()
                .all(|entry| entry.project_file_id != project_file_id)
        );
        let single = database.get_board_entry(&project_file_id).unwrap();
        assert_eq!(single.relative_path, "song-100.flp");
        assert_eq!(single.file_name, "song-100.flp");
        database
            .set_project_note(&project_file_id, "Late match", "## **Visible**", 0, 50)
            .unwrap();
        let note_only = BoardFilters {
            note_search: "late visible".into(),
            ..BoardFilters::default()
        };
        let matched = database.read_board_filtered(&note_only).unwrap();
        assert_eq!(matched.total_projects, 1);
        assert_eq!(matched.entries[0].project_file_id, project_file_id);
        database
            .set_project_tags(&project_file_id, &["Demo".into(), "Live".into()])
            .unwrap();
        let filters = BoardFilters {
            tags: vec!["demo".into(), "missing".into()],
            tag_mode: "or".into(),
            ..BoardFilters::default()
        };
        let matched = database.read_board_filtered(&filters).unwrap();
        assert_eq!(matched.total_projects, 1);
        assert_eq!(matched.entries[0].project_file_id, project_file_id);
        assert!(!matched.truncated);
        database
            .set_project_fields(
                &project_file_id,
                &BoardFieldUpdate {
                    rating: Some(Some(4)),
                    priority: Some("high".into()),
                    is_favorite: Some(true),
                    disposition: Some("normal".into()),
                },
            )
            .unwrap();
        let combined = BoardFilters {
            search: "song-100".into(),
            query: "name:song-100 stage:idea tag:live".into(),
            presence: Some("present".into()),
            stage_id: Some("ws_idea".into()),
            favorites_only: true,
            tags: vec!["demo".into()],
            rating: Some(4),
            priority: Some("high".into()),
            disposition: Some("normal".into()),
            ..note_only
        };
        assert_eq!(
            database
                .read_board_filtered(&combined)
                .unwrap()
                .total_projects,
            1
        );
        for nonmatching in [
            BoardFilters {
                search: "song-000".into(),
                ..combined.clone()
            },
            BoardFilters {
                query: "name:song-000".into(),
                ..combined.clone()
            },
            BoardFilters {
                presence: Some("missing".into()),
                ..combined.clone()
            },
            BoardFilters {
                stage_id: Some("ws_mix".into()),
                ..combined.clone()
            },
            BoardFilters {
                tags: vec!["absent".into()],
                ..combined.clone()
            },
            BoardFilters {
                rating: Some(5),
                ..combined.clone()
            },
            BoardFilters {
                priority: Some("none".into()),
                ..combined.clone()
            },
            BoardFilters {
                disposition: Some("deprecated".into()),
                ..combined.clone()
            },
            BoardFilters {
                albums: vec!["album".into()],
                ..combined.clone()
            },
            BoardFilters {
                genres: vec!["genre".into()],
                ..combined
            },
        ] {
            assert_eq!(
                database
                    .read_board_filtered(&nonmatching)
                    .unwrap()
                    .total_projects,
                0
            );
        }
        let all_tags = BoardFilters {
            tag_mode: "and".into(),
            ..filters
        };
        assert_eq!(
            database
                .read_board_filtered(&all_tags)
                .unwrap()
                .total_projects,
            0
        );
        let query = BoardFilters {
            query: "tag:demo name:song-100 rating:5".into(),
            ..BoardFilters::default()
        };
        assert_eq!(
            database.read_board_filtered(&query).unwrap().total_projects,
            0
        );
        assert!(parse_board_query("name:\"unterminated").is_none());
        assert!(parse_board_query("unknown:value").is_none());
    }

    #[test]
    fn board_genre_filter_matches_beyond_the_per_lane_card_limit() {
        let directory = BoardTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        let files = (0..=BOARD_CARDS_PER_COLUMN_LIMIT)
            .map(|index| (format!("song-{index:03}.flp"), 10_u64, index))
            .collect::<Vec<_>>();
        let observations = files
            .iter()
            .map(|(path, size, modified)| (path.as_str(), *size, *modified))
            .collect::<Vec<_>>();
        stage_scan(&mut database, &root.id, &observations);

        let project_file_id: String = database
            .connection
            .query_row(
                "SELECT project_file_id FROM file_location WHERE relative_path = 'song-100.flp'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let project_id: String = database
            .connection
            .query_row(
                "SELECT project_id FROM project_file WHERE id = ?1",
                [&project_file_id],
                |row| row.get(0),
            )
            .unwrap();
        database
            .set_manual_genres(&project_id, &["House".to_owned()], 10)
            .unwrap();

        // Unfiltered, song-100 sorts past the bounded per-lane page.
        let unfiltered = database.read_board().unwrap();
        assert_eq!(unfiltered.total_projects, BOARD_CARDS_PER_COLUMN_LIMIT + 1);
        assert!(unfiltered.truncated);
        assert!(
            unfiltered
                .entries
                .iter()
                .all(|entry| entry.project_file_id != project_file_id)
        );

        // The Genre filter resolves before the lane limit, so the match
        // beyond card 100 is returned with exact filtered totals.
        let matched = database
            .read_board_filtered(&BoardFilters {
                genres: vec!["house".to_owned()],
                genre_mode: "and".to_owned(),
                ..BoardFilters::default()
            })
            .unwrap();
        assert_eq!(matched.total_projects, 1);
        assert_eq!(matched.entries.len(), 1);
        assert_eq!(matched.entries[0].project_file_id, project_file_id);
        assert!(!matched.truncated);
        assert_eq!(
            matched.columns,
            vec![BoardColumnCount {
                stage_id: "ws_idea".to_owned(),
                total_count: 1,
            }]
        );
    }

    #[test]
    fn board_freshness_reports_no_scan_and_latest_root_generation() {
        let directory = BoardTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let empty = database.board_scan_freshness().unwrap();
        assert_eq!(empty.last_successful_at_ms, None);
        assert_eq!(empty.last_successful_generation, None);
        assert_eq!(empty.scanned_roots, 0);
        assert_eq!(empty.total_roots, 0);

        let first = database.add_scan_root("First", "C:\\Music\\First").unwrap();
        let second = database
            .add_scan_root("Second", "C:\\Music\\Second")
            .unwrap();
        stage_scan(&mut database, &first.id, &[("first.flp", 10, 1)]);
        database
            .connection
            .execute(
                "UPDATE scan_root SET last_successful_at_ms = 99,
                        last_successful_generation = 4
                 WHERE id = ?1",
                [&second.id],
            )
            .unwrap();
        let freshness = database.board_scan_freshness().unwrap();
        assert_eq!(freshness.last_successful_at_ms, Some(99));
        assert_eq!(freshness.last_successful_generation, Some(4));
        assert_eq!(freshness.scanned_roots, 2);
        assert_eq!(freshness.total_roots, 2);
    }

    #[test]
    fn board_single_card_lookup_returns_moved_card() {
        let directory = BoardTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        stage_scan(
            &mut database,
            &root.id,
            &[("a.flp", 10, 10), ("b.flp", 11, 11)],
        );

        let entries = database.read_board().unwrap().entries;
        assert_eq!(entries.len(), 2);
        let target = entries
            .iter()
            .find(|entry| entry.relative_path == "b.flp")
            .expect("seeded b.flp");
        let single = database.get_board_entry(&target.project_file_id).unwrap();
        assert_eq!(single.project_file_id, target.project_file_id);
        assert_eq!(single.relative_path, "b.flp");
        assert_eq!(single.file_name, "b.flp");
        assert_eq!(single.stage_id, "ws_idea");

        database
            .set_project_stage(
                &target.project_file_id,
                "ws_mix",
                10,
                ActivityActor::LocalUser,
            )
            .unwrap();
        let moved = database.get_board_entry(&target.project_file_id).unwrap();
        assert_eq!(moved.stage_id, "ws_mix");
        assert_eq!(moved.project_file_id, target.project_file_id);

        assert!(matches!(
            database.get_board_entry("missing-file"),
            Err(StorageError::NotFound)
        ));
        assert!(matches!(
            database.get_board_entry(""),
            Err(StorageError::NotFound)
        ));
        assert!(matches!(
            database.get_board_entry("a\0b"),
            Err(StorageError::NotFound)
        ));
    }

    #[test]
    fn project_locations_list_every_location_of_one_file_in_card_order() {
        let directory = BoardTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        stage_scan(&mut database, &root.id, &[("b.flp", 10, 10)]);
        let project_file_id = database.read_board().unwrap().entries[0]
            .project_file_id
            .clone();
        // A second committed location (alternate device path) for the same
        // discovered file shares the project_file row.
        database
            .connection
            .execute(
                "INSERT INTO file_location(id, project_file_id, scan_root_id,
                        normalized_path, locator_key, relative_path, byte_size,
                        modified_at_ms, modified_at_ns, presence,
                        created_at_ms, updated_at_ms)
                 VALUES ('alias-location', ?1, ?2, 'v1:i:a.flp', 'v1:i:a.flp',
                        'a.flp', 10, 11, 11000000, 'missing', 1, 1)",
                [&project_file_id, &root.id],
            )
            .unwrap();

        let entries = database
            .list_project_board_entries(&project_file_id)
            .unwrap();
        assert_eq!(entries.len(), 2);
        // Same stable order as the single-card lookup: relative path, then id.
        assert_eq!(entries[0].relative_path, "a.flp");
        assert_eq!(entries[0].presence, "missing");
        assert_eq!(entries[1].relative_path, "b.flp");
        assert_eq!(
            database
                .get_board_entry(&project_file_id)
                .unwrap()
                .location_id,
            entries[0].location_id
        );
        assert!(
            database
                .list_project_board_entries("missing-file")
                .unwrap()
                .is_empty()
        );
        assert!(matches!(
            database.list_project_board_entries(""),
            Err(StorageError::NotFound)
        ));
        assert!(matches!(
            database.list_project_board_entries("a\0b"),
            Err(StorageError::NotFound)
        ));
    }

    #[test]
    fn board_quick_fields_validate_and_tags_replace_atomically() {
        let directory = BoardTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        stage_scan(&mut database, &root.id, &[("song.flp", 10, 10)]);
        let project_file_id = database.read_board().unwrap().entries[0]
            .project_file_id
            .clone();

        database
            .set_project_fields(
                &project_file_id,
                &BoardFieldUpdate {
                    rating: Some(Some(4)),
                    priority: Some("high".to_owned()),
                    is_favorite: Some(true),
                    disposition: Some("abandoned".to_owned()),
                },
            )
            .unwrap();
        let fields = database.get_project_board_fields(&project_file_id).unwrap();
        assert_eq!(fields.rating, Some(4));
        assert_eq!(fields.priority, "high");
        assert!(fields.is_favorite);
        assert_eq!(fields.disposition, "abandoned");
        assert!(fields.tags.is_empty());

        // Clearing the rating keeps the other quick fields.
        database.set_project_rating(&project_file_id, None).unwrap();
        let cleared = database.get_project_board_fields(&project_file_id).unwrap();
        assert_eq!(cleared.rating, None);

        // Tags normalize identity but keep first-seen display spelling.
        database
            .set_project_tags(&project_file_id, &["Demo".to_owned(), " demo ".to_owned()])
            .unwrap();
        // Duplicate normalized names collapse to one stored tag.
        let single = database.get_board_entry(&project_file_id).unwrap();
        assert_eq!(single.tags, vec!["Demo".to_owned()]);
        database
            .set_project_tags(&project_file_id, &["Live".to_owned()])
            .unwrap();
        assert_eq!(
            database.get_board_entry(&project_file_id).unwrap().tags,
            vec!["Live".to_owned()]
        );
        // Orphaned tags are removed; an empty list clears all tags.
        let count: i64 = database
            .connection
            .query_row("SELECT count(*) FROM tag", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 1);
        database.set_project_tags(&project_file_id, &[]).unwrap();
        assert!(
            database
                .get_board_entry(&project_file_id)
                .unwrap()
                .tags
                .is_empty()
        );

        // Bounds are rejected without touching committed state.
        assert!(matches!(
            database.set_project_rating(&project_file_id, Some(0)),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.set_project_rating(&project_file_id, Some(6)),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.set_project_priority(&project_file_id, "urgent"),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.set_project_disposition(&project_file_id, "done"),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.set_project_tags(&project_file_id, &["".to_owned()]),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.set_project_fields(&project_file_id, &BoardFieldUpdate::default()),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.set_project_fields(
                "missing-file",
                &BoardFieldUpdate {
                    is_favorite: Some(true),
                    ..BoardFieldUpdate::default()
                }
            ),
            Err(StorageError::NotFound)
        ));
        assert!(matches!(
            database.set_project_tags("missing-file", &["Demo".to_owned()]),
            Err(StorageError::NotFound)
        ));
        let fields = database.get_project_board_fields(&project_file_id).unwrap();
        assert_eq!(fields.priority, "high");
        assert!(fields.is_favorite);
        assert_eq!(fields.disposition, "abandoned");
    }

    #[test]
    fn board_stage_reference_is_restrict_and_file_cascade_cleans_state() {
        let directory = BoardTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        stage_scan(&mut database, &root.id, &[("song.flp", 10, 10)]);
        let project_file_id = database.read_board().unwrap().entries[0]
            .project_file_id
            .clone();
        database
            .set_project_stage(&project_file_id, "ws_mix", 10, ActivityActor::LocalUser)
            .unwrap();
        // A referenced stage cannot be deleted without a replacement.
        assert!(
            database
                .connection
                .execute("DELETE FROM workflow_stage WHERE id = 'ws_mix'", [])
                .is_err()
        );
        // Removing the file cascades its manual cell (locations reference the
        // file, so they are removed first, mirroring the committed teardown).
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
            database.get_project_board_state(&project_file_id),
            Err(StorageError::NotFound)
        ));
    }

    #[test]
    fn upgrades_v12_to_v13_preserving_rows_references_and_seeded_stages() {
        use crate::migrations::MIGRATIONS;
        let directory = BoardTestDirectory::new();
        let project_file_id;
        {
            let mut fixture =
                Database::open_with_migrations(directory.path(), &MIGRATIONS[..12]).unwrap();
            let root = fixture
                .add_scan_root("Projects", "C:\\Music\\Projects")
                .unwrap();
            stage_scan(&mut fixture, &root.id, &[("song.flp", 10, 10)]);
            // The v12 schema has no quick-field columns, so the current
            // `read_board` reader cannot run until after the upgrade.
            // Read the single file id with plain SQL that is valid on v12.
            project_file_id = fixture
                .connection
                .query_row("SELECT id FROM project_file LIMIT 1", [], |row| {
                    row.get::<_, String>(0)
                })
                .unwrap();
            fixture
                .set_project_stage(&project_file_id, "ws_mix", 10, ActivityActor::LocalUser)
                .unwrap();
            fixture
                .set_project_progress(&project_file_id, Some(40), 11, ActivityActor::LocalUser)
                .unwrap();
            // A name changed before the upgrade must survive it untouched.
            fixture
                .connection
                .execute(
                    "UPDATE workflow_stage SET name = 'mixagem' WHERE id = 'ws_mix'",
                    [],
                )
                .unwrap();
        }
        let mut database = Database::open(directory.path()).unwrap();
        assert_eq!(database.schema_version().unwrap(), MIGRATIONS.len());
        let stages = database.list_workflow_stages().unwrap();
        assert_eq!(stages.len(), 5);
        let mix = stages.iter().find(|stage| stage.id == "ws_mix").unwrap();
        assert_eq!(mix.name, "mixagem");
        assert_eq!(mix.built_in_key.as_deref(), Some("mix"));
        assert_eq!(mix.rank_key, 3);
        // The manual cell still resolves to the same stage and progress.
        assert_eq!(
            database.get_project_board_state(&project_file_id).unwrap(),
            ("ws_mix".to_owned(), Some(40))
        );
        // The rebuilt table accepts custom stages with a NULL built-in key.
        let custom = database.create_workflow_stage("revisão").unwrap();
        assert_eq!(custom.built_in_key, None);
    }

    #[test]
    fn custom_stage_add_rename_and_reorder_preserve_identity_and_unique_ranks() {
        let directory = BoardTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();

        let custom = database.create_workflow_stage("  revisão  ").unwrap();
        assert!(custom.id.starts_with("ws_"));
        assert_eq!(custom.name, "revisão");
        assert_eq!(custom.built_in_key, None);
        assert!(!custom.is_terminal);
        assert!(!custom.is_archived_stage);
        assert_eq!(custom.rank_key, 5);
        assert_eq!(database.list_workflow_stages().unwrap().len(), 6);

        // Renaming a seeded stage never perturbs its built-in key or rank.
        let renamed_mix = database.rename_workflow_stage("ws_mix", "mixagem").unwrap();
        assert_eq!(renamed_mix.name, "mixagem");
        assert_eq!(renamed_mix.built_in_key.as_deref(), Some("mix"));
        assert_eq!(renamed_mix.rank_key, 3);

        let renamed = database
            .rename_workflow_stage(&custom.id, "revisão final")
            .unwrap();
        assert_eq!(renamed.built_in_key, None);
        assert_eq!(renamed.rank_key, 5);

        for invalid in ["", "   ", &"x".repeat(MAX_BOARD_STAGE_NAME_CHARS + 1)] {
            assert!(matches!(
                database.create_workflow_stage(invalid),
                Err(StorageError::InvalidSchema)
            ));
            assert!(matches!(
                database.rename_workflow_stage(&custom.id, invalid),
                Err(StorageError::InvalidSchema)
            ));
        }
        assert!(matches!(
            database.rename_workflow_stage("ws_unknown", "nome"),
            Err(StorageError::NotFound)
        ));

        // Reorder the custom stage first, then the seeded order reversed.
        let ordered = vec![
            custom.id.clone(),
            "ws_finished".to_owned(),
            "ws_mix".to_owned(),
            "ws_arrangement".to_owned(),
            "ws_sketch".to_owned(),
            "ws_idea".to_owned(),
        ];
        let reordered = database.reorder_workflow_stages(&ordered).unwrap();
        assert_eq!(
            reordered
                .iter()
                .map(|stage| stage.id.as_str())
                .collect::<Vec<_>>(),
            ordered.iter().map(String::as_str).collect::<Vec<_>>()
        );
        assert_eq!(
            reordered
                .iter()
                .map(|stage| stage.rank_key)
                .collect::<Vec<_>>(),
            vec![0, 1, 2, 3, 4, 5]
        );

        // Duplicate, incomplete, and unknown permutations are rejected and
        // leave the committed order untouched.
        let mut duplicated = ordered.clone();
        duplicated[1] = duplicated[0].clone();
        assert!(matches!(
            database.reorder_workflow_stages(&duplicated),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.reorder_workflow_stages(&ordered[..5]),
            Err(StorageError::Conflict)
        ));
        let mut unknown = ordered.clone();
        unknown[0] = "ws_unknown".to_owned();
        assert!(matches!(
            database.reorder_workflow_stages(&unknown),
            Err(StorageError::NotFound)
        ));
        assert_eq!(
            database
                .list_workflow_stages()
                .unwrap()
                .iter()
                .map(|stage| stage.id.as_str())
                .collect::<Vec<_>>(),
            ordered.iter().map(String::as_str).collect::<Vec<_>>()
        );
    }

    #[test]
    fn delete_stage_without_replacement_is_rejected_and_with_replacement_moves_rows() {
        let directory = BoardTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        stage_scan(&mut database, &root.id, &[("song.flp", 10, 10)]);
        let project_file_id = database.read_board().unwrap().entries[0]
            .project_file_id
            .clone();
        database
            .set_project_stage(&project_file_id, "ws_mix", 20, ActivityActor::LocalUser)
            .unwrap();
        database
            .set_project_progress(&project_file_id, Some(40), 21, ActivityActor::LocalUser)
            .unwrap();

        // Referenced stage, no replacement: rejected, nothing moves.
        assert!(matches!(
            database.delete_workflow_stage("ws_mix", None, 22, ActivityActor::LocalUser),
            Err(StorageError::StageInUse)
        ));
        // The stage cannot be replaced by itself or by an unknown stage.
        assert!(matches!(
            database.delete_workflow_stage("ws_mix", Some("ws_mix"), 22, ActivityActor::LocalUser),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.delete_workflow_stage(
                "ws_mix",
                Some("ws_unknown"),
                22,
                ActivityActor::LocalUser
            ),
            Err(StorageError::NotFound)
        ));
        assert!(matches!(
            database.delete_workflow_stage("ws_unknown", None, 22, ActivityActor::LocalUser),
            Err(StorageError::NotFound)
        ));
        assert_eq!(
            database.get_project_board_state(&project_file_id).unwrap(),
            ("ws_mix".to_owned(), Some(40))
        );

        // With a replacement, rows move and the stage disappears together.
        // The bulk move is timeline history, like a single-card move.
        database
            .delete_workflow_stage("ws_mix", Some("ws_sketch"), 30, ActivityActor::LocalUser)
            .unwrap();
        assert_eq!(
            database.get_project_board_state(&project_file_id).unwrap(),
            ("ws_sketch".to_owned(), Some(40))
        );
        let moved = database
            .list_activity_events(&project_file_id, None, crate::MAX_ACTIVITY_PAGE_SIZE)
            .unwrap();
        assert!(moved.events.iter().any(|event| {
            event.event_type == ActivityEventType::StageChanged
                && event.payload_json == "{\"v\":1,\"from\":\"ws_mix\",\"to\":\"ws_sketch\"}"
        }));
        assert_eq!(
            database.get_project_board_state(&project_file_id).unwrap(),
            ("ws_sketch".to_owned(), Some(40))
        );
        assert!(
            database
                .list_workflow_stages()
                .unwrap()
                .iter()
                .all(|stage| stage.id != "ws_mix")
        );

        // An unreferenced stage needs no replacement.
        database
            .delete_workflow_stage("ws_arrangement", None, 31, ActivityActor::LocalUser)
            .unwrap();
        assert!(
            database
                .list_workflow_stages()
                .unwrap()
                .iter()
                .all(|stage| stage.id != "ws_arrangement")
        );
    }

    #[test]
    fn built_in_finalized_cannot_be_deleted_even_after_rename_or_with_a_replacement() {
        let directory = BoardTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        assert!(matches!(
            database.delete_workflow_stage("ws_finished", None, 10, ActivityActor::LocalUser),
            Err(StorageError::Conflict)
        ));

        let renamed = database
            .rename_workflow_stage("ws_finished", "Ready")
            .unwrap();
        assert_eq!(renamed.name, "Ready");
        assert_eq!(renamed.built_in_key.as_deref(), Some("finished"));
        assert!(renamed.is_terminal);

        // A custom stage with the old display name remains deletable.
        let custom = database.create_workflow_stage("Finalized").unwrap();
        database
            .delete_workflow_stage(&custom.id, None, 11, ActivityActor::LocalUser)
            .unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        stage_scan(&mut database, &root.id, &[("song.flp", 10, 10)]);
        let project_id = database.read_board().unwrap().entries[0]
            .project_file_id
            .clone();
        database
            .set_project_stage(&project_id, &renamed.id, 20, ActivityActor::LocalUser)
            .unwrap();
        let stages = database.list_workflow_stages().unwrap();
        let history = database
            .list_activity_events(&project_id, None, crate::MAX_ACTIVITY_PAGE_SIZE)
            .unwrap();
        for replacement in [None, Some("ws_mix")] {
            assert!(matches!(
                database.delete_workflow_stage(
                    &renamed.id,
                    replacement,
                    30,
                    ActivityActor::LocalUser
                ),
                Err(StorageError::Conflict)
            ));
        }
        assert_eq!(database.list_workflow_stages().unwrap(), stages);
        assert_eq!(
            database.get_project_board_state(&project_id).unwrap().0,
            renamed.id
        );
        assert_eq!(
            database
                .list_activity_events(&project_id, None, crate::MAX_ACTIVITY_PAGE_SIZE)
                .unwrap(),
            history
        );
    }

    #[test]
    fn delete_rejects_removing_the_last_stage_and_default_falls_back_without_idea() {
        let directory = BoardTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        // Simulate a legacy board that lost Finalized before its deletion was guarded.
        database
            .connection
            .execute("DELETE FROM workflow_stage WHERE id = 'ws_finished'", [])
            .unwrap();
        for stage_id in ["ws_sketch", "ws_arrangement", "ws_mix"] {
            database
                .delete_workflow_stage(stage_id, None, 40, ActivityActor::LocalUser)
                .unwrap();
        }
        assert!(matches!(
            database.delete_workflow_stage("ws_idea", None, 40, ActivityActor::LocalUser),
            Err(StorageError::Conflict)
        ));
        assert_eq!(database.list_workflow_stages().unwrap().len(), 1);

        let directory = BoardTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        stage_scan(&mut database, &root.id, &[("song.flp", 10, 10)]);
        let project_file_id = database.read_board().unwrap().entries[0]
            .project_file_id
            .clone();
        database
            .delete_workflow_stage("ws_idea", Some("ws_sketch"), 41, ActivityActor::LocalUser)
            .unwrap();
        // Untracked files now default to the first remaining stage instead
        // of the deleted idea lane.
        assert_eq!(
            database.read_board().unwrap().entries[0].stage_id,
            "ws_sketch"
        );
        database
            .set_project_progress(&project_file_id, Some(10), 42, ActivityActor::LocalUser)
            .unwrap();
        assert_eq!(
            database.get_project_board_state(&project_file_id).unwrap(),
            ("ws_sketch".to_owned(), Some(10))
        );
    }

    #[test]
    fn quick_fields_use_first_fallback_stage_after_idea_is_deleted() {
        let directory = BoardTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        stage_scan(&mut database, &root.id, &[("song.flp", 10, 10)]);
        let project_file_id = database.read_board().unwrap().entries[0]
            .project_file_id
            .clone();
        database
            .delete_workflow_stage("ws_idea", Some("ws_sketch"), 50, ActivityActor::LocalUser)
            .unwrap();

        database
            .set_project_rating(&project_file_id, Some(4))
            .unwrap();
        let entry = database.get_board_entry(&project_file_id).unwrap();
        assert_eq!(entry.stage_id, "ws_sketch");
        assert_eq!(entry.rating, Some(4));
    }

    #[test]
    fn stage_changes_default_to_first_fallback_stage_after_idea_is_deleted() {
        let directory = BoardTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        stage_scan(
            &mut database,
            &root.id,
            &[("a.flp", 10, 10), ("b.flp", 11, 11)],
        );
        let entries = database.read_board().unwrap().entries;
        let a = entries
            .iter()
            .find(|entry| entry.file_name == "a.flp")
            .unwrap()
            .project_file_id
            .clone();
        let b = entries
            .iter()
            .find(|entry| entry.file_name == "b.flp")
            .unwrap()
            .project_file_id
            .clone();
        database
            .delete_workflow_stage("ws_idea", Some("ws_sketch"), 50, ActivityActor::LocalUser)
            .unwrap();

        // The visible fallback stage is now ws_sketch, so setting a.flp to it
        // repeats the current stage and must not emit a synthetic transition.
        database
            .set_project_stage(&a, "ws_sketch", 60, ActivityActor::LocalUser)
            .unwrap();
        let a_events = database
            .list_activity_events(&a, None, crate::MAX_ACTIVITY_PAGE_SIZE)
            .unwrap();
        assert_eq!(a_events.total_count, 1);
        assert_eq!(a_events.events[0].event_type, ActivityEventType::Discovered);

        // A real move records the visible fallback as the previous stage.
        database
            .set_project_stage(&b, "ws_mix", 61, ActivityActor::LocalUser)
            .unwrap();
        let b_events = database
            .list_activity_events(&b, None, crate::MAX_ACTIVITY_PAGE_SIZE)
            .unwrap();
        assert_eq!(b_events.total_count, 2);
        assert_eq!(
            b_events.events[0].event_type,
            ActivityEventType::StageChanged
        );
        assert_eq!(
            b_events.events[0].payload_json,
            "{\"v\":1,\"from\":\"ws_sketch\",\"to\":\"ws_mix\"}"
        );
    }

    #[test]
    fn project_archive_rejects_negative_timestamps_without_writing() {
        let directory = BoardTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        stage_scan(&mut database, &root.id, &[("song.flp", 10, 10)]);
        let project_file_id = database.read_board().unwrap().entries[0]
            .project_file_id
            .clone();

        assert!(matches!(
            database.set_project_archived(&project_file_id, true, -1),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.set_project_archived(&project_file_id, false, -1),
            Err(StorageError::Conflict)
        ));
        assert_eq!(database.read_board().unwrap().entries.len(), 1);
        assert!(matches!(
            database.get_project_board_state(&project_file_id),
            Err(StorageError::NotFound)
        ));
    }

    #[test]
    fn create_rejects_beyond_the_max_stage_count() {
        let directory = BoardTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        for index in 0..(MAX_BOARD_STAGES - 5) {
            database
                .connection
                .execute(
                    "INSERT INTO workflow_stage
                         (id, name, rank_key, built_in_key, is_terminal, is_archived_stage)
                     VALUES (?1, 'fill', ?2, NULL, 0, 0)",
                    rusqlite::params![format!("ws_fill_{index}"), 1000 + index as i64],
                )
                .unwrap();
        }
        assert_eq!(
            database.list_workflow_stages().unwrap().len(),
            MAX_BOARD_STAGES
        );
        assert!(matches!(
            database.create_workflow_stage("overflow"),
            Err(StorageError::Conflict)
        ));
    }
    fn seeded_project_file(database: &mut Database) -> (String, String) {
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        stage_scan(database, &root.id, &[("song.flp", 10, 10)]);
        let project_file_id = database.read_board().unwrap().entries[0]
            .project_file_id
            .clone();
        (root.id, project_file_id)
    }

    fn revision_rows(
        database: &Database,
        project_file_id: &str,
    ) -> Vec<(i64, String, String, i64, i64)> {
        let mut statement = database
            .connection
            .prepare(
                "SELECT revision_number, title, body, document_version, created_at_ms
                 FROM project_note_revision
                 WHERE project_file_id = ?1
                 ORDER BY revision_number ASC",
            )
            .unwrap();
        statement
            .query_map([project_file_id], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, i64>(4)?,
                ))
            })
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap()
    }

    #[test]
    fn project_note_roundtrips_survives_restart_and_rescan_then_clears() {
        let directory = BoardTestDirectory::new();
        let (root_id, project_file_id) = {
            let mut database = Database::open(directory.path()).unwrap();
            let (root_id, project_file_id) = seeded_project_file(&mut database);
            // A known file without a note reads as the empty note and has no
            // revision yet: it was never saved, distinct from a clear.
            assert_eq!(
                database.get_project_note(&project_file_id).unwrap(),
                ProjectNote::empty(&project_file_id)
            );
            let saved = database
                .set_project_note(
                    &project_file_id,
                    "  Bassline ideas  ",
                    "Second bar needs a shorter tail.",
                    0,
                    1_700_000_000_000,
                )
                .unwrap();
            assert_eq!(saved.title, "Bassline ideas");
            assert_eq!(saved.body, "Second bar needs a shorter tail.");
            assert_eq!(saved.updated_at_ms, Some(1_700_000_000_000));
            assert_eq!(saved.revision_number, 1);
            assert_eq!(saved.document_version, PROJECT_NOTE_DOCUMENT_VERSION);
            // The derived plain text is heading, blank line, body.
            let plain_text: String = database
                .connection
                .query_row(
                    "SELECT plain_text FROM project_note WHERE project_file_id = ?1",
                    [&project_file_id],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(
                plain_text,
                "Bassline ideas\n\nSecond bar needs a shorter tail."
            );
            let version: i64 = database
                .connection
                .query_row(
                    "SELECT document_version FROM project_note WHERE project_file_id = ?1",
                    [&project_file_id],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(version, PROJECT_NOTE_DOCUMENT_VERSION);
            let history = database
                .get_project_note_history(&project_file_id, None)
                .unwrap();
            assert_eq!(history.note, saved);
            assert_eq!(history.total_revisions, 1);
            assert!(!history.has_more);
            assert_eq!(history.revisions.len(), 1);
            assert_eq!(history.revisions[0].revision_number, 1);
            assert_eq!(history.revisions[0].title, "Bassline ideas");
            assert_eq!(
                history.revisions[0].body,
                "Second bar needs a shorter tail."
            );
            assert_eq!(
                history.revisions[0].document_version,
                PROJECT_NOTE_DOCUMENT_VERSION
            );
            (root_id, project_file_id)
        };

        // Restart: reopening the same directory keeps the note and history,
        // and a rescan publishing the same file does not touch them.
        let mut database = Database::open(directory.path()).unwrap();
        assert_eq!(
            database.get_project_note(&project_file_id).unwrap().title,
            "Bassline ideas"
        );
        stage_scan_with_session(
            &mut database,
            &root_id,
            &[("song.flp", 10, 10)],
            "board-session-2",
            100,
        );
        let after_rescan = database.get_project_note(&project_file_id).unwrap();
        assert_eq!(after_rescan.title, "Bassline ideas");
        assert_eq!(after_rescan.body, "Second bar needs a shorter tail.");
        assert_eq!(
            database
                .get_project_note_history(&project_file_id, None)
                .unwrap()
                .total_revisions,
            1
        );

        // Overwriting replaces the stamp and appends revision 2.
        let overwritten = database
            .set_project_note(&project_file_id, "Refined", "", 1, 1_700_000_005_000)
            .unwrap();
        assert_eq!(overwritten.updated_at_ms, Some(1_700_000_005_000));
        assert_eq!(overwritten.revision_number, 2);

        // Saving blank after a populated note appends a cleared snapshot,
        // removes the current row/search projection, and keeps history.
        let cleared = database
            .set_project_note(&project_file_id, "  ", " \n ", 2, 1_700_000_010_000)
            .unwrap();
        assert_eq!(cleared.title, "");
        assert_eq!(cleared.body, "");
        assert_eq!(cleared.updated_at_ms, Some(1_700_000_010_000));
        assert_eq!(cleared.revision_number, 3);
        assert_eq!(cleared.document_version, PROJECT_NOTE_DOCUMENT_VERSION);
        assert_eq!(
            database.get_project_note(&project_file_id).unwrap(),
            cleared
        );
        let rows: i64 = database
            .connection
            .query_row("SELECT count(*) FROM project_note", [], |row| row.get(0))
            .unwrap();
        assert_eq!(rows, 0);
        let history = database
            .get_project_note_history(&project_file_id, None)
            .unwrap();
        assert_eq!(history.note, cleared);
        assert_eq!(history.total_revisions, 3);
        assert_eq!(
            history
                .revisions
                .iter()
                .map(|revision| revision.revision_number)
                .collect::<Vec<_>>(),
            vec![3, 2, 1]
        );
        assert_eq!(history.revisions[0].title, "");
        assert_eq!(history.revisions[0].body, "");
        assert_eq!(history.revisions[1].title, "Refined");
        assert_eq!(history.revisions[2].title, "Bassline ideas");
        assert!(
            history
                .revisions
                .iter()
                .all(|revision| revision.document_version == PROJECT_NOTE_DOCUMENT_VERSION)
        );

        // Saving blank again on the already-cleared note is a no-op: no new
        // revision and the clear timestamp stays.
        let same_clear = database
            .set_project_note(&project_file_id, "", "   ", 3, 1_700_000_015_000)
            .unwrap();
        assert_eq!(same_clear, cleared);
        assert_eq!(
            database
                .get_project_note_history(&project_file_id, None)
                .unwrap()
                .total_revisions,
            3
        );
    }

    #[test]
    fn project_note_revision_overflow_fails_closed_without_panicking() {
        let directory = BoardTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let (_, project_file_id) = seeded_project_file(&mut database);
        database
            .set_project_note(&project_file_id, "First", "old body", 0, 1000)
            .unwrap();
        database
            .set_project_note(&project_file_id, "Current", "body", 1, 2000)
            .unwrap();
        database
            .connection
            .execute(
                "UPDATE project_note_revision SET revision_number = ?1
                 WHERE project_file_id = ?2 AND revision_number = 2",
                rusqlite::params![i64::MAX, &project_file_id],
            )
            .unwrap();

        assert!(matches!(
            database.set_project_note(&project_file_id, "Next", "new body", i64::MAX, 3000),
            Err(StorageError::InvalidSchema)
        ));
        assert!(matches!(
            database.restore_project_note_revision(&project_file_id, 1, i64::MAX, 4000),
            Err(StorageError::InvalidSchema)
        ));
        let history = database
            .get_project_note_history(&project_file_id, None)
            .unwrap();
        assert_eq!(history.total_revisions, 2);
        assert_eq!(history.note.title, "Current");
        assert_eq!(history.note.body, "body");
        assert_eq!(history.note.revision_number, i64::MAX);
        assert_eq!(
            history
                .revisions
                .iter()
                .map(|revision| revision.revision_number)
                .collect::<Vec<_>>(),
            vec![i64::MAX, 1]
        );
    }

    #[test]
    fn project_note_rejects_unknown_file_oversize_nul_stale_and_invalid_input() {
        let directory = BoardTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let (_, project_file_id) = seeded_project_file(&mut database);
        let kept = database
            .set_project_note(&project_file_id, "Kept", "Body", 0, 10)
            .unwrap();

        assert!(matches!(
            database.get_project_note("missing-file"),
            Err(StorageError::NotFound)
        ));
        assert!(matches!(
            database.set_project_note("missing-file", "T", "B", 0, 11),
            Err(StorageError::NotFound)
        ));
        assert!(matches!(
            database.get_project_note_history("missing-file", None),
            Err(StorageError::NotFound)
        ));
        assert!(matches!(
            database.restore_project_note_revision("missing-file", 1, 0, 11),
            Err(StorageError::NotFound)
        ));
        assert!(matches!(
            database.set_project_note(
                &project_file_id,
                &"x".repeat(MAX_PROJECT_NOTE_TITLE_CHARS + 1),
                "B",
                1,
                11
            ),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.set_project_note(
                &project_file_id,
                "T",
                &"x".repeat(MAX_PROJECT_NOTE_BODY_CHARS + 1),
                1,
                11
            ),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.set_project_note(&project_file_id, "T\0T", "B", 1, 11),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.set_project_note(&project_file_id, "T", "B\0B", 1, 11),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.set_project_note(&project_file_id, "T", "B", 1, -1),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.set_project_note(&project_file_id, "T", "B", -1, 11),
            Err(StorageError::Conflict)
        ));
        // A stale base revision rejects save, clear, and restore atomically.
        assert!(matches!(
            database.set_project_note(&project_file_id, "Stale", "Draft", 0, 11),
            Err(StorageError::StaleRevision)
        ));
        assert!(matches!(
            database.set_project_note(&project_file_id, "", "", 0, 11),
            Err(StorageError::StaleRevision)
        ));
        assert!(matches!(
            database.restore_project_note_revision(&project_file_id, 1, 0, 11),
            Err(StorageError::StaleRevision)
        ));
        // Unknown revisions and invalid cursors are rejected.
        assert!(matches!(
            database.restore_project_note_revision(&project_file_id, 99, 1, 11),
            Err(StorageError::RevisionNotFound)
        ));
        assert!(matches!(
            database.restore_project_note_revision(&project_file_id, 0, 1, 11),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.restore_project_note_revision(&project_file_id, 1, 1, -1),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.get_project_note_history(&project_file_id, Some(0)),
            Err(StorageError::Conflict)
        ));
        // Rejected writes never reached the tables.
        assert_eq!(database.get_project_note(&project_file_id).unwrap(), kept);
        assert_eq!(
            database
                .get_project_note_history(&project_file_id, None)
                .unwrap()
                .total_revisions,
            1
        );
        // The exact bounds are accepted.
        let at_bounds = database
            .set_project_note(
                &project_file_id,
                &"t".repeat(MAX_PROJECT_NOTE_TITLE_CHARS),
                &"b".repeat(MAX_PROJECT_NOTE_BODY_CHARS),
                1,
                12,
            )
            .unwrap();
        assert_eq!(
            at_bounds.title.chars().count(),
            MAX_PROJECT_NOTE_TITLE_CHARS
        );
        assert_eq!(at_bounds.body.chars().count(), MAX_PROJECT_NOTE_BODY_CHARS);
        // The at-bounds save is what is stored now; the rejected writes
        // above never reached the table.
        assert_eq!(
            database.get_project_note(&project_file_id).unwrap(),
            at_bounds
        );
        assert_eq!(
            database
                .get_project_note_history(&project_file_id, None)
                .unwrap()
                .total_revisions,
            2
        );
    }

    #[test]
    fn project_note_revisions_track_changed_saves_clear_recreate_and_restore() {
        let directory = BoardTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let (_, project_file_id) = seeded_project_file(&mut database);

        // Revision 1: initial save.
        let first = database
            .set_project_note(&project_file_id, "Draft", "first line\nsecond", 0, 100)
            .unwrap();
        assert_eq!(first.revision_number, 1);

        // An identical save (after the same heading trim) is a no-op and keeps
        // the original stamp and revision count.
        let identical = database
            .set_project_note(&project_file_id, "  Draft  ", "first line\nsecond", 1, 200)
            .unwrap();
        assert_eq!(identical, first);
        assert_eq!(
            database
                .get_project_note_history(&project_file_id, None)
                .unwrap()
                .total_revisions,
            1
        );

        // A formatting-only body change still appends a full snapshot.
        let formatted = database
            .set_project_note(&project_file_id, "Draft", "**first line**\nsecond", 1, 300)
            .unwrap();
        assert_eq!(formatted.revision_number, 2);
        assert_eq!(formatted.body, "**first line**\nsecond");

        // Clearing appends a cleared state, removes the search projection,
        // and keeps every earlier snapshot reachable from the empty editor.
        let cleared = database
            .set_project_note(&project_file_id, "", "", 2, 400)
            .unwrap();
        assert_eq!(cleared.revision_number, 3);
        assert_eq!(cleared.title, "");
        assert_eq!(cleared.body, "");
        assert_eq!(cleared.updated_at_ms, Some(400));
        let search_hits: i64 = database
            .connection
            .query_row(
                "SELECT count(*) FROM project_note
                 WHERE project_file_id = ?1 AND plain_text LIKE '%first line%'",
                [&project_file_id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(search_hits, 0);
        let current_rows: i64 = database
            .connection
            .query_row("SELECT count(*) FROM project_note", [], |row| row.get(0))
            .unwrap();
        assert_eq!(current_rows, 0);

        // A second clear on the cleared note is a no-op.
        let cleared_again = database
            .set_project_note(&project_file_id, " ", "\n", 3, 450)
            .unwrap();
        assert_eq!(cleared_again, cleared);
        assert_eq!(
            database
                .get_project_note_history(&project_file_id, None)
                .unwrap()
                .total_revisions,
            3
        );

        let before_competing = revision_rows(&database, &project_file_id);
        // Competing saves based on pre-clear revisions reject atomically.
        assert!(matches!(
            database.set_project_note(&project_file_id, "Stale draft", "x", 2, 500),
            Err(StorageError::StaleRevision)
        ));
        assert!(matches!(
            database.set_project_note(&project_file_id, "", "", 1, 500),
            Err(StorageError::StaleRevision)
        ));
        assert!(matches!(
            database.restore_project_note_revision(&project_file_id, 1, 2, 500),
            Err(StorageError::StaleRevision)
        ));
        assert_eq!(revision_rows(&database, &project_file_id), before_competing);
        assert_eq!(
            database.get_project_note(&project_file_id).unwrap(),
            cleared
        );

        // Recreate after the clear from the current clear revision.
        let recreated = database
            .set_project_note(&project_file_id, "Recreated", "fresh", 3, 600)
            .unwrap();
        assert_eq!(recreated.revision_number, 4);
        let plain_text: String = database
            .connection
            .query_row(
                "SELECT plain_text FROM project_note WHERE project_file_id = ?1",
                [&project_file_id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(plain_text, "Recreated\n\nfresh");

        // Restoring revision 1 appends revision 5 and leaves 1..4 untouched.
        let history_before_restore = database
            .get_project_note_history(&project_file_id, None)
            .unwrap();
        assert_eq!(history_before_restore.total_revisions, 4);
        let before_restore = revision_rows(&database, &project_file_id);
        let restored = database
            .restore_project_note_revision(&project_file_id, 1, 4, 700)
            .unwrap();
        assert_eq!(restored.revision_number, 5);
        assert_eq!(restored.title, "Draft");
        assert_eq!(restored.body, "first line\nsecond");
        assert_eq!(restored.updated_at_ms, Some(700));
        assert_eq!(
            revision_rows(&database, &project_file_id)[..4],
            before_restore[..]
        );
        assert_eq!(
            revision_rows(&database, &project_file_id)[..3],
            before_competing[..]
        );
        let restored_plain: String = database
            .connection
            .query_row(
                "SELECT plain_text FROM project_note WHERE project_file_id = ?1",
                [&project_file_id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(restored_plain, "Draft\n\nfirst line\nsecond");
        let restored_search_hits: i64 = database
            .connection
            .query_row(
                "SELECT count(*) FROM project_note
                 WHERE project_file_id = ?1 AND plain_text LIKE '%first line%'",
                [&project_file_id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(restored_search_hits, 1);

        // Restoring identical content is a no-op.
        let restored_same = database
            .restore_project_note_revision(&project_file_id, 1, 5, 750)
            .unwrap();
        assert_eq!(restored_same, restored);
        assert_eq!(
            database
                .get_project_note_history(&project_file_id, None)
                .unwrap()
                .total_revisions,
            5
        );

        // Restoring the cleared revision appends another clear; history stays
        // recoverable and earlier snapshots remain intact.
        let restored_clear = database
            .restore_project_note_revision(&project_file_id, 3, 5, 800)
            .unwrap();
        assert_eq!(restored_clear.revision_number, 6);
        assert_eq!(restored_clear.title, "");
        assert_eq!(restored_clear.body, "");
        let cleared_rows: i64 = database
            .connection
            .query_row("SELECT count(*) FROM project_note", [], |row| row.get(0))
            .unwrap();
        assert_eq!(cleared_rows, 0);
        // Restoring another cleared snapshot while already cleared is a no-op.
        let restored_clear_again = database
            .restore_project_note_revision(&project_file_id, 3, 6, 850)
            .unwrap();
        assert_eq!(restored_clear_again, restored_clear);
        assert_eq!(
            database
                .get_project_note_history(&project_file_id, None)
                .unwrap()
                .total_revisions,
            6
        );
        let restored_again = database
            .restore_project_note_revision(&project_file_id, 5, 6, 900)
            .unwrap();
        assert_eq!(restored_again.revision_number, 7);
        assert_eq!(restored_again.title, "Draft");
        assert_eq!(restored_again.body, "first line\nsecond");

        let history = database
            .get_project_note_history(&project_file_id, None)
            .unwrap();
        assert_eq!(history.total_revisions, 7);
        assert_eq!(
            history
                .revisions
                .iter()
                .map(|revision| revision.revision_number)
                .collect::<Vec<_>>(),
            vec![7, 6, 5, 4, 3, 2, 1]
        );
        // Every earlier snapshot's content and version is unchanged.
        for (revision, expected) in history.revisions.iter().zip([
            (7, "Draft", "first line\nsecond"),
            (6, "", ""),
            (5, "Draft", "first line\nsecond"),
            (4, "Recreated", "fresh"),
            (3, "", ""),
            (2, "Draft", "**first line**\nsecond"),
            (1, "Draft", "first line\nsecond"),
        ]) {
            assert_eq!(
                (
                    revision.revision_number,
                    revision.title.as_str(),
                    revision.body.as_str()
                ),
                expected
            );
            assert_eq!(revision.document_version, PROJECT_NOTE_DOCUMENT_VERSION);
        }
        // Revision IDs are stable and unique.
        let ids = history
            .revisions
            .iter()
            .map(|revision| revision.id.as_str())
            .collect::<std::collections::HashSet<_>>();
        assert_eq!(ids.len(), 7);
    }

    #[test]
    fn project_note_history_pages_every_revision_and_restores_beyond_500_recent() {
        let directory = BoardTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let (_, project_file_id) = seeded_project_file(&mut database);
        let total = MAX_PROJECT_NOTE_REVISIONS_PER_READ + 5;
        for revision in 1..=total {
            let saved = database
                .set_project_note(
                    &project_file_id,
                    &format!("version {revision}"),
                    &format!("body {revision}"),
                    revision - 1,
                    1_000 + revision,
                )
                .unwrap();
            assert_eq!(saved.revision_number, revision);
        }

        // The first page is capped only per read; older revisions stay
        // reachable through the continuation cursor.
        let first = database
            .get_project_note_history(&project_file_id, None)
            .unwrap();
        assert_eq!(first.total_revisions, total);
        assert_eq!(
            first.revisions.len() as i64,
            MAX_PROJECT_NOTE_REVISIONS_PER_READ
        );
        assert!(first.has_more);
        assert_eq!(first.revisions.first().unwrap().revision_number, total);
        assert_eq!(
            first.revisions.last().unwrap().revision_number,
            total - MAX_PROJECT_NOTE_REVISIONS_PER_READ + 1
        );
        let next = first.next_before_revision.unwrap();
        assert_eq!(next, first.revisions.last().unwrap().revision_number);

        let second = database
            .get_project_note_history(&project_file_id, Some(next))
            .unwrap();
        assert_eq!(second.total_revisions, total);
        assert_eq!(second.revisions.len(), 5);
        assert!(!second.has_more);
        assert!(second.next_before_revision.is_none());
        assert_eq!(
            second
                .revisions
                .iter()
                .map(|revision| revision.revision_number)
                .collect::<Vec<_>>(),
            vec![5, 4, 3, 2, 1]
        );
        // The pages together cover every retained version exactly once.
        let mut seen = first
            .revisions
            .iter()
            .chain(second.revisions.iter())
            .map(|revision| revision.revision_number)
            .collect::<Vec<_>>();
        seen.sort_unstable();
        assert_eq!(seen, (1..=total).collect::<Vec<_>>());

        // Restoring revision 1 (well beyond the 500 most recent) appends
        // revision total + 1 with that version's content.
        let restored = database
            .restore_project_note_revision(&project_file_id, 1, total, 9_000)
            .unwrap();
        assert_eq!(restored.revision_number, total + 1);
        assert_eq!(restored.title, "version 1");
        assert_eq!(restored.body, "body 1");
        let after = database
            .get_project_note_history(&project_file_id, None)
            .unwrap();
        assert_eq!(after.total_revisions, total + 1);
        assert_eq!(after.revisions[0].revision_number, total + 1);
        assert_eq!(after.revisions[0].title, "version 1");
        assert!(after.has_more);
        assert_eq!(
            after.revisions.last().unwrap().revision_number,
            total + 2 - MAX_PROJECT_NOTE_REVISIONS_PER_READ
        );
        // The restored old snapshot is still reachable on the last page.
        let last_page = database
            .get_project_note_history(&project_file_id, Some(2))
            .unwrap();
        assert_eq!(last_page.revisions.len(), 1);
        assert_eq!(last_page.revisions[0].revision_number, 1);
        assert_eq!(last_page.revisions[0].body, "body 1");
    }

    #[test]
    fn project_note_max_length_v2_roundtrips_and_restores_without_truncation() {
        let directory = BoardTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let (_, project_file_id) = seeded_project_file(&mut database);

        let title_pattern = "T!tle,(v1)—'#*_[]{}<>\"';:";
        let mut title = String::new();
        while title.chars().count() < MAX_PROJECT_NOTE_TITLE_CHARS {
            title.push_str(title_pattern);
        }
        let title: String = title.chars().take(MAX_PROJECT_NOTE_TITLE_CHARS).collect();
        // Every asterisk is followed by a space, so no emphasis opens and
        // the visible text equals the stored v2 source text.
        let body_pattern = "line one, punctuation: * _ # [ ] ( ) { } < > & \" ' ` ~ ! ? ; :\n\tindented line\n— unicode\n";
        let mut body = String::new();
        while body.chars().count() < MAX_PROJECT_NOTE_BODY_CHARS {
            body.push_str(body_pattern);
        }
        let body: String = body.chars().take(MAX_PROJECT_NOTE_BODY_CHARS).collect();
        assert_eq!(title.chars().count(), MAX_PROJECT_NOTE_TITLE_CHARS);
        assert_eq!(body.chars().count(), MAX_PROJECT_NOTE_BODY_CHARS);

        let saved = database
            .set_project_note(&project_file_id, &title, &body, 0, 1_700_000_000_000)
            .unwrap();
        assert_eq!(saved.title, title);
        assert_eq!(saved.body, body);
        assert_eq!(saved.revision_number, 1);
        let stored_plain: String = database
            .connection
            .query_row(
                "SELECT plain_text FROM project_note WHERE project_file_id = ?1",
                [&project_file_id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(stored_plain, format!("{title}\n\n{body}"));
        assert_eq!(
            stored_plain.chars().count(),
            MAX_PROJECT_NOTE_TITLE_CHARS + 2 + MAX_PROJECT_NOTE_BODY_CHARS
        );

        // Replace with shorter content, then restore the maximum-length v2.
        let shortened = database
            .set_project_note(&project_file_id, "Short", "tail", 1, 1_700_000_001_000)
            .unwrap();
        assert_eq!(shortened.revision_number, 2);
        let restored = database
            .restore_project_note_revision(&project_file_id, 1, 2, 1_700_000_002_000)
            .unwrap();
        assert_eq!(restored.revision_number, 3);
        assert_eq!(restored.title.chars().count(), MAX_PROJECT_NOTE_TITLE_CHARS);
        assert_eq!(restored.body.chars().count(), MAX_PROJECT_NOTE_BODY_CHARS);
        assert_eq!(restored.title, title);
        assert_eq!(restored.body, body);
        assert_eq!(
            database.get_project_note(&project_file_id).unwrap(),
            restored
        );
        let history = database
            .get_project_note_history(&project_file_id, None)
            .unwrap();
        assert_eq!(history.total_revisions, 3);
        assert_eq!(history.revisions[0].title, title);
        assert_eq!(history.revisions[0].body, body);
        assert_eq!(history.revisions[2].title, title);
        assert_eq!(history.revisions[2].body, body);
        let restored_plain: String = database
            .connection
            .query_row(
                "SELECT plain_text FROM project_note WHERE project_file_id = ?1",
                [&project_file_id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(restored_plain, format!("{title}\n\n{body}"));
    }

    #[test]
    fn project_note_v1_escape_and_v2_visible_text_match_the_shared_subset() {
        // Escaping a v1 body yields literal v2 source with the same
        // visible text: line-start triggers and every `*`/`\` escaped.
        assert_eq!(
            escape_v1_project_note_body(
                "## heading\n- item\n12. numbered\nplain *star* and \\ slash"
            ),
            "\\## heading\n\\- item\n\\12. numbered\nplain \\*star\\* and \\\\ slash"
        );
        // Other Markdown-looking syntax is not syntax in v2 and needs no
        // escape: single `#`, `###`, quotes, code ticks, links, HTML.
        assert_eq!(
            escape_v1_project_note_body(
                "# one\n### three\n> quote\n`code` [link](https://example.com) <b>html</b>"
            ),
            "# one\n### three\n> quote\n`code` [link](https://example.com) <b>html</b>"
        );
        // Only a digit at line start is escaped, never mid-line digits.
        assert_eq!(
            escape_v1_project_note_body("track 12. saved\n3.15 BPM"),
            "track 12. saved\n\\3.15 BPM"
        );
        assert_eq!(escape_v1_project_note_body(""), "");
        assert_eq!(escape_v1_project_note_body("## "), "\\## ");
        // Round-trip: the escaped form reads back as the original text.
        for original in [
            "## heading\n- item\n12. numbered\nplain *star* and \\ slash",
            "# one\n### three\n> quote\n`code` [link](https://example.com) <b>html</b>",
            "track 12. saved\n3.15 BPM",
            "**already bold** and *italic* \\",
            "\n\n- \n## \n9.",
        ] {
            assert_eq!(
                visible_project_note_body(&escape_v1_project_note_body(original)),
                original,
                "escape round-trip for {original:?}"
            );
        }

        // Visible text of authored v2: markers removed, content kept,
        // line breaks preserved.
        assert_eq!(
            visible_project_note_body(
                "## Session notes\n\n**Mix** the *vocal* at 2 * 3 * 4\n- drums\n- bass\n5. first\n9. second"
            ),
            "Session notes\n\nMix the vocal at 2 * 3 * 4\ndrums\nbass\nfirst\nsecond"
        );
        assert_eq!(
            visible_project_note_body(
                "\\## not a heading\n\\- not a list\n\\*not italic\\*\n\\\\ literal"
            ),
            "## not a heading\n- not a list\n*not italic*\n\\ literal"
        );
        // Unmatched and whitespace-bound markers stay literal.
        assert_eq!(
            visible_project_note_body("**open\n*also open\nclosed** tail"),
            "**open\n*also open\nclosed** tail"
        );
        assert_eq!(
            visible_project_note_body("* spaced* and *spaced * and ** spaced**"),
            "* spaced* and *spaced * and ** spaced**"
        );
        // Emphasis does not nest: markers inside emphasis stay literal.
        assert_eq!(
            visible_project_note_body("**bold *inner* end**"),
            "bold *inner* end"
        );
        // Links, HTML, and code ticks are literal text, never active.
        assert_eq!(
            visible_project_note_body("[text](https://example.com) <script>x</script> `code`"),
            "[text](https://example.com) <script>x</script> `code`"
        );
        // CRLF normalizes to LF in the derived visible text.
        assert_eq!(
            visible_project_note_body("## Head\r\n- item\r\n"),
            "Head\nitem\n"
        );
        // The plain-text projection is version-aware.
        assert_eq!(
            ProjectNote::plain_text("Title", "## Head\n**bold** body", 2),
            "Title\n\nHead\nbold body"
        );
        assert_eq!(
            ProjectNote::plain_text("Title", "## Head", 1),
            "Title\n\n## Head"
        );
        assert_eq!(ProjectNote::plain_text("", "**bold**", 2), "bold");
        assert_eq!(ProjectNote::plain_text("Title", "- ", 2), "Title");
    }

    #[test]
    fn project_note_v2_save_derives_plain_text_and_appends_formatting_only_revisions() {
        let directory = BoardTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let (_, project_file_id) = seeded_project_file(&mut database);

        let saved = database
            .set_project_note(
                &project_file_id,
                "Mix notes",
                "## Vocal\n\n**Loud** *and* clear\n- one\n2 * 3",
                0,
                1_700_000_000_000,
            )
            .unwrap();
        assert_eq!(saved.document_version, 2);
        assert_eq!(saved.revision_number, 1);
        let stored_plain: String = database
            .connection
            .query_row(
                "SELECT plain_text FROM project_note WHERE project_file_id = ?1",
                [&project_file_id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(
            stored_plain,
            "Mix notes\n\nVocal\n\nLoud and clear\none\n2 * 3"
        );

        // A formatting-only change (same visible text, different source)
        // still appends a revision and leaves the projection unchanged.
        let reformatted = database
            .set_project_note(
                &project_file_id,
                "Mix notes",
                "## Vocal\n\nLoud and clear\n- one\n2 * 3",
                1,
                1_700_000_001_000,
            )
            .unwrap();
        assert_eq!(reformatted.revision_number, 2);
        // An identical save appends nothing.
        let identical = database
            .set_project_note(
                &project_file_id,
                "Mix notes",
                "## Vocal\n\nLoud and clear\n- one\n2 * 3",
                2,
                1_700_000_002_000,
            )
            .unwrap();
        assert_eq!(identical, reformatted);

        // Links and HTML are stored verbatim as literal text and project
        // to themselves; nothing is rendered or fetched from them.
        let literal = database
            .set_project_note(
                &project_file_id,
                "Refs",
                "[x](https://example.com) <b>hi</b>",
                2,
                1_700_000_003_000,
            )
            .unwrap();
        assert_eq!(literal.body, "[x](https://example.com) <b>hi</b>");
        let stored_plain: String = database
            .connection
            .query_row(
                "SELECT plain_text FROM project_note WHERE project_file_id = ?1",
                [&project_file_id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(stored_plain, "Refs\n\n[x](https://example.com) <b>hi</b>");
    }

    // Migration fixtures open older schemas, so look up the scanned file without the Board reader.
    fn fixture_project_file_id(fixture: &Database, root_id: &str, relative_path: &str) -> String {
        fixture
            .connection
            .query_row(
                "SELECT project_file_id FROM file_location
                 WHERE scan_root_id = ?1 AND relative_path = ?2",
                [root_id, relative_path],
                |row| row.get(0),
            )
            .unwrap()
    }

    #[test]
    fn project_note_restore_of_legacy_cleared_v1_state_is_a_no_op() {
        use crate::migrations::MIGRATIONS;
        let directory = BoardTestDirectory::new();
        let project_file_id = {
            let mut fixture =
                Database::open_with_migrations(directory.path(), &MIGRATIONS[..26]).unwrap();
            let root = fixture
                .add_scan_root("Projects", "C:\\Music\\Projects")
                .unwrap();
            stage_scan(&mut fixture, &root.id, &[("cleared.flp", 10, 10)]);
            let project_file_id = fixture_project_file_id(&fixture, &root.id, "cleared.flp");
            fixture
                .connection
                .execute(
                    "INSERT INTO project_note_revision
                         (id, project_file_id, revision_number, title, body,
                          plain_text, document_version, created_at_ms)
                     VALUES ('clear-v1', ?1, 1, '', '', '', 1, 9999)",
                    rusqlite::params![project_file_id],
                )
                .unwrap();
            project_file_id
        };
        let mut database = Database::open(directory.path()).unwrap();
        let cleared = database.get_project_note(&project_file_id).unwrap();
        assert_eq!(cleared.document_version, 1);
        assert_eq!(cleared.revision_number, 1);
        let restored = database
            .restore_project_note_revision(&project_file_id, 1, 1, 12_000)
            .unwrap();
        assert_eq!(restored, cleared);
        assert_eq!(
            database
                .get_project_note_history(&project_file_id, None)
                .unwrap()
                .total_revisions,
            1
        );
    }

    #[test]
    fn project_note_restore_converts_v1_snapshot_literally_and_keeps_it() {
        let directory = BoardTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let (_, project_file_id) = seeded_project_file(&mut database);
        database
            .set_project_note(&project_file_id, "Current", "body", 0, 1000)
            .unwrap();
        // Seed a v1 snapshot exactly as the pre-v2 writer stored it: the
        // amended schema still admits version 1 rows.
        let v1_body = "## literal\n- item\n12. thing *star* \\ end";
        database
            .connection
            .execute(
                "INSERT INTO project_note_revision
                     (id, project_file_id, revision_number, title, body,
                      plain_text, document_version, created_at_ms)
                 VALUES ('seeded-v1', ?1, 2, 'Old', ?2, ?3, 1, 999)",
                rusqlite::params![project_file_id, v1_body, format!("Old\n\n{v1_body}")],
            )
            .unwrap();

        let restored = database
            .restore_project_note_revision(&project_file_id, 2, 2, 2000)
            .unwrap();
        assert_eq!(restored.revision_number, 3);
        assert_eq!(restored.document_version, 2);
        assert_eq!(restored.title, "Old");
        assert_eq!(
            restored.body,
            "\\## literal\n\\- item\n\\12. thing \\*star\\* \\\\ end"
        );
        let stored_plain: String = database
            .connection
            .query_row(
                "SELECT plain_text FROM project_note WHERE project_file_id = ?1",
                [&project_file_id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(stored_plain, format!("Old\n\n{v1_body}"));

        // The v1 snapshot itself is never rewritten.
        let history = database
            .get_project_note_history(&project_file_id, None)
            .unwrap();
        let v1_snapshot = history
            .revisions
            .iter()
            .find(|revision| revision.revision_number == 2)
            .unwrap();
        assert_eq!(v1_snapshot.body, v1_body);
        assert_eq!(v1_snapshot.document_version, 1);

        // Restoring the same v1 snapshot again is a no-op: the converted
        // literal text already is the current state.
        let again = database
            .restore_project_note_revision(&project_file_id, 2, 3, 3000)
            .unwrap();
        assert_eq!(again, restored);
    }

    #[test]
    fn project_note_v26_rich_format_migration_converts_populated_and_keeps_cleared() {
        use crate::migrations::MIGRATIONS;
        let directory = BoardTestDirectory::new();
        let body_a = "## literal heading\n- literal bullet\n12. literal numbered\n\
                      *stars* and \\ backslash\n[link](https://example.com) <i>html</i>";
        let escaped_a = "\\## literal heading\n\\- literal bullet\n\\12. literal numbered\n\
                         \\*stars\\* and \\\\ backslash\n[link](https://example.com) <i>html</i>";
        assert_eq!(escaped_a, escape_v1_project_note_body(body_a));
        let ids = {
            let mut fixture =
                Database::open_with_migrations(directory.path(), &MIGRATIONS[..26]).unwrap();
            let root = fixture
                .add_scan_root("Projects", "C:\\Music\\Projects")
                .unwrap();
            stage_scan(
                &mut fixture,
                &root.id,
                &[("a.flp", 10, 10), ("b.flp", 10, 10), ("c.flp", 10, 10)],
            );
            let id_a = fixture_project_file_id(&fixture, &root.id, "a.flp");
            let id_b = fixture_project_file_id(&fixture, &root.id, "b.flp");
            let id_c = fixture_project_file_id(&fixture, &root.id, "c.flp");
            // Populated note A with its v1 snapshot (state after 026).
            fixture
                .connection
                .execute(
                    "INSERT INTO project_note
                         (project_file_id, title, body, plain_text,
                          document_version, updated_at_ms)
                     VALUES (?1, 'A title', ?2, ?3, 1, 7777)",
                    rusqlite::params![id_a, body_a, format!("A title\n\n{body_a}")],
                )
                .unwrap();
            fixture
                .connection
                .execute(
                    "INSERT INTO project_note_revision
                         (id, project_file_id, revision_number, title, body,
                          plain_text, document_version, created_at_ms)
                     VALUES ('note-revision-1:' || ?1, ?1, 1, 'A title', ?2, ?3, 1, 7777)",
                    rusqlite::params![id_a, body_a, format!("A title\n\n{body_a}")],
                )
                .unwrap();
            // Title-only note B (populated row, empty body).
            fixture
                .connection
                .execute(
                    "INSERT INTO project_note
                         (project_file_id, title, body, plain_text,
                          document_version, updated_at_ms)
                     VALUES (?1, 'Only title', '', 'Only title', 1, 8888)",
                    rusqlite::params![id_b],
                )
                .unwrap();
            fixture
                .connection
                .execute(
                    "INSERT INTO project_note_revision
                         (id, project_file_id, revision_number, title, body,
                          plain_text, document_version, created_at_ms)
                     VALUES ('note-revision-1:' || ?1, ?1, 1, 'Only title', '', 'Only title', 1, 8888)",
                    rusqlite::params![id_b],
                )
                .unwrap();
            // Cleared note C: clear revision only, no current row.
            fixture
                .connection
                .execute(
                    "INSERT INTO project_note_revision
                         (id, project_file_id, revision_number, title, body,
                          plain_text, document_version, created_at_ms)
                     VALUES ('clear-c', ?1, 1, '', '', '', 1, 9999)",
                    rusqlite::params![id_c],
                )
                .unwrap();
            (id_a, id_b, id_c)
        };
        let (id_a, id_b, id_c) = ids;

        let database = Database::open(directory.path()).unwrap();
        assert_eq!(database.schema_version().unwrap(), MIGRATIONS.len());

        let note_a = database.get_project_note(&id_a).unwrap();
        assert_eq!(note_a.title, "A title");
        assert_eq!(note_a.body, escaped_a);
        assert_eq!(note_a.document_version, 2);
        assert_eq!(note_a.updated_at_ms, Some(7777));
        assert_eq!(note_a.revision_number, 2);
        let current_plain: String = database
            .connection
            .query_row(
                "SELECT plain_text FROM project_note WHERE project_file_id = ?1",
                [&id_a],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(current_plain, format!("A title\n\n{body_a}"));
        let history_a = database.get_project_note_history(&id_a, None).unwrap();
        assert_eq!(history_a.total_revisions, 2);
        assert_eq!(history_a.revisions[0].revision_number, 2);
        assert_eq!(history_a.revisions[0].body, escaped_a);
        assert_eq!(history_a.revisions[0].document_version, 2);
        assert_eq!(history_a.revisions[0].created_at_ms, 7777);
        assert_eq!(
            history_a.revisions[0].id,
            format!("note-revision-v2-upgrade:{id_a}")
        );
        assert_eq!(history_a.revisions[1].revision_number, 1);
        assert_eq!(history_a.revisions[1].body, body_a);
        assert_eq!(history_a.revisions[1].document_version, 1);

        let note_b = database.get_project_note(&id_b).unwrap();
        assert_eq!(note_b.body, "");
        assert_eq!(note_b.document_version, 2);
        assert_eq!(note_b.revision_number, 2);

        // The cleared note keeps its v1 clear revision as the latest
        // state; no upgrade revision is appended for an empty state.
        let note_c = database.get_project_note(&id_c).unwrap();
        assert_eq!(note_c.revision_number, 1);
        assert_eq!(note_c.document_version, 1);
        assert_eq!(
            database
                .get_project_note_history(&id_c, None)
                .unwrap()
                .total_revisions,
            1
        );

        // Deleting the file cascades the converted note and both
        // snapshots, and the rebuilt tables keep their foreign keys.
        database
            .connection
            .execute(
                "DELETE FROM file_location WHERE project_file_id = ?1",
                [&id_a],
            )
            .unwrap();
        database
            .connection
            .execute("DELETE FROM project_file WHERE id = ?1", [&id_a])
            .unwrap();
        let remaining: i64 = database
            .connection
            .query_row(
                "SELECT count(*) FROM project_note_revision WHERE project_file_id = ?1",
                [&id_a],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(remaining, 0);
    }

    #[test]
    fn project_note_rich_format_migration_rolls_back_on_failure() {
        use crate::migrations::{MIGRATIONS, Migration};
        let directory = BoardTestDirectory::new();
        let body = "## literal\n*star* and \\ slash";
        let project_file_id = {
            let mut fixture =
                Database::open_with_migrations(directory.path(), &MIGRATIONS[..26]).unwrap();
            let root = fixture
                .add_scan_root("Projects", "C:\\Music\\Projects")
                .unwrap();
            stage_scan(&mut fixture, &root.id, &[("rollback.flp", 10, 10)]);
            let project_file_id = fixture_project_file_id(&fixture, &root.id, "rollback.flp");
            fixture
                .connection
                .execute(
                    "INSERT INTO project_note
                         (project_file_id, title, body, plain_text,
                          document_version, updated_at_ms)
                     VALUES (?1, 'Title', ?2, ?3, 1, 4242)",
                    rusqlite::params![project_file_id, body, format!("Title\n\n{body}")],
                )
                .unwrap();
            fixture
                .connection
                .execute(
                    "INSERT INTO project_note_revision
                         (id, project_file_id, revision_number, title, body,
                          plain_text, document_version, created_at_ms)
                     VALUES ('note-revision-1:' || ?1, ?1, 1, 'Title', ?2, ?3, 1, 4242)",
                    rusqlite::params![project_file_id, body, format!("Title\n\n{body}")],
                )
                .unwrap();
            project_file_id
        };
        let mut failing: Vec<Migration> = MIGRATIONS.to_vec();
        let last = failing.last_mut().unwrap();
        let failing_sql: &'static str = Box::leak(
            format!(
                "{}\nINSERT INTO missing_rollback_table VALUES (1);",
                last.sql
            )
            .into_boxed_str(),
        );
        *last = Migration {
            name: last.name,
            sql: failing_sql,
        };
        assert!(matches!(
            Database::open_with_migrations(directory.path(), &failing),
            Err(StorageError::MigrationFailed)
        ));
        let fixture = Database::open_with_migrations(directory.path(), &MIGRATIONS[..26]).unwrap();
        assert_eq!(fixture.schema_version().unwrap(), 26);
        let stored: (String, String, i64) = fixture
            .connection
            .query_row(
                "SELECT title, body, document_version FROM project_note
                 WHERE project_file_id = ?1",
                [&project_file_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap();
        assert_eq!(stored, ("Title".to_owned(), body.to_owned(), 1));
        let revisions: i64 = fixture
            .connection
            .query_row(
                "SELECT count(*) FROM project_note_revision WHERE project_file_id = ?1",
                [&project_file_id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(revisions, 1);
    }

    #[test]
    fn project_note_max_length_v1_migrates_and_restores_without_truncation() {
        use crate::migrations::MIGRATIONS;
        let directory = BoardTestDirectory::new();
        let title = "Max v1";
        // Exactly the old v1 bound, packed with line-start triggers,
        // emphasis characters, and backslashes on every repetition.
        let pattern = "## head\n- item\n12. step *star* \\ slash\nplain line\n";
        let mut body = String::new();
        while body.chars().count() < 20_000 {
            body.push_str(pattern);
        }
        let body: String = body.chars().take(20_000).collect();
        assert_eq!(body.chars().count(), 20_000);
        let project_file_id = {
            let mut fixture =
                Database::open_with_migrations(directory.path(), &MIGRATIONS[..26]).unwrap();
            let root = fixture
                .add_scan_root("Projects", "C:\\Music\\Projects")
                .unwrap();
            stage_scan(&mut fixture, &root.id, &[("song.flp", 10, 10)]);
            let project_file_id = fixture_project_file_id(&fixture, &root.id, "song.flp");
            fixture
                .connection
                .execute(
                    "INSERT INTO project_note
                         (project_file_id, title, body, plain_text,
                          document_version, updated_at_ms)
                     VALUES (?1, ?2, ?3, ?4, 1, 4242)",
                    rusqlite::params![project_file_id, title, body, format!("{title}\n\n{body}")],
                )
                .unwrap();
            fixture
                .connection
                .execute(
                    "INSERT INTO project_note_revision
                         (id, project_file_id, revision_number, title, body,
                          plain_text, document_version, created_at_ms)
                     VALUES ('note-revision-1:' || ?1, ?1, 1, ?2, ?3, ?4, 1, 4242)",
                    rusqlite::params![project_file_id, title, body, format!("{title}\n\n{body}")],
                )
                .unwrap();
            project_file_id
        };

        let mut database = Database::open(directory.path()).unwrap();
        let migrated = database.get_project_note(&project_file_id).unwrap();
        // The SQL migration and the Rust escape agree character for
        // character, and the escaped text fits the v2 bound.
        assert_eq!(migrated.body, escape_v1_project_note_body(&body));
        assert!(migrated.body.chars().count() > 20_000);
        assert!(migrated.body.chars().count() <= MAX_PROJECT_NOTE_BODY_CHARS);
        assert_eq!(migrated.document_version, 2);
        assert_eq!(migrated.revision_number, 2);
        let history = database
            .get_project_note_history(&project_file_id, None)
            .unwrap();
        assert_eq!(history.total_revisions, 2);
        assert_eq!(history.revisions[1].body, body);
        assert_eq!(history.revisions[1].document_version, 1);

        // Restoring the v1 snapshot after a newer save converts it to
        // the same escaped v2 text with the original visible text.
        let shortened = database
            .set_project_note(&project_file_id, "Short", "tail", 2, 5000)
            .unwrap();
        assert_eq!(shortened.revision_number, 3);
        let restored = database
            .restore_project_note_revision(&project_file_id, 1, 3, 6000)
            .unwrap();
        assert_eq!(restored.body, migrated.body);
        assert_eq!(restored.revision_number, 4);
        let restored_plain: String = database
            .connection
            .query_row(
                "SELECT plain_text FROM project_note WHERE project_file_id = ?1",
                [&project_file_id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(restored_plain, format!("{title}\n\n{body}"));
    }

    #[test]
    fn project_note_v24_backfill_history_backup_restore_and_atomic_rollback() {
        use crate::migrations::MIGRATIONS;
        let directory = BoardTestDirectory::new();
        let title = "Existing v1 heading — punctuation & line breaks";
        let body = "first line\nsecond line with *markup-looking* text\n\tand <tags> & quotes \"'";
        let project_file_id = {
            let mut fixture =
                Database::open_with_migrations(directory.path(), &MIGRATIONS[..24]).unwrap();
            let root = fixture
                .add_scan_root("Projects", "C:\\Music\\Projects")
                .unwrap();
            stage_scan(&mut fixture, &root.id, &[("song.flp", 10, 10)]);
            let project_file_id = fixture_project_file_id(&fixture, &root.id, "song.flp");
            // The v24 schema is the last prior schema before note revisions.
            // Seed a populated v1 note row exactly as the old writer stored it.
            fixture
                .connection
                .execute(
                    "INSERT INTO project_note
                         (project_file_id, title, body, plain_text,
                          document_version, updated_at_ms)
                     VALUES (?1, ?2, ?3, ?4, 1, 4242)",
                    rusqlite::params![project_file_id, title, body, format!("{title}\n\n{body}"),],
                )
                .unwrap();
            project_file_id
        };

        let mut database = Database::open(directory.path()).unwrap();
        assert_eq!(database.schema_version().unwrap(), MIGRATIONS.len());
        // Migration 026 backfills the v1 note as revision 1 and migration
        // 028 escapes it literally into v2 as revision 2, preserving the
        // title, visible text (`plain_text`), and `updated_at_ms`.
        let escaped_body =
            "first line\nsecond line with \\*markup-looking\\* text\n\tand <tags> & quotes \"'";
        assert_eq!(escaped_body, escape_v1_project_note_body(body));
        let note = database.get_project_note(&project_file_id).unwrap();
        assert_eq!(note.title, title);
        assert_eq!(note.body, escaped_body);
        assert_eq!(note.updated_at_ms, Some(4242));
        assert_eq!(note.revision_number, 2);
        assert_eq!(note.document_version, 2);
        let history = database
            .get_project_note_history(&project_file_id, None)
            .unwrap();
        assert_eq!(history.total_revisions, 2);
        assert_eq!(history.revisions[0].revision_number, 2);
        assert_eq!(history.revisions[0].title, title);
        assert_eq!(history.revisions[0].body, escaped_body);
        assert_eq!(history.revisions[0].created_at_ms, 4242);
        assert_eq!(history.revisions[0].document_version, 2);
        assert_eq!(history.revisions[1].revision_number, 1);
        assert_eq!(history.revisions[1].title, title);
        assert_eq!(history.revisions[1].body, body);
        assert_eq!(history.revisions[1].created_at_ms, 4242);
        assert_eq!(history.revisions[1].document_version, 1);
        let stored_plain: String = database
            .connection
            .query_row(
                "SELECT plain_text FROM project_note_revision
                 WHERE project_file_id = ?1 AND revision_number = 1",
                [&project_file_id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(stored_plain, format!("{title}\n\n{body}"));
        let upgrade_plain: String = database
            .connection
            .query_row(
                "SELECT plain_text FROM project_note_revision
                 WHERE project_file_id = ?1 AND revision_number = 2",
                [&project_file_id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(upgrade_plain, format!("{title}\n\n{body}"));

        // Backup and recovery keep the note and backfilled revision history.
        let backup = database.create_backup().unwrap();
        let recovered_directory = BoardTestDirectory::new();
        let mut recovered = Database::recover_to(&backup, recovered_directory.path()).unwrap();
        assert_eq!(recovered.get_project_note(&project_file_id).unwrap(), note);
        assert_eq!(
            recovered
                .get_project_note_history(&project_file_id, None)
                .unwrap()
                .total_revisions,
            2
        );

        // A stale write rolls back atomically without touching note/history.
        assert!(matches!(
            recovered.set_project_note(&project_file_id, "Overwrite", "x", 0, 5000),
            Err(StorageError::StaleRevision)
        ));
        assert_eq!(recovered.get_project_note(&project_file_id).unwrap(), note);
        assert_eq!(
            recovered
                .get_project_note_history(&project_file_id, None)
                .unwrap()
                .total_revisions,
            2
        );
        // A valid save after the recovered migration appends revision 3.
        let next = recovered
            .set_project_note(&project_file_id, "Updated", "after recovery", 2, 6000)
            .unwrap();
        assert_eq!(next.revision_number, 3);
        let history = recovered
            .get_project_note_history(&project_file_id, None)
            .unwrap();
        assert_eq!(history.total_revisions, 3);
        assert_eq!(history.revisions[2].title, title);
        assert_eq!(history.revisions[2].body, body);
        assert_eq!(history.revisions[2].document_version, 1);
    }

    #[test]
    fn project_note_save_clear_and_restore_roll_back_atomically_on_failure() {
        let directory = BoardTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let (_, project_file_id) = seeded_project_file(&mut database);
        let first = database
            .set_project_note(&project_file_id, "Kept", "Body", 0, 10)
            .unwrap();
        database
            .connection
            .execute_batch(
                "CREATE TRIGGER fail_note_revision
                 BEFORE INSERT ON project_note_revision
                 WHEN NEW.revision_number >= 2
                 BEGIN SELECT RAISE(ABORT, 'forced'); END;",
            )
            .unwrap();

        // A save that fails mid-transaction leaves both the current row and
        // the revision ledger at revision 1.
        assert!(
            database
                .set_project_note(&project_file_id, "Changed", "New body", 1, 20)
                .is_err()
        );
        assert_eq!(database.get_project_note(&project_file_id).unwrap(), first);
        assert_eq!(
            database
                .get_project_note_history(&project_file_id, None)
                .unwrap()
                .total_revisions,
            1
        );

        // A clear that fails mid-transaction does not delete the current row.
        assert!(
            database
                .set_project_note(&project_file_id, "", "", 1, 30)
                .is_err()
        );
        assert_eq!(database.get_project_note(&project_file_id).unwrap(), first);
        assert_eq!(
            database
                .connection
                .query_row("SELECT count(*) FROM project_note", [], |row| {
                    row.get::<_, i64>(0)
                })
                .unwrap(),
            1
        );
        assert_eq!(
            database
                .get_project_note_history(&project_file_id, None)
                .unwrap()
                .total_revisions,
            1
        );

        // Allow a second revision, then fail a restore: the current row and
        // revision 2 remain intact.
        database
            .connection
            .execute_batch("DROP TRIGGER fail_note_revision;")
            .unwrap();
        let second = database
            .set_project_note(&project_file_id, "Second", "Draft", 1, 40)
            .unwrap();
        assert_eq!(second.revision_number, 2);
        database
            .connection
            .execute_batch(
                "CREATE TRIGGER fail_note_revision
                 BEFORE INSERT ON project_note_revision
                 WHEN NEW.revision_number >= 3
                 BEGIN SELECT RAISE(ABORT, 'forced'); END;",
            )
            .unwrap();
        assert!(
            database
                .restore_project_note_revision(&project_file_id, 1, 2, 50)
                .is_err()
        );
        assert_eq!(database.get_project_note(&project_file_id).unwrap(), second);
        assert_eq!(
            database
                .get_project_note_history(&project_file_id, None)
                .unwrap()
                .total_revisions,
            2
        );
    }

    #[test]
    fn project_note_cascades_when_the_file_row_is_removed() {
        let directory = BoardTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let (_, project_file_id) = seeded_project_file(&mut database);
        database
            .set_project_note(&project_file_id, "T", "B", 0, 10)
            .unwrap();
        database
            .set_project_note(&project_file_id, "T2", "B2", 1, 20)
            .unwrap();
        database
            .set_project_note(&project_file_id, "", "", 2, 30)
            .unwrap();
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
            database.get_project_note(&project_file_id),
            Err(StorageError::NotFound)
        ));
        assert!(matches!(
            database.get_project_note_history(&project_file_id, None),
            Err(StorageError::NotFound)
        ));
        for table in ["project_note", "project_note_revision"] {
            let rows: i64 = database
                .connection
                .query_row(&format!("SELECT count(*) FROM {table}"), [], |row| {
                    row.get(0)
                })
                .unwrap();
            assert_eq!(rows, 0, "cascade should empty {table}");
        }
    }

    #[test]
    fn upgrades_v12_to_latest_preserving_board_rows() {
        use crate::migrations::MIGRATIONS;
        let directory = BoardTestDirectory::new();
        let project_file_id = {
            let mut fixture =
                Database::open_with_migrations(directory.path(), &MIGRATIONS[..12]).unwrap();
            fixture.set_startup_view(crate::StartupView::Board).unwrap();
            let root = fixture
                .add_scan_root("Projects", "C:\\Music\\Projects")
                .unwrap();
            stage_scan(&mut fixture, &root.id, &[("song.flp", 10, 10)]);
            // The v12 schema predates quick-field columns, so the current
            // `read_board` reader cannot run until after the upgrade.
            fixture
                .connection
                .query_row("SELECT id FROM project_file LIMIT 1", [], |row| {
                    row.get::<_, String>(0)
                })
                .unwrap()
        };
        let mut database = Database::open(directory.path()).unwrap();
        assert_eq!(database.schema_version().unwrap(), MIGRATIONS.len());
        assert_eq!(database.startup_view().unwrap(), crate::StartupView::Board);
        assert_eq!(database.read_board().unwrap().entries.len(), 1);
        assert_eq!(
            database.get_project_note(&project_file_id).unwrap(),
            ProjectNote::empty(&project_file_id)
        );
        let saved = database
            .set_project_note(&project_file_id, "After upgrade", "Note", 0, 20)
            .unwrap();
        assert_eq!(saved.revision_number, 1);
        assert_eq!(
            database.get_project_note(&project_file_id).unwrap().title,
            "After upgrade"
        );
    }
}
