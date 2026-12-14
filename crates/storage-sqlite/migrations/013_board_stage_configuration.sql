-- Custom board workflow stages (migration 013).
--
-- SQLite cannot drop NOT NULL from workflow_stage.built_in_key in place, so
-- this rebuilds workflow_stage with built_in_key nullable and copies every
-- row verbatim (ids, names, rank keys, flags). project_board_state is not
-- rebuilt: its rows keep pointing at the same stage ids, which the new table
-- carries over unchanged.
--
-- Migrations run in a single transaction with foreign-key enforcement
-- disabled by the migration runner (the SQLite table-rebuild procedure),
-- and integrity validation runs a foreign-key check before commit. That is
-- what lets the old parent table be dropped while project_board_state rows
-- still reference it; a failed check aborts the whole migration.
--
-- built_in_key stays UNIQUE. SQLite treats NULLs as distinct, so any number
-- of custom stages can carry NULL while the five seeded built-ins keep their
-- stable ids and keys. Renaming a stage only updates its name, so a built-in
-- key can never be perturbed by a rename.
CREATE TABLE workflow_stage_new (
    id TEXT PRIMARY KEY CHECK (length(id) > 0),
    name TEXT NOT NULL CHECK (length(name) > 0),
    rank_key INTEGER NOT NULL UNIQUE CHECK (rank_key >= 0),
    built_in_key TEXT UNIQUE CHECK (
        built_in_key IS NULL OR length(built_in_key) > 0
    ),
    is_terminal INTEGER NOT NULL CHECK (is_terminal IN (0, 1)),
    is_archived_stage INTEGER NOT NULL CHECK (is_archived_stage IN (0, 1))
) STRICT;

INSERT INTO workflow_stage_new
    (id, name, rank_key, built_in_key, is_terminal, is_archived_stage)
SELECT id, name, rank_key, built_in_key, is_terminal, is_archived_stage
FROM workflow_stage;

DROP TABLE workflow_stage;
ALTER TABLE workflow_stage_new RENAME TO workflow_stage;

-- Idempotent re-seed guard: on a normal v12 database every row already
-- exists and IGNORE keeps the (possibly renamed) rows untouched.
INSERT OR IGNORE INTO workflow_stage
    (id, name, rank_key, built_in_key, is_terminal, is_archived_stage)
VALUES
    ('ws_idea', 'ideia', 0, 'idea', 0, 0),
    ('ws_sketch', 'esboço', 1, 'sketch', 0, 0),
    ('ws_arrangement', 'arranjo', 2, 'arrangement', 0, 0),
    ('ws_mix', 'mix', 3, 'mix', 0, 0),
    ('ws_finished', 'finalizada', 4, 'finished', 1, 0);
