import { describe, expect, it } from "vitest";
import {
  escapeV1ProjectNoteBody,
  parseNoteInline,
  parseProjectNoteBody,
  prefixNoteLines,
  wrapNoteSelection,
  type NoteBlock,
  type NoteInline,
} from "./projectNoteFormat";

function visibleInline(inline: readonly NoteInline[]): string {
  return inline.map((node) => node.text).join("");
}

/** Visible text of parsed blocks, joining block lines with newlines. */
function visibleBlocks(blocks: readonly NoteBlock[]): string {
  return blocks
    .map((block) => {
      if (block.kind === "heading") return visibleInline(block.content);
      if (block.kind === "paragraph") {
        return block.lines.map(visibleInline).join("\n");
      }
      return block.items.map(visibleInline).join("\n");
    })
    .join("\n");
}

describe("project note inline formatting", () => {
  it("parses bold and italic and leaves unmatched or spaced markers literal", () => {
    expect(parseNoteInline("**Mix** the *vocal* at 2 * 3 * 4")).toEqual([
      { kind: "bold", text: "Mix" },
      { kind: "text", text: " the " },
      { kind: "italic", text: "vocal" },
      { kind: "text", text: " at 2 * 3 * 4" },
    ]);
    for (const literal of [
      "* spaced* and *spaced * and ** spaced**",
      "**open and *unclosed",
      "****",
      "2 * 3 * 4",
      "*",
      "**",
    ]) {
      expect(parseNoteInline(literal)).toEqual([
        { kind: "text", text: literal },
      ]);
    }
    // Emphasis does not nest: inner markers stay visible literal text.
    expect(parseNoteInline("**bold *inner* end**")).toEqual([
      { kind: "bold", text: "bold *inner* end" },
    ]);
  });

  it("resolves only the documented backslash escapes", () => {
    expect(parseNoteInline("\\*literal\\* \\\\ \\# \\- \\. \\1 \\x")).toEqual([
      { kind: "text", text: "*literal* \\ # - . 1 \\x" },
    ]);
    expect(parseNoteInline("**\\*bold\\***")).toEqual([
      { kind: "bold", text: "*bold*" },
    ]);
  });
});

describe("project note block parser", () => {
  it("parses headings, paragraphs, line breaks, and flat lists in v2", () => {
    const blocks = parseProjectNoteBody(
      "## Session notes\n\n**Mix** the *vocal*\nsecond line\n\n- drums\n- bass\n\n5. first\n9. second",
      2,
    );
    expect(blocks).toEqual([
      { kind: "heading", content: [{ kind: "text", text: "Session notes" }] },
      {
        kind: "paragraph",
        lines: [
          [
            { kind: "bold", text: "Mix" },
            { kind: "text", text: " the " },
            { kind: "italic", text: "vocal" },
          ],
          [{ kind: "text", text: "second line" }],
        ],
      },
      {
        kind: "bulletList",
        items: [
          [{ kind: "text", text: "drums" }],
          [{ kind: "text", text: "bass" }],
        ],
      },
      {
        kind: "numberedList",
        items: [
          [{ kind: "text", text: "first" }],
          [{ kind: "text", text: "second" }],
        ],
      },
    ]);
  });

  it("keeps unsupported markdown syntax as literal text", () => {
    const body =
      "# one\n### three\n> quote\n`code`\n  - indented\n- one\n- [x] task\n[link](https://example.com) <b>html</b> https://example.com";
    const blocks = parseProjectNoteBody(body, 2);
    expect(blocks.map((block) => block.kind)).toEqual([
      "paragraph",
      "bulletList",
      "paragraph",
    ]);
    const paragraph = blocks[0];
    expect(paragraph?.kind).toBe("paragraph");
    if (paragraph?.kind !== "paragraph") return;
    expect(paragraph.lines.map(visibleInline)).toEqual([
      "# one",
      "### three",
      "> quote",
      "`code`",
      "  - indented",
    ]);
    const list = blocks[1];
    expect(list?.kind).toBe("bulletList");
    if (list?.kind !== "bulletList") return;
    expect(list.items.map(visibleInline)).toEqual(["one", "[x] task"]);
    const trailing = blocks[2];
    expect(trailing?.kind).toBe("paragraph");
    if (trailing?.kind !== "paragraph") return;
    expect(trailing.lines.map(visibleInline)).toEqual([
      "[link](https://example.com) <b>html</b> https://example.com",
    ]);
  });

  it("normalizes CRLF and treats v1 bodies as literal text", () => {
    expect(
      visibleBlocks(parseProjectNoteBody("## Head\r\n- item\r\n", 2)),
    ).toBe("Head\nitem");
    const blocks = parseProjectNoteBody(
      "## literal\n**bold** *italic*\n- item\n1. one",
      1,
    );
    expect(blocks).toEqual([
      {
        kind: "paragraph",
        lines: [
          [{ kind: "text", text: "## literal" }],
          [{ kind: "text", text: "**bold** *italic*" }],
          [{ kind: "text", text: "- item" }],
          [{ kind: "text", text: "1. one" }],
        ],
      },
    ]);
  });
});

