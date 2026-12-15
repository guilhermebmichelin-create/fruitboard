# Phase 7 media threat model — mentor review

Decision evidence: full review text from Astra's mentor review. Machine-local
absolute worktree paths in link destinations were rewritten to
repository-relative paths for repository privacy verification; no review
content or finding was changed.

## Verdict — ACCEPT WITH AMENDMENTS

**I recommend accepting the design direction after eight specific amendments. Keep the Phase 7 entry gate pending until those amendments are incorporated and you approve them.**

### In plain English

The draft does a good job of protecting your music files, keeping playback local, and preventing Fruitboard from silently deciding which export belongs to a project. I checked those promises against the actual repository and found several places where the proposed protections need tightening.

The most important lesson is that **permission to discover a file and permission to read its contents are different things**. Fruitboard needs to establish both explicitly.

You still need to approve the product decisions, particularly what happens when you replace an export and which audio files the first player will support.

---

## 1. Review evidence

I located and read the [complete 766-line draft](README.md).

| Item | Verified result |
| --- | --- |
| Draft date | 2026-12-14 |
| Source commit | `3f4c502f58c0609e8f677d94488996fbbb130609` |
| Draft SHA-256 | `6504ef16e3c5d42d573ce8ef6fbb6f8261429814c934b8038d08f410fd73dc2a` |
| Pinned Markdown lint 0.50.0 | Passed |
| Repository privacy verification | Passed, 936 files |
| Markdown links and anchors | All 39 resolved |
| Tracked source changes | None |
| Draft status | Untracked, pending owner acceptance |

I also compared the draft's source boundary with this review checkout, `a04f0d97`. Migration 019 now exists for English Board stage names. It does not introduce media functionality or change the conclusions below.

## 2. Overall security assessment

The draft has a strong foundation.

- All six STRIDE categories are represented.
- All six roadmap work areas are covered.
- The distinction between existing protections and proposed protections is generally clear.
- The read-only scope is appropriate.
- The document correctly acknowledges that browser decoding remains a security-sensitive operation.
- The test expectations are substantially better than a generic threat-model checklist.

The principal weakness is that several controls are described as stronger or more complete than the repository or platform currently supports.

The missing topics can be incorporated into the existing twelve threats. I would retain the numbering.

## 3. Exact required amendments

### A1 — Establish explicit authority to read audio

**Priority — High.** Sections 1.2, 1.3, B1, B4, T-03 and T-08.

The draft says absolute paths never cross IPC and describes roots as entering exclusively through the native picker.

The existing [scan-root implementation](../../../apps/desktop/src-tauri/src/lib.rs) (line 127) accepts a path through the add-root command. The [client contract](../../../apps/client/src/platform/contracts.ts) (line 37) also includes canonical paths.

Required text:

> Existing scan-root management exchanges paths through typed IPC. Phase 7 media commands must introduce no additional path-based authority. Before reading audio content, the native host must establish that an enabled, qualified root has explicit authority for media reads. Existing scanner configuration alone must not silently expand into unrestricted audio-content permission. Document the grant, revocation and existing-root upgrade behavior before implementation.

This is the most important amendment.

### A2 — Resolve the browser playback policy

**Priority — High.** B3, T-04 and OQ-7.

The proposed media origin differs from the packaged application origin. The draft simultaneously requires `Cross-Origin-Resource-Policy: same-origin`.

Default cross-origin media loading can consequently be blocked. The proposed combination needs a coherent request policy.

