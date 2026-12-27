-- Phase 9 release foundation: the minimal logical project spine and ordered
-- release membership. Migration 033 was verified against live origin/main at
-- 1f0e4f46 (migrations 001-032) on 2026-12-26; the live open-PR list had no
-- migration claims. Existing project_file rows begin as one logical project
-- each. New discoveries receive the same stable one-to-one mapping through
-- project_file.project_id until explicit grouping/branch operations exist.

CREATE TABLE project (
    id TEXT PRIMARY KEY CHECK (length(id) BETWEEN 1 AND 128),
    display_name TEXT NOT NULL CHECK (length(display_name) > 0),
    created_at_ms INTEGER NOT NULL,
    updated_at_ms INTEGER NOT NULL
) STRICT;

ALTER TABLE project_file
    ADD COLUMN project_id TEXT REFERENCES project(id) ON DELETE RESTRICT;

INSERT INTO project (id, display_name, created_at_ms, updated_at_ms)
SELECT id, display_filename, created_at_ms, updated_at_ms
FROM project_file;

UPDATE project_file SET project_id = id;

CREATE INDEX project_file_project_id
    ON project_file (project_id, id);

CREATE TRIGGER project_file_create_default_project
AFTER INSERT ON project_file
WHEN NEW.project_id IS NULL
BEGIN
    INSERT INTO project (id, display_name, created_at_ms, updated_at_ms)
    VALUES (NEW.id, NEW.display_filename, NEW.created_at_ms, NEW.updated_at_ms);

    UPDATE project_file SET project_id = NEW.id WHERE id = NEW.id;
END;

CREATE TRIGGER project_file_project_id_required
BEFORE UPDATE OF project_id ON project_file
WHEN NEW.project_id IS NULL
BEGIN
    SELECT RAISE(ABORT, 'project_id_required');
END;

CREATE TABLE "release" (
    id TEXT PRIMARY KEY CHECK (length(id) BETWEEN 1 AND 128),
    title TEXT NOT NULL CHECK (length(trim(title)) BETWEEN 1 AND 200),
    kind TEXT NOT NULL CHECK (kind IN ('album', 'ep', 'soundtrack', 'collection')),
    notes TEXT NOT NULL DEFAULT '',
    archived_at_ms INTEGER CHECK (archived_at_ms IS NULL OR archived_at_ms >= 0),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0)
) STRICT;

CREATE INDEX release_archive_order
    ON "release" (archived_at_ms, created_at_ms, id);

CREATE TABLE release_track (
    id TEXT PRIMARY KEY CHECK (length(id) BETWEEN 1 AND 128),
    release_id TEXT NOT NULL REFERENCES "release"(id) ON DELETE CASCADE,
    project_id TEXT NOT NULL REFERENCES project(id) ON DELETE RESTRICT,
    rank_key INTEGER NOT NULL CHECK (rank_key BETWEEN 0 AND 9007199254740991),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0),
    UNIQUE (release_id, project_id),
    UNIQUE (release_id, rank_key)
) STRICT;

CREATE INDEX release_track_project
    ON release_track (project_id, release_id);