describe("v1 literal upgrade escaping", () => {
  it("matches the native and migration escape vectors", () => {
    expect(
      escapeV1ProjectNoteBody(
        "## heading\n- item\n12. numbered\nplain *star* and \\ slash",
      ),
    ).toBe(
      "\\## heading\n\\- item\n\\12. numbered\nplain \\*star\\* and \\\\ slash",
    );
    expect(
      escapeV1ProjectNoteBody(
        "# one\n### three\n> quote\n`code` [link](https://example.com) <b>html</b>",
      ),
    ).toBe(
      "# one\n### three\n> quote\n`code` [link](https://example.com) <b>html</b>",
    );
    expect(escapeV1ProjectNoteBody("track 12. saved\n3.15 BPM")).toBe(
      "track 12. saved\n\\3.15 BPM",
    );
    expect(escapeV1ProjectNoteBody("")).toBe("");
    expect(escapeV1ProjectNoteBody("## ")).toBe("\\## ");
  });

  it("round-trips v1 text through literal v2 parsing", () => {
    for (const original of [
      "## heading\n- item\n12. numbered\nplain *star* and \\ slash",
      "# one\n### three\n> quote\n`code` [link](https://example.com) <b>html</b>",
      "track 12. saved\n3.15 BPM",
      "**already bold** and *italic* \\",
    ]) {
      const parsed = parseProjectNoteBody(escapeV1ProjectNoteBody(original), 2);
      expect(visibleBlocks(parsed)).toBe(original);
      expect(parsed.some((block) => block.kind !== "paragraph")).toBe(false);
      expect(JSON.stringify(parsed)).not.toContain('"kind":"bold"');
      expect(JSON.stringify(parsed)).not.toContain('"kind":"italic"');
    }
  });
});

describe("note formatting toolbar helpers", () => {
  it("wraps selected text and restores the inner selection", () => {
    expect(wrapNoteSelection("mix vocal", 4, 9, "**", "bold text")).toEqual({
      text: "mix **vocal**",
      selectionStart: 6,
      selectionEnd: 11,
    });
    expect(wrapNoteSelection("mix vocal", 9, 4, "*", "italic text")).toEqual({
      text: "mix *vocal*",
      selectionStart: 5,
      selectionEnd: 10,
    });
    expect(wrapNoteSelection("mix", 3, 3, "**", "bold text")).toEqual({
      text: "mix**bold text**",
      selectionStart: 5,
      selectionEnd: 14,
    });
  });

  it("prefixes only the non-blank lines touched by the selection", () => {
    expect(prefixNoteLines("intro\nsecond", 0, 12, "heading")).toEqual({
      text: "## intro\n## second",
      selectionStart: 0,
      selectionEnd: 18,
    });
    expect(prefixNoteLines("## intro\nsecond", 0, 15, "heading").text).toBe(
      "## intro\n## second",
    );
    expect(prefixNoteLines("drums\nbass", 0, 10, "bullet").text).toBe(
      "- drums\n- bass",
    );
    expect(
      prefixNoteLines("intro\n2. stale\n\noutro", 0, 21, "numbered"),
    ).toEqual({
      text: "1. intro\n2. stale\n\n3. outro",
      selectionStart: 0,
      selectionEnd: 27,
    });
    // A selection ending just after a newline does not touch the next line.
    expect(prefixNoteLines("first\nsecond", 0, 6, "heading")).toEqual({
      text: "## first\nsecond",
      selectionStart: 0,
      selectionEnd: 8,
    });
    expect(prefixNoteLines("first\nsecond", 8, 8, "bullet")).toEqual({
      text: "first\n- second",
      selectionStart: 6,
      selectionEnd: 14,
    });
    // Blank lines are left unchanged.
    expect(prefixNoteLines("\n", 0, 1, "bullet").text).toBe("\n");
  });
});
