/**
 * The bounded Markdown subset stored in project note bodies
 * (document version 2, migration 028; NQ-1/NQ-2). This parser is the
 * client mirror of the native derivation in
 * `crates/storage-sqlite/src/board.rs`: both implement the same subset,
 * the same scan rules, and the same test vectors.
 *
 * Supported syntax, and nothing else:
 * - paragraphs and line breaks (consecutive lines join with a break),
 * - one heading level: lines starting with `## `,
 * - bold with `**...**` and italic with `*...*` (same line only, the
 *   opening marker may not be followed by whitespace, the closing
 *   marker may not be preceded by whitespace, emphasis never nests --
 *   markers inside emphasis stay literal text),
 * - flat bulleted lists (`- ` lines) and flat numbered lists
 *   (`<digits>. ` lines); no indentation, nesting, or checklists.
 *
 * Everything else is literal text: links, bare URLs, images, HTML,
 * code ticks/spans/blocks, blockquotes, `#`/`###` headings, and
 * underscores. Nothing here ever produces a link, an image, or raw
 * HTML; rendering maps these nodes to plain React elements and text.
 * A backslash before `\`, `*`, `#`, `-`, `.`, or an ASCII digit renders
 * that next character literally (this is how migrated v1 text keeps a
 * literal `##` or leading digit visible); a backslash before anything
 * else stays a literal backslash.
 */

export type NoteInline =
  | { readonly kind: "text"; readonly text: string }
  | { readonly kind: "bold"; readonly text: string }
  | { readonly kind: "italic"; readonly text: string };

export type NoteBlock =
  | { readonly kind: "heading"; readonly content: readonly NoteInline[] }
  | {
      readonly kind: "paragraph";
      readonly lines: readonly (readonly NoteInline[])[];
    }
  | {
      readonly kind: "bulletList";
      readonly items: readonly (readonly NoteInline[])[];
    }
  | {
      readonly kind: "numberedList";
      readonly items: readonly (readonly NoteInline[])[];
    };

const isEscapable = (character: string): boolean =>
  character === "\\" ||
  character === "*" ||
  character === "#" ||
  character === "-" ||
  character === "." ||
  (character >= "0" && character <= "9");

/**
 * Matches Rust `char::is_whitespace` (Unicode White_Space). JavaScript's
 * `\s` also matches U+FEFF, which Rust does not treat as whitespace.
 */
const isWhitespace = (character: string): boolean =>
  /[\t\n\v\f\r \u0085\u00a0\u1680\u2000-\u200a\u2028\u2029\u202f\u205f\u3000]/u.test(
    character,
  );

/** Resolves backslash escapes to their literal characters. */
function resolveEscapes(characters: readonly string[]): string {
  let resolved = "";
  let index = 0;
  while (index < characters.length) {
    const character = characters[index]!;
    if (
      character === "\\" &&
      index + 1 < characters.length &&
      isEscapable(characters[index + 1]!)
    ) {
      resolved += characters[index + 1];
      index += 2;
    } else {
      resolved += character;
      index += 1;
    }
  }
  return resolved;
}

/**
 * Finds the closing `**` for a bold span starting at `from`: escaped
 * pairs are skipped, an immediately empty candidate is skipped, and a
 * candidate directly preceded by whitespace does not close.
 */
function findBoldClose(
  characters: readonly string[],
  from: number,
): number | null {
  let index = from;
  while (index < characters.length) {
    if (
      characters[index] === "\\" &&
      index + 1 < characters.length &&
      isEscapable(characters[index + 1]!)
    ) {
      index += 2;
      continue;
    }
    if (characters[index] === "*" && characters[index + 1] === "*") {
      if (index > from && !isWhitespace(characters[index - 1]!)) {
        return index;
      }
      index += 2;
      continue;
    }
    index += 1;
  }
  return null;
}

/**
 * Finds the closing single `*` for an italic span starting at `from`:
 * escaped asterisks are skipped, `**` pairs stay literal content, an
 * immediately empty candidate is skipped, and a candidate directly
 * preceded by whitespace does not close.
 */
function findItalicClose(
  characters: readonly string[],
  from: number,
): number | null {
  let index = from;
  while (index < characters.length) {
    if (
      characters[index] === "\\" &&
      index + 1 < characters.length &&
      isEscapable(characters[index + 1]!)
    ) {
      index += 2;
      continue;
    }
    if (characters[index] === "*") {
      if (characters[index + 1] === "*") {
        index += 2;
        continue;
      }
      if (index > from && !isWhitespace(characters[index - 1]!)) {
        return index;
      }
    }
    index += 1;
  }
  return null;
}

