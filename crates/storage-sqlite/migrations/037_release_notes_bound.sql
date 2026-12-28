-- Release liner-notes bound at the SQLite layer (releases follow-up step 6).
-- Numbered 037 after checking live origin/main held 001-036 (036 added by
-- PR #825) on 2026-12-28; the live open PRs (#835, #836) are docs-only and
-- claim no migration. It stays last positionally after 036.
--
-- Owner answer Q7/RL-2b (2026-12-27): liner notes up to 20,000 UTF-16 units;
-- over-limit saves are rejected with the draft intact. The Rust writers
-- (storage and native command validation) already enforce the exact UTF-16
-- bound, so every row a supported build could have written has at most
-- 20,000 characters (UTF-16 units are never fewer than characters) and the
-- copy below cannot trip the new check. This rebuild adds the matching
-- SQLite-side check as defense in depth, following the project_note
-- precedent (migrations 014/028): `length()` counts characters, so the
-- database bound is deliberately the looser character bound underneath the
-- exact UTF-16 rule in Rust.
--
-- The "release" table is rebuilt because SQLite cannot add a CHECK to an
-- existing column. The migration runner executes with foreign-key
-- enforcement disabled and validates integrity (including a foreign-key
-- check) before commit, as in migration 028; release_track and
-- release_track_removal keep referencing the same release IDs.
CREATE TABLE "release_new" (
    id TEXT PRIMARY KEY CHECK (length(id) BETWEEN 1 AND 128),
    title TEXT NOT NULL CHECK (length(trim(title)) BETWEEN 1 AND 200),
    kind TEXT NOT NULL CHECK (kind IN ('album', 'ep', 'soundtrack', 'collection')),
    notes TEXT NOT NULL DEFAULT '' CHECK (length(notes) <= 20000),
    archived_at_ms INTEGER CHECK (archived_at_ms IS NULL OR archived_at_ms >= 0),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0),
    requires_audio INTEGER NOT NULL DEFAULT 0 CHECK (requires_audio IN (0, 1))
) STRICT;

INSERT INTO "release_new"
    (id, title, kind, notes, archived_at_ms, created_at_ms, updated_at_ms,
     requires_audio)
SELECT id, title, kind, notes, archived_at_ms, created_at_ms, updated_at_ms,
       requires_audio
FROM "release";

DROP TABLE "release";
ALTER TABLE "release_new" RENAME TO "release";

CREATE INDEX release_archive_order
    ON "release" (archived_at_ms, created_at_ms, id);
