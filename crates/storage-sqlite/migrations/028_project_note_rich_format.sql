-- Phase 5 notes slice 3 (NQ-1 through NQ-3): rich formatting for the main
-- project note body. Document v2 stores a bounded Markdown subset as
-- canonical source text in the existing `body` column: paragraphs and
-- line breaks, one heading level (`## ` lines), bold (`**`), italic
-- (`*`), and flat bulleted (`- `) and numbered (`1. `) lists. The separate
-- plain `title` (at most 200 characters) is unchanged. No links, images,
-- code, quotes, nested lists, checklists, or HTML are syntax: they stay
-- literal text and are never rendered as HTML or active links. Journal
-- entries and task text stay plain-text v1 (NQ-2). Full-text search is
-- slice 4 and is not part of this migration.
--
-- Migration 014 fixed `document_version = 1` and migration 026 repeated
-- that check on `project_note_revision`, so both tables are rebuilt with
-- `document_version IN (1, 2)`. The v2 stored-body bound is 40,000
-- characters and the derived `plain_text` bound is 40,202 (200 title +
-- 2 separator + 40,000). The body bound is deliberately twice the v1
-- 20,000 bound: escaping a v1 body into literal v2 text at most doubles
-- its length (see below), so every maximum-length v1 note converts
-- without truncation. Existing v1 snapshot rows are copied verbatim --
-- earlier snapshots are never rewritten -- and keep satisfying the
-- relaxed checks.
--
-- Conversion of the populated current note: each v1 body is escaped into
-- literal v2 text with the same algorithm the storage writer uses on
-- restore (`escape_v1_project_note_body` in
-- `crates/storage-sqlite/src/board.rs`):
--   1. double every backslash;
--   2. escape every asterisk as `\*`;
--   3. insert a backslash before the first character of any line that
--      starts a heading (`## ` -> `\## `), a bullet (`- ` -> `\- `), or
--      a digit (`12. x` -> `\12. x`). Each step-3 update prefixes a
--      newline so start-of-body counts as a line start, then strips it.
-- The visible text is unchanged: the v2 parser resolves those escapes
-- back to the literal characters, so `plain_text` is copied verbatim,
-- `updated_at_ms` is preserved, and a literal `##` stays visible. The
-- formatting upgrade is recorded as one new revision per populated note
-- (`note-revision-v2-upgrade:<project_file_id>`, next revision number,
-- created at the note's existing `updated_at_ms`) storing the escaped
-- body at document version 2; every v1 snapshot stays untouched.
-- Cleared notes (a clear revision and no current row) and never-saved
-- notes get no upgrade revision: their empty state needs no conversion,
-- and restoring an older v1 snapshot later still converts it literally
-- at the storage restore boundary.
--
-- The staged conversion lives in a TEMP table that is dropped at the end
-- of the migration, so the escaped text feeds both the current row and
-- the upgrade revision from one source. Migrations run in one
-- transaction with foreign-key enforcement disabled by the runner (the
-- SQLite table-rebuild procedure, as in migration 013) and validated
-- before commit.
--
-- Migration number note: this file was prepared while live origin/main
-- held 001-026 and open PR #570 claimed 027 for plugin-inventory storage,
-- so it is numbered 028 and never collides with 027. PR #570 has since
-- landed as ledger version 27, so this migration applies positionally after
-- 027 as ledger version 28, with no SQL change.
CREATE TEMP TABLE project_note_v2_upgrade (
    project_file_id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    body TEXT NOT NULL,
    plain_text TEXT NOT NULL,
    updated_at_ms INTEGER NOT NULL,
    revision_number INTEGER NOT NULL
) STRICT;

INSERT INTO project_note_v2_upgrade
    (project_file_id, title, body, plain_text, updated_at_ms, revision_number)
SELECT
    project_file_id,
    title,
    body,
    plain_text,
    updated_at_ms,
    (
        SELECT COALESCE(MAX(revision_number), 0) + 1
        FROM project_note_revision
        WHERE project_note_revision.project_file_id =
            project_note.project_file_id
    )
FROM project_note;

-- Step 1: double every backslash, then step 2: escape every asterisk.
UPDATE project_note_v2_upgrade SET body = replace(body, '\', '\\');
UPDATE project_note_v2_upgrade SET body = replace(body, '*', '\*');
-- Step 3: escape line-start triggers (the prefixed newline makes
-- start-of-body a line start; `substr(..., 2)` drops it again).
UPDATE project_note_v2_upgrade
SET body = substr(
    replace(char(10) || body, char(10) || '## ', char(10) || '\## '),
    2
);
UPDATE project_note_v2_upgrade
SET body = substr(
    replace(char(10) || body, char(10) || '- ', char(10) || '\- '),
    2
);
UPDATE project_note_v2_upgrade
SET body = substr(replace(char(10) || body, char(10) || '0', char(10) || '\0'), 2);
UPDATE project_note_v2_upgrade
SET body = substr(replace(char(10) || body, char(10) || '1', char(10) || '\1'), 2);
UPDATE project_note_v2_upgrade
SET body = substr(replace(char(10) || body, char(10) || '2', char(10) || '\2'), 2);
UPDATE project_note_v2_upgrade
SET body = substr(replace(char(10) || body, char(10) || '3', char(10) || '\3'), 2);
UPDATE project_note_v2_upgrade
SET body = substr(replace(char(10) || body, char(10) || '4', char(10) || '\4'), 2);
UPDATE project_note_v2_upgrade
SET body = substr(replace(char(10) || body, char(10) || '5', char(10) || '\5'), 2);
UPDATE project_note_v2_upgrade
SET body = substr(replace(char(10) || body, char(10) || '6', char(10) || '\6'), 2);
UPDATE project_note_v2_upgrade
SET body = substr(replace(char(10) || body, char(10) || '7', char(10) || '\7'), 2);
UPDATE project_note_v2_upgrade
SET body = substr(replace(char(10) || body, char(10) || '8', char(10) || '\8'), 2);
UPDATE project_note_v2_upgrade
SET body = substr(replace(char(10) || body, char(10) || '9', char(10) || '\9'), 2);

CREATE TABLE project_note_revision_new (
    id TEXT PRIMARY KEY CHECK (length(id) > 0),
    project_file_id TEXT NOT NULL REFERENCES project_file(id) ON DELETE CASCADE,
    revision_number INTEGER NOT NULL CHECK (revision_number >= 1),
    title TEXT NOT NULL CHECK (length(title) <= 200),
    body TEXT NOT NULL CHECK (length(body) <= 40000),
    plain_text TEXT NOT NULL CHECK (length(plain_text) <= 40202),
    document_version INTEGER NOT NULL CHECK (document_version IN (1, 2)),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    UNIQUE (project_file_id, revision_number)
) STRICT;

INSERT INTO project_note_revision_new
    (id, project_file_id, revision_number, title, body, plain_text,
     document_version, created_at_ms)
SELECT
    id, project_file_id, revision_number, title, body, plain_text,
    document_version, created_at_ms
FROM project_note_revision;

INSERT INTO project_note_revision_new
    (id, project_file_id, revision_number, title, body, plain_text,
     document_version, created_at_ms)
SELECT
    'note-revision-v2-upgrade:' || project_file_id,
    project_file_id,
    revision_number,
    title,
    body,
    plain_text,
    2,
    updated_at_ms
FROM project_note_v2_upgrade;

DROP TABLE project_note_revision;
ALTER TABLE project_note_revision_new RENAME TO project_note_revision;

CREATE INDEX project_note_revision_project_number
    ON project_note_revision (project_file_id, revision_number DESC);

CREATE TABLE project_note_new (
    project_file_id TEXT PRIMARY KEY REFERENCES project_file(id) ON DELETE CASCADE,
    title TEXT NOT NULL CHECK (length(title) <= 200),
    body TEXT NOT NULL CHECK (length(body) <= 40000),
    plain_text TEXT NOT NULL CHECK (length(plain_text) <= 40202),
    document_version INTEGER NOT NULL CHECK (document_version IN (1, 2)),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0)
) STRICT;

INSERT INTO project_note_new
    (project_file_id, title, body, plain_text, document_version, updated_at_ms)
SELECT
    project_file_id,
    title,
    body,
    plain_text,
    2,
    updated_at_ms
FROM project_note_v2_upgrade;

DROP TABLE project_note;
ALTER TABLE project_note_new RENAME TO project_note;

DROP TABLE project_note_v2_upgrade;