This follows from the [Fetch Standard](https://fetch.spec.whatwg.org/#cross-origin-resource-policy-header), [HTML media request rules](https://html.spec.whatwg.org/multipage/media.html) and [Tauri's Windows protocol documentation](https://docs.rs/tauri/latest/tauri/struct.Builder.html).

Required text:

> Specify one reviewed, compatible origin, media-request, CORS and response-policy contract for packaged Windows and development builds. Constrain access to the intended application context and authorized playback session. Do not assume that CSP alone authorizes protocol requests. Require installed WebView2 evidence demonstrating successful authorized playback and rejection of unauthorized contexts before accepting the protocol implementation.

Keep the dedicated media protocol recommendation.

### A3 — Define freshness guarantees and replacement behavior

**Priority — High.** T-05, T-10, T-12 and OQ-9.

Shared access is the right direction. However, file identity, size and modification time cannot establish that every byte remains unchanged throughout playback.

The project's own [ADR-007](../../../docs/adr/007-sample-presence-boundary.md) (line 81) recognizes this limitation. Windows can also delay modification-time updates until writing handles close. [Microsoft file-time documentation](https://learn.microsoft.com/en-us/windows/win32/sysinfo/file-times).

Required text:

> Playback provides bounded freshness checks and does not guarantee an immutable filesystem snapshot. Detected changes revoke playback and require fresh authorization. Preserve the historical association and manual decision, but require explicit user re-confirmation before playing a replacement with a different file identity. Document the residual risk of undetectable in-place changes and the treatment of already-buffered audio.

### A4 — Cover hardlinks and ambiguous file ownership

**Priority — High.** B5 and T-03.

The draft covers symbolic links and junctions thoroughly. Hardlinks need their own treatment because multiple names can represent one underlying file.

The [existing enumerator](../../../crates/filesystem-enumeration/README.md) (line 121) already recognizes this distinction. See also [Microsoft's hardlink documentation](https://learn.microsoft.com/en-us/windows/win32/fileio/hard-links-and-junctions).

Required text:

> Define the media-read policy for files with multiple hardlinks. Do not treat a path, file identity or extension alone as proof of exclusive in-root ownership. Until a reviewed policy establishes acceptable behavior, refuse ambiguous multi-link candidates for content reads. Include synthetic Windows hardlink cases in the authority review.

### A5 — Make resource limits enforceable

**Priority — High.** T-02, T-06, OQ-3 and OQ-12.

The proposed limits mostly describe desirable behavior. Only concurrency and retry policy are sufficiently concrete.

Required text:

> Before the relevant implementation is accepted, specify enforceable numeric limits for candidate counts, traversal, metadata inspection, supported file size, duration, audio characteristics, response bytes, aggregate in-flight memory, outstanding requests, session lifetime and worker deadlines. Define the outcome when each limit is reached. Distinguish native-enforced limits from decoder behavior that Fruitboard cannot directly enforce. Record measurement evidence separately from product acceptance budgets.

Also require a documented policy for ordinary browser range requests, partial responses, seeking and requests without a range. The chosen behavior must be compatible with [HTTP range semantics](https://www.rfc-editor.org/rfc/rfc9110.html#section-14).

### A6 — Correct the token and privacy contracts

**Priority — High.** B6, T-04, T-05 and T-07.

The draft requires an opaque token in the media URL, while its privacy tests also require the token to be absent from the URL path and command envelopes. Those requirements need reconciliation.

Required text:

> Define the sole approved transport of the ephemeral playback capability to the player. Its presence in that transport is an explicit exception to the general response exclusion. It must never appear in persisted logs, diagnostic context, error responses, browser history, durable renderer storage, sync projections or unrelated IPC. Distinguish approved display labels from private filesystem locators. Test each permitted and prohibited destination separately.

Keep fixed diagnostic codes and the proposed audio-redaction regressions.

### A7 — Separate export eligibility from sample eligibility

**Priority — Medium.** Sections 1.1 and 5, T-01 and T-08.

The draft excludes playback of FLP samples while permitting discovery of ordinary audio files in project folders. An audio file's extension cannot establish whether it is a sample, stem or finished export.

Required text:

> FLP sample references grant no audio-read or playback authority. A file independently discovered within an authorized export scope may become playable only through the reviewed export-association workflow. Filename matching and folder proximity are suggestion evidence only. Define how stems and sample-like candidates are presented or excluded without claiming reliable classification from names alone.

### A8 — Complete the session lifecycle and validation gates

**Priority — Medium.** T-04, T-05, T-09 and section 7.

`preload="none"` is only a browser hint. [MDN audio documentation](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/audio) confirms the browser is not required to obey it.

Required text:

> Do not mint a playback capability or attach a media source before explicit playback activation, except for a separately authorized bounded metadata operation. Define revocation on stop, replacement, navigation, window destruction, renderer failure, root changes, expiration and shutdown. Include cancellation of outstanding work and clearing of player state. Require installed playback evidence when the protocol/player integration exists, with scope-appropriate checks for earlier implementation slices and complete end-to-end evidence at Phase 7 exit.

This avoids making the first enumeration-only implementation dependent on an unfinished player.

---

## 4. Per-threat assessment

| Threat | Assessment | Mentor finding |
| --- | --- | --- |
| **T-01** Spoofed candidates | Amend | Strong matching and confirmation rules. Clarify sample/stem eligibility through A7. |
| **T-02** Crafted audio | Amend | Appropriate small format allowlist and patched runtime. Define supported codec variants and resource guarantees through A5. |
| **T-03** Path traversal | Amend | Strong containment approach. Explicit media grants and hardlink policy remain necessary. A1, A4. |
| **T-04** Media protocol | Amend | Correct architectural direction. Resolve browser-policy compatibility and capability lifecycle. A2, A6, A8. |
| **T-05** Source change | Amend | Good session binding and revocation design. Clarify freshness limitations and replacement consent. A3, A8. |
| **T-06** Resource exhaustion | Amend | Comprehensive risk identification. Numeric enforcement and aggregate limits remain outstanding. A5. |
| **T-07** Privacy | Amend | Correctly identifies the audio-redaction gap. Reconcile permitted token transport with privacy tests. A6. |
| **T-08** Export destinations | Amend | Read-only direction is correct. Distinguish root configuration, content grants and association eligibility. A1, A7. |
| **T-09** Renderer injection | Amend | Text rendering, accessibility and explicit activation are sound. Strengthen the no-preload guarantee. A8. |
| **T-10** Unavailable recovery | Amend | Excellent preservation principle. Require re-confirmation of replaced files and preserve detached history. A3. |
| **T-11** Decision provenance | Accept | Appropriate transactional decisions, rejection memory and algorithm-version evidence. |
| **T-12** Playback locking | Amend | The concern is valid. Retain concurrent-use requirements and document the resulting freshness tradeoff. A3. |

None of the twelve threats should be removed.

### STRIDE coverage

| Category | Coverage |
| --- | --- |
| Spoofing | Adequate after A1 and A3 |
| Tampering | Adequate after A3 and A4 |
| Repudiation | Adequate for a local, single-user application |
| Information disclosure | Adequate after A1, A2 and A6 |
| Denial of service | Requires A5 |
| Elevation of privilege | Adequate after A1, A2 and A4 |

I would also explicitly recognize playback privacy in the user interface, including unexpected audible playback, restoring playback after restart, and exposing private filenames through operating-system media features if those features are introduced.

## 5. Section 4 — contradictions and tensions

| Topic | Finding |
| --- | --- |
| Enumeration versus content sniffing | **Real and correctly reconciled.** Discovery can remain metadata-only. Content inspection occurs later under explicit authorization. |
| `authorize_source` sharing behavior | **Real.** The [existing implementation](../../../crates/flp-parser/src/authorized_input.rs) (line 57) uses `FILE_SHARE_READ`. The draft slightly overstates its effect on unrelated neighboring files. The primary concern is interference with the opened objects and replacement operations. |
| CSP and capabilities | **Real, with qualification.** There is no dedicated media surface. An absent `media-src` inherits `default-src`, so the current CSP does not categorically prohibit every media load. [CSP reference](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy/media-src). |
| Logging redaction | **Confirmed.** The [actual `PATH_SIGNAL` expression](../../../apps/desktop/src-tauri/src/foundation/logging.rs) (line 32) does not cover ordinary relative audio filenames. |
| Sync exclusions | **Correct.** Original exports and filesystem paths remain local. Future decision projections are consistent with existing sync policy. |
| Phase 7 status | **Correct at the pinned source boundary.** Migration 018 was the latest there. Migration 019 in this checkout is unrelated. |

The draft should add the existing scan-root IPC behavior from A1 as another repository tension.

## 6. T-06 proposed limits

**Reasonable starting policy, incomplete acceptance criteria.**

| Proposed limit | Recommendation |
| --- | --- |
| Metadata-only enumeration | Accept |
| Bounded traversal and candidate counts | Accept principle, specify numbers |
| Fixed-prefix header inspection | Accept with explicit unsupported/indeterminate outcomes |
| One stream per window | Accept |
| Two streams globally | Reduce to one initially, given the current single-window application |
| Bounded single-range responses | Accept subject to WebView2 compatibility evidence |
| No whole-file preload | Accept |
| No unbounded queue | Accept |
| File-size and duration limits | Unresolved |
| No automatic retry loop | Accept |
| Explicit user retry with fresh authorization | Accept |

I would avoid selecting arbitrary file-size and duration ceilings today. Legitimate high-resolution WAV masters can be large. The implementation team should propose limits using representative synthetic files and measured memory consumption.

The existing [security policy](../../../SECURITY.md) (line 199) already requires file-size, duration, metadata and decompression limits. Those cannot remain indefinitely unspecified.

## 7. Per-open-question recommendations

These are my recommended owner decisions.

| Question | Recommendation | Assessment |
| --- | --- | --- |
| **OQ-1** Read-only Phase 7 | **Yes** | Agree. No audio creation, copying, conversion or deletion. |
| **OQ-2** Export locations | **Selected qualified roots only** | Agree with A1. Require explicit media-read authority. |
| **OQ-3** Formats and limits | **WAV PCM, MP3 and FLAC** | Agree provisionally. Exact variants and numerical limits require a reviewed matrix. |
| **OQ-4** Content inspection | **At explicit playback** | Keep enumeration metadata-only. Defer optional duration information until authorized inspection. |
| **OQ-5** Concurrent saves | **Allow concurrent use** | Agree. Stop on detected change and disclose freshness limitations. |
| **OQ-6** Drive virtual and mapped roots | **Exclude** | Agree. Ordinary resident local NTFS files remain eligible after qualification. |
| **OQ-7** Protocol and CSP | **Dedicated Rust protocol with a short ADR** | Agree with the architecture. Require A2 before implementation acceptance. |
| **OQ-8** Playback persistence | **Ephemeral only** | Agree. No resume-on-startup, stored tokens or persistent playback position in v1. |
| **OQ-9** Same-path replacement | **Require re-confirmation** | **Disagree with the draft's weaker recommendation.** Preserve the old association, but require consent for replacement audio. |
| **OQ-10** External actions | **Exclude** | Agree. Keep the first player self-contained. |
| **OQ-11** Inherited trust assumptions | **Accept with clarification** | Existing host-compromise exclusions are reasonable. Malformed media and a compromised renderer remain within the model's defensive assumptions. |
| **OQ-12** Proposed limits | **Accept principles only** | **Do not approve the complete limits section yet.** Require A5 and measured implementation evidence. |

## 8. Scope boundaries

The proposed scope is appropriate for Phase 7.

I would retain the exclusions covering audio creation, transcoding, external players, network streaming, cloud hydration, artwork, waveform analysis, mobile previews and master uploads.

The important clarifications are that existing sample-reference permissions do not automatically become playback permissions, and that media discovery must not silently broaden access to every audio file the scanner encounters.

A complete decoder sandbox, protection against a compromised operating system and formal codec fuzzing qualification can remain outside this phase. Their exclusion must not weaken the required malformed-media handling or native authorization review.

## 9. Owner decision

My recommendation is to record the following decision once the amendments are incorporated.

> Accept the Phase 7 media threat model with amendments A1–A8. Phase 7 covers read-only discovery, explicit association and local playback of authorized WAV PCM, MP3 and FLAC exports. Playback state is ephemeral. Replaced files require renewed confirmation. External actions and audio writing remain excluded. Numeric resource limits and protocol compatibility require documented validation before the corresponding implementation is accepted.

**Current gate status — PENDING OWNER ACCEPTANCE.**

The draft is sufficiently mature to amend without restarting the design. Acceptance should remain separate from authorization to begin implementation and from completion of the preceding phase checkpoint.

---

### Review handoff

- Documentation-only review completed. No files edited, committed or pushed.
- No PR opened or merged.
- No build, installed test, fixture generation or Cargo cache required.
- C: had approximately 50.26 GiB free.
- No generated intermediates, cleanup or rebuild cost.
- Retain the original draft and this review as decision evidence.

**Bottom line:** The author chose a good overall architecture. The eight amendments make its security promises precise enough to guide implementation without risking your creative files or unnecessarily interfering with FL Studio.
