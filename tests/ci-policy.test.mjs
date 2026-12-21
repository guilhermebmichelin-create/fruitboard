import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const readRootFile = (path) =>
  readFileSync(new URL(`../${path}`, import.meta.url), "utf8");

const workflow = readRootFile(".github/workflows/foundation.yml");

const securityWorkflows = [
  readRootFile(".github/workflows/codeql.yml"),
  readRootFile(".github/workflows/dependency-review.yml"),
];

const workflowJob = (name) => {
  const marker = `  ${name}:\n`;
  const start = workflow.indexOf(marker);
  assert.notEqual(start, -1, `${name} job must be present`);

  const bodyStart = start + marker.length;
  const nextJob = workflow.slice(bodyStart).match(/^  [A-Za-z0-9_.-]+:\n/m);
  const end = nextJob ? bodyStart + nextJob.index : workflow.length;
  return workflow.slice(start, end);
};

test("foundation CI exposes stable, always-present checks", () => {
  for (const job of [
    "docs-policy",
    "client",
    "rust-portable",
    "migration",
    "flp-parser-portable",
    "windows-foundation",
    "security",
  ]) {
    assert.match(workflow, new RegExp(`^  ${job}:\\n    name: ${job}$`, "m"));
  }

  assert.match(workflow, /^  pull_request:$/m);
  assert.match(workflow, /^  push:$/m);
  assert.match(workflow, /^  workflow_dispatch:$/m);
  assert.doesNotMatch(workflow, /pull_request_target|\n\s+paths(?:-ignore)?:/);
  assert.doesNotMatch(workflow, /^    if:/m);
  assert.doesNotMatch(workflow, /continue-on-error:/);
});

