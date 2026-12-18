import { DatabaseSync } from "node:sqlite";
import type { ProjectNote } from "./contracts";
import { hasNoteSearch } from "./noteSearch";
import { parseProjectNoteBody, type NoteInline } from "./projectNoteFormat";

const textOf = (content: readonly NoteInline[]) =>
  content.map((item) => item.text).join("");

function visibleText(
  note: Pick<ProjectNote, "title" | "body" | "documentVersion">,
) {
  const body =
    note.documentVersion === 1
      ? note.body
      : parseProjectNoteBody(note.body, note.documentVersion)
          .map((block) => {
            if (block.kind === "heading") return textOf(block.content);
            return (block.kind === "paragraph" ? block.lines : block.items)
              .map(textOf)
              .join("\n");
          })
          .join("\n");
  return `${note.title}\n\n${body}`;
}

// These adapters run only in Node tests. Use SQLite's tokenizer so fake
// fixtures follow the same Unicode, accent, and punctuation rules as native.
let tokenize: ((text: string) => Set<string>) | undefined;
function noteTokens(text: string): Set<string> {
  if (tokenize === undefined) {
    const database = new DatabaseSync(":memory:");
    database.exec(`
      CREATE VIRTUAL TABLE token_input USING fts5(body, tokenize = 'unicode61');
      CREATE VIRTUAL TABLE tokens USING fts5vocab(token_input, instance);
    `);
    const insert = database.prepare("INSERT INTO token_input VALUES (?)");
    const terms = database.prepare("SELECT DISTINCT term FROM tokens");
    const clear = database.prepare("DELETE FROM token_input");
    tokenize = (value) => {
      insert.run(value);
      try {
        return new Set(terms.all().map((row) => String(row["term"])));
      } finally {
        clear.run();
      }
    };
  }
  return tokenize(text);
}

export function createFakeProjectNoteSearch() {
  const current = new Map<string, string>();
  let revision = 0;
  return {
    get revision() {
      return revision;
    },
    set(
      note: Pick<
        ProjectNote,
        "projectFileId" | "title" | "body" | "documentVersion"
      >,
    ) {
      if (note.title === "" && note.body === "") {
        if (!current.delete(note.projectFileId)) return;
      } else {
        current.set(note.projectFileId, visibleText(note));
      }
      revision += 1;
    },
    matches(query: string | undefined): (projectFileId: string) => boolean {
      if (query === undefined || !hasNoteSearch(query)) return () => true;
      const terms = [...noteTokens(query)];
      if (terms.length === 0) return () => false;
      return (projectFileId) => {
        const text = current.get(projectFileId);
        if (text === undefined) return false;
        const words = noteTokens(text);
        return terms.every((term) => words.has(term));
      };
    },
  };
}
