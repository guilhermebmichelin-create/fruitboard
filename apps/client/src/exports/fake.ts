import {
  ExportAssociationsError,
  type EnumerateExportsResult,
  type ExportAssociationApplySummary,
  type ExportAssociationOrigin,
  type ExportAssociationPage,
  type ExportAssociationPlaybackGate,
  type ExportAssociationReplacement,
  type ExportAssociationState,
  type ExportAssociationSummary,
  type ExportAssociationsAdapter,
  type ExportCandidatePage,
  type ExportCandidateSummary,
  type ExportMatchEvidence,
  type ExportPresence,
  type ManualDecisionAction,
  type ManualDecisionProvenance,
} from "./contracts";

export const TEST_FINGERPRINT_A = "a".repeat(64);
export const TEST_FINGERPRINT_B = "b".repeat(64);

export function makeEvidence(
  overrides: Partial<ExportMatchEvidence> = {},
): ExportMatchEvidence {
  return {
    evidenceVersion: 1,
    ruleVersion: "export-match-v1",
    reviewState: "unreviewed_suggestion",
    presentation: "likely",
    requiresExplicitConfirmation: true,
    nameClassification: "unclassified",
    ambiguity: "unique",
    candidateLabel: "Song.wav",
    projectLabel: "Song.flp",
    clauses: [
      { code: "normalized_stem_exact", weight: 100 },
      { code: "same_folder", weight: 20 },
    ],
    ...overrides,
  };
}

export function makeAssociation(
  overrides: Partial<ExportAssociationSummary> & {
    readonly id: string;
    readonly projectFileId: string;
    readonly exportedAudioId: string;
  },
): ExportAssociationSummary {
  const { id, projectFileId, exportedAudioId, ...rest } = overrides;
  const state: ExportAssociationState = rest.state ?? "suggested";
  const base: ExportAssociationSummary = {
    projectDisplayFilename: "Song.flp",
    exportDisplayFilename: "Song.wav",
    origin: "suggestion",
    suggestion:
      state === "suggested" || rest.suggestion !== undefined
        ? {
            score: 100,
            algorithmVersion: "export-match-v1",
            evidence: makeEvidence(),
          }
        : null,
    manualOverrideAtMs: null,
    manualProvenance: null,
    replacesAssociationId: null,
    fingerprint: TEST_FINGERPRINT_A,
    presence: "present",
    presenceSinceAtMs: 1_700_000_000_000,
    retired: false,
    ambiguousHardlink: false,
    replacement: null,
    playbackGate: state === "confirmed" ? "confirmed_current" : "not_confirmed",
    createdAtMs: 1_700_000_000_000,
    updatedAtMs: 1_700_000_000_000,
    ...rest,
    id,
    projectFileId,
    exportedAudioId,
    state,
  };
  if (state === "confirmed" || state === "rejected") {
    const decidedAtMs = base.manualOverrideAtMs ?? 1_700_000_001_000;
    const action: ManualDecisionAction =
      overrides.origin === "manual_association"
        ? "manual_associate"
        : overrides.origin === "replacement_reconfirmation"
          ? "replacement_reconfirm"
          : state === "confirmed"
            ? "confirm"
            : "reject";
    return {
      ...base,
      manualOverrideAtMs: decidedAtMs,
      manualProvenance: overrides.manualProvenance ?? {
        provenanceVersion: 1,
        source: "explicit_user_action",
        action,
        decisionState: state,
        decidedAtMs,
        ...(base.replacesAssociationId === null
          ? {}
          : { replacesAssociationId: base.replacesAssociationId }),
        ...(action === "replacement_reconfirm" &&
        base.replacesAssociationId !== null
          ? {
              previousFingerprint:
                base.fingerprint === TEST_FINGERPRINT_A
                  ? TEST_FINGERPRINT_B
                  : TEST_FINGERPRINT_A,
              replacementFingerprint: base.fingerprint,
            }
          : {}),
      },
      playbackGate:
        overrides.playbackGate ??
        (base.replacement === null &&
        base.presence === "present" &&
        !base.retired
          ? "confirmed_current"
          : base.replacement !== null
            ? "replacement_reconfirmation_required"
            : "subject_unavailable"),
    };
  }
  return {
    ...base,
    manualOverrideAtMs: null,
    manualProvenance: null,
    playbackGate: overrides.playbackGate ?? "not_confirmed",
  };
}

