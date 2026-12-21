# Architecture Decision Records

ADRs describe consequential choices. ADR-001 through ADR-006 were approved by
the product owner on 2026-09-04; later dated decisions and proposed records are
marked individually. If a decision changes, add a superseding ADR rather than
silently rewriting implementation history.

| ADR | Title | Status |
| --- | --- | --- |
| [ADR-001](001-tauri-desktop-framework.md) | Tauri 2 desktop framework | Accepted |
| [ADR-002](002-flp-parser-process.md) | Versioned FLP parser sidecar boundary | Accepted conditionally; PyFLP blocked; Rust selected 2026-09-28 |
| [ADR-003](003-sqlite-storage.md) | Rust-owned local SQLite database | Accepted |
| [ADR-004](004-project-identity.md) | Separate Project, ProjectFile, and FileLocation | Accepted |
| [ADR-005](005-google-drive-sync.md) | Drive app-data operation-log synchronization | Accepted |
| [ADR-006](006-shared-client-architecture.md) | Shared desktop/PWA client architecture | Accepted |
| [ADR-007](007-sample-presence-boundary.md) | Bounded checks for saved sample paths | Accepted; absolute-path slice |
| [ADR-008](008-project-relative-sample-candidates.md) | Project-relative sample candidates | Accepted 2026-10-21; scoped #332 native review; implemented and validated via #348 (merged 2026-10-28) |
| [ADR-009](009-dedicated-rust-audio-transport.md) | Dedicated Rust-protocol audio transport | Accepted 2026-12-16 (AU-5); #506 protocol (PR #527) and #507 player (PR #530) merged; installed acceptance evidence partial |
| [ADR-010](010-installed-plugin-inventory-boundary.md) | Installed-plugin inventory boundary | Accepted 2026-12-16 (PP-4); Slice 2 policy crate; later slices follow implementation plan |
