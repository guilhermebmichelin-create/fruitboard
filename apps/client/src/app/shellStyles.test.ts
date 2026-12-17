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

interface CssRuleLike {
  readonly cssText?: string;
  readonly selectorText?: string;
  readonly style?: CSSStyleDeclaration;
  readonly media?: { readonly mediaText: string };
  readonly cssRules?: CSSRuleList;
}

interface ViewportSize {
  readonly width: number;
  readonly height: number;
}

const layerOrder = ["reset", "base", "layout", "components"] as const;

function layerRank(name: string | null): number {
  if (name === null) return layerOrder.length;
  const index = layerOrder.indexOf(name as (typeof layerOrder)[number]);
  return index === -1 ? layerOrder.length : index;
}

function mediaMatches(mediaText: string, viewport: ViewportSize): boolean {
  const query = mediaText.trim();
  if (query === "" || !query.startsWith("(")) return false;
  return query.split(/\s+and\s+/i).every((rawCondition) => {
    const condition = rawCondition.trim();
    const match =
      /^\(\s*(min|max)-(width|height)\s*:\s*([0-9.]+)(rem|px)\s*\)$/i.exec(
        condition,
      );
    if (match === null) return false;
    const bound = match[1] ?? "";
    const axis = match[2] ?? "";
    const value =
      Number(match[3] ?? "0") * (match[4]?.toLowerCase() === "px" ? 1 : 16);
    const actual =
      axis.toLowerCase() === "width" ? viewport.width : viewport.height;
    return bound.toLowerCase() === "max" ? actual <= value : actual >= value;
  });
}

function flattenedRulesFor(viewport: ViewportSize): string {
  // Resolve matching media rules through the real cascade layers so these
  // assertions check computed styles rather than raw CSS text.
  const parser = document.createElement("style");
  parser.textContent = styles.replace(/^@import[^;]+;\s*$/gm, "");
  document.head.appendChild(parser);
  try {
    const sheet = parser.sheet;
    if (sheet === null) throw new Error("style sheet did not parse");
    const collected: Array<{
      readonly layer: string | null;
      readonly order: number;
      readonly css: string;
    }> = [];
    let order = 0;
    const visit = (rules: CSSRuleList, layer: string | null): void => {
      for (const raw of Array.from(rules)) {
        const rule = raw as unknown as CssRuleLike;
        const text = (rule.cssText ?? "").trimStart();
        if (text.startsWith("@layer")) {
          if (rule.cssRules !== undefined) {
            const name = /^@layer\s+([a-z-]+)/i.exec(text)?.[1] ?? layer;
            visit(rule.cssRules, name);
          }
          continue;
        }
        if (rule.media !== undefined && rule.cssRules !== undefined) {
          if (mediaMatches(rule.media.mediaText, viewport)) {
            visit(rule.cssRules, layer);
          }
          continue;
        }
        if (rule.selectorText !== undefined && rule.style !== undefined) {
          collected.push({
            layer,
            order,
            css: `${rule.selectorText}{${rule.style.cssText}}`,
          });
          order += 1;
        }
      }
    };
    visit(sheet.cssRules, null);
    collected.sort(
      (left, right) =>
        layerRank(left.layer) - layerRank(right.layer) ||
        left.order - right.order,
    );
    return collected.map((rule) => rule.css).join("\n");
  } finally {
    parser.remove();
  }
}

const shellFixture = `
<div class="app-enclosure" data-shell-layout="compact">
  <div class="app-bezel">
    <div class="app-shell">
      <header class="shell-rail">
        <div class="rail-brand"></div>
        <nav class="rail-keys"></nav>
      </header>
      <div class="shell-column">
        <div class="screen">
          <main class="main-content">
            <form class="preference-form"></form>
          </main>
        </div>
      </div>
      <div class="shell-nav-slot shell-nav-slot--bottom">
        <nav aria-label="primary" class="primary-navigation primary-navigation--bottom">
          <ul class="index-tabs">
            <li>
              <a class="index-tab" href="#library" style="--tab-color: var(--nav-library)">
                <span aria-hidden="true" class="index-tab__fin"></span>
                <span class="index-tab__icon"></span>
                <span class="index-tab__copy">
                  <span class="index-tab__name">library</span>
                  <span class="index-tab__subtitle">01 collection</span>
                </span>
                <span aria-hidden="true" class="index-tab__target"></span>
              </a>
            </li>
            <li>
              <span aria-disabled="true" role="link" class="index-tab index-tab--disabled" style="--tab-color: var(--nav-project)">
                <span aria-hidden="true" class="index-tab__fin"></span>
                <span class="index-tab__icon"></span>
                <span class="index-tab__copy">
                  <span class="index-tab__name">project</span>
                  <span class="index-tab__subtitle">02 detail</span>
                  <span class="index-tab__reason">choose a project in library or board</span>
                </span>
                <span aria-hidden="true" class="index-tab__target"></span>
              </span>
            </li>
            <li>
              <a class="index-tab" href="#board" style="--tab-color: var(--nav-board)">
                <span aria-hidden="true" class="index-tab__fin"></span>
                <span class="index-tab__icon"></span>
                <span class="index-tab__copy">
                  <span class="index-tab__name">board</span>
                  <span class="index-tab__subtitle">03 production</span>
                </span>
                <span aria-hidden="true" class="index-tab__target"></span>
              </a>
            </li>
            <li>
              <a class="index-tab" href="#plugins" style="--tab-color: var(--nav-plugins)">
                <span aria-hidden="true" class="index-tab__fin"></span>
                <span class="index-tab__icon"></span>
                <span class="index-tab__copy">
                  <span class="index-tab__name">plugins</span>
                  <span class="index-tab__subtitle">04 explorer</span>
                </span>
                <span aria-hidden="true" class="index-tab__target"></span>
              </a>
            </li>
          </ul>
        </nav>
      </div>
    </div>
  </div>
</div>
`;

