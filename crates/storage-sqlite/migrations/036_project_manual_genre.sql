-- Manual Genre choices per logical project (releases follow-up step 4).
-- Numbered 036 after checking main held 001-035 (035_release_audio_and_undo)
-- and no open PR claimed a migration when this slice was prepared. It stays
-- last positionally after 035.
--
-- Manual choices are stored separately from ordinary Tags: one row per
-- normalized choice on the logical project, so they survive current-version
-- switches. The FLP Genre saved in the current version's metadata snapshot
-- wins while present (owner answer Q8/D13, 2026-12-27); manual choices stay
-- underneath and become effective again when the file supplies no genre.
-- Display and normalized forms are trimmed, 1..=80 characters, with no
-- control characters; the writer enforces the same bounds (see genre.rs).

CREATE TABLE project_manual_genre (
    project_id TEXT NOT NULL REFERENCES project(id) ON DELETE CASCADE,
    normalized_name TEXT NOT NULL CHECK (length(normalized_name) BETWEEN 1 AND 80),
    display_name TEXT NOT NULL CHECK (length(display_name) BETWEEN 1 AND 80),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    PRIMARY KEY (project_id, normalized_name)
) STRICT;
