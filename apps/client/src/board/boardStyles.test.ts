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

    const corner = findRule(
      boardStyles,
      ".board-state-panel::after",
      "mask-image: var(--joint-corner)",
    );
    for (const selector of statePanelSelectors) {
      expect(corner.selectors).toContain(`${selector}::after`);
    }
    expect(corner.body).toContain("position: absolute");
    expect(corner.body).toContain("inset-block-start: -0.375rem");
    expect(corner.body).toContain("inset-inline-end: -0.375rem");
    expect(corner.body).toContain("inline-size: 0.875rem");
    expect(corner.body).toContain("block-size: 0.375rem");
    expect(corner.body).toContain("background-color: var(--joint-color)");
    expect(corner.body).toContain("mask-image: var(--joint-corner)");
    expect(corner.body).toContain("mask-repeat: no-repeat");
    expect(corner.body).toContain('content: ""');
    expect(corner.body).toContain("pointer-events: none");
    expect(corner.body).not.toContain("border-inline-end");

    // The approved joint is a diagonal, not the old flat bracket: a 1px front
    // edge, 4px right and 4px up, a 12px return left, and a 4px vertical tick.
    const diagonal = findRule(boardStyles, ".board-page,", "M9 5 L13 1 H1 V5");
    expect(diagonal.selectors).toContain(".board-page");
    expect(diagonal.selectors).toContain(
      '.state-panel[data-board-state="disabled"]',
    );
    expect(diagonal.body).toContain("--joint-corner: url(");
    expect(diagonal.body).toContain("viewBox='0 0 14 6'");
    expect(diagonal.body).toContain("M9 5 L13 1 H1 V5");
  });

  it("draws one masked diagonal joint on the stage header rule", () => {
    const header = findRule(
      boardStyles,
      ".board-column__header",
      "--joint-color: var(--stage-color, var(--color-stage-custom))",
    );
    expect(header.body).toContain(
      "--joint-color: var(--stage-color, var(--color-stage-custom))",
    );

    const joint = findRule(
      boardStyles,
      ".board-column__header::after",
      "mask-image: var(--joint-corner)",
    );
    expect(joint.selectors).toContain(".board-column__header::after");
    expect(joint.body).toContain("position: absolute");
    expect(joint.body).toContain("inset-inline-end: 0");
    expect(joint.body).toContain("inset-block-end: 0.125rem");
    expect(joint.body).toContain("inline-size: 0.875rem");
    expect(joint.body).toContain("block-size: 0.375rem");
    expect(joint.body).toContain("background-color: var(--joint-color)");
    expect(joint.body).toContain("mask-image: var(--joint-corner)");
    expect(joint.body).toContain("mask-repeat: no-repeat");
    expect(joint.body).not.toContain("border-block-start");
    expect(joint.body).not.toContain("border-inline-end");
    expect(boardStyles).not.toMatch(/\.board-column__header::before\s*\{/);

    const diagonal = findRule(boardStyles, ".board-page,", "M9 5 L13 1 H1 V5");
    expect(diagonal.body).toContain("--joint-corner: url(");
    expect(diagonal.body).toContain("viewBox='0 0 14 6'");
    expect(diagonal.body).toContain("M9 5 L13 1 H1 V5");
  });

  it("draws the same masked joint on the freshness rule", () => {
    const freshness = findRule(
      boardStyles,
      ".board-freshness",
      "--joint-color: var(--color-border-strong)",
    );
    expect(freshness.body).toContain(
      "--joint-color: var(--color-border-strong)",
    );

    const stale = findRule(
      boardStyles,
      '.board-freshness[data-board-freshness="stale"]',
      "--joint-color: var(--color-warning)",
    );
    expect(stale.selectors).toContain(
      '.board-freshness[data-board-freshness="stale"]',
    );

    const joint = findRule(
      boardStyles,
      ".board-freshness::after",
      "mask-image: var(--joint-corner)",
    );
    expect(joint.body).toContain("inline-size: 0.875rem");
    expect(joint.body).toContain("block-size: 0.375rem");
    expect(joint.body).toContain("background-color: var(--joint-color)");
    expect(joint.body).not.toContain("border-block-start");
    expect(joint.body).not.toContain("border-inline-start");
    expect(boardStyles).not.toMatch(/\.board-freshness::before\s*\{/);
    expect(boardStyles).not.toMatch(
      /\.board-freshness\[data-board-freshness="stale"\]::(?:before|after)\s*\{/,
    );
  });

  it("does not force a fixed 320px minimum width on the page body", () => {
    const body = findRule(
      boardStyles,
      "body",
      "background: var(--color-canvas)",
    );
    expect(body.selectors).toContain("body");
    expect(body.body).not.toMatch(/min-inline-size:\s*320px/);
    expect(body.body).not.toMatch(/min-width:\s*320px/);
    expect(body.body).not.toMatch(/min-inline-size:\s*20rem/);
    const minimum = body.body.match(/min-inline-size:\s*([^;]+);/)?.[1];
    if (minimum !== undefined) {
      expect(minimum.trim()).toBe("0");
    }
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
      "background: CanvasText",
    );
    for (const selector of statePanelSelectors) {
      expect(after.selectors).toContain(`${selector}::after`);
    }
    expect(after.body).toContain("background: CanvasText");

    const headerJoint = findRule(
      forcedColors,
      ".board-column__header::after",
      "background: CanvasText",
    );
    expect(headerJoint.selectors).toContain(".board-column__header::after");
    expect(headerJoint.selectors).toContain(".board-freshness::after");
    expect(forcedColors).not.toContain(".board-column__header::before");
    expect(forcedColors).not.toContain(".board-freshness::before");

    const disabledButton = findRule(
      forcedColors,
      ".board-page .library-button:disabled",
      "border-color: GrayText",
    );
    expect(disabledButton.body).toContain("color: GrayText");
  });
});
