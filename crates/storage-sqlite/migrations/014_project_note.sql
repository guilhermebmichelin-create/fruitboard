-- Persistent structured project note (ROADMAP Phase 5 item 5).
-- Follows DATA_MODEL.md "Project management" (`project_note`): one main note
-- per project, versioned document, derived plain text for search, and a
-- sanitization schema version (`document_version`). The smallest honest
-- identity the shipped schema owns is `project_file_id` (the same keying as
-- `project_board_state` in migration 012): until the Phase 4 logical
-- `project` entity exists, the note targets the discovered file, so every
-- device path (file_location) of that file shares the note and rescans,
-- which publish the same `project_file` row, never touch it.
--
-- Document version 1 is plain text only: `title` is the heading and `body`
-- is the text below it. No HTML or markup is stored or rendered, so the
-- sanitization rule for v1 is "text only, bounded, no NUL" (enforced in the
-- storage writer and again in the desktop command). `plain_text` is derived
-- from title + body at write time for future search; no FTS index reads it
-- yet. `updated_at_ms` is UTC Unix milliseconds, replaced on every save.
--
-- Migration number note: 013 was claimed by PR #471 (landed first as
-- board_stage_configuration), so this migration is numbered 014 and is
-- ledger version 14 after it.
CREATE TABLE project_note (
    project_file_id TEXT PRIMARY KEY REFERENCES project_file(id) ON DELETE CASCADE,
    title TEXT NOT NULL CHECK (length(title) <= 200),
    body TEXT NOT NULL CHECK (length(body) <= 20000),
    plain_text TEXT NOT NULL CHECK (length(plain_text) <= 20202),
    document_version INTEGER NOT NULL CHECK (document_version = 1),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0)
) STRICT;
