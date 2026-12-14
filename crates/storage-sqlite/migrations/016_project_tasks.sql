-- Ordered tasks/checklists per project with a completion summary
-- (ROADMAP Phase 5 item 7).
-- Follows DATA_MODEL.md "Project management" (`task`): per-project ordered
-- rows with a title, notes, completion timestamp, due date, and rank key.
-- Category is deferred there, so no category column exists here; stable
-- string IDs keep it additive later. The logical `project` entity does not
-- exist yet, so the interim key is `project_file_id` (the same keying as
-- `project_board_state` in migration 012 and the note/journal slices):
-- until the Phase 4 logical `project` entity exists, tasks target the
-- discovered file, so every device path (file_location) of that file shares
-- the checklist and rescans, which publish the same `project_file` row,
-- never touch it. Deleting the file row cascades its tasks away.
--
-- Ordering is an explicit dense `rank_key` (0, 1, 2, ...) per project. New
-- tasks append after the current maximum; reorder rewrites the whole
-- project's ranks in one transaction. Deletes leave ranks sparse; ordering
-- by `(rank_key, id)` stays correct without compaction. The completion
-- summary is a query, not a stored value: total and completed counts per
-- project, derived from `completed_at_ms`.
--
-- Title is required plain text (stored trimmed, at most 200 characters,
-- mirroring the note heading bound); `notes` is optional plain text (at
-- most 2000 characters). Both forbid NUL. `due_date_ms` is an optional UTC
-- Unix-millisecond instant (the client date field is interpreted as UTC
-- midnight so it round-trips as the same calendar day). `created_at_ms`
-- never changes after insert; `updated_at_ms` advances on every content
-- mutation, including reorder.
--
-- Migration number note: 013 is taken by #471 (merged), 014 by #475
-- (merged), and 015 by #480 (merged), so this migration is numbered 016.
-- All predecessors have landed: this is the final ledger version 16 with
-- no SQL changes and no resequencing needed. (Open PR #482 carries a
-- conflicting 016 for the timeline slice; it resequences after this lands.)
CREATE TABLE project_task (
    id TEXT PRIMARY KEY CHECK (length(id) > 0),
    project_file_id TEXT NOT NULL REFERENCES project_file(id) ON DELETE CASCADE,
    title TEXT NOT NULL CHECK (length(title) >= 1 AND length(title) <= 200),
    notes TEXT NOT NULL DEFAULT '' CHECK (length(notes) <= 2000),
    completed_at_ms INTEGER CHECK (completed_at_ms IS NULL OR completed_at_ms >= 0),
    due_date_ms INTEGER CHECK (due_date_ms IS NULL OR due_date_ms >= 0),
    rank_key INTEGER NOT NULL CHECK (rank_key >= 0),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0)
) STRICT;

CREATE INDEX project_task_project_rank
    ON project_task (project_file_id, rank_key, id);

CREATE INDEX project_task_project_completed
    ON project_task (project_file_id, completed_at_ms);
