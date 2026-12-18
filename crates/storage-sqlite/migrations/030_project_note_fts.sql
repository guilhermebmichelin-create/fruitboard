-- The current note's native-derived projection already includes its title.
CREATE VIRTUAL TABLE project_note_fts USING fts5(plain_text, tokenize = 'unicode61');

CREATE TABLE project_note_search_revision (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    revision INTEGER NOT NULL CHECK (revision >= 0)
) STRICT;

INSERT INTO project_note_search_revision (singleton, revision) VALUES (1, 0);

CREATE TRIGGER project_note_fts_insert AFTER INSERT ON project_note BEGIN
    INSERT INTO project_note_fts (rowid, plain_text) VALUES (new.rowid, new.plain_text);
    UPDATE project_note_search_revision SET revision = revision + 1 WHERE singleton = 1;
END;

CREATE TRIGGER project_note_fts_update AFTER UPDATE ON project_note BEGIN
    DELETE FROM project_note_fts WHERE rowid = old.rowid;
    INSERT INTO project_note_fts (rowid, plain_text) VALUES (new.rowid, new.plain_text);
    UPDATE project_note_search_revision SET revision = revision + 1 WHERE singleton = 1;
END;

CREATE TRIGGER project_note_fts_delete AFTER DELETE ON project_note BEGIN
    DELETE FROM project_note_fts WHERE rowid = old.rowid;
    UPDATE project_note_search_revision SET revision = revision + 1 WHERE singleton = 1;
END;

INSERT INTO project_note_fts (rowid, plain_text) SELECT rowid, plain_text FROM project_note;
INSERT INTO project_note_fts (project_note_fts) VALUES ('integrity-check');
