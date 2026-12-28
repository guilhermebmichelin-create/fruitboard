-- Version choices for the G1 logical project and release memberships.
-- Existing project IDs and release membership IDs/ranks remain unchanged.

CREATE TABLE project_version_selection (
    project_id TEXT PRIMARY KEY REFERENCES project(id) ON DELETE CASCADE,
    current_project_file_id TEXT REFERENCES project_file(id) ON DELETE RESTRICT,
    final_export_association_id TEXT REFERENCES export_association(id) ON DELETE SET NULL,
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0)
) STRICT;

CREATE TRIGGER project_version_selection_validate_insert
BEFORE INSERT ON project_version_selection
WHEN (
        NEW.current_project_file_id IS NOT NULL
        AND NOT EXISTS (
            SELECT 1 FROM project_file
            WHERE id = NEW.current_project_file_id AND project_id = NEW.project_id
        )
    ) OR (
        NEW.final_export_association_id IS NOT NULL
        AND NOT EXISTS (
            SELECT 1
            FROM export_association AS ea
            JOIN project_file AS pf ON pf.id = ea.project_file_id
            WHERE ea.id = NEW.final_export_association_id AND pf.project_id = NEW.project_id
        )
    )
BEGIN
    SELECT RAISE(ABORT, 'project_version_selection_mismatch');
END;

CREATE TRIGGER project_version_selection_validate_update
BEFORE UPDATE OF project_id, current_project_file_id, final_export_association_id
ON project_version_selection
WHEN (
        NEW.current_project_file_id IS NOT NULL
        AND NOT EXISTS (
            SELECT 1 FROM project_file
            WHERE id = NEW.current_project_file_id AND project_id = NEW.project_id
        )
    ) OR (
        NEW.final_export_association_id IS NOT NULL
        AND NOT EXISTS (
            SELECT 1
            FROM export_association AS ea
            JOIN project_file AS pf ON pf.id = ea.project_file_id
            WHERE ea.id = NEW.final_export_association_id AND pf.project_id = NEW.project_id
        )
    )
BEGIN
    SELECT RAISE(ABORT, 'project_version_selection_mismatch');
END;

CREATE TABLE release_track_version (
    release_track_id TEXT NOT NULL REFERENCES release_track(id) ON DELETE CASCADE,
    project_file_id TEXT NOT NULL REFERENCES project_file(id) ON DELETE RESTRICT,
    is_selected INTEGER NOT NULL DEFAULT 0 CHECK (is_selected IN (0, 1)),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    PRIMARY KEY (release_track_id, project_file_id)
) STRICT;

CREATE UNIQUE INDEX release_track_version_single_selection
    ON release_track_version (release_track_id)
    WHERE is_selected = 1;

CREATE INDEX release_track_version_file
    ON release_track_version (project_file_id, release_track_id);

CREATE TRIGGER release_track_version_validate_insert
BEFORE INSERT ON release_track_version
WHEN NOT EXISTS (
    SELECT 1
    FROM release_track AS rt
    JOIN project_file AS pf ON pf.id = NEW.project_file_id
    WHERE rt.id = NEW.release_track_id AND rt.project_id = pf.project_id
)
BEGIN
    SELECT RAISE(ABORT, 'release_track_version_mismatch');
END;

CREATE TRIGGER release_track_version_validate_update
BEFORE UPDATE OF release_track_id, project_file_id
ON release_track_version
WHEN NOT EXISTS (
    SELECT 1
    FROM release_track AS rt
    JOIN project_file AS pf ON pf.id = NEW.project_file_id
    WHERE rt.id = NEW.release_track_id AND rt.project_id = pf.project_id
)
BEGIN
    SELECT RAISE(ABORT, 'release_track_version_mismatch');
END;

-- Migration 033 created one project per file, so each existing membership has
-- exactly one existing album version to preserve. Later branch versions are
-- attached only to the release from which the branch was made.
INSERT INTO release_track_version
    (release_track_id, project_file_id, is_selected, created_at_ms)
SELECT rt.id, pf.id, 1, rt.created_at_ms
FROM release_track AS rt
JOIN project_file AS pf ON pf.project_id = rt.project_id;
