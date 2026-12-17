-- Phase 5 notes slice 1 (NQ-10, option J3): two-stage journal deletion.
--
-- Stage 1 moves an entry to journal history by stamping `deleted_at_ms`;
-- the entry row and every `journal_entry_revision` row stay in the active
-- database and remain restorable. Stage 2 either removes one older revision
-- (without renumbering the others or changing the current snapshot) or
-- purges a deleted entry together with all remaining revisions. Both history
-- removals apply only to the active database with no UI undo; earlier schema
-- backups stay intact and can bring removed text back on restore.
--
-- Existing rows are active entries, so the new nullable column starts NULL.
-- Journal entries and revisions never create `activity_event` rows.
--
-- Numbered 025: live origin/main held 001-024 (024 is the max) and no open PR
-- held a migration when this slice was prepared. The sibling project-note
-- revisions slice reserves 026. This migration stays last positionally after
-- 024.

ALTER TABLE journal_entry
    ADD COLUMN deleted_at_ms INTEGER CHECK (
        deleted_at_ms IS NULL OR deleted_at_ms >= 0
    );

CREATE INDEX journal_entry_project_deleted_occurred
    ON journal_entry (project_file_id, deleted_at_ms, occurred_at_ms, id);