test("workflow permissions and third-party execution fail closed", () => {
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.match(workflow, /cancel-in-progress: true/);
  assert.doesNotMatch(workflow, /\bsecrets[.:]/);
  assert.doesNotMatch(workflow, /upload-artifact|release|publish/i);

  const actionReferences = [
    ...workflow.matchAll(/^\s*uses:\s*([^\s#]+)$/gm),
  ].map((match) => match[1]);
  const approvedActionReferences = new Set([
    "actions/cache@55cc8345863c7cc4c66a329aec7e433d2d1c52a9",
    "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
    "actions/setup-node@8fccf151e3ba8038c300f83b40c8fd1e94f9c5ce",
    "astral-sh/setup-uv@36300bab3f61b84e19f32b6bd26b7897f3c7e951",
  ]);
  assert.ok(actionReferences.length > 0);
  for (const reference of actionReferences) {
    assert.match(
      reference,
      /^[^@]+@[0-9a-f]{40}$/,
      `${reference} must use an immutable commit SHA`,
    );
    assert.ok(
      approvedActionReferences.has(reference),
      `${reference} must be explicitly reviewed and allowlisted`,
    );
  }
  assert.deepEqual(new Set(actionReferences), approvedActionReferences);

  const checkoutCount = actionReferences.filter((reference) =>
    reference.startsWith("actions/checkout@"),
  ).length;
  const disabledCredentialCount = (
    workflow.match(/^\s+persist-credentials: false$/gm) ?? []
  ).length;
  assert.equal(checkoutCount, 10);
  assert.equal(disabledCredentialCount, checkoutCount);
});

test("security workflows stay pinned, read-only, and informational", () => {
  const approvedSecurityActionReferences = new Set([
    "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
    "actions/dependency-review-action@bbc44d14a204704ccc493733616cd1e93a0321ec",
    "github/codeql-action/analyze@536ab0cf61cdc964bbc218ac93b5274e7c297b2c",
    "github/codeql-action/init@536ab0cf61cdc964bbc218ac93b5274e7c297b2c",
  ]);

  for (const securityWorkflow of securityWorkflows) {
    assert.match(securityWorkflow, /^permissions:\n  contents: read$/m);
    assert.match(securityWorkflow, /cancel-in-progress: true/);
    assert.doesNotMatch(
      securityWorkflow,
      /pull_request_target|\n\s+paths(?:-ignore)?:/,
    );
    assert.doesNotMatch(securityWorkflow, /^    if:/m);
    assert.doesNotMatch(securityWorkflow, /continue-on-error:/);
    assert.doesNotMatch(securityWorkflow, /\bsecrets[.:]/);
    assert.doesNotMatch(securityWorkflow, /upload-artifact|release|publish/i);

    const actionReferences = [
      ...securityWorkflow.matchAll(/^\s*uses:\s*([^\s#]+)$/gm),
    ].map((match) => match[1]);
    assert.ok(actionReferences.length > 0);
    for (const reference of actionReferences) {
      assert.match(
        reference,
        /^[^@]+@[0-9a-f]{40}$/,
        `${reference} must use an immutable commit SHA`,
      );
      assert.ok(
        approvedSecurityActionReferences.has(reference),
        `${reference} must be explicitly reviewed and allowlisted`,
      );
    }

    const checkoutCount = actionReferences.filter((reference) =>
      reference.startsWith("actions/checkout@"),
    ).length;
    const disabledCredentialCount = (
      securityWorkflow.match(/^\s+persist-credentials: false$/gm) ?? []
    ).length;
    assert.equal(disabledCredentialCount, checkoutCount);
  }
});

test("CI commands cover locked client, portable storage, migrations, and Windows", () => {
  assert.match(workflow, /pnpm install --frozen-lockfile --ignore-scripts/);
  assert.match(
    workflow,
    /pnpm\.cmd install --frozen-lockfile --ignore-scripts/,
  );
  assert.match(workflow, /pnpm --filter @fruitboard\/client build/);
  assert.doesNotMatch(workflow, /pnpm --filter @fruitboard\/desktop build/);
  assert.match(
    workflow,
    /cargo clippy -p fruitboard-storage --all-targets --locked -- -D warnings/,
  );
  assert.match(workflow, /cargo test -p fruitboard-storage --locked/);
  assert.match(
    workflow,
    /upgrades_every_supported_fixture_and_preserves_existing_rows/,
  );
  assert.match(
    workflow,
    /killed_migration_recovers_the_original_committed_database/,
  );
  assert.match(workflow, /pnpm\.cmd check/);
  assert.match(workflow, /uv python install 3\.11\.16/);
  assert.match(workflow, /uv sync --frozen --python 3\.11\.16/);
});

test("required Windows foundation runs both feature-off and feature-on desktop checks", () => {
  const windowsFoundation = workflowJob("windows-foundation");

  assert.match(windowsFoundation, /^        run: pnpm\.cmd check$/m);
  assert.match(
    windowsFoundation,
    /^        run: cargo test -p fruitboard-desktop --features scan-console --locked$/m,
  );
  assert.match(
    windowsFoundation,
    /^        run: cargo clippy -p fruitboard-desktop --features scan-console --all-targets --locked -- -D warnings$/m,
  );
  assert.match(
    windowsFoundation,
    /^        run: cargo test -p fruitboard-desktop --features plugin-inventory --locked$/m,
  );
  assert.match(
    windowsFoundation,
    /^        run: cargo clippy -p fruitboard-desktop --features plugin-inventory --all-targets --locked -- -D warnings$/m,
  );
  assert.match(
    windowsFoundation,
    /^        run: cargo test -p fruitboard-desktop --features analysis-jobs --locked$/m,
  );
  assert.match(
    windowsFoundation,
    /^        run: cargo clippy -p fruitboard-desktop --features analysis-jobs --all-targets --locked -- -D warnings$/m,
  );
  assert.match(
    windowsFoundation,
    /^        run: cargo test -p fruitboard-desktop --features analysis-jobs,packaging-smoke --locked$/m,
  );
  assert.match(
    windowsFoundation,
    /^        run: cargo clippy -p fruitboard-desktop --features analysis-jobs,packaging-smoke --all-targets --locked -- -D warnings$/m,
  );
  assert.doesNotMatch(windowsFoundation, /^\s+if:/m);
  assert.doesNotMatch(windowsFoundation, /^\s+continue-on-error:/m);
});

test("security checks cover repository privacy and both dependency locks", () => {
  const packageJson = JSON.parse(readRootFile("package.json"));
  const auditConfig = readRootFile(".cargo/audit.toml");

  assert.match(packageJson.scripts.check, /pnpm privacy:check/);
  assert.match(workflow, /node scripts\/verify-repository-privacy\.mjs/);
  assert.match(workflow, /pnpm audit --audit-level moderate/);
  assert.match(
    workflow,
    /cargo install cargo-audit --locked --version 0\.22\.2/,
  );
  assert.match(workflow, /cargo audit --file Cargo\.lock/);
  assert.match(
    workflow,
    /cargo tree --locked --workspace --all-features --target x86_64-pc-windows-msvc --prefix none/,
  );
  assert.match(workflow, /grep -qE '\^chrono v'[\s\S]+?exit 1/);
  assert.match(auditConfig, /deny = \["warnings"\]/);
  assert.deepEqual((auditConfig.match(/RUSTSEC-\d{4}-\d{4}/g) ?? []).sort(), [
    "RUSTSEC-2024-0370",
    "RUSTSEC-2024-0411",
    "RUSTSEC-2024-0412",
    "RUSTSEC-2024-0413",
    "RUSTSEC-2024-0414",
    "RUSTSEC-2024-0415",
    "RUSTSEC-2024-0416",
    "RUSTSEC-2024-0417",
    "RUSTSEC-2024-0418",
    "RUSTSEC-2024-0419",
    "RUSTSEC-2024-0420",
    "RUSTSEC-2024-0429",
    "RUSTSEC-2025-0075",
    "RUSTSEC-2025-0080",
    "RUSTSEC-2025-0081",
    "RUSTSEC-2025-0098",
    "RUSTSEC-2025-0100",
    "RUSTSEC-2026-0543",
  ]);
});

test("repository ownership and update automation use real maintainers and ecosystems", () => {
  const codeowners = readRootFile(".github/CODEOWNERS");
  const dependabot = readRootFile(".github/dependabot.yml");

  assert.match(codeowners, /^\* @guilhermebmichelin-create$/m);
  assert.match(codeowners, /^\/\.github\/ @guilhermebmichelin-create$/m);
  assert.match(
    codeowners,
    /^\/crates\/storage-sqlite\/migrations\/ @guilhermebmichelin-create$/m,
  );
  assert.doesNotMatch(codeowners, /@(?:owner|team|placeholder)\b/i);

  for (const ecosystem of ["npm", "cargo", "github-actions"]) {
    assert.match(dependabot, new RegExp(`package-ecosystem: ${ecosystem}`));
  }
  assert.equal((dependabot.match(/package-ecosystem:/g) ?? []).length, 3);
  assert.equal(
    (dependabot.match(/^      interval: weekly$/gm) ?? []).length,
    3,
  );
  assert.equal((dependabot.match(/^      day: monday$/gm) ?? []).length, 3);
  assert.equal(
    (dependabot.match(/^    open-pull-requests-limit: 5$/gm) ?? []).length,
    3,
  );
  assert.doesNotMatch(dependabot, /auto-merge|target-branch/i);
});

test("issue forms require scoped, privacy-aware reports", () => {
  const config = readRootFile(".github/ISSUE_TEMPLATE/config.yml");
  const bug = readRootFile(".github/ISSUE_TEMPLATE/bug.yml");
  const feature = readRootFile(".github/ISSUE_TEMPLATE/feature.yml");

  assert.match(config, /blank_issues_enabled: false/);
  assert.match(config, /security\/advisories\/new/);
  for (const form of [bug, feature]) {
    assert.match(form, /Privacy confirmation/);
    assert.match(form, /personal paths/);
    assert.match(form, /required: true/);
  }
  assert.match(bug, /Minimal reproduction/);
  assert.match(feature, /Non-goals and deferrals/);
  assert.match(feature, /Accessibility and application states/);
});

test("portable CI exercises parser filesystem authorization on Linux", () => {
  const portable = workflowJob("rust-portable");
  assert.match(portable, /runs-on: ubuntu-latest/);
  assert.match(
    portable,
    /cargo clippy -p fruitboard-flp-parser --all-targets --locked -- -D warnings/,
  );
  assert.match(portable, /cargo test -p fruitboard-flp-parser --locked/);
});

test("portable CI covers plugin inventory pure policy and non-Windows adapter", () => {
  const portable = workflowJob("rust-portable");
  assert.match(
    portable,
    /cargo clippy -p fruitboard-plugin-inventory --all-targets --locked -- -D warnings/,
  );
  assert.match(portable, /cargo test -p fruitboard-plugin-inventory --locked/);
});

test("security workflows keep the approved triggers, matrix, and dependency policy", () => {
  const codeql = readRootFile(".github/workflows/codeql.yml");
  const dependencyReview = readRootFile(
    ".github/workflows/dependency-review.yml",
  );

  assert.match(codeql, /^name: CodeQL$/m);
  assert.match(codeql, /^on:\n  pull_request:\n    branches: \[main\]$/m);
  assert.match(codeql, /^  push:\n    branches: \[main\]$/m);
  assert.match(codeql, /^  schedule:\n    - cron: "41 4 \* \* 1"$/m);
  assert.match(codeql, /^  workflow_dispatch:$/m);
  assert.match(codeql, /^    runs-on: ubuntu-latest$/m);
  assert.match(
    codeql,
    /^      - name: Analyze\n        uses: github\/codeql-action\/analyze@[0-9a-f]{40}$/m,
  );
  assert.match(
    codeql,
    /- language: javascript-typescript\n\s+build-mode: none/,
  );
  assert.match(codeql, /- language: rust\n\s+build-mode: none/);
  assert.match(codeql, /category: \/language:\$\{\{ matrix\.language \}\}$/m);

  assert.match(dependencyReview, /^name: Dependency Review$/m);
  assert.match(
    dependencyReview,
    /^on:\n  pull_request:\n    branches: \[main\]$/m,
  );
  assert.doesNotMatch(
    dependencyReview,
    /^  (?:push|schedule|workflow_dispatch):$/m,
  );
  assert.match(dependencyReview, /fail-on-severity: high/);
  assert.match(dependencyReview, /comment-summary-in-pr: never/);
});

test("CodeQL initialization and analysis use the same reviewed release", () => {
  const codeql = readFileSync(
    new URL("../.github/workflows/codeql.yml", import.meta.url),
    "utf8",
  );
  const pins = [
    ...codeql.matchAll(
      /^\s*uses:\s*github\/codeql-action\/(?:init|analyze)@([0-9a-f]{40})$/gm,
    ),
  ].map((match) => match[1]);
  assert.equal(pins.length, 2);
  assert.equal(
    new Set(pins).size,
    1,
    "CodeQL cannot mix initialization and analysis versions",
  );

  const provenance = codeql.match(
    /^\s*# - github\/codeql-action@([0-9a-f]{40}) = tag (v\d+\.\d+\.\d+)$/m,
  );
  assert.ok(
    provenance,
    "the CodeQL workflow must record the pinned action tag provenance",
  );
  assert.equal(
    provenance[1],
    pins[0],
    "the CodeQL provenance comment must match the pinned action commit",
  );
  assert.equal(
    provenance[2],
    "v4.39.7",
    "the CodeQL provenance comment must name the reviewed tag",
  );
  assert.match(
    codeql,
    /^\s*#   \(annotated tag [0-9a-f]{40} dereferences to it\)$/m,
    "the CodeQL provenance comment must record the annotated tag object",
  );
});

test("issue #148 audit records live settings, findings, and owner-only steps", () => {
  const audit = readRootFile(
    "docs/review/security/issue-148-activation-audit-20261221.md",
  );
  for (const path of ["README.md", "DEVELOPMENT.md", "SECURITY.md"]) {
    assert.match(
      readRootFile(path),
      /docs\/review\/security\/issue-148-activation-audit-20261221\.md/,
      `${path} must link the current issue #148 audit`,
    );
  }
  assert.match(audit, /Aguardando Gui/);
  assert.match(audit, /secret_scanning_push_protection/);
  assert.match(audit, /not-configured/);
  assert.match(audit, /analyze \(javascript-typescript\)/);
  assert.match(audit, /analyze \(rust\)/);
  assert.match(audit, /dependency-review/);
  assert.match(audit, /not claimed as (?:passed|a pass)/i);
});

test("Dependabot proposes CodeQL action steps together", () => {
  const dependabot = readRootFile(".github/dependabot.yml");
  const actions = dependabot.split(
    "  - package-ecosystem: github-actions\n",
  )[1];
  assert.ok(actions, "GitHub Actions updates must remain enabled");
  assert.match(
    actions,
    /groups:\n\s+codeql-action:\n\s+patterns:\n\s+- "github\/codeql-action\/\*"/,
    "CodeQL init and analyze updates must be proposed as one group",
  );
});