export function makeReplacement(
  overrides: Partial<ExportAssociationReplacement> = {},
): ExportAssociationReplacement {
  return {
    replacementExportedAudioId: "audio-replacement",
    replacementDisplayFilename: "Song.wav",
    replacementFormat: "wav",
    replacementPresence: "present",
    replacementAmbiguousHardlink: false,
    replacementRetired: false,
    previousFingerprint: TEST_FINGERPRINT_A,
    replacementFingerprint: TEST_FINGERPRINT_B,
    identityChanged: true,
    detectedAtMs: 1_700_000_100_000,
    reconfirmedByAssociationId: null,
    ...overrides,
  };
}

export function makeCandidate(
  overrides: Partial<ExportCandidateSummary> & {
    readonly exportedAudioId: string;
  },
): ExportCandidateSummary {
  const { exportedAudioId, ...rest } = overrides;
  return {
    locationId: "location-1",
    displayFilename: "Song.wav",
    format: "wav",
    byteSize: 2_000_000,
    modifiedAtNs: "2000000000000",
    presence: "present",
    ambiguousHardlink: false,
    contentReadPolicy: "refused_media_read_grant_required",
    lastSeenAtMs: 1_700_000_000_000,
    fingerprint: TEST_FINGERPRINT_A,
    ...rest,
    exportedAudioId,
  };
}

function decodeOffset(cursor: string | null): number {
  if (cursor === null) return 0;
  const match = /^v1:(\d+)$/.exec(cursor);
  if (match === null) throw new ExportAssociationsError("invalid_cursor");
  return Number(match[1]);
}

function page<T>(
  items: readonly T[],
  cursor: string | null,
  pageSize: number,
): {
  readonly items: readonly T[];
  readonly nextCursor: string | null;
  readonly hasMore: boolean;
} {
  const offset = decodeOffset(cursor);
  const slice = items.slice(offset, offset + pageSize);
  const nextOffset = offset + slice.length;
  const hasMore = nextOffset < items.length;
  return {
    items: slice,
    nextCursor: hasMore ? `v1:${nextOffset}` : null,
    hasMore,
  };
}

export interface FakeExportAssociationsOptions {
  readonly associations?: readonly ExportAssociationSummary[];
  readonly candidates?: readonly ExportCandidateSummary[];
  readonly projectDisplayFilename?: string;
  readonly nowMs?: () => number;
  /** Scripted result returned by `enumerateExports` (issue #508 tests). */
  readonly enumerateResult?: EnumerateExportsResult;
  /**
   * Presence each exported-audio ID transitions to when `enumerateExports`
   * runs, keyed by exported audio ID. Lets tests script recovered, still
   * missing, offline, and access-denied outcomes deterministically.
   */
  readonly presenceAfterEnumerate?: Readonly<
    Record<string, ExportPresence>
  >;
}

