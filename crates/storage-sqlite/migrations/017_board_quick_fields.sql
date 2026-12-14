-- Board quick fields and file-level tags (Phase 5 items 3-4, Board slice).
--
-- The logical DATA_MODEL.md `project` table does not exist yet (Phase 4
-- grouping is still open), so these manual product fields live in the
-- file-scoped `project_board_state` cell beside stage/progress, keyed by
-- `project_file_id` exactly like the v1 slice. Tags attach to
-- `project_file` for the same reason; they move to the logical project
-- when grouping lands. Extracted facts stay in immutable snapshots.
--
-- Columns are additive with checked bounds and safe defaults so a v12
-- database upgrades without touching committed rows:
-- rating 1-5 or NULL (unset), priority none/low/medium/high,
-- is_favorite 0/1, disposition normal/abandoned/deprecated.
-- Tag display names keep their first-seen spelling; the normalized
-- (trimmed, lowercased) name is the unique identity. Tag rows that lose
-- their last file reference are removed by the storage writer, never by
-- a database trigger, so concurrent add/remove behavior stays explicit.
CREATE TABLE IF NOT EXISTS tag (
    id TEXT PRIMARY KEY CHECK (length(id) > 0),
    display_name TEXT NOT NULL CHECK (
        length(display_name) > 0 AND length(display_name) <= 40
    ),
    normalized_name TEXT NOT NULL UNIQUE CHECK (
        length(normalized_name) > 0 AND length(normalized_name) <= 40
    )
) STRICT;

CREATE TABLE IF NOT EXISTS project_file_tag (
    project_file_id TEXT NOT NULL REFERENCES project_file(id) ON DELETE CASCADE,
    tag_id TEXT NOT NULL REFERENCES tag(id) ON DELETE CASCADE,
    PRIMARY KEY (project_file_id, tag_id)
) STRICT;

ALTER TABLE project_board_state
    ADD COLUMN rating INTEGER CHECK (
        rating IS NULL OR (rating BETWEEN 1 AND 5)
    );

ALTER TABLE project_board_state
    ADD COLUMN priority TEXT NOT NULL DEFAULT 'none' CHECK (
        priority IN ('none', 'low', 'medium', 'high')
    );

ALTER TABLE project_board_state
    ADD COLUMN is_favorite INTEGER NOT NULL DEFAULT 0 CHECK (
        is_favorite IN (0, 1)
    );

ALTER TABLE project_board_state
    ADD COLUMN disposition TEXT NOT NULL DEFAULT 'normal' CHECK (
        disposition IN ('normal', 'abandoned', 'deprecated')
    );

CREATE INDEX IF NOT EXISTS project_board_state_priority
    ON project_board_state (priority);
CREATE INDEX IF NOT EXISTS project_board_state_rating
    ON project_board_state (rating);
CREATE INDEX IF NOT EXISTS project_board_state_favorite
    ON project_board_state (is_favorite);
CREATE INDEX IF NOT EXISTS project_board_state_disposition
    ON project_board_state (disposition);
CREATE INDEX IF NOT EXISTS project_file_tag_tag
    ON project_file_tag (tag_id);
