-- Per-release audio requirement and removal undo for release tracks.
-- Numbered 035 after checking main held 001-034 (034_release_versions) and no
-- open PR claimed a migration when this slice was prepared. It stays last
-- positionally after 034.
--
-- Owner answers 2026-12-27 (D7): requiring confirmed audio is per release and
-- initially off, so existing releases default to 0 and an audio-less ready
-- track stays ready. The Q2 answer (a present suggested export satisfies the
-- requirement when confirmed audio is missing) is read logic over the
-- existing export_association states, not a schema change to associations.

ALTER TABLE "release"
    ADD COLUMN requires_audio INTEGER NOT NULL DEFAULT 0 CHECK (requires_audio IN (0, 1));

-- One-slot-per-membership stash of a removed track. Removing a membership
-- snapshots its stable ID, rank, stamps and album-version rows here in the
-- same transaction as the delete, so an immediate undo can restore the exact
-- prior position and version choices instead of appending a new track at the
-- end. A later re-add appends normally; undo then conflicts while a live
-- membership exists, and a later removal overwrites the stash.
CREATE TABLE release_track_removal (
    release_id TEXT NOT NULL REFERENCES "release"(id) ON DELETE CASCADE,
    project_id TEXT NOT NULL REFERENCES project(id) ON DELETE CASCADE,
    track_id TEXT NOT NULL,
    rank_key INTEGER NOT NULL CHECK (rank_key BETWEEN 0 AND 9007199254740991),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0),
    removed_at_ms INTEGER NOT NULL CHECK (removed_at_ms >= 0),
    PRIMARY KEY (release_id, project_id)
) STRICT;

CREATE TABLE release_track_removal_version (
    release_id TEXT NOT NULL,
    project_id TEXT NOT NULL,
    project_file_id TEXT NOT NULL REFERENCES project_file(id) ON DELETE RESTRICT,
    is_selected INTEGER NOT NULL DEFAULT 0 CHECK (is_selected IN (0, 1)),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    PRIMARY KEY (release_id, project_id, project_file_id),
    FOREIGN KEY (release_id, project_id)
        REFERENCES release_track_removal (release_id, project_id) ON DELETE CASCADE
) STRICT;