function mountShellAt(viewport: ViewportSize): {
  readonly computed: (selector: string) => CSSStyleDeclaration;
  readonly dispose: () => void;
} {
  const style = document.createElement("style");
  style.textContent = flattenedRulesFor(viewport);
  const fixture = document.createElement("div");
  fixture.innerHTML = shellFixture;
  document.head.appendChild(style);
  document.body.appendChild(fixture);
  return {
    computed(selector) {
      const element = fixture.querySelector(selector);
      if (element === null) {
        throw new Error(`missing fixture element: ${selector}`);
      }
      return window.getComputedStyle(element);
    },
    dispose() {
      fixture.remove();
      style.remove();
    },
  };
}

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

  it("computes a scrollable compact shell with a non-collapsing content floor", () => {
    for (const viewport of [
      { width: 320, height: 300 },
      { width: 320, height: 675 },
    ]) {
      const view = mountShellAt(viewport);
      try {
        const shell = view.computed(".app-shell");
        expect(shell.display).toBe("flex");
        expect(shell.flexDirection).toBe("column");
        expect(shell.overflowX).toBe("hidden");
        expect(shell.overflowY).toBe("auto");

        const column = view.computed(".shell-column");
        expect(column.flexGrow).toBe("1");
        expect(column.flexShrink).toBe("1");
        expect(column.minHeight).toBe("256px");

        expect(view.computed(".shell-rail").flex).toBe("0 0 auto");
        expect(view.computed(".shell-nav-slot").flex).toBe("0 0 auto");
        expect(view.computed(".primary-navigation--bottom").flex).toBe(
          "0 0 auto",
        );
        expect(view.computed(".main-content").overflowY).toBe("auto");
      } finally {
        view.dispose();
      }
    }
  });

  it("computes compact tab card fit rules and the full-width disabled reason", () => {
    const view = mountShellAt({ width: 320, height: 300 });
    try {
      const active = view.computed(".index-tab:not(.index-tab--disabled)");
      expect(active.padding).toBe("8px");
      expect(active.columnGap).toBe("6px");
      expect(active.minHeight).toBe("48px");

      const copy = view.computed(
        ".index-tab:not(.index-tab--disabled) .index-tab__copy",
      );
      expect(copy.flexGrow).toBe("1");
      expect(
        view.computed(
          ".index-tab:not(.index-tab--disabled) .index-tab__subtitle",
        ).display,
      ).toBe("none");

      const disabled = view.computed(".index-tab--disabled");
      expect(disabled.display).toBe("grid");
      expect(disabled.gridTemplateAreas).toContain("reason reason reason");
      expect(disabled.padding).toBe("8px");
      expect(
        view.computed(".index-tab--disabled .index-tab__copy").display,
      ).toBe("contents");
    } finally {
      view.dispose();
    }
  });

  it("leaves the wide 1280x800 shell and tabs unchanged", () => {
    const view = mountShellAt({ width: 1280, height: 800 });
    try {
      const shell = view.computed(".app-shell");
      expect(shell.display).toBe("grid");
      expect(shell.overflowY).toBe("hidden");
      expect(view.computed(".shell-column").minHeight).toBe("0px");
      const card = view.computed(".index-tab:not(.index-tab--disabled)");
      expect(card.paddingLeft).toBe("20px");
      expect(card.paddingRight).toBe("16px");
      expect(
        view.computed(
          ".index-tab:not(.index-tab--disabled) .index-tab__subtitle",
        ).display,
      ).not.toBe("none");
    } finally {
      view.dispose();
    }
  });

  it("computes four equal top-tab columns at desktop width and a balanced 2x2 grid below", () => {
    for (const viewport of [
      { width: 1024, height: 640 },
      { width: 1280, height: 800 },
    ]) {
      const view = mountShellAt(viewport);
      try {
        const tabs = view.computed(".index-tabs");
        expect(tabs.display).toBe("grid");
        expect(tabs.gridTemplateColumns).toBe("repeat(4, minmax(0px, 1fr))");

        const card = view.computed(".index-tab:not(.index-tab--disabled)");
        expect(card.columnGap).toBe("8px");

        const reason = view.computed(".index-tab--disabled .index-tab__reason");
        expect(reason.whiteSpace).toBe("nowrap");
        expect(reason.overflowX).toBe("hidden");
        expect(reason.textOverflow).toBe("ellipsis");
      } finally {
        view.dispose();
      }
    }

    const medium = mountShellAt({ width: 900, height: 600 });
    try {
      const tabs = medium.computed(".index-tabs");
      expect(tabs.display).toBe("grid");
      expect(tabs.gridTemplateColumns).toBe("repeat(2, minmax(0px, 1fr))");
    } finally {
      medium.dispose();
    }
  });
});