/** Parses one line of v2 source into inline nodes. */
export function parseNoteInline(text: string): readonly NoteInline[] {
  const characters = Array.from(text);
  const nodes: NoteInline[] = [];
  const pushText = (value: string): void => {
    if (value === "") return;
    const last = nodes[nodes.length - 1];
    if (last?.kind === "text") {
      nodes[nodes.length - 1] = { kind: "text", text: last.text + value };
    } else {
      nodes.push({ kind: "text", text: value });
    }
  };
  let index = 0;
  while (index < characters.length) {
    const character = characters[index]!;
    if (
      character === "\\" &&
      index + 1 < characters.length &&
      isEscapable(characters[index + 1]!)
    ) {
      pushText(characters[index + 1]!);
      index += 2;
      continue;
    }
    if (
      character === "*" &&
      characters[index + 1] === "*" &&
      index + 2 < characters.length &&
      !isWhitespace(characters[index + 2]!)
    ) {
      const close = findBoldClose(characters, index + 2);
      if (close !== null) {
        nodes.push({
          kind: "bold",
          text: resolveEscapes(characters.slice(index + 2, close)),
        });
        index = close + 2;
        continue;
      }
      pushText("**");
      index += 2;
      continue;
    }
    if (
      character === "*" &&
      characters[index + 1] !== undefined &&
      characters[index + 1] !== "*" &&
      index + 1 < characters.length &&
      !isWhitespace(characters[index + 1]!)
    ) {
      const close = findItalicClose(characters, index + 1);
      if (close !== null) {
        nodes.push({
          kind: "italic",
          text: resolveEscapes(characters.slice(index + 1, close)),
        });
        index = close + 1;
        continue;
      }
    }
    pushText(character);
    index += 1;
  }
  return nodes;
}

const numberedListMarker = /^(\d+)\. /;

/**
 * Parses a stored note body into blocks. Document version 1 bodies are
 * plain text: every line is literal paragraph text with no marker or
 * inline parsing, so the visible rendering is exactly the v1 text.
 * Any other version parses the v2 subset above.
 */
export function parseProjectNoteBody(
  body: string,
  documentVersion: number,
): readonly NoteBlock[] {
  const lines = body
    .split("\n")
    .map((line) => (line.endsWith("\r") ? line.slice(0, -1) : line));
  const blocks: NoteBlock[] = [];
  let paragraph: (readonly NoteInline[])[] | null = null;
  let list: {
    readonly kind: "bulletList" | "numberedList";
    items: (readonly NoteInline[])[];
  } | null = null;

  const flushParagraph = (): void => {
    if (paragraph !== null && paragraph.length > 0) {
      blocks.push({ kind: "paragraph", lines: paragraph });
    }
    paragraph = null;
  };
  const flushList = (): void => {
    if (list !== null && list.items.length > 0) {
      blocks.push({ kind: list.kind, items: list.items });
    }
    list = null;
  };
  const flushAll = (): void => {
    flushParagraph();
    flushList();
  };

  for (const line of lines) {
    if (line.trim() === "") {
      flushAll();
      continue;
    }
    if (documentVersion === 2 && line.startsWith("## ")) {
      flushAll();
      blocks.push({
        kind: "heading",
        content: parseNoteInline(line.slice(3)),
      });
      continue;
    }
    if (documentVersion === 2 && line.startsWith("- ")) {
      flushParagraph();
      if (list?.kind !== "bulletList") {
        flushList();
        list = { kind: "bulletList", items: [] };
      }
      list.items.push(parseNoteInline(line.slice(2)));
      continue;
    }
    const numbered =
      documentVersion === 2 ? numberedListMarker.exec(line) : null;
    if (numbered !== null) {
      flushParagraph();
      if (list?.kind !== "numberedList") {
        flushList();
        list = { kind: "numberedList", items: [] };
      }
      list.items.push(parseNoteInline(line.slice(numbered[0].length)));
      continue;
    }
    flushList();
    if (paragraph === null) {
      paragraph = [];
    }
    paragraph.push(
      documentVersion === 2
        ? parseNoteInline(line)
        : [{ kind: "text", text: line }],
    );
  }
  flushAll();
  return blocks;
}

