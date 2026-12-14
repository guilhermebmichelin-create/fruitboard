import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

const here = dirname(fileURLToPath(import.meta.url));
const boardStyles = readFileSync(resolve(here, "../styles.css"), "utf8");
const tokens = readFileSync(
  resolve(here, "../../../../packages/ui/src/tokens.css"),
  "utf8",
);
const boardPage = readFileSync(resolve(here, "BoardPage.tsx"), "utf8");

const compact = (value: string): string => value.replace(/\s+/g, " ").trim();

const closingBrace = (text: string, open: number): number => {
  let depth = 0;
  for (let index = open; index < text.length; index += 1) {
    if (text[index] === "{") depth += 1;
    if (text[index] === "}") {
      depth -= 1;
      if (depth === 0) return index;
    }
  }
  throw new Error("unclosed CSS block");
};

const findRule = (
  css: string,
  selector: string,
  bodyContains = "",
): { readonly selectors: string; readonly body: string } => {
  const text = compact(css);
  let offset = 0;
  while (offset < text.length) {
    const start = text.indexOf(selector, offset);
    if (start === -1) break;
    const open = text.indexOf("{", start);
    if (open === -1) break;
    const close = closingBrace(text, open);
    const body = text.slice(open + 1, close).trim();
    if (body.includes(bodyContains)) {
      const boundary = Math.max(
        text.lastIndexOf("}", start),
        text.lastIndexOf("{", start),
      );
      return { selectors: text.slice(boundary + 1, open).trim(), body };
    }
    offset = close + 1;
  }
  throw new Error(`missing CSS rule: ${selector} (${bodyContains})`);
};

const findMediaBlock = (
  css: string,
  query: string,
  contains: string,
): string => {
  const text = compact(css);
  let offset = 0;
  while (offset < text.length) {
    const start = text.indexOf(query, offset);
    if (start === -1) break;
    const open = text.indexOf("{", start);
    const close = closingBrace(text, open);
    const block = text.slice(open + 1, close);
    if (block.includes(contains)) return block;
    offset = close + 1;
  }
  throw new Error(`missing media block: ${query} (${contains})`);
};

const statePanelSelectors = [
  ".board-state-panel",
  '.state-panel[data-board-state="disabled"]',
  ".board-page .library-button",
  ".board-page .inline-action",
  '.state-panel[data-board-state="disabled"] .inline-action',
] as const;

