# Issue #148 GitHub-native security activation audit - 2026-12-21

Status: **Repo-side audit complete; owner-only repository settings and executable
verification remain.** This record is a read-only snapshot plus the repository
changes that can be made without changing GitHub repository settings, branch
protection, or secrets.

Audit baseline: `origin/main` at
`27853f1aca54c6d865d877d7cf76cb60b8ae5868` (after #654 merged the grouped
CodeQL Action update). The initial read-only snapshot was taken on
`1cf43918440bf4d486e2a5a2a6c20df73e327436`; the only security-configuration
change before this branch was rebased was #654. Live state was read with
`gh api` and `gh run`; no GitHub setting was changed by this audit. The
activation proposal is
[issue-148-proposal-20260920.md](issue-148-proposal-20260920.md).

## Verified live configuration

| Area | Observed state on 2026-12-21 | Source / boundary |
| --- | --- | --- |
| Secret scanning | `secret_scanning.status: enabled`; `secret_scanning_validity_checks.status: disabled`; `secret_scanning_non_provider_patterns.status: disabled` | Repository settings API; not a repository file |
| Push protection | `secret_scanning_push_protection.status: enabled` | Repository settings API; not a repository file |
| Dependabot alerts | Enabled (vulnerability-alerts endpoint returned HTTP 204) | Repository settings API; not a repository file |
| Dependabot security updates | `dependabot_security_updates.status: enabled` | Repository settings API; not a repository file |
| Dependabot version updates | Weekly (Monday 08:00, `America/Sao_Paulo`) for `npm`, `cargo`, and `github-actions`; open pull-request limit 5; CodeQL steps grouped; existing ignore rules retained | [`.github/dependabot.yml`](../../../.github/dependabot.yml) |
| CodeQL | Default setup `not-configured`; the advanced workflow is the active CodeQL configuration. JavaScript/TypeScript and Rust use `build-mode: none`, the default query suite, pull requests to `main`, pushes to `main`, weekly schedule (`41 4 * * 1`), and manual dispatch. Top-level permissions are read-only; the analysis job receives `security-events: write` for SARIF upload. Recent runs and analyses for both languages succeeded. | [`.github/workflows/codeql.yml`](../../../.github/workflows/codeql.yml); CodeQL default-setup API |
| Dependency review | Active on pull requests to `main` only; fails on high severity; no pull-request summary comment; read-only permissions and no persisted checkout credentials. Recent runs succeeded. | [`.github/workflows/dependency-review.yml`](../../../.github/workflows/dependency-review.yml) |
| Branch protection | Strict required checks remain the eleven existing contexts: `docs-policy`, `client`, `rust-portable`, `migration`, `windows-foundation`, `security`, `windows-packaging-smoke`, `enumeration-windows`, `filesystem-watcher-windows`, `scan-execution-windows`, and `flp-parser-portable`. Neither CodeQL nor dependency review is a required context yet. | Branch protection API; owner-only setting |
| Actions permissions | Default workflow token permissions: read-only. `allowed_actions: all`; `sha_pinning_required: false`. Repository workflows and policy tests still require immutable full-length action SHAs. | Actions permissions API; owner-only settings |
| CI isolation | Security workflows do not reference repository secrets, use `pull_request_target`, set path filters, skip jobs conditionally, upload artifacts, or publish releases. | Workflow files and [policy tests](../../../tests/ci-policy.test.mjs) |

CodeQL is provided by the committed advanced workflow, not GitHub default
setup, so `not-configured` for default setup is the expected pairing rather than
an absent security product. Enabling default setup while this workflow remains
active would conflict; changing that choice is an owner setting decision.

## Action pin provenance

- `github/codeql-action` in the workflow is pinned to
  `536ab0cf61cdc964bbc218ac93b5274e7c297b2c` = tag `v4.39.7`; annotated tag
  `faf3e3d1797bc5b1e86869552ce4a683cbc8d678` dereferences to it. #654
  (`27853f1aca54c6d865d877d7cf76cb60b8ae5868`) moved both grouped steps from
  `v4.39.4` and updated the policy allowlist. Upstream `v4.39.7` addresses
  advisory `GHSA-r4rr-x8p7-qv2x`. This PR refreshes the workflow provenance
  comment, which still named `v4.39.1`, and adds a policy assertion that the
  provenance comment matches both CodeQL steps and names the reviewed `v4.39.7`
  tag. Any later bump must update both pins, the policy allowlist, the
  provenance comment, and the expected tag assertion together.
- `actions/dependency-review-action` is pinned to
  `bbc44d14a204704ccc493733616cd1e93a0321ec` = tag `v5.0.1`.
