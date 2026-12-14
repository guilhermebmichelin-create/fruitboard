-- Timestamped per-project journal with revision behavior (ROADMAP Phase 5 item 6).
-- Follows DATA_MODEL.md "Project management" (`journal_entry`): entries carry
-- their own journal timestamp (`occurred_at_ms`, the date the entry is about)
-- separately from the row's created time (`created_at_ms`), and every edit
-- appends a `journal_entry_revision` row so earlier versions stay readable.
-- The smallest honest identity the shipped schema owns is `project_file_id`
-- (the same keying as `project_board_state` in migration 012): until the
-- Phase 4 logical `project` entity exists, entries target the discovered file,
-- so every device path (file_location) of that file shares the journal and
-- rescans, which publish the same `project_file` row, never touch it.
--
-- Document version 1 is plain text only: `body` holds the entry text, no
-- markup is stored or rendered, so the sanitization rule for v1 is "text
-- only, bounded, no NUL" (enforced in the storage writer and again in the
-- desktop command). `plain_text` mirrors the body at write time as the
-- derived search document; no FTS index reads it yet. All timestamps are UTC
-- Unix milliseconds; `created_at_ms` never changes after the insert while
-- `updated_at_ms` advances on every content revision.
--
-- Migration number note: 013 is already claimed by open PR #472 (and
-- shipped by merged PR #471), and 014 is shipped by merged PR #475, so this
-- migration is numbered 015 on this branch. The ledger runner is positional,
-- and on this branch it lands as ledger version 15, matching its file number,
-- so no resequencing is needed for this entry.
CREATE TABLE journal_entry (
    id TEXT PRIMARY KEY CHECK (length(id) > 0),
    project_file_id TEXT NOT NULL REFERENCES project_file(id) ON DELETE CASCADE,
    occurred_at_ms INTEGER NOT NULL CHECK (occurred_at_ms >= 0),
    body TEXT NOT NULL CHECK (length(body) <= 20000),
    plain_text TEXT NOT NULL CHECK (length(plain_text) <= 20000),
    document_version INTEGER NOT NULL CHECK (document_version = 1),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0)
) STRICT;

CREATE TABLE journal_entry_revision (
    id TEXT PRIMARY KEY CHECK (length(id) > 0),
    journal_entry_id TEXT NOT NULL REFERENCES journal_entry(id) ON DELETE CASCADE,
    revision_number INTEGER NOT NULL CHECK (revision_number >= 1),
    body TEXT NOT NULL CHECK (length(body) <= 20000),
    plain_text TEXT NOT NULL CHECK (length(plain_text) <= 20000),
    occurred_at_ms INTEGER NOT NULL CHECK (occurred_at_ms >= 0),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    UNIQUE (journal_entry_id, revision_number)
) STRICT;

CREATE INDEX journal_entry_project_occurred
    ON journal_entry (project_file_id, occurred_at_ms, id);

CREATE INDEX journal_entry_revision_entry_number
    ON journal_entry_revision (journal_entry_id, revision_number);