export function createFakeExportAssociationsAdapter(
  options: FakeExportAssociationsOptions = {},
): ExportAssociationsAdapter & {
  readonly associations: () => readonly ExportAssociationSummary[];
  readonly recomputeCalls: () => number;
  readonly enumerateCalls: () => number;
  readonly stoppedSessions: () => readonly string[];
} {
  let associations: ExportAssociationSummary[] = (
    options.associations ?? []
  ).map((entry) => structuredClone(entry));
  const candidates = (options.candidates ?? []).map((entry) =>
    structuredClone(entry),
  );
  let sequence = 0;
  let recomputeCalls = 0;
  let enumerateCalls = 0;
  let activeSessionId: string | null = null;
  const stoppedSessionIds: string[] = [];
  const now = options.nowMs ?? (() => 1_700_000_500_000);
  const projectFilename = options.projectDisplayFilename ?? "Song.flp";

  const nextId = (prefix: string) => {
    sequence += 1;
    return `${prefix}-${sequence}`;
  };

  const findById = (id: string) => {
    const found = associations.find((entry) => entry.id === id);
    if (found === undefined) throw new ExportAssociationsError("not_found");
    return found;
  };

  const replace = (updated: ExportAssociationSummary) => {
    associations = associations.map((entry) =>
      entry.id === updated.id ? updated : entry,
    );
    return updated;
  };

  const hasPendingReplacementReconfirmation = (
    row: ExportAssociationSummary,
  ): boolean => {
    const previous = associations.find(
      (candidate) =>
        candidate.id !== row.id &&
        candidate.state === "confirmed" &&
        candidate.replacement?.replacementExportedAudioId ===
          row.exportedAudioId,
    );
    if (previous?.replacement === null || previous?.replacement === undefined) {
      return false;
    }
    const provenance = row.manualProvenance;
    const valid =
      row.state === "confirmed" &&
      row.replacesAssociationId === previous.id &&
      provenance?.action === "replacement_reconfirm" &&
      provenance.replacesAssociationId === previous.id &&
      provenance.previousFingerprint ===
        previous.replacement.previousFingerprint &&
      provenance.replacementFingerprint ===
        previous.replacement.replacementFingerprint;
    return !valid;
  };

  const decide = (
    id: string,
    expectedFingerprint: string,
    decision: "confirmed" | "rejected",
    action: ManualDecisionAction,
  ): ExportAssociationSummary => {
    const current = findById(id);
    if (current.fingerprint !== expectedFingerprint) {
      throw new ExportAssociationsError("conflict");
    }
    if (current.state === decision) return current;
    const decidedAtMs = now();
    const provenance: ManualDecisionProvenance = {
      provenanceVersion: 1,
      source: "explicit_user_action",
      action,
      decisionState: decision,
      previousState: current.state,
      previousOrigin: current.origin,
      decidedAtMs,
      ...(current.replacesAssociationId === null
        ? {}
        : { replacesAssociationId: current.replacesAssociationId }),
    };
    const candidate: ExportAssociationSummary = {
      ...current,
      state: decision,
      manualOverrideAtMs: decidedAtMs,
      manualProvenance: provenance,
      updatedAtMs: decidedAtMs,
    };
    const pendingReconfirmation =
      decision === "confirmed" &&
      hasPendingReplacementReconfirmation(candidate);
    return replace({
      ...candidate,
      playbackGate:
        decision === "rejected"
          ? "not_confirmed"
          : pendingReconfirmation || current.replacement !== null
            ? "replacement_reconfirmation_required"
            : current.presence === "present" && !current.retired
              ? "confirmed_current"
              : "subject_unavailable",
    });
  };

  const applyEnumeratedPresence = (
    transitions: Readonly<Record<string, ExportPresence>>,
  ): number => {
    let restored = 0;
    associations = associations.map((row) => {
      let next = row;
      const subjectPresence = transitions[row.exportedAudioId];
      if (subjectPresence !== undefined && subjectPresence !== row.presence) {
        if (subjectPresence === "present" && row.presence !== "present") {
          restored += 1;
        }
        next = {
          ...next,
          presence: subjectPresence,
          presenceSinceAtMs: now(),
          playbackGate:
            row.state === "confirmed" &&
            row.replacement === null &&
            !row.retired &&
            !row.ambiguousHardlink
              ? subjectPresence === "present"
                ? "confirmed_current"
                : "subject_unavailable"
              : row.playbackGate,
        };
      }
      if (next.replacement !== null) {
        const replacementPresence =
          transitions[next.replacement.replacementExportedAudioId];
        if (
          replacementPresence !== undefined &&
          replacementPresence !== next.replacement.replacementPresence
        ) {
          next = {
            ...next,
            replacement: {
              ...next.replacement,
              replacementPresence,
            },
          };
        }
      }
      return next;
    });
    return restored;
  };

  return {
    associations: () => associations,
    recomputeCalls: () => recomputeCalls,
    enumerateCalls: () => enumerateCalls,
    stoppedSessions: () => [...stoppedSessionIds],
    enumerateExports(): Promise<EnumerateExportsResult> {
      enumerateCalls += 1;
      const transitions = options.presenceAfterEnumerate ?? {};
      const restored = applyEnumeratedPresence(transitions);
      return Promise.resolve(
        options.enumerateResult ?? {
          outcome: "complete",
          authoritative: true,
          created: 0,
          updated: 0,
          replaced: 0,
          restored,
          missingMarked: 0,
          offlineMarked: 0,
          permissionDeniedMarked: 0,
        },
      );
    },
    listProjectAssociations(projectFileId, cursor) {
      const filtered = associations.filter(
        (entry) => entry.projectFileId === projectFileId,
      );
      return Promise.resolve(page(filtered, cursor, 50));
    },
    listCandidates(_rootId, cursor): Promise<ExportCandidatePage> {
      return Promise.resolve(page(candidates, cursor, 50));
    },
    recomputeAssociations(): Promise<ExportAssociationApplySummary> {
      recomputeCalls += 1;
      return Promise.resolve({
        outcome: "complete",
        authoritative: true,
        algorithmVersion: "export-match-v1",
        comparisons: 0,
        created: 0,
        updated: 0,
        unchanged: associations.length,
        preservedManual: associations.filter(
          (entry) => entry.state !== "suggested",
        ).length,
      });
    },
    confirmAssociation(id, expectedFingerprint) {
      return Promise.resolve().then(() =>
        decide(id, expectedFingerprint, "confirmed", "confirm"),
      );
    },
    rejectAssociation(id, expectedFingerprint) {
      return Promise.resolve().then(() =>
        decide(id, expectedFingerprint, "rejected", "reject"),
      );
    },
    associateManually(projectFileId, exportedAudioId, expectedFingerprint) {
      return Promise.resolve().then(() => {
        const candidate = candidates.find(
          (entry) => entry.exportedAudioId === exportedAudioId,
        );
        if (candidate === undefined) {
          throw new ExportAssociationsError("not_found");
        }
        if (
          candidate.fingerprint !== expectedFingerprint ||
          candidate.presence !== "present"
        ) {
          throw new ExportAssociationsError("conflict");
        }
        const existing = associations.find(
          (entry) =>
            entry.projectFileId === projectFileId &&
            entry.exportedAudioId === exportedAudioId,
        );
        if (existing !== undefined) {
          return decide(
            existing.id,
            existing.fingerprint,
            "confirmed",
            "manual_associate",
          );
        }
        const prior = associations.find(
          (entry) =>
            entry.state === "confirmed" &&
            entry.replacement?.replacementExportedAudioId === exportedAudioId,
        );
        const decidedAtMs = now();
        const created = makeAssociation({
          id: nextId("manual"),
          projectFileId,
          exportedAudioId,
          projectDisplayFilename: projectFilename,
          exportDisplayFilename: candidate.displayFilename,
          state: "confirmed",
          origin: "manual_association",
          suggestion: null,
          manualOverrideAtMs: decidedAtMs,
          manualProvenance: {
            provenanceVersion: 1,
            source: "explicit_user_action",
            action: "manual_associate",
            decisionState: "confirmed",
            decidedAtMs,
            ...(prior === undefined ? {} : { replacesAssociationId: prior.id }),
          },
          replacesAssociationId: prior?.id ?? null,
          fingerprint: candidate.fingerprint,
          presence: candidate.presence,
          ambiguousHardlink: candidate.ambiguousHardlink,
          playbackGate:
            prior !== undefined
              ? "replacement_reconfirmation_required"
              : candidate.ambiguousHardlink
                ? "refused_ambiguous_hardlink"
                : "confirmed_current",
          createdAtMs: decidedAtMs,
          updatedAtMs: decidedAtMs,
        });
        associations = [...associations, created];
        return created;
      });
    },
    reconfirmReplacedExport(
      associationId,
      expectedAssociationFingerprint,
      replacementExportedAudioId,
      expectedReplacementFingerprint,
    ) {
      return Promise.resolve().then(() => {
        const old = findById(associationId);
        if (
          old.state !== "confirmed" ||
          old.fingerprint !== expectedAssociationFingerprint ||
          old.replacement === null ||
          old.replacement.replacementExportedAudioId !==
            replacementExportedAudioId ||
          old.replacement.replacementFingerprint !==
            expectedReplacementFingerprint
        ) {
          throw new ExportAssociationsError("conflict");
        }
        const existing = associations.find(
          (entry) =>
            entry.projectFileId === old.projectFileId &&
            entry.exportedAudioId === replacementExportedAudioId,
        );
        let confirmed: ExportAssociationSummary;
        if (existing !== undefined) {
          const alreadyConfirmed =
            existing.state === "confirmed" &&
            existing.replacesAssociationId === old.id &&
            existing.manualProvenance?.action === "replacement_reconfirm" &&
            existing.manualProvenance.replacesAssociationId === old.id &&
            existing.manualProvenance.previousFingerprint ===
              old.replacement.previousFingerprint &&
            existing.manualProvenance.replacementFingerprint ===
              old.replacement.replacementFingerprint;
          if (alreadyConfirmed) {
            confirmed = existing;
          } else {
            const decidedAtMs = now();
            confirmed = replace({
              ...existing,
              state: "confirmed",
              manualOverrideAtMs: decidedAtMs,
              manualProvenance: {
                provenanceVersion: 1,
                source: "explicit_user_action",
                action: "replacement_reconfirm",
                decisionState: "confirmed",
                previousState: existing.state,
                previousOrigin: existing.origin,
                decidedAtMs,
                replacesAssociationId: old.id,
                previousFingerprint: old.replacement.previousFingerprint,
                replacementFingerprint: old.replacement.replacementFingerprint,
              },
              replacesAssociationId: old.id,
              fingerprint: old.replacement.replacementFingerprint,
              presence: old.replacement.replacementPresence,
              retired: old.replacement.replacementRetired,
              ambiguousHardlink: old.replacement.replacementAmbiguousHardlink,
              playbackGate:
                old.replacement.replacementPresence === "present"
                  ? "confirmed_current"
                  : "subject_unavailable",
              updatedAtMs: decidedAtMs,
            });
          }
        } else {
          const decidedAtMs = now();
          confirmed = makeAssociation({
            id: nextId("replacement"),
            projectFileId: old.projectFileId,
            exportedAudioId: replacementExportedAudioId,
            projectDisplayFilename: old.projectDisplayFilename,
            exportDisplayFilename: old.replacement.replacementDisplayFilename,
            state: "confirmed",
            origin: "replacement_reconfirmation",
            suggestion: null,
            manualOverrideAtMs: decidedAtMs,
            manualProvenance: {
              provenanceVersion: 1,
              source: "explicit_user_action",
              action: "replacement_reconfirm",
              decisionState: "confirmed",
              previousState: old.state,
              previousOrigin: old.origin,
              decidedAtMs,
              replacesAssociationId: old.id,
              previousFingerprint: old.replacement.previousFingerprint,
              replacementFingerprint: old.replacement.replacementFingerprint,
            },
            replacesAssociationId: old.id,
            fingerprint: old.replacement.replacementFingerprint,
            presence: old.replacement.replacementPresence,
            retired: old.replacement.replacementRetired,
            ambiguousHardlink: old.replacement.replacementAmbiguousHardlink,
            playbackGate:
              old.replacement.replacementPresence === "present"
                ? "confirmed_current"
                : "subject_unavailable",
            createdAtMs: decidedAtMs,
            updatedAtMs: decidedAtMs,
          });
          associations = [...associations, confirmed];
        }
        replace({
          ...old,
          replacement: {
            ...old.replacement,
            reconfirmedByAssociationId: confirmed.id,
          },
        });
        return confirmed;
      });
    },
    removeAssociation(associationId, expectedFingerprint) {
      return Promise.resolve().then(() => {
        const current = findById(associationId);
        if (current.fingerprint !== expectedFingerprint) {
          throw new ExportAssociationsError("conflict");
        }
        associations = associations.filter(
          (entry) => entry.id !== associationId,
        );
        return associationId;
      });
    },
    createPlaybackSession(associationId, expectedFingerprint) {
      return Promise.resolve().then(() => {
        const current = findById(associationId);
        if (current.fingerprint !== expectedFingerprint) {
          throw new ExportAssociationsError("conflict");
        }
        if (current.playbackGate !== "confirmed_current") {
          throw new ExportAssociationsError("access_denied");
        }
        const sessionId = nextId("session");
        activeSessionId = sessionId;
        const token = String(sequence).padStart(64, "0");
        const prefix = ["http", "fruitboard-media.localhost/play?token="].join(
          "://",
        );
        const lowerName = current.exportDisplayFilename.toLowerCase();
        const format = lowerName.endsWith(".mp3")
          ? ("mp3" as const)
          : lowerName.endsWith(".flac")
            ? ("flac" as const)
            : ("wav" as const);
        return {
          sessionId,
          mediaSrc: `${prefix}${token}`,
          expiresAtMs: now() + 600_000,
          format,
        };
      });
    },
    stopPlaybackSession(sessionId) {
      return Promise.resolve().then(() => {
        const revoked = activeSessionId === sessionId;
        if (revoked) {
          activeSessionId = null;
          stoppedSessionIds.push(sessionId);
        }
        return { sessionId, revoked };
      });
    },
  };
}

export function makeAssociationPage(
  items: readonly ExportAssociationSummary[],
): ExportAssociationPage {
  return { items, nextCursor: null, hasMore: false };
}

export function makeCandidatePage(
  items: readonly ExportCandidateSummary[],
): ExportCandidatePage {
  return { items, nextCursor: null, hasMore: false };
}

export type {
  ExportAssociationOrigin,
  ExportAssociationPlaybackGate,
  ExportPresence,
};
