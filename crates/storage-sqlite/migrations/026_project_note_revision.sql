-- Phase 5 notes slice 2 (NQ-7 through NQ-9): append-only project note
-- revision history. Every content-changing save (including clearing a
-- populated note and restoring an older snapshot) appends one full snapshot
-- row. Identical saves append nothing. Revisions are retained for the life of
-- the owning project_file row with no automatic age, count, or size pruning;
-- deleting the file row cascades the note and every revision.
--
-- The current `project_note` row remains the latest populated state and must
-- match the highest revision. Clearing deletes that row so the derived
-- `plain_text` search projection disappears, while the cleared state is kept
-- as the latest (empty title/body) revision: this distinguishes a never-saved
-- note (no revisions) from a cleared note (a clear revision). History reads
-- page newest-first with a per-read ceiling; the ceiling is never a cap on
-- accessible history because older pages remain reachable by cursor.
--
-- Each snapshot stores the document version it was written with so a later
-- rich-text migration can restore v1 bodies as literal v2 text without
-- rewriting earlier snapshots. Backfill every existing populated note as
-- revision 1 so history starts from a known point.
--
-- Migration number note: live origin/main held 001-024 and no open PR held a
-- migration when this slice was prepared; slice 1 (journal deletion) claims
-- 025 in parallel, so this note-history migration is numbered 026 and stays
-- last positionally after 024 (and after 025 once that slice lands).
CREATE TABLE project_note_revision (
    id TEXT PRIMARY KEY CHECK (length(id) > 0),
    project_file_id TEXT NOT NULL REFERENCES project_file(id) ON DELETE CASCADE,
    revision_number INTEGER NOT NULL CHECK (revision_number >= 1),
    title TEXT NOT NULL CHECK (length(title) <= 200),
    body TEXT NOT NULL CHECK (length(body) <= 20000),
    plain_text TEXT NOT NULL CHECK (length(plain_text) <= 20202),
    document_version INTEGER NOT NULL CHECK (document_version = 1),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    UNIQUE (project_file_id, revision_number)
) STRICT;

CREATE INDEX project_note_revision_project_number
    ON project_note_revision (project_file_id, revision_number DESC);

INSERT INTO project_note_revision
    (id, project_file_id, revision_number, title, body, plain_text,
     document_version, created_at_ms)
SELECT
    'note-revision-1:' || project_file_id,
    project_file_id,
    1,
    title,
    body,
    plain_text,
    document_version,
    updated_at_ms
FROM project_note;