describe("Board state panel and action styles", () => {
  it("uses the 3px radius token and rectangular control geometry", () => {
    const radius = tokens.match(/--radius-small:\s*([\d.]+)rem;/)?.[1];
    expect(Number(radius) * 16).toBe(3);
    expect(tokens).toMatch(/--control-size-compact:\s*2\.5rem;/);

    const button = findRule(
      boardStyles,
      ".board-page .library-button",
      "border-radius: var(--radius-small)",
    );
    expect(button.selectors).toBe(".board-page .library-button");
    expect(button.body).toContain(
      "min-block-size: var(--control-size-compact)",
    );
    expect(button.body).toContain("border-radius: var(--radius-small)");
    expect(button.body).not.toContain("radius-pill");

    const inlineAction = findRule(
      boardStyles,
      ".board-page .inline-action,",
      "border-radius: var(--radius-small)",
    );
    expect(inlineAction.selectors).toContain(".board-page .inline-action");
    expect(inlineAction.selectors).toContain(
      '.state-panel[data-board-state="disabled"] .inline-action',
    );
    expect(inlineAction.body).toContain(
      "min-block-size: var(--control-size-compact)",
    );
    expect(inlineAction.body).toContain("border-radius: var(--radius-small)");

    const disabledPanel = findRule(
      boardStyles,
      '.state-panel[data-board-state="disabled"]',
      "display: grid",
    );
    expect(disabledPanel.body).toContain("display: grid");
    expect(disabledPanel.body).toContain("border-radius: var(--radius-small)");
    expect(disabledPanel.body).toContain(
      "border: var(--border-width-standard) solid var(--color-border)",
    );
    expect(disabledPanel.body).toContain("box-shadow: none");

    const statePanel = findRule(
      boardStyles,
      ".board-state-panel",
      "padding: var(--space-3)",
    );
    expect(statePanel.body).toContain("border-radius: var(--radius-small)");
  });

  it("draws one projected corner joint on state panels and actions", () => {
    const variables = findRule(
      boardStyles,
      ".board-page,",
      "--joint-color: var(--color-border-strong)",
    );
    expect(variables.selectors).toContain(".board-page");
    expect(variables.selectors).toContain(
      '.state-panel[data-board-state="disabled"]',
    );

    const error = findRule(
      boardStyles,
      ".board-state-panel.board-page--error",
      "--joint-color: var(--color-danger)",
    );
    expect(error.body).toContain("border-color: var(--color-danger-border)");
    expect(error.body).toContain("background: var(--color-danger-soft)");

    const relative = findRule(
      boardStyles,
      ".board-state-panel,",
      "position: relative",
    );
    for (const selector of statePanelSelectors) {
      expect(relative.selectors).toContain(selector);
    }

    const after = findRule(
      boardStyles,
      ".board-state-panel::after",
      "border-block-start: var(--border-width-standard) solid var(--joint-color)",
    );
    for (const selector of statePanelSelectors) {
      expect(after.selectors).toContain(`${selector}::after`);
    }
    expect(after.body).toContain("position: absolute");
    expect(after.body).toContain("inset-block-start: 0.1875rem");
    expect(after.body).toContain("inset-inline-end: 0");
    expect(after.body).toContain("inline-size: 0.75rem");
    expect(after.body).toContain("block-size: 0.25rem");
    expect(after.body).toContain(
      "border-block-start: var(--border-width-standard) solid var(--joint-color)",
    );
    expect(after.body).toContain(
      "border-inline-end: var(--border-width-standard) solid var(--joint-color)",
    );
    expect(after.body).toContain('content: ""');
    expect(after.body).toContain("pointer-events: none");

    const before = findRule(
      boardStyles,
      ".board-state-panel::before",
      "background: var(--joint-color)",
    );
    for (const selector of statePanelSelectors) {
      expect(before.selectors).toContain(`${selector}::before`);
    }
    expect(before.body).toContain("position: absolute");
    expect(before.body).toContain("inset-block-start: 0.1875rem");
    expect(before.body).toContain("inset-inline-end: 0.75rem");
    expect(before.body).toContain("inline-size: var(--border-width-standard)");
    expect(before.body).toContain("block-size: 0.25rem");
    expect(before.body).toContain("background: var(--joint-color)");
    expect(before.body).toContain('content: ""');
    expect(before.body).toContain("pointer-events: none");
  });

  it("covers the Refresh board button and disabled panel markup", () => {
    expect(boardPage).toMatch(
      /className="board-page board-page--empty board-state-panel"[\s\S]*?className="library-button library-button--secondary"[\s\S]*?>\s*Refresh board\s*<\/button>/,
    );
    expect(boardPage).toMatch(
      /className="state-panel state-panel--empty"[\s\S]*?data-board-state="disabled"[\s\S]*?className="inline-action"/,
    );
    expect(boardPage).toMatch(
      /className="board-page board-page--loading board-state-panel"/,
    );
    expect(boardPage).toMatch(
      /className="board-page board-page--error board-state-panel"/,
    );
  });

  it("retains Board state panel and action joints in forced colors", () => {
    const forcedColors = findMediaBlock(
      boardStyles,
      "@media (forced-colors: active)",
      ".board-state-panel::after",
    );
    const borders = findRule(
      forcedColors,
      ".board-state-panel,",
      "border-color: CanvasText",
    );
    for (const selector of statePanelSelectors) {
      expect(borders.selectors).toContain(selector);
    }

    const active = findRule(
      forcedColors,
      ".board-page .library-button--primary,",
      "border-color: Highlight",
    );
    expect(active.selectors).toContain(".board-page .library-button--primary");
    expect(active.selectors).toContain(".board-page .inline-action");
    expect(active.selectors).toContain(
      '.state-panel[data-board-state="disabled"] .inline-action',
    );

    const after = findRule(
      forcedColors,
      ".board-state-panel::after",
      "border-block-start-color: CanvasText",
    );
    for (const selector of statePanelSelectors) {
      expect(after.selectors).toContain(`${selector}::after`);
    }
    expect(after.body).toContain("border-inline-end-color: CanvasText");

    const before = findRule(
      forcedColors,
      ".board-state-panel::before",
      "background: CanvasText",
    );
    for (const selector of statePanelSelectors) {
      expect(before.selectors).toContain(`${selector}::before`);
    }
    expect(before.body).toContain("background: CanvasText");

    const disabledButton = findRule(
      forcedColors,
      ".board-page .library-button:disabled",
      "border-color: GrayText",
    );
    expect(disabledButton.body).toContain("color: GrayText");
  });
});
