import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

const here = dirname(fileURLToPath(import.meta.url));
const css = readFileSync(resolve(here, "visual-treatment.css"), "utf8");
const forcedColorsActive = "(forced-colors: active)";

// Replace only the transient pseudo-classes with test attributes. This lets
// the selector engine evaluate hover and press together, without relying on
// jsdom to synthesize pointer or keyboard pseudo-class state.
function stateRules(
  element: HTMLElement,
  excludedMedia?: string,
): CSSStyleRule[] {
  const sheet = document.createElement("style");
  sheet.textContent = css
    .replaceAll(":hover", "[data-test-hover]")
    .replaceAll(":active", "[data-test-active]");
  document.head.append(sheet);
  const rules: CSSStyleRule[] = [];
  function collect(list: CSSRuleList): void {
    for (const rule of Array.from(list)) {
      if (
        excludedMedia !== undefined &&
        "media" in rule &&
        (rule as CSSMediaRule).media.mediaText === excludedMedia
      ) {
        continue;
      }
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
  excludedMedia?: string,
): CSSStyleRule[] {
  const sheet = document.createElement("style");
  sheet.textContent = css
    .replaceAll(":hover", "[data-test-hover]")
    .replaceAll(":active", "[data-test-active]");
  document.head.append(sheet);
  const rules: CSSStyleRule[] = [];
  function collect(list: CSSRuleList): void {
    for (const rule of Array.from(list)) {
      if (
        excludedMedia !== undefined &&
        "media" in rule &&
        (rule as CSSMediaRule).media.mediaText === excludedMedia
      ) {
        continue;
      }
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

type InteractionState = {
  hover: boolean;
  active: boolean;
  disabled: boolean;
  ariaDisabled: string | null;
  ariaPressed: string | null;
};

type InteractionRuleSet = { state: InteractionState; rules: CSSStyleRule[] };

function interactionStateRules(
  element: HTMLElement,
  collectRules: () => CSSStyleRule[],
): InteractionRuleSet[] {
  const attributeNames = [
    "data-test-hover",
    "data-test-active",
    "disabled",
    "aria-disabled",
    "aria-pressed",
  ];
  const originalAttributes = new Map<string, string | null>();
  for (const name of attributeNames) {
    originalAttributes.set(name, element.getAttribute(name));
  }
  const pointerStates = [
    { name: "rest", hover: false, active: false },
    { name: "hover", hover: true, active: false },
    { name: "active", hover: false, active: true },
    { name: "hover-active", hover: true, active: true },
  ] as const;
  // Include absent, false, true, and mixed ARIA values where applicable.
  const controlStates = [false, true].flatMap((disabled) =>
    [null, "false", "true"].flatMap((ariaDisabled) =>
      [null, "false", "true", "mixed"].map((ariaPressed) => ({
        disabled,
        ariaDisabled,
        ariaPressed,
      })),
    ),
  );
  const ruleSets: InteractionRuleSet[] = [];

  try {
    for (const controlState of controlStates) {
      for (const pointerState of pointerStates) {
        element.toggleAttribute("data-test-hover", pointerState.hover);
        element.toggleAttribute("data-test-active", pointerState.active);
        element.toggleAttribute("disabled", controlState.disabled);
        if (controlState.ariaDisabled === null) {
          element.removeAttribute("aria-disabled");
        } else {
          element.setAttribute("aria-disabled", controlState.ariaDisabled);
        }
        if (controlState.ariaPressed === null) {
          element.removeAttribute("aria-pressed");
        } else {
          element.setAttribute("aria-pressed", controlState.ariaPressed);
        }
        ruleSets.push({
          state: { ...controlState, ...pointerState },
          rules: collectRules(),
        });
      }
    }
  } finally {
    for (const [name, value] of originalAttributes) {
      if (value === null) element.removeAttribute(name);
      else element.setAttribute(name, value);
    }
  }

  return ruleSets;
}

function rulesForState(
  ruleSets: InteractionRuleSet[],
  state: Partial<InteractionState>,
): CSSStyleRule[] {
  const ruleSet = ruleSets.find(
    ({ state: candidate }) =>
      (state.hover === undefined || candidate.hover === state.hover) &&
      (state.active === undefined || candidate.active === state.active) &&
      (state.disabled === undefined || candidate.disabled === state.disabled) &&
      (state.ariaDisabled === undefined ||
        candidate.ariaDisabled === state.ariaDisabled) &&
      (state.ariaPressed === undefined ||
        candidate.ariaPressed === state.ariaPressed),
  );
  return ruleSet?.rules ?? [];
}

function hasNoBorder(style: CSSStyleDeclaration): boolean {
  return (
    style.getPropertyValue("border-width") === "0px" ||
    ["0", "0px"].includes(style.getPropertyValue("border").toLowerCase())
  );
}

function hasPaintedBorderOrShadow(style: CSSStyleDeclaration): boolean {
  const isZeroLength = (value: string) =>
    /^0(?:\.0+)?(?:[a-z%]+)?$/.test(value);
  const borderLineProperty =
    /^border(?:-(?:top|right|bottom|left|block|inline|block-start|block-end|inline-start|inline-end))?(?:-(?:width|style))?$/;
  // CSSOM expands `border: 0` with a default border-image width of 1.
  const explicitBorderImageWidth = style.cssText.match(
    /(?:^|;)\s*border-image-width\s*:\s*([^;]+)/i,
  )?.[1];
  const explicitBorderImage = style.cssText.match(
    /(?:^|;)\s*border-image\s*:\s*([^;]+)/i,
  )?.[1];

  if (
    explicitBorderImage !== undefined &&
    explicitBorderImage.trim().toLowerCase() !== "none"
  ) {
    return true;
  }
  if (
    explicitBorderImageWidth !== undefined &&
    !explicitBorderImageWidth
      .trim()
      .toLowerCase()
      .split(/\s+/)
      .every(isZeroLength)
  ) {
    return true;
  }

  for (let index = 0; index < style.length; index += 1) {
    const property = style.item(index).toLowerCase();
    const value = style.getPropertyValue(property).trim().toLowerCase();

    if (
      (property === "box-shadow" && value !== "none") ||
      (property === "filter" && /\bdrop-shadow\s*\(/.test(value))
    ) {
      return true;
    }
    if (!borderLineProperty.test(property)) continue;

    if (property.endsWith("-width")) {
      if (!value.split(/\s+/).every(isZeroLength)) return true;
      continue;
    }
    if (property.endsWith("-style")) {
      if (
        !value.split(/\s+/).every((part) => ["none", "hidden"].includes(part))
      ) {
        return true;
      }
      continue;
    }
    if (["none", "hidden"].includes(value)) continue;
    if (value.split(/\s+/).some(isZeroLength)) continue;
    return true;
  }

  return false;
}

describe("painted edge detection", () => {
  it.each([
    ["border-image-width", "1"],
    ["filter", "drop-shadow(0 0 1px currentColor)"],
  ])("recognizes %s as a painted edge", (property, value) => {
    const style = document.createElement("div").style;
    style.setProperty(property, value);
    expect(style.getPropertyValue(property)).not.toBe("");
    expect(hasPaintedBorderOrShadow(style)).toBe(true);
  });
});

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

      // Forced-colors intentionally restore a visible system border.
      const buttonRuleSets = interactionStateRules(button, () =>
        stateRules(button, forcedColorsActive),
      );
      const buttonRules = buttonRuleSets.flatMap((ruleSet) => ruleSet.rules);
      const buttonRulesFor = (state: Partial<InteractionState>) =>
        rulesForState(buttonRuleSets, state);
      expect(
        buttonRulesFor({ hover: true, active: false }).some((rule) =>
          rule.selectorText.includes("[data-test-hover]"),
        ),
      ).toBe(true);
      expect(
        buttonRulesFor({ hover: false, active: true }).some((rule) =>
          rule.selectorText.includes("[data-test-active]"),
        ),
      ).toBe(true);
      expect(
        buttonRulesFor({
          disabled: true,
          ariaDisabled: null,
          ariaPressed: null,
          hover: false,
          active: false,
        }).some(
          (rule) =>
            rule.style.getPropertyValue("--prism-face") ===
            "var(--key-disabled)",
        ),
      ).toBe(true);
      expect(
        buttonRulesFor({
          disabled: false,
          ariaDisabled: "true",
          ariaPressed: null,
          hover: false,
          active: false,
        }).some(
          (rule) =>
            rule.style.getPropertyValue("--prism-face") ===
            "var(--key-disabled)",
        ),
      ).toBe(true);
      expect(
        buttonRulesFor({
          disabled: false,
          ariaDisabled: null,
          ariaPressed: "true",
          hover: false,
          active: false,
        }).some(
          (rule) =>
            rule.style.getPropertyValue("--prism-face") ===
            "var(--key-selected)",
        ),
      ).toBe(true);
      expect(
        buttonRuleSets.some(
          (ruleSet) => ruleSet.state.ariaDisabled === "false",
        ),
      ).toBe(true);
      expect(
        buttonRuleSets.some((ruleSet) => ruleSet.state.ariaPressed === "false"),
      ).toBe(true);
      expect(
        buttonRuleSets.some((ruleSet) => ruleSet.state.ariaPressed === "mixed"),
      ).toBe(true);
      const buttonFaceRule = buttonRules.find(
        (rule) =>
          rule.style.background === "none" &&
          rule.style.getPropertyValue("--prism-face") !== "",
      );
      expect(buttonFaceRule).toBeDefined();
      expect(buttonFaceRule && hasNoBorder(buttonFaceRule.style)).toBe(true);
      expect(buttonFaceRule?.style.boxShadow).toBe("none");
      expect(
        buttonRules.some(
          (rule) => rule.style.getPropertyValue("--prism-face") === face,
        ),
      ).toBe(true);
      expect(
        buttonRules.every((rule) => !hasPaintedBorderOrShadow(rule.style)),
      ).toBe(true);

      const beforeRuleSets = interactionStateRules(button, () =>
        pseudoRules(button, "::before", forcedColorsActive),
      );
      const beforeRules = beforeRuleSets.flatMap((ruleSet) => ruleSet.rules);
      const beforeRulesFor = (state: Partial<InteractionState>) =>
        rulesForState(beforeRuleSets, state);
      expect(
        beforeRulesFor({
          disabled: true,
          ariaDisabled: null,
          hover: false,
          active: false,
        }).some((rule) => rule.style.opacity === "1"),
      ).toBe(true);
      expect(
        beforeRulesFor({
          disabled: false,
          ariaDisabled: "true",
          hover: false,
          active: false,
        }).some((rule) => rule.style.opacity === "1"),
      ).toBe(true);
      expect(
        beforeRules.every((rule) => !hasPaintedBorderOrShadow(rule.style)),
      ).toBe(true);
      const beforeFaceRule = beforeRules.find(
        (rule) => rule.style.background === "var(--prism-face)",
      );
      expect(beforeFaceRule).toBeDefined();
      expect(beforeFaceRule && hasNoBorder(beforeFaceRule.style)).toBe(true);
      expect(beforeFaceRule?.style.boxShadow).toBe("none");
      expect(
        beforeRules.some(
          (rule) =>
            rule.style.background === "var(--prism-face)" &&
            rule.style.clipPath.startsWith("polygon("),
        ),
      ).toBe(true);

      const afterRuleSets = interactionStateRules(button, () =>
        pseudoRules(button, "::after", forcedColorsActive),
      );
      const afterRules = afterRuleSets.flatMap((ruleSet) => ruleSet.rules);
      expect(
        afterRules.every((rule) => !hasPaintedBorderOrShadow(rule.style)),
      ).toBe(true);
      const afterDepthRule = afterRules.find(
        (rule) => rule.style.background === "var(--key-return)",
      );
      expect(afterDepthRule).toBeDefined();
      expect(afterDepthRule && hasNoBorder(afterDepthRule.style)).toBe(true);
      expect(
        afterRules.some(
          (rule) =>
            rule.style.background === "var(--key-return)" &&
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
