import { readFileSync } from "node:fs";
import { createElement } from "react";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { render } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { AppIcon } from "./AppIcon";
import { BackChevronIcon } from "../icons";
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
    expect(styles).not.toMatch(/blur\(|backdrop-filter/i);
    expect(styles).not.toMatch(/(?<!repeating-)linear-gradient/i);
    expect(styles).not.toMatch(/radial-gradient|conic-gradient/i);
    for (const [name, value] of [
      ["face", "#fbfbf8"],
      ["wall", "#c8c8bf"],
      ["top", "#ffffff"],
      ["action-wall", "#d63e00"],
      ["action-top", "#ff6a2b"],
      ["action-hover-top", "#ff7a3d"],
      ["reverse-wall", "#0d0d0c"],
      ["reverse-top", "#55554f"],
      ["drawing", "#0d0d0c"],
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
    expect(styles).toContain("drop-shadow(");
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

  it("uses link semantics, shared original drawings and current-route state", () => {
    expect(appSource).toContain('aria-current={current ? "page" : undefined}');
    expect(appSource).not.toContain("aria-pressed");
    expect(appSource).toContain("choose a project in library or board");
    expect(appSource).not.toContain("fruitboardMark");
    expect(appSource).not.toContain("<img");
    expect(appSource).toContain("<FruitIcon");
    expect(appSource).toContain("<AppIcon icon={BackChevronIcon}");
    expect(appSource).toContain("connection-status__led");
    expect(navigationSource).toContain('from "../icons"');
    expect(pagesSource).toContain('from "../icons"');
    expect(pagesSource).toContain("<AppIcon icon={FolderIcon}");
    expect(pagesSource).toContain("<AppIcon icon={LibrarySpinesIcon}");
    expect(pagesSource).toContain("<AppIcon icon={HomeIcon}");
    expect(pagesSource).toContain("<AppIcon icon={ForwardChevronIcon}");
    expect(styles).toContain("index-tab__target");
    expect(styles).toContain(".index-tab::before");
    expect(styles).toMatch(
      /\.index-tab__icon\s*\{[^}]*inline-size: 1\.3125rem/s,
    );
    expect(styles).toMatch(
      /\.index-tab__icon\s*\{[^}]*inline-size: 1\.0625rem/s,
    );
    expect(styles).toMatch(
      /\.rail-key \.app-icon\s*\{[^}]*inline-size: 1\.1875rem/s,
    );
    expect(styles).toMatch(
      /\.rail-fruit-icon\s*\{[^}]*inline-size: 1\.375rem/s,
    );
    const drawings = render(
      createElement(
        "div",
        null,
        navigationItems.map((item) =>
          createElement(item.icon, {
            className: "index-tab__icon",
            key: item.id,
          }),
        ),
      ),
    );
    const icons = [...drawings.container.querySelectorAll("svg")];
    expect(icons).toHaveLength(4);
    for (const svg of icons) {
      expect(svg.getAttribute("aria-hidden")).toBe("true");
      expect(svg.getAttribute("focusable")).toBe("false");
      expect(svg.getAttribute("viewBox")).toBe("0 0 24 24");
      expect(svg.getAttribute("fill")).toBe("none");
      expect(svg.getAttribute("stroke")).toBe("currentColor");
      expect(svg.getAttribute("stroke-linecap")).toBe("round");
      expect(svg.getAttribute("stroke-linejoin")).toBe("round");
      expect(["2", "2.4"]).toContain(svg.getAttribute("stroke-width"));
      expect(svg.querySelector("title")).toBeNull();
      expect(svg.getAttribute("role")).toBeNull();
      expect(svg.getAttribute("tabindex")).toBeNull();
    }

    const wrapped = render(
      createElement(AppIcon, { icon: BackChevronIcon, size: "small" }),
    );
    const back = wrapped.container.querySelector("svg");
    expect(back?.getAttribute("class")).toBe("app-icon app-icon--small");
    expect(back?.getAttribute("stroke-width")).toBe("2.4");
    expect(back?.getAttribute("aria-hidden")).toBe("true");
    expect(back?.getAttribute("focusable")).toBe("false");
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
    expect(tokens).not.toMatch(/--color-mixer:\s*#8dbbff/i);
  });
});
