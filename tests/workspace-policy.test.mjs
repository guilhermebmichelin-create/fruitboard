import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import test from "node:test";
import { readToolchainPolicy } from "../scripts/lib/toolchain-policy.mjs";

const policy = readToolchainPolicy();
const readRootFile = (path) =>
  readFileSync(new URL(`../${path}`, import.meta.url), "utf8");

test("interface icons never depend on platform emoji rendering", () => {
  for (const dir of ["apps/client/src", "packages/ui/src"]) {
    for (const name of readdirSync(
      new URL("../" + dir + "/", import.meta.url),
      { recursive: true },
    )) {
      if (!/\.(tsx?|css)$/.test(name) || /\.(test|fixture)\./.test(name))
        continue;
      const source = readRootFile(dir + "/" + name);
      assert.doesNotMatch(
        source,
        /[\p{Extended_Pictographic}\p{Regional_Indicator}\uFE0F\u20E3]/u,
        name,
      );
    }
  }
});

const readHexToken = (css, name) => {
  const value = css.match(new RegExp(`--${name}:\\s*(#[0-9a-f]{6})`, "i"))?.[1];
  assert.ok(value, `missing hexadecimal token --${name}`);
  return value;
};

// Resolve semantic aliases instead of assuming every role is a literal color.
const resolveColorToken = (css, name, seen = new Set()) => {
  assert.ok(!seen.has(name), `cyclic color alias --${name}`);
  seen.add(name);
  const value = css.match(new RegExp(`--${name}:\\s*([^;]+);`))?.[1].trim();
  assert.ok(value, `missing color token --${name}`);
  if (/^#[0-9a-f]{6}$/i.test(value)) return value;
  const alias = value.match(/^var\(--([a-z0-9-]+)\)$/i);
  assert.ok(alias, `unsupported color token --${name}: ${value}`);
  return resolveColorToken(css, alias[1], seen);
};

const relativeLuminance = (hex) => {
  const channels = hex
    .slice(1)
    .match(/.{2}/g)
    .map((channel) => Number.parseInt(channel, 16) / 255)
    .map((channel) =>
      channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4,
    );

  return channels[0] * 0.2126 + channels[1] * 0.7152 + channels[2] * 0.0722;
};

const contrastRatio = (first, second) => {
  const luminances = [relativeLuminance(first), relativeLuminance(second)].sort(
    (left, right) => right - left,
  );
  return (luminances[0] + 0.05) / (luminances[1] + 0.05);
};

test("JavaScript manifests agree with the central toolchain policy", () => {
  const packageJson = JSON.parse(readRootFile("package.json"));
  assert.equal(packageJson.engines.node, policy.node);
  assert.equal(packageJson.engines.pnpm, policy.pnpm);
  assert.match(
    packageJson.packageManager,
    new RegExp(`^pnpm@${policy.pnpm}\\+sha512\\.`),
  );
  assert.equal(packageJson.devDependencies.corepack, policy.corepack);
});

test("Rust and Python pins agree with the central policy", () => {
  assert.equal(readRootFile(".node-version").trim(), policy.node);
  assert.equal(readRootFile(".python-version").trim(), policy.python);
  assert.match(
    readRootFile("rust-toolchain.toml"),
    new RegExp(`channel = "${policy.rust}"`),
  );
  assert.match(
    readRootFile("pyproject.toml"),
    /requires-python = "==3\.11\.\*"/,
  );
});

test("research environment contains no PyFLP dependency", () => {
  const dependencyFiles = `${readRootFile("pyproject.toml")}\n${readRootFile("uv.lock")}`;
  assert.doesNotMatch(dependencyFiles, /pyflp/i);
});

test("privacy and generated-output ignore rules remain present", () => {
  const gitignore = readRootFile(".gitignore");
  for (const pattern of [
    "*.flp",
    "*.fst",
    "*.wav",
    "*.mp3",
    "*.flac",
    ".env",
    "node_modules/",
    "target/",
    ".venv/",
    "*.db",
    "*.db-*",
    "*.sqlite-*",
    "*.sqlite3-*",
    "backups/",
  ]) {
    assert.match(
      gitignore,
      new RegExp(`^${pattern.replaceAll("*", "\\*")}$`, "m"),
    );
  }
});

test("application manifests use exact dependency versions", () => {
  for (const path of [
    "apps/client/package.json",
    "apps/desktop/package.json",
    "packages/ui/package.json",
  ]) {
    const manifest = JSON.parse(readRootFile(path));

    for (const section of ["dependencies", "devDependencies"]) {
      for (const [name, version] of Object.entries(manifest[section] ?? {})) {
        if (name.startsWith("@fruitboard/")) {
          assert.equal(
            version,
            "workspace:*",
            `${path} must resolve ${name} from this workspace`,
          );
          continue;
        }

        assert.match(
          version,
          /^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/,
          `${path} must pin ${name} exactly`,
        );
      }
    }
  }
});

test("the shared UI package owns the accessible shell token vocabulary", () => {
  const clientManifest = JSON.parse(readRootFile("apps/client/package.json"));
  const uiManifest = JSON.parse(readRootFile("packages/ui/package.json"));
  const tokens = readRootFile("packages/ui/src/tokens.css");
  const clientStyles = readRootFile("apps/client/src/styles.css");

  assert.equal(clientManifest.dependencies["@fruitboard/ui"], "workspace:*");
  assert.equal(uiManifest.exports["./tokens.css"], "./src/tokens.css");
  assert.match(clientStyles, /@import "@fruitboard\/ui\/tokens\.css"/);
  assert.doesNotMatch(clientStyles, /#[0-9a-f]{3,8}\b|\brgb\(/i);

  for (const tokenGroup of [
    "font-family",
    "font-size",
    "space",
    "color-surface",
    "color-border",
    "border-width",
    "radius",
    "shadow",
    "duration",
    "focus-outline",
    "icon-size",
    "control-size",
  ]) {
    assert.match(tokens, new RegExp(`--${tokenGroup}`));
  }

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
    ["nav-library", "#8dbbff"],
    ["nav-project", "#50daa0"],
    ["nav-home", "#50daa0"],
    ["nav-board", "#ff804d"],
    ["nav-plugins", "#9a9a94"],
    ["nav-preferences", "#b9b9b0"],
    ["nav-releases", "#b7aaff"],
    ["wordmark-blue", "#62a9ed"],
    ["stage-idea", "#58baff"],
    ["stage-sketch", "#b29aff"],
    ["stage-arrangement", "#ff6597"],
    ["stage-mix", "#ffb463"],
    ["stage-finalized", "#44e3a1"],
  ]) {
    assert.match(
      tokens,
      new RegExp(`--${name}:\\s*${value};`, "i"),
      `shared token --${name} must keep the approved value`,
    );
  }
  assert.match(tokens, /color-scheme:\s*dark/);
  assert.doesNotMatch(tokens, /color-scheme:\s*light/);

  assert.match(clientStyles, /prefers-reduced-motion: reduce/);
  assert.match(clientStyles, /forced-colors: active/);
  assert.match(clientStyles, /var\(--control-size-touch\)/);
  assert.match(clientStyles, /var\(--duration-spin\)/);
  assert.doesNotMatch(clientStyles, /0\.0625rem solid/);
  assert.doesNotMatch(clientStyles, /gradient|blur\(|backdrop-filter/i);

  for (const [foreground, background] of [
    ["color-text", "color-surface"],
    ["color-text", "color-canvas"],
    ["color-text-muted", "color-surface"],
    ["color-text-muted", "color-canvas"],
    ["color-text-muted", "color-border"],
    ["color-text-on-dark", "color-sidebar"],
    ["color-text-on-dark-muted", "color-sidebar"],
    ["color-accent-strong", "color-accent-soft"],
    ["color-text-on-accent", "color-accent"],
    ["color-text-on-accent", "action-top"],
    ["color-danger", "color-danger-soft"],
    // Pairs actually used by the CSS: preference and library error text,
    // the narrow-layout connection error, the desktop sidebar connection
    // error (via its on-dark token), and the stale-banner warning text.
    ["color-danger", "color-surface"],
    ["color-danger", "color-canvas"],
    ["color-danger", "color-border"],
    ["color-danger-on-dark", "color-sidebar"],
    ["color-warning", "color-surface-subtle"],
    ["color-warning", "color-surface"],
    ["color-note", "color-surface"],
    ["color-automation", "color-surface"],
    ["color-mixer", "color-surface"],
  ]) {
    assert.ok(
      contrastRatio(
        readHexToken(tokens, foreground),
        readHexToken(tokens, background),
      ) >= 4.5,
      `${foreground} must retain WCAG AA text contrast on ${background}`,
    );
  }

  for (const [foreground, background] of [
    ["focus", "surface"],
    ["focus", "enclosure"],
    ["action", "surface"],
    ["on-accent", "action"],
    ["ink", "surface"],
    ["ink", "enclosure"],
  ]) {
    assert.ok(
      contrastRatio(
        readHexToken(tokens, foreground),
        readHexToken(tokens, background),
      ) >= 3,
      `${foreground} must retain 3:1 non-text contrast on ${background}`,
    );
  }
});

test("desktop stage marks, control fills and focus colors retain calculated contrast", () => {
  const tokens = readRootFile("packages/ui/src/tokens.css");
  const styles = readRootFile("apps/client/src/styles.css");
  const treatment = readRootFile("apps/client/src/visual-treatment.css");
  const entry = readRootFile("apps/client/src/entries/desktop.tsx");

  const blueprint = readRootFile("apps/client/src/blueprint.css");
  // Keep the underlying control states and their contrast pairs available
  // beneath the workspace rules, including high-contrast system colors.
  assert.ok(entry.includes('import "../blueprint.css"'));
  assert.match(
    blueprint,
    /@import "\.\/styles\.css" layer\(foundation\);\s*@import "\.\/visual-treatment\.css" layer\(controls\);\s*@import "\.\/navigation-treatment\.css";/,
  );
  for (const role of [
    "key-primary",
    "key-primary-hover",
    "key-primary-press",
  ]) {
    assert.ok(treatment.includes(`--prism-face: var(--${role})`));
  }
  assert.match(treatment, /--prism-face:\s*var\(--key-secondary\)/);
  assert.match(treatment, /--prism-face:\s*var\(--key-secondary-hover\)/);
  assert.match(treatment, /--prism-face:\s*var\(--key-secondary-press\)/);
  assert.match(treatment, /--prism-face:\s*var\(--key-selected\)/);
  // Both project searches use the shared non-file text input rule. Keep
  // its rest face and ink tied to the contrast pairs checked below.
  for (const [page, id] of [
    ["library/LibraryPage", "library-search"],
    ["board/BoardPage", "board-search"],
  ]) {
    const markup = readRootFile(`apps/client/src/${page}.tsx`);
    const field = markup.match(
      new RegExp(
        `<label className="index-field" htmlFor="${id}">([\\s\\S]*?)</label>`,
      ),
    );
    assert.match(
      field?.[1] ?? "",
      new RegExp(`<input\\s+id="${id}"[^>]*type="search"`),
    );
  }
  assert.match(
    treatment,
    /:is\(\s*input:not\(\[type="checkbox"\]\):not\(\[type="radio"\]\):not\(\[type="range"\]\):not\(\s*\[type="file"\]\s*\),\s*select,\s*textarea\s*\)\s*\{[^}]*background-color:\s*var\(--key-secondary\);[^}]*color:\s*var\(--ink\);/,
  );
  assert.match(treatment, /background-color:\s*var\(--key-secondary-hover\)/);
  assert.match(
    treatment,
    /\.library-jumps button,[\s\S]*?\.library-jumps__link/,
  );
  assert.match(
    styles,
    /outline:\s*var\(--focus-outline-width\) solid var\(--color-focus\)/,
  );
  assert.match(tokens, /--focus-outline-width:\s*0\.1875rem/);
  for (const stage of [
    "idea",
    "sketch",
    "arrangement",
    "mix",
    "finalized",
    "custom",
  ]) {
    for (const background of ["surface", "panel", "card", "inset"]) {
      assert.ok(
        contrastRatio(
          resolveColorToken(tokens, `color-stage-${stage}`),
          resolveColorToken(tokens, background),
        ) >= 3,
        `stage ${stage} on ${background}`,
      );
    }
  }
  // Jump controls and search sit on dark planes. Hover and press are distinct
  // painted faces; focus has an offset, so the surrounding plane is adjacent.
  for (const foreground of [
    "key-primary",
    "key-primary-hover",
    "key-primary-press",
    "key-secondary",
    "key-secondary-hover",
    "key-secondary-press",
    "key-selected",
    "color-focus",
  ]) {
    for (const background of ["surface", "panel", "card", "inset"]) {
      assert.ok(
        contrastRatio(
          resolveColorToken(tokens, foreground),
          resolveColorToken(tokens, background),
        ) >= 3,
        `${foreground} on ${background}`,
      );
    }
  }

  // Text painted on the key fills. Secondary keys and text fields carry ink
  // text at rest and on hover (visual-treatment sets --ink for both) and
  // on-accent text while pressed; primary and selected keys carry on-accent
  // text. Disabled keys keep secondary text on the disabled face; the face
  // itself is an inactive component and exempt from boundary contrast.
  assert.match(treatment, /background-color:\s*var\(--key-secondary-hover\)/);
  assert.match(treatment, /color:\s*var\(--ink\);/);
  assert.match(treatment, /color:\s*var\(--on-accent\);/);
  assert.match(treatment, /--key-disabled/);
  for (const [foreground, background] of [
    ["ink", "key-secondary"],
    ["ink", "key-secondary-hover"],
    ["on-accent", "key-secondary-press"],
    ["on-accent", "key-primary"],
    ["on-accent", "key-primary-hover"],
    ["on-accent", "key-primary-press"],
    ["on-accent", "key-selected"],
    ["on-accent", "action"],
    ["secondary", "key-disabled"],
  ]) {
    assert.ok(
      contrastRatio(
        resolveColorToken(tokens, foreground),
        resolveColorToken(tokens, background),
      ) >= 4.5,
      `${foreground} text on ${background} must retain AA contrast`,
    );
  }

  // Body text on the desktop planes the treatment paints (panel sections,
  // card records, inset columns), not only the shell surface. Stage names
  // also appear as text, so they are locked at text contrast on those
  // planes in addition to the 3:1 mark contrast above.
  assert.match(treatment, /background-color:\s*var\(--panel\)/);
  assert.match(treatment, /background-color:\s*var\(--card\)/);
  assert.match(treatment, /background:\s*var\(--inset\)/);
  for (const foreground of ["color-text", "color-text-muted"]) {
    for (const background of ["panel", "card", "inset"]) {
      assert.ok(
        contrastRatio(
          resolveColorToken(tokens, foreground),
          resolveColorToken(tokens, background),
        ) >= 4.5,
        `${foreground} text on ${background}`,
      );
    }
  }
  for (const stage of [
    "idea",
    "sketch",
    "arrangement",
    "mix",
    "finalized",
    "custom",
  ]) {
    for (const background of ["surface", "panel", "card", "inset"]) {
      assert.ok(
        contrastRatio(
          resolveColorToken(tokens, `color-stage-${stage}`),
          resolveColorToken(tokens, background),
        ) >= 4.5,
        `stage text ${stage} on ${background}`,
      );
    }
  }

  // The original weak-boundary pairs: jump/search boundary tokens on the
  // inset plane they sit on. In the shipped path the boundary these tokens
  // name is carried by the key fills locked above; the token pair itself is
  // locked here so the tokens cannot drift below boundary contrast.
  for (const foreground of [
    "secondary",
    "color-border-strong",
    "color-focus",
  ]) {
    assert.ok(
      contrastRatio(
        resolveColorToken(tokens, foreground),
        resolveColorToken(tokens, "inset"),
      ) >= 3,
      `${foreground} boundary on inset`,
    );
  }

  // Lock the scan ruler and its marker against the card. The unfilled
  // track is decorative and the adjacent text carries the numeric value.
  assert.match(styles, /background:\s*var\(--present\)/);
  assert.match(styles, /background:\s*var\(--missing\)/);
  assert.match(treatment, /scrollbar-color:\s*var\(--scroll-thumb\)/);
  const board = readRootFile("apps/client/src/board.css");
  assert.match(
    board,
    /\.library-progress__segments\s*{\s*--stage-color:\s*var\(--blueprint\)/,
  );
  assert.match(board, /\.progress-scale\s*{[^}]*color:\s*var\(--stage-color\)/);
  for (const part of ["scale-ruler", "scale-index"]) {
    assert.match(
      board,
      new RegExp(
        "[.]" + part + "::before\\s*{[^}]*background:\\s*currentColor",
      ),
    );
  }
  for (const foreground of ["present", "missing"]) {
    for (const background of ["surface", "panel", "card", "inset"]) {
      assert.ok(
        contrastRatio(
          resolveColorToken(tokens, foreground),
          resolveColorToken(tokens, background),
        ) >= 3,
        `${foreground} LED on ${background}`,
      );
    }
  }
  for (const foreground of [
    "scroll-thumb",
    "scroll-thumb-hover",
    "scroll-thumb-drag",
  ]) {
    assert.ok(
      contrastRatio(
        resolveColorToken(tokens, foreground),
        resolveColorToken(tokens, "scroll-track"),
      ) >= 3,
      `${foreground} on scroll-track`,
    );
  }
  assert.ok(
    contrastRatio(
      resolveColorToken(tokens, "blueprint"),
      resolveColorToken(tokens, "card"),
    ) >= 3,
    "scan progress ruler and marker on card",
  );
});

test("Blueprint text, selected states and control boundaries remain legible", () => {
  const tokens = readRootFile("packages/ui/src/tokens.css");
  for (const surface of ["enclosure", "recess", "deck"]) {
    for (const role of [
      "paper",
      "muted",
      "blueprint",
      "signal",
      "result",
      "guide",
    ]) {
      const minimum = role === "guide" ? 3 : 4.5;
      const ratio = contrastRatio(
        readHexToken(tokens, surface),
        readHexToken(tokens, role),
      );
      assert.ok(
        ratio >= minimum,
        role + " on " + surface + " falls below " + minimum + ":1",
      );
    }
  }
  const styles = readRootFile("apps/client/src/blueprint.css");
  assert.match(styles, /prefers-reduced-motion: reduce/);
  assert.match(styles, /forced-colors: active/);
  assert.doesNotMatch(styles, /https?:/);
});

test("Blueprint uses bundled typefaces and shared stage roles", () => {
  const tokens = readRootFile("packages/ui/src/tokens.css");
  const legacyStageTokens = readRootFile(
    "packages/ui/src/library-projects-tokens.css",
  );
  const clientStyles = readRootFile("apps/client/src/styles.css");

  assert.match(
    tokens,
    /--font-family-sans:\s*"Inter Tight", "Helvetica Neue", Helvetica, Arial, sans-serif;/,
  );
  assert.match(
    tokens,
    /--font-family-mono:\s*"Space Mono", ui-monospace, Menlo, monospace;/,
  );
  assert.doesNotMatch(tokens, /Segoe|Cascadia/);
  assert.match(tokens, /font-synthesis:\s*none;/);

  // Every typography size is expressed in rem, without viewport units that
  // would ignore text scaling (especially the responsive screen title).
  const sizes = [...tokens.matchAll(/--font-size-[a-z-]+:\s*([^;]+);/g)];
  assert.ok(sizes.length >= 20, "role font sizes must be defined");
  for (const [, value] of sizes) {
    assert.match(value, /rem\b/);
    assert.doesNotMatch(value, /px\b/);
    assert.doesNotMatch(value, /\d(?:\.\d+)?v[wh]\b/);
  }
  const screenTitleSteps = [
    ...tokens.matchAll(/--font-size-screen-title:\s*([^;]+);/g),
  ].map(([, value]) => value.trim());
  assert.deepEqual(screenTitleSteps, [
    "2.125rem",
    "2.25rem",
    "2.5rem",
    "2.75rem",
    "3rem",
    "3.2rem",
    "3.25rem",
  ]);

  // No legacy competing weight defaults or uppercase control styling remains.
  assert.doesNotMatch(tokens, /--font-weight-(?:regular|medium|bold)/);
  assert.doesNotMatch(tokens, /:\s*720;/);
  assert.doesNotMatch(clientStyles, /text-transform:\s*uppercase/);
  for (const match of clientStyles.matchAll(
    /font-(?:size|weight):\s*([^;]+);/g,
  )) {
    assert.match(
      match[1].trim(),
      /^(?:var\(|100%$)/,
      `unexpected raw typography value: ${match[1]}`,
    );
  }

  // Stage roles must use the published palette without repeating a fill.
  const stages = [
    "idea",
    "sketch",
    "arrangement",
    "mix",
    "finalized",
    "custom",
  ];
  const fills = stages.map((stage) => {
    const fill = resolveColorToken(tokens, "color-stage-" + stage);
    assert.equal(fill, readHexToken(tokens, "stage-" + stage));
    return fill.toLowerCase();
  });
  assert.equal(new Set(fills).size, stages.length);
  assert.equal(readHexToken(tokens, "stage-custom"), "#9a9a94");
  assert.doesNotMatch(legacyStageTokens, /#[0-9a-f]{3,8}\b/i);
  assert.match(
    legacyStageTokens,
    /--color-library-stage-sketch:\s*var\(--color-stage-sketch\);/,
  );
  assert.doesNotMatch(
    clientStyles,
    /color-library-stage|var\(--color-stage-[a-z]+,\s*var\(--color-stage/,
  );
});

test("the client uses the approved custom pictograms without a stock icon dependency", () => {
  const clientManifest = JSON.parse(readRootFile("apps/client/package.json"));
  const lockfile = readRootFile("pnpm-lock.yaml");
  const icons = readRootFile("apps/client/src/icons.tsx");
  const identity = readRootFile("docs/design/identity/fruitboard-small.svg");

  assert.equal(clientManifest.dependencies["lucide-react"], undefined);
  assert.doesNotMatch(lockfile, /lucide-react/);
  assert.match(icons, /strokeWidth=\{1\.25\}/);
  assert.match(icons, /vectorEffect="non-scaling-stroke"/);
  for (const name of [
    "access",
    "album-flag",
    "archive",
    "associate",
    "branch",
    "confirm",
    "cover",
    "current",
    "exports",
    "filter",
    "final",
    "genre",
    "match",
    "merge",
    "move",
    "notes",
    "order",
    "pause",
    "play",
    "ready",
    "recheck",
    "reject",
    "releases",
    "replace",
    "seek",
    "stop",
    "tag",
    "track",
    "unlink",
    "unmerge",
    "versions",
    "volume",
  ]) {
    const source = readRootFile(`docs/design/icons/${name}.svg`);
    const path = source.match(/<path d="([^"]+)"/)?.[1];
    assert.ok(path, `approved icon ${name} must have its path`);
    assert.ok(icons.includes(path), `approved icon ${name} path must match`);
  }
  for (const asset of [
    "apps/client/src/assets/fruitboard-small.svg",
    "apps/desktop/src-tauri/icons/app-icon.svg",
    "apps/desktop/src-tauri/icons/app-icon-small.svg",
  ]) {
    assert.equal(
      readRootFile(asset),
      identity,
      `${asset} must keep the approved DS-8b fruit`,
    );
  }
});

test("the Phase 1 shell does not introduce PWA or scanner authority", () => {
  const clientManifest = JSON.parse(readRootFile("apps/client/package.json"));
  const dependencyNames = Object.keys({
    ...clientManifest.dependencies,
    ...clientManifest.devDependencies,
  }).join("\n");
  const navigation = readRootFile("apps/client/src/app/navigation.ts");

  assert.doesNotMatch(dependencyNames, /(?:workbox|vite-plugin-pwa)/i);
  assert.doesNotMatch(navigation, /(?:scanner|service worker)/i);
});

test("Cargo workspace includes the isolated filesystem reconciliation core", () => {
  const cargoManifest = readRootFile("Cargo.toml");

  for (const member of [
    "apps/desktop/src-tauri",
    "crates/foundation-sidecar-smoke",
    "crates/storage-sqlite",
    "crates/reconciliation",
    "crates/plugin-inventory",
  ]) {
    assert.match(cargoManifest, new RegExp(`"${member}"`));
  }
  assert.doesNotMatch(cargoManifest, /(?:scanner|parser-protocol)/);
});