- `actions/checkout` is pinned to
  `3d3c42e5aac5ba805825da76410c181273ba90b1` with `persist-credentials: false`.

## Findings observed at audit time

These findings are recorded as found; they are not hidden, baselined away, or
represented as a clean result.

- Code scanning had two open alerts on `main`, both in review-harness scripts
  rather than application code:
  - `js/bad-code-sanitization` in
    `docs/review/library-projects-responsive-states/capture.mjs` around the
    dynamic text waiting expression;
  - `js/incomplete-url-substring-sanitization` in
    `docs/review/phase-2-integration/installed-journey/cdp-session.mjs` around
    host prefix matching.
  This PR removes both code shapes. Closure must be confirmed by CodeQL on the
  merged head; the alerts are not claimed closed before that analysis exists.
- Three Dependabot alerts were open: `minimatch` (low, `GHSA-3924-r96c-gp9w`,
  pnpm development tooling), `katex` (low, `GHSA-238p-pmpm-9mq7`, documentation
  tooling), and `glib` (medium, `GHSA-wrw7-89jp-8q8g`, Rust dependency lock).
  They are pre-existing findings and are not changed by this audit.
- The proposal's executable positive/clean verification pairs have not been
  recorded yet: CodeQL finding/clean pair, dependency-review vulnerable/clean
  pair, and push-protection capability check. They remain owner-run procedures
  and are not claimed as passed. A missing fixture or product result is
  recorded as inconclusive, never as a pass.

## Repo-side changes in this audit

- Refreshed the CodeQL action provenance comment to the actual reviewed
  `v4.39.7` pin and made the provenance block and expected tag required by the
  CI policy test.
- Added policy assertions for the CodeQL triggers, languages, build modes,
  category, and dependency-review trigger/severity policy, plus Dependabot
  weekly scheduling and no auto-merge configuration.
- Removed the two review-harness code shapes reported by CodeQL and added a
  policy assertion linking this audit from the status documents.
- Linked this current audit from `README.md`, `DEVELOPMENT.md`, and `SECURITY.md`
  so historical activation notes do not read as if required-check promotion had
  already happened.
- No workflow trigger, permission, required check, repository setting, secret,
  application source, database schema, or dependency version is changed.

## Aguardando Gui - owner-only steps

- [ ] Confirm the issue #148 activation outcome and keep the issue open until
      all repository settings and executable evidence are complete.
- [ ] After observing successful CodeQL and dependency-review runs on the
      merged head, add these exact contexts to `main` branch protection:
      `analyze (javascript-typescript)`, `analyze (rust)`, and
      `dependency-review`. Keep the existing eleven required checks unchanged
      and do not promote a context before it has reported successfully.
- [ ] Leave CodeQL default setup `not-configured` while the advanced workflow
      is active. If switching to default setup later, remove the advanced
      workflow and update the policy tests and docs in a focused change.
- [ ] Decide whether to enable the currently disabled secret-scanning options:
      validity checks and non-provider patterns. Also decide whether a
      repository bypass policy for push protection is needed, and record the
      decision. Never commit a real credential to test push protection.
- [ ] Optional Actions hardening: decide whether to enable server-side
      "Require actions to be pinned to a full-length commit SHA"
      (`sha_pinning_required: false` today). Repository policy tests already
      enforce immutable action SHAs.
- [ ] Run and record the owner-run verification procedures from the proposal
      in an isolated scratch branch or repository, then delete the scratch
      branch/data:
  - CodeQL: introduce the documented JavaScript code-injection shape on a
    scratch branch, record the workflow URL, commit SHA, alert/SARIF reference,
    rule id, path, and line, then verify a clean control on a new commit.
  - Dependency review: add a vulnerable high-severity package only in a scratch
    pull request, observe the failure naming the advisory, then change to the
    patched version and observe a clean run.
  - Push protection: use only a documented non-secret fixture or an
    owner-approved provider test credential in a throwaway repository. Record
    the provider/detector, file, commit, and rejection message; if no official
    fixture is available, record the check as explicitly unavailable and do not
    claim it passed. Document the bypass approval path without using it for a
    real credential.
- [ ] Record the completed verification evidence in the repository/issue, then
      decide whether to close issue #148. This PR intentionally does not close
      it.

## Validation boundary and handoff

This is a workflow/configuration, documentation, policy-test, and review-harness
script change. It requires no local native build, Cargo target cache, installer,
fixture generation, or installed-app test; no local build cache was written or
reused, no retained private evidence was created, and there is nothing to clean
up. The read-only repository privacy, Markdown, script syntax, policy test, and
YAML parse checks were run locally; updated-head CI remains authoritative for
CodeQL, dependency review, and all required checks. Repository settings changes
remain manual owner actions and are never simulated by a workflow.
