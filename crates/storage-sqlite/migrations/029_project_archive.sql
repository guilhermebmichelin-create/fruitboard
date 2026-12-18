-- Manual archive belongs to the discovered project file shared by its locations.
ALTER TABLE project_board_state ADD COLUMN archived_at_ms INTEGER
    CHECK (archived_at_ms IS NULL OR archived_at_ms >= 0);

-- A committed archive/restore changes membership independently of scan snapshots.
CREATE TABLE project_archive_revision (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    revision INTEGER NOT NULL CHECK (revision >= 0)
) STRICT;

INSERT INTO project_archive_revision (singleton, revision) VALUES (1, 0);