/**
 * Escapes a document v1 plain-text body into literal v2 source text so the
 * v2 parser renders exactly the original characters. The client mirror of
 * `escape_v1_project_note_body` in `crates/storage-sqlite/src/board.rs` and
 * the SQL conversion in migration 028; the shared vectors are pinned by
 * tests on both sides. Order: double every backslash, escape every
 * asterisk, then escape the first character of line-start triggers (`## `,
 * `- `, or an ASCII digit at the start of any line).
 */
export function escapeV1ProjectNoteBody(body: string): string {
  const doubled = body.replaceAll("\\", "\\\\").replaceAll("*", "\\*");
  let escaped = "";
  let atLineStart = true;
  for (let index = 0; index < doubled.length; index += 1) {
    const character = doubled[index]!;
    if (atLineStart) {
      const startsHeading =
        character === "#" &&
        doubled[index + 1] === "#" &&
        doubled[index + 2] === " ";
      const startsBullet = character === "-" && doubled[index + 1] === " ";
      const startsDigit = character >= "0" && character <= "9";
      if (startsHeading || startsBullet || startsDigit) {
        escaped += "\\";
      }
    }
    escaped += character;
    atLineStart = character === "\n";
  }
  return escaped;
}

/** One toolbar/text-edit result: new text plus the selection to restore. */
export interface NoteTextEdit {
  readonly text: string;
  readonly selectionStart: number;
  readonly selectionEnd: number;
}

function clampSelection(
  text: string,
  selectionStart: number,
  selectionEnd: number,
): { readonly start: number; readonly end: number } {
  const first = Math.max(0, Math.min(text.length, selectionStart));
  const second = Math.max(0, Math.min(text.length, selectionEnd));
  return first <= second
    ? { start: first, end: second }
    : { start: second, end: first };
}

/**
 * Wraps the selected text in `**` (bold) or `*` (italic). With an empty
 * selection, inserts the markers around `placeholder` and selects the
 * placeholder so typing replaces it.
 */
export function wrapNoteSelection(
  text: string,
  selectionStart: number,
  selectionEnd: number,
  marker: "**" | "*",
  placeholder: string,
): NoteTextEdit {
  const { start, end } = clampSelection(text, selectionStart, selectionEnd);
  if (start === end) {
    const inserted = `${marker}${placeholder}${marker}`;
    return {
      text: text.slice(0, start) + inserted + text.slice(end),
      selectionStart: start + marker.length,
      selectionEnd: start + marker.length + placeholder.length,
    };
  }
  return {
    text:
      text.slice(0, start) +
      marker +
      text.slice(start, end) +
      marker +
      text.slice(end),
    selectionStart: start + marker.length,
    selectionEnd: end + marker.length,
  };
}

/**
 * Prefixes every non-blank line touched by the selection: `## ` for a
 * heading (already-headed lines unchanged), `- ` for a bullet
 * (already-bulleted lines unchanged), or sequential `1. `, `2.`, ...
 * for a numbered list (an existing numbered marker is replaced). The
 * restored selection covers the whole edited line region.
 */
export function prefixNoteLines(
  text: string,
  selectionStart: number,
  selectionEnd: number,
  kind: "heading" | "bullet" | "numbered",
): NoteTextEdit {
  const { start, end } = clampSelection(text, selectionStart, selectionEnd);
  let regionEnd = end;
  if (regionEnd > start && text[regionEnd - 1] === "\n") {
    // A selection ending just after a newline does not touch the next line.
    regionEnd -= 1;
  }
  const lineStart = start === 0 ? 0 : text.lastIndexOf("\n", start - 1) + 1;
  const newlineAfter = text.indexOf("\n", regionEnd);
  const lineEnd = newlineAfter === -1 ? text.length : newlineAfter;
  const segment = text.slice(lineStart, lineEnd);
  let itemNumber = 0;
  const prefixed = segment
    .split("\n")
    .map((line) => {
      if (line.trim() === "") return line;
      if (kind === "heading") {
        return line.startsWith("## ") ? line : `## ${line}`;
      }
      if (kind === "bullet") {
        return line.startsWith("- ") ? line : `- ${line}`;
      }
      itemNumber += 1;
      const stripped = line.replace(/^\d+\. /, "");
      return `${itemNumber}. ${stripped}`;
    })
    .join("\n");
  return {
    text: text.slice(0, lineStart) + prefixed + text.slice(lineEnd),
    selectionStart: lineStart,
    selectionEnd: lineStart + prefixed.length,
  };
}
