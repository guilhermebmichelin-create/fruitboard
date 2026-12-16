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
      read("./ExportPlaybackPlayer.tsx"),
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
    // The one deliberate exception (issues #506/#507): a single <audio>
    // element in the dedicated player, mounted only with the session the
    // explicit Play click minted. It must carry preload="none", never
    // autoPlay, and take its source solely from that session. No other
    // file may construct media.
    const audioTags = shared.match(/<audio\b/gi) ?? [];
    expect(audioTags).toHaveLength(1);
    const audioStart = shared.indexOf("<audio");
    const audioTag = shared.slice(audioStart, shared.indexOf("/>", audioStart));
    expect(audioTag).toMatch(/preload="none"/);
    expect(audioTag).not.toMatch(/autoPlay/i);
    expect(shared).toMatch(/src=\{session\.mediaSrc\}/);
    expect(shared).not.toMatch(/new Audio\(/);
    expect(shared).not.toMatch(/localStorage|sessionStorage|indexedDB/);
    expect(shared).not.toMatch(/document\.cookie/);
  });

  it("uses semantic theme tokens and narrow/large-text safe wrapping", () => {
    const css = read("../styles.css");
    const start = css.indexOf("/* Phase 7 export association");
    const playerStart = css.indexOf("/* Phase 7 accessible export player");
    expect(start).toBeGreaterThanOrEqual(0);
    expect(playerStart).toBeGreaterThan(start);
    const block = css
      .slice(start, playerStart)
      .replace(/\/\*[\s\S]*?\*\//g, "");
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
    // Playback activation is click-only too (A8): effects may only stop a
    // session during cleanup, never mint one.
    expect(panel).not.toMatch(/useEffect\([\s\S]{0,400}createPlaybackSession/);
    expect(panel).not.toMatch(/\.play\(\)/);
  });

  it("keeps player activation guarded, ephemeral, and motion-free", () => {
    const player = read("./ExportPlaybackPlayer.tsx");
    // The player only consumes a session the panel minted on explicit Play;
    // it never mints, stores, or navigates.
    expect(player).not.toMatch(/createPlaybackSession|stopPlaybackSession/);
    expect(player).not.toMatch(/localStorage|sessionStorage|indexedDB/);
    expect(player).not.toMatch(/autoPlay|autoplay/i);
    expect(player).not.toMatch(/dangerouslySetInnerHTML/);
    // Exactly two play call sites: the per-session activation continuation
    // and the explicit Resume/Play toggle. Both are generation-fenced.
    expect(player.match(/\.play\(\)/g) ?? []).toHaveLength(2);
    expect(player).toMatch(/terminatedRef/);
    expect(player).toMatch(/preload="none"/);

    const css = read("../styles.css");
    const start = css.indexOf("/* Phase 7 accessible export player");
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
    // Reduced motion: the player introduces no motion at all.
    expect(block).not.toMatch(/animation:|transition:/);
    expect(block).not.toMatch(
      /(?:^|[;{\s])(?:block-size|inline-size|height|width):\s*\d+(?:\.\d+)?(?:px|rem)/m,
    );
  });
});
