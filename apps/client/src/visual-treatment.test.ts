import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

const here = dirname(fileURLToPath(import.meta.url));
const css = readFileSync(resolve(here, "visual-treatment.css"), "utf8");

// Replace only the transient pseudo-classes with test attributes. This lets
// the selector engine evaluate hover and press together, without relying on
// jsdom to synthesize pointer or keyboard pseudo-class state.
function stateRules(element: HTMLElement): CSSStyleRule[] {
  const sheet = document.createElement("style");
  sheet.textContent = css
    .replaceAll(":hover", "[data-test-hover]")
    .replaceAll(":active", "[data-test-active]");
  document.head.append(sheet);
  const rules: CSSStyleRule[] = [];
  function collect(list: CSSRuleList): void {
    for (const rule of Array.from(list)) {
      if ("selectorText" in rule) {
        const styleRule = rule as CSSStyleRule;
        if (element.matches(styleRule.selectorText)) rules.push(styleRule);
      }
      if ("cssRules" in rule) {
        collect((rule as CSSGroupingRule).cssRules);
      }
    }
  }
  collect(sheet.sheet!.cssRules);
  sheet.remove();
  return rules;
}

function pseudoRules(
  element: HTMLElement,
  pseudo: "::before" | "::after",
): CSSStyleRule[] {
  const sheet = document.createElement("style");
  sheet.textContent = css;
  document.head.append(sheet);
  const rules: CSSStyleRule[] = [];
  function collect(list: CSSRuleList): void {
    for (const rule of Array.from(list)) {
      if ("selectorText" in rule) {
        const styleRule = rule as CSSStyleRule;
        if (
          styleRule.selectorText.includes(pseudo) &&
          element.matches(styleRule.selectorText.replace(pseudo, ""))
        ) {
          rules.push(styleRule);
        }
      }
      if ("cssRules" in rule) {
        collect((rule as CSSGroupingRule).cssRules);
      }
    }
  }
  collect(sheet.sheet!.cssRules);
  sheet.remove();
  return rules;
}

function hasNoBorder(style: CSSStyleDeclaration): boolean {
  return (
    style.getPropertyValue("border-width") === "0px" ||
    ["0", "0px"].includes(style.getPropertyValue("border").toLowerCase())
  );
}

describe("action key states", () => {
  it.each([
    ["inline-action inline-action--primary", "--key-primary-press"],
    ["inline-action", "--key-secondary-press"],
    ["library-button library-button--primary", "--key-primary-press"],
    ["library-button library-button--secondary", "--key-secondary-press"],
  ])("uses the pressed face when %s is hovered and held", (classes, face) => {
    const key = document.createElement("button");
    key.className = classes;
    key.dataset["testHover"] = "";
    key.dataset["testActive"] = "";
    document.body.append(key);
    const rules = stateRules(key);
    const hoverRules = rules.filter((rule) =>
      rule.selectorText.includes("[data-test-hover]"),
    );
    const activeRules = rules.filter((rule) =>
      rule.selectorText.includes("[data-test-active]"),
    );
    expect(hoverRules).toHaveLength(0);
    expect(
      activeRules.some(
        (rule) =>
          rule.style.getPropertyValue("--prism-face") === `var(${face})`,
      ),
    ).toBe(true);
    expect(
      activeRules.some(
        (rule) => rule.style.getPropertyValue("--prism-y") === "0.0625rem",
      ),
    ).toBe(true);
    expect(
      activeRules.some(
        (rule) => rule.style.getPropertyValue("--key-depth") === "0",
      ),
    ).toBe(true);
    key.remove();
  });
});

describe("plugin action key fills", () => {
  it.each([
    [
      "plugin explorer secondary",
      "plugin-explorer",
      "library-button library-button--secondary",
      "refresh plugin explorer",
      "var(--key-secondary)",
    ],
    [
      "installed plugins primary",
      "installed-plugins",
      "library-button library-button--primary",
      "Refresh inventory",
      "var(--key-primary)",
    ],
    [
      "installed plugins secondary",
      "installed-plugins",
      "library-button library-button--secondary",
      "Add search folder",
      "var(--key-secondary)",
    ],
  ])(
    "uses borderless face and depth fills for %s",
    (_name, containerClass, buttonClass, label, face) => {
      const container = document.createElement("section");
      container.className = containerClass;
      const button = document.createElement("button");
      button.className = buttonClass;
      button.textContent = label;
      container.append(button);
      document.body.append(container);

      const buttonRules = stateRules(button);
      expect(
        buttonRules.some(
          (rule) =>
            hasNoBorder(rule.style) &&
            rule.style.background === "none" &&
            rule.style.boxShadow === "none",
        ),
      ).toBe(true);
      expect(
        buttonRules
          .map((rule) => rule.style.getPropertyValue("--prism-face"))
          .filter(Boolean)
          .at(-1),
      ).toBe(face);

      const beforeRules = pseudoRules(button, "::before");
      expect(
        beforeRules.some(
          (rule) =>
            hasNoBorder(rule.style) &&
            rule.style.background === "var(--prism-face)" &&
            rule.style.boxShadow === "none" &&
            rule.style.clipPath.startsWith("polygon("),
        ),
      ).toBe(true);

      const afterRules = pseudoRules(button, "::after");
      expect(
        afterRules.some(
          (rule) =>
            hasNoBorder(rule.style) &&
            rule.style.background === "var(--key-return)" &&
            ["", "none"].includes(rule.style.boxShadow) &&
            rule.style.clipPath.includes("var(--key-depth)"),
        ),
      ).toBe(true);
      container.remove();
    },
  );
});

describe("forced-colors field boundaries", () => {
  it.each([
    ["input", "index-field"],
    ["select", "preference-field"],
    ["textarea", "index-field"],
    ["input", "board-field"],
    ["input", "plugin-explorer__search"],
  ])("restores a visible system border on %s in %s", (tag, containerClass) => {
    const container = document.createElement("div");
    container.className = containerClass;
    const field = document.createElement(tag);
    container.append(field);
    document.body.append(container);
    const sheet = document.createElement("style");
    sheet.textContent = css;
    document.head.append(sheet);
    const media = Array.from(sheet.sheet!.cssRules).filter(
      (rule): rule is CSSMediaRule =>
        "media" in rule &&
        (rule as CSSMediaRule).media.mediaText === "(forced-colors: active)",
    );
    const matching = media
      .flatMap((rule) => Array.from(rule.cssRules))
      .filter(
        (rule): rule is CSSStyleRule =>
          "selectorText" in rule &&
          field.matches((rule as CSSStyleRule).selectorText),
      );
    expect(
      matching.some(
        (rule) => rule.style.border.toLowerCase() === "1px solid buttontext",
      ),
    ).toBe(true);
    sheet.remove();
    container.remove();
  });
});

describe("project readout separators", () => {
  it("uses transparent spacing instead of a painted divider", () => {
    const styles = readFileSync(resolve(here, "styles.css"), "utf8");
    const rules = [
      ...styles.matchAll(
        /(?:^|\n)\s*(?::where\([^\n]*\)\s+)?\.project-readouts\s*\{([^}]*)\}/g,
      ),
    ];
    expect(rules.length).toBeGreaterThan(0);
    for (const rule of rules) {
      expect(rule[1]).not.toMatch(
        /gap:\s*1px|background:\s*var\(--color-border\)/,
      );
    }
  });
});
