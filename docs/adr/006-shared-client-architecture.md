# ADR-006: Shared desktop/PWA client architecture

- Status: Accepted
- Date: 2026-09-04
- Approved: 2026-09-04 by the product owner

## Context

Desktop and PWA share project-management concepts and most screens, but only the
desktop scans files, parses FLPs, opens FL Studio, and owns native SQLite. A
shrunk desktop interface would also produce a poor touch experience. Two
unrelated clients would duplicate behavior and drift.

## Decision

Build one React/TypeScript client workspace with shared domain, screen, and UI
packages. All product code consumes explicit platform ports. Desktop adapters
call typed Tauri use cases; PWA adapters use IndexedDB/Drive. Platform
capabilities and routes are feature-declared, so desktop-only actions are absent
or clearly unavailable on PWA.

Use distinct responsive navigation/layout shells where appropriate. Share
concepts and components, not forced pixel-identical layouts. Build separate
desktop and PWA entries so service-worker/browser-auth code does not enter the
privileged desktop bundle unnecessarily.

## Alternatives

- Independent desktop and PWA codebases: maximum layout freedom but duplicate
  domain rules, accessibility work, and conflict bugs.
- One desktop DOM simply scaled down: poor touch/navigation hierarchy and
  confusing desktop-only actions.
- Tauri mobile app instead of PWA: does not match the requested installable web
  companion and adds native distribution complexity now.
- Server-rendered full-stack framework: no server requirement and unnecessary
  runtime coupling for the local-first client.

## Consequences

- Platform interfaces must remain clean and fakeable in tests.
- Shared merge/query/domain rules reduce drift.
- Desktop and PWA persistence implementations require common conformance tests.
- Conditional code splitting and capability-aware navigation add some structure.
- Responsive UX can diverge deliberately while design tokens and vocabulary
  remain consistent.

## Phase 1 implementation note

Issue #11 creates the root pnpm and Cargo workspaces without empty application
packages. Issue #12 implements `apps/client` as the reusable React client and
`apps/desktop/src-tauri` as its native host. Shared components receive a typed
`PlatformPort`; only `src/entries/desktop.tsx` selects the Tauri adapter, and a
fake port exercises the client without a native runtime. A later PWA entry can
mount the same client with a browser adapter without importing Tauri or adding a
service worker to the desktop bundle.

Issue #13 adds the first shared UI package, containing semantic light-theme CSS
tokens with no runtime dependency. The desktop client creates one hash-based
data router and renders the same route content through desktop-sidebar and
narrow-touch layouts. Native landmarks and links cover this shell's behavior;
React Aria Components remains the choice for the first composite widget that
needs managed keyboard interaction. Dark mode and an explicit PWA browser target
remain deferred.
The Phase 13 (formerly Phase 12) PWA entry will reuse `createRoutes` with a
browser platform adapter rather than create a second route tree.

Owner decision 2026-12-16 (DS-9): ONE theme only for the foreseeable future,
dark-only; no light mode is scheduled. The earlier wording above that dark mode
remains deferred is kept as historical record; the explicit PWA browser target
remains a later entry (Phase 13, formerly Phase 12). Full record:
[owner-decisions-20261216](../../docs/review/owner-decisions-20261216.md).

Issue #16 adds startup-view read/write methods to `PlatformPort`. The Tauri
adapter validates exact versioned envelopes, while the stateful fake drives the
same Preferences and startup-routing behavior in component tests. An empty
desktop hash restores the saved route before router creation; an explicit hash
route remains authoritative. This adds no PWA entry or second route tree.

## References

- [Repository and client architecture](../../ARCHITECTURE.md)
- [PWA offline/sync design](../../SYNC.md#pwa-offline-architecture)
