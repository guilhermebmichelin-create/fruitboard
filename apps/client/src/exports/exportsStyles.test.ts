import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";

const here = import.meta.dirname;
const read = (relative: string) =>
  readFileSync(resolve(here, relative), "utf8");

describe("export association UI safety and theme policy", () => {
  it("renders metadata as text without HTML, URLs, or Tauri imports in shared components", () => {
    const shared = [
      read("./ExportAssociationsPanel.tsx"),
      read("./contracts.ts"),
      read("./fake.ts"),
    ].join("\n");
    expect(shared).not.toMatch(/dangerouslySetInnerHTML/);
    expect(shared).not.toMatch(/innerHTML|outerHTML|document\.write/);
    expect(shared).not.toMatch(/eval\(|new Function\(/);
    expect(shared).not.toMatch(/@tauri-apps\//);
    expect(shared).not.toMatch(/https?:\/\//);
    expect(shared).not.toMatch(/createElement\(["'](?:a|img|script)/);
    expect(shared).not.toMatch(/window\.open|location\.href/);
    expect(shared).not.toMatch(/<audio/i);
    expect(shared).not.toMatch(/new Audio\(/);
    expect(shared).not.toMatch(/localStorage|sessionStorage|indexedDB/);
    expect(shared).not.toMatch(/document\.cookie/);
  });

  it("uses semantic theme tokens and narrow/large-text safe wrapping", () => {
    const css = read("../styles.css");
    const start = css.indexOf("/* Phase 7 export association");
    expect(start).toBeGreaterThanOrEqual(0);
    const block = css.slice(start).replace(/\/\*[\s\S]*?\*\//g, "");
    expect(block).not.toMatch(/#[0-9a-fA-F]{3,8}\b/);
    expect(block).not.toMatch(/\brgba?\(/);
    expect(block).not.toMatch(/\bhsla?\(/);
    expect(block).toMatch(/var\(--color-text\)/);
    expect(block).toMatch(/var\(--color-surface/);
    expect(block).toMatch(/var\(--space-/);
    expect(block).toMatch(/overflow-wrap:\s*anywhere/);
    expect(block).toMatch(/@media \(max-width: 48rem\)/);
    expect(block).toMatch(/min-block-size:\s*var\(--control-size-touch\)/);
    expect(block).not.toMatch(/animation:|transition:/);
    expect(block).not.toMatch(
      /(?:^|[;{\s])(?:block-size|inline-size|height|width):\s*\d+(?:\.\d+)?(?:px|rem)/m,
    );
  });

  it("keeps confirmation out of effects and focus handlers", () => {
    const panel = read("./ExportAssociationsPanel.tsx");
    expect(panel).not.toMatch(/onFocus/);
    expect(panel).not.toMatch(/autoFocus/);
    expect(panel).not.toMatch(/useEffect\([\s\S]{0,400}confirmAssociation/);
    expect(panel).not.toMatch(/useEffect\([\s\S]{0,400}rejectAssociation/);
    expect(panel).not.toMatch(/useEffect\([\s\S]{0,400}associateManually/);
    expect(panel).not.toMatch(
      /useEffect\([\s\S]{0,400}reconfirmReplacedExport/,
    );
  });
});
