import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { navigationItems } from "./navigation";

const here = dirname(fileURLToPath(import.meta.url));
const styles = readFileSync(resolve(here, "../styles.css"), "utf8");
const tokens = readFileSync(
  resolve(here, "../../../../packages/ui/src/tokens.css"),
  "utf8",
);
const appSource = readFileSync(resolve(here, "FruitboardApp.tsx"), "utf8");
const navigationSource = readFileSync(resolve(here, "navigation.ts"), "utf8");
const pagesSource = readFileSync(resolve(here, "pages.tsx"), "utf8");

describe("step 1 shell geometry and navigation vocabulary", () => {
  it("defines the dark enclosure geometry and dark scheme tokens", () => {
    for (const [name, value] of [
      ["enclosure", "#000000"],
      ["seam", "#353538"],
      ["surface", "#141416"],
      ["inset", "#0b0b0d"],
      ["ink", "#f0f0ea"],
      ["secondary", "#b9b9b0"],
      ["on-accent", "#101012"],
      ["action", "#ff804d"],
      ["focus", "#9dceff"],
      ["wordmark-blue", "#62a9ed"],
      ["radius-enclosure", "1.625rem"],
      ["radius-enclosure-compact", "1.25rem"],
      ["radius-bezel", "0.875rem"],
      ["radius-screen", "0.4375rem"],
      ["radius-module", "0.8125rem"],
      ["border-width-outline", "0.0625rem"],
      ["border-width-division", "0.03125rem"],
      ["border-width-guide", "0.03125rem"],
      ["shell-rail-width", "9.875rem"],
    ] as const) {
      expect(tokens).toMatch(
        new RegExp(`--${name}:\\s*${value.replace(".", "\\.")};`, "i"),
      );
    }
    expect(tokens).toMatch(/color-scheme:\s*dark/);
    expect(tokens).not.toMatch(/color-scheme:\s*light/);
    expect(styles).not.toMatch(/blur\(|backdrop-filter/i);
    expect(styles).not.toMatch(/(?<!repeating-)linear-gradient/i);
    expect(styles).not.toMatch(/radial-gradient|conic-gradient/i);
    for (const [name, value] of [
      ["face", "#202023"],
      ["wall", "#45454b"],
      ["top", "#606067"],
      ["action-wall", "#c34b1b"],
      ["action-top", "#ffab85"],
      ["action-hover-top", "#ffc8ad"],
      ["reverse", "#f0f0ea"],
      ["reverse-wall", "#000000"],
      ["reverse-top", "#b9b9b0"],
      ["drawing", "#000000"],
      ["icon-idea", "#ffda63"],
      ["icon-sketch", "#97cbff"],
      ["icon-arrangement", "#ff9866"],
      ["icon-mix", "#68e9a8"],
      ["icon-finalized", "#c7b5ff"],
      ["duration-press", "140ms"],
      ["duration-tab", "200ms"],
      ["duration-entry", "220ms"],
      ["radius-card", "0.625rem"],
      ["radius-input", "0.5625rem"],
      ["radius-track", "0.3125rem"],
      ["radius-seal", "0.25rem"],
      ["radius-segment", "0.125rem"],
    ] as const) {
      expect(tokens).toMatch(
        new RegExp(`--${name}:\\s*${value.replace(".", "\\.")};`, "i"),
      );
    }
    expect(tokens).toMatch(/--easing-tab:/);
    expect(styles).toContain(".index-tab__fin");
    expect(styles).toContain("data:image/svg+xml");
    expect(styles).toContain("--prism-face");
    expect(styles).not.toContain("drop-shadow(");
  });

  it("faces the shared nine-step spacing grid and shell radii", () => {
    expect(tokens).toMatch(/--space-7:\s*1\.75rem;/);
    expect(styles).toContain("border-radius: var(--radius-enclosure)");
    expect(styles).toContain("border-radius: var(--radius-bezel)");
    expect(styles).toContain("border-radius: var(--radius-screen)");
    expect(styles).toContain("border-radius: var(--radius-module)");
    expect(styles).toContain("border-width-outline");
    expect(styles).toContain("border-width-division");
  });

  it("keeps the four index tabs in the required order and colors", () => {
    expect(
      navigationItems.map((item) => ({
        id: item.id,
        label: item.label,
        subtitle: item.subtitle,
        color: item.colorToken,
        path: item.path,
      })),
    ).toEqual([
      {
        id: "library",
        label: "library",
        subtitle: "01 · collection",
        color: "--nav-library",
        path: "/library",
      },
      {
        id: "project",
        label: "project",
        subtitle: "02 · detail",
        color: "--nav-project",
        path: "/project",
      },
      {
        id: "board",
        label: "board",
        subtitle: "03 · production",
        color: "--nav-board",
        path: "/board",
      },
      {
        id: "plugins",
        label: "plugins",
        subtitle: "04 · explorer",
        color: "--nav-plugins",
        path: "/library?view=plugins",
      },
    ]);
    for (const [name, value] of [
      ["nav-library", "#8dbbff"],
      ["nav-project", "#50daa0"],
      ["nav-home", "#50daa0"],
      ["nav-board", "#ff804d"],
      ["nav-plugins", "#9a9a94"],
      ["nav-preferences", "#b9b9b0"],
      ["nav-releases", "#b7aaff"],
    ] as const) {
      expect(tokens).toMatch(new RegExp(`--${name}:\\s*${value};`, "i"));
    }
  });

  it("uses link semantics and current-route state instead of toggle state", () => {
    expect(appSource).toContain('aria-current={current ? "page" : undefined}');
    expect(appSource).not.toContain("aria-pressed");
    expect(appSource).toContain("choose a project in library or board");
    expect(appSource).toContain("fruitboardMark");
    expect(appSource).toContain("rail-wordmark__fruit");
    expect(appSource).toContain("rail-wordmark__board");
    expect(appSource).not.toMatch(/lucide-react/);
    expect(navigationSource).not.toMatch(/lucide-react/);
    expect(pagesSource).not.toMatch(/lucide-react/);
    expect(navigationSource).toMatch(/from "\.\.\/icons"/);
    expect(pagesSource).toMatch(/from "\.\.\/icons"/);
    expect(styles).toContain("index-tab__target");
    expect(styles).toContain(".index-tab::before");
    expect(styles).toContain(".rail-wordmark__board");
    expect(styles).toContain("color: var(--wordmark-blue)");
    expect(styles).toContain(".rail-home-indicator");
    expect(styles).toContain('.rail-home-link[aria-current="page"]');
    expect(styles).not.toContain(".rail-home-link.rail-key--current");
    expect(appSource).toContain('className="rail-home-link"');
    expect(appSource).toContain("rail-home-indicator");
    expect(appSource).not.toContain("rail-home-link${homeCurrent");
    expect(styles).not.toMatch(
      /rail-home-link\[aria-current="page"\][^{]*\{[^}]*var\(--reverse\)/,
    );
  });

  it("keeps the wide rail, wrapping tabs and compact bottom navigation geometry", () => {
    expect(styles).toContain("min-block-size: 3.625rem");
    expect(styles).toContain("@media (max-width: 47.999rem)");
    expect(styles).toContain("@media (max-width: 42.5rem)");
    expect(styles).toContain("repeat(2, minmax(0, 1fr))");
    expect(styles).toContain("env(safe-area-inset-bottom)");
    expect(styles).toContain(".primary-navigation--bottom");
    expect(styles).toContain("flex-wrap: wrap");
    expect(styles).toContain("overflow-wrap: anywhere");
    expect(tokens).toMatch(/--focus-outline-offset:\s*0\.125rem;/);
    expect(tokens).toMatch(/--color-mixer:\s*#8dbbff/i);
  });
});
