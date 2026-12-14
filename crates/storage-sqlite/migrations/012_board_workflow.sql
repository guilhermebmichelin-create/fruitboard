-- Board workflow stages and per-file manual state (v1 minimal slice).
-- Follows DATA_MODEL.md "Identity and workflow" + "Provenance and effective values":
-- manual stage/progress live on the domain side (keyed here by project_file_id
-- as the smallest honest identity the shipped schema owns), extracted facts
-- stay in immutable metadata_snapshot payloads and are never mixed into these
-- columns. Progress is never inferred from BPM, counts, or FL time.
CREATE TABLE workflow_stage (
    id TEXT PRIMARY KEY CHECK (length(id) > 0),
    name TEXT NOT NULL CHECK (length(name) > 0),
    rank_key INTEGER NOT NULL UNIQUE CHECK (rank_key >= 0),
    built_in_key TEXT NOT NULL UNIQUE CHECK (length(built_in_key) > 0),
    is_terminal INTEGER NOT NULL CHECK (is_terminal IN (0, 1)),
    is_archived_stage INTEGER NOT NULL CHECK (is_archived_stage IN (0, 1))
) STRICT;

-- One manual cell per logical file. project_file is the closest shipped
-- identity to DATA_MODEL.md's project: one row groups all device paths
-- (file_location) for the same discovered file, so stage/progress set here
-- is shared across hardlink aliases while presence stays per path.
-- Deleting the file row removes its manual cell; deleting a stage that is
-- still referenced is rejected (RESTRICT) until a replacement is supplied.
CREATE TABLE project_board_state (
    project_file_id TEXT PRIMARY KEY REFERENCES project_file(id) ON DELETE CASCADE,
    workflow_stage_id TEXT NOT NULL REFERENCES workflow_stage(id) ON DELETE RESTRICT,
    progress_percent INTEGER CHECK (
        progress_percent IS NULL OR (progress_percent BETWEEN 0 AND 100)
    )
) STRICT;

CREATE INDEX project_board_state_stage
    ON project_board_state (workflow_stage_id);

-- Stable seeded stages, idempotent on re-run (INSERT OR IGNORE). IDs and
-- built-in keys are stable; names are the Portuguese product labels.
-- Rank follows the sequencer-lane column order: ideia, esboco, arranjo, mix,
-- finalizada. Only the last lane is terminal. None is an archived stage.
INSERT OR IGNORE INTO workflow_stage
    (id, name, rank_key, built_in_key, is_terminal, is_archived_stage)
VALUES
    ('ws_idea', 'ideia', 0, 'idea', 0, 0),
    ('ws_sketch', 'esboço', 1, 'sketch', 0, 0),
    ('ws_arrangement', 'arranjo', 2, 'arrangement', 0, 0),
    ('ws_mix', 'mix', 3, 'mix', 0, 0),
    ('ws_finished', 'finalizada', 4, 'finished', 1, 0);
