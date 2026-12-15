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
  it("defines the pale enclosure geometry and light scheme tokens", () => {
    for (const [name, value] of [
      ["enclosure", "#e7e7e2"],
      ["seam", "#d0d0c8"],
      ["surface", "#f6f6f2"],
      ["inset", "#ecece6"],
      ["ink", "#151513"],
      ["secondary", "#55554f"],
      ["action", "#ff4d00"],
      ["focus", "#2e62d6"],
      ["radius-enclosure", "1.625rem"],
      ["radius-enclosure-compact", "1.25rem"],
      ["radius-bezel", "0.875rem"],
      ["radius-screen", "0.4375rem"],
      ["radius-module", "0.8125rem"],
      ["border-width-outline", "0.125rem"],
      ["border-width-division", "0.09375rem"],
      ["border-width-guide", "0.0625rem"],
      ["shell-rail-width", "9.875rem"],
    ] as const) {
      expect(tokens).toMatch(
        new RegExp(`--${name}:\\s*${value.replace(".", "\\.")};`, "i"),
      );
    }
    expect(tokens).toMatch(/color-scheme:\s*light/);
    expect(styles).not.toMatch(/gradient|blur\(|backdrop-filter/i);
    for (const deferredToken of [
      "--face:",
      "--wall:",
      "--top:",
      "--action-wall:",
      "--action-top:",
      "--action-hover-top:",
      "--reverse-wall:",
      "--drawing:",
      "--duration-press:",
      "--duration-tab:",
      "--duration-entry:",
      "--easing-tab:",
      "--radius-card:",
      "--radius-input:",
      "--radius-track:",
      "--radius-seal:",
      "--radius-segment:",
    ]) {
      expect(tokens).not.toContain(deferredToken);
    }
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
      ["nav-library", "#2e62d6"],
      ["nav-project", "#1d9e63"],
      ["nav-board", "#ff4d00"],
      ["nav-plugins", "#9a9a94"],
    ] as const) {
      expect(tokens).toMatch(new RegExp(`--${name}:\\s*${value};`, "i"));
    }
  });

  it("uses link semantics and current-route state instead of toggle state", () => {
    expect(appSource).toContain('aria-current={current ? "page" : undefined}');
    expect(appSource).not.toContain("aria-pressed");
    expect(appSource).toContain("choose a project in library or board");
    expect(appSource).toContain("fruitboardMark");
    expect(navigationSource).toMatch(/from "lucide-react"/);
    expect(pagesSource).toMatch(/from "lucide-react"/);
    expect(styles).not.toContain("index-tab__target");
    expect(styles).not.toContain("index-tab::before");
  });

  it("keeps the wide rail, wrapping tabs and compact bottom navigation geometry", () => {
    expect(styles).not.toContain("min-block-size: 3.625rem");
    expect(styles).toContain("@media (max-width: 47.999rem)");
    expect(styles).toContain("@media (max-width: 42.5rem)");
    expect(styles).toContain("repeat(2, minmax(0, 1fr))");
    expect(styles).toContain("env(safe-area-inset-bottom)");
    expect(styles).toContain(".primary-navigation--bottom");
    expect(styles).toContain("flex-wrap: wrap");
    expect(styles).toContain("overflow-wrap: anywhere");
    expect(tokens).toMatch(/--focus-outline-offset:\s*0\.1875rem;/);
    expect(tokens).not.toMatch(/--color-mixer:\s*#8dbbff/i);
  });
});
