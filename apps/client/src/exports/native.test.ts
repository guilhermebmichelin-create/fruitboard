import { describe, expect, it, vi } from "vitest";
import {
  ExportAssociationsError,
  type ExportAssociationSummary,
} from "./contracts";
import {
  makeAssociation,
  makeCandidate,
  makeEvidence,
  makeReplacement,
  TEST_FINGERPRINT_B,
} from "./fake";
import {
  ASSOCIATE_EXPORT_MANUALLY_COMMAND,
  CONFIRM_EXPORT_ASSOCIATION_COMMAND,
  ENUMERATE_EXPORTS_COMMAND,
  LIST_EXPORT_ASSOCIATIONS_COMMAND,
  LIST_EXPORT_CANDIDATES_COMMAND,
  RECOMPUTE_EXPORT_ASSOCIATIONS_COMMAND,
  RECONFIRM_REPLACED_EXPORT_COMMAND,
  REJECT_EXPORT_ASSOCIATION_COMMAND,
  REMOVE_EXPORT_ASSOCIATION_COMMAND,
  createNativeExportAssociationsAdapter as createTauriExportAssociationsAdapter,
} from "./native";

const correlationId = `correlation_${"a".repeat(32)}`;

const ok = (data: unknown) => ({
  status: "ok",
  schemaVersion: 1,
  correlationId,
  data,
});

const failure = (code: string, message: string, retryable: boolean) => ({
  status: "error",
  schemaVersion: 1,
  correlationId,
  error: { code, message, retryable },
});

const messages: Record<string, string> = {
  invalid_request: "The request was not valid.",
  not_found: "The requested item is no longer available.",
  conflict: "The request could not be completed because its state changed.",
  unavailable: "The requested service is temporarily unavailable.",
  access_denied: "The requested location could not be accessed.",
  invalid_cursor:
    "The page continuation is not valid; start from the first page.",
  internal: "Fruitboard could not complete the request.",
};
const retryable = new Set(["conflict", "unavailable"]);

const errorEnvelope = (code: string) =>
  failure(code, messages[code] ?? "", retryable.has(code));

const projectId = "project-1";
const rootId = "root-1";

describe("native export association adapter", () => {
  it("sends strict versioned opaque arguments and parses each command", async () => {
    const suggested = makeAssociation({
      id: "assoc-1",
      projectFileId: projectId,
      exportedAudioId: "audio-1",
    });
    const confirmed = makeAssociation({
      id: "assoc-1",
      projectFileId: projectId,
      exportedAudioId: "audio-1",
      state: "confirmed",
    });
    const manual = makeAssociation({
      id: "manual-1",
      projectFileId: projectId,
      exportedAudioId: "audio-2",
      state: "confirmed",
      origin: "manual_association",
      suggestion: null,
      exportDisplayFilename: "Other.wav",
    });
    const replacement = makeAssociation({
      id: "replacement-1",
      projectFileId: projectId,
      exportedAudioId: "audio-3",
      state: "confirmed",
      origin: "replacement_reconfirmation",
      suggestion: null,
      replacesAssociationId: "assoc-1",
    });
    const candidate = makeCandidate({
      exportedAudioId: "audio-2",
      displayFilename: "Other.wav",
    });
    const invoke = vi.fn((command: string, args: Record<string, unknown>) => {
      void args;
      switch (command) {
        case LIST_EXPORT_ASSOCIATIONS_COMMAND:
          return Promise.resolve(
            ok({
              page: { items: [suggested], nextCursor: null, hasMore: false },
            }),
          );
        case LIST_EXPORT_CANDIDATES_COMMAND:
          return Promise.resolve(
            ok({
              rootId,
              page: { items: [candidate], nextCursor: null, hasMore: false },
            }),
          );
        case RECOMPUTE_EXPORT_ASSOCIATIONS_COMMAND:
          return Promise.resolve(
            ok({
              outcome: "complete",
              authoritative: true,
              algorithmVersion: "export-match-v1",
              comparisons: 3,
              created: 1,
              updated: 0,
              unchanged: 0,
              preservedManual: 0,
            }),
          );
        case CONFIRM_EXPORT_ASSOCIATION_COMMAND:
          return Promise.resolve(ok({ association: confirmed }));
        case REJECT_EXPORT_ASSOCIATION_COMMAND:
          return Promise.resolve(
            ok({
              association: {
                ...confirmed,
                state: "rejected",
                manualProvenance: {
                  provenanceVersion: 1,
                  source: "explicit_user_action",
                  action: "reject",
                  decisionState: "rejected",
                  previousState: "confirmed",
                  previousOrigin: "suggestion",
                  decidedAtMs: 1_700_000_001_000,
                },
              },
            }),
          );
        case ASSOCIATE_EXPORT_MANUALLY_COMMAND:
          return Promise.resolve(ok({ association: manual }));
        case RECONFIRM_REPLACED_EXPORT_COMMAND:
          return Promise.resolve(ok({ association: replacement }));
        case REMOVE_EXPORT_ASSOCIATION_COMMAND:
          return Promise.resolve(ok({ associationId: "assoc-1" }));
        default:
          return Promise.reject(new Error(`unexpected command: ${command}`));
      }
    });
    const adapter = createTauriExportAssociationsAdapter(invoke);

    const page = await adapter.listProjectAssociations(projectId, null);
    expect(page.items).toHaveLength(1);
    expect(page.items[0]?.id).toBe("assoc-1");
    expect(invoke).toHaveBeenLastCalledWith(LIST_EXPORT_ASSOCIATIONS_COMMAND, {
      request: {
        schemaVersion: 1,
        projectFileId: projectId,
        pageSize: 50,
      },
    });

    const candidates = await adapter.listCandidates(rootId, "v1:50");
    expect(candidates.items[0]?.fingerprint).toHaveLength(64);
    expect(invoke).toHaveBeenLastCalledWith(LIST_EXPORT_CANDIDATES_COMMAND, {
      request: {
        schemaVersion: 1,
        rootId,
        pageSize: 50,
        cursor: "v1:50",
      },
    });

    const summary = await adapter.recomputeAssociations();
    expect(summary).toEqual({
      outcome: "complete",
      authoritative: true,
      algorithmVersion: "export-match-v1",
      comparisons: 3,
      created: 1,
      updated: 0,
      unchanged: 0,
      preservedManual: 0,
    });
    expect(invoke).toHaveBeenLastCalledWith(
      RECOMPUTE_EXPORT_ASSOCIATIONS_COMMAND,
      { request: { schemaVersion: 1 } },
    );

    await adapter.confirmAssociation(suggested.id, suggested.fingerprint);
    expect(invoke).toHaveBeenLastCalledWith(
      CONFIRM_EXPORT_ASSOCIATION_COMMAND,
      {
        request: {
          schemaVersion: 1,
          associationId: suggested.id,
          expectedFingerprint: suggested.fingerprint,
        },
      },
    );

    await adapter.rejectAssociation(suggested.id, suggested.fingerprint);
    expect(invoke).toHaveBeenLastCalledWith(REJECT_EXPORT_ASSOCIATION_COMMAND, {
      request: {
        schemaVersion: 1,
        associationId: suggested.id,
        expectedFingerprint: suggested.fingerprint,
      },
    });

    await adapter.associateManually(
      projectId,
      candidate.exportedAudioId,
      candidate.fingerprint,
    );
    expect(invoke).toHaveBeenLastCalledWith(ASSOCIATE_EXPORT_MANUALLY_COMMAND, {
      request: {
        schemaVersion: 1,
        projectFileId: projectId,
        exportedAudioId: candidate.exportedAudioId,
        expectedFingerprint: candidate.fingerprint,
      },
    });

    await adapter.reconfirmReplacedExport(
      suggested.id,
      suggested.fingerprint,
      "audio-3",
      TEST_FINGERPRINT_B,
    );
    expect(invoke).toHaveBeenLastCalledWith(RECONFIRM_REPLACED_EXPORT_COMMAND, {
      request: {
        schemaVersion: 1,
        associationId: suggested.id,
        expectedAssociationFingerprint: suggested.fingerprint,
        replacementExportedAudioId: "audio-3",
        expectedReplacementFingerprint: TEST_FINGERPRINT_B,
      },
    });

    await expect(
      adapter.removeAssociation(suggested.id, suggested.fingerprint),
    ).resolves.toBe("assoc-1");
    expect(invoke).toHaveBeenLastCalledWith(REMOVE_EXPORT_ASSOCIATION_COMMAND, {
      request: {
        schemaVersion: 1,
        associationId: suggested.id,
        expectedFingerprint: suggested.fingerprint,
      },
    });

    for (const call of invoke.mock.calls) {
      const request = call[1]["request"] as Record<string, unknown>;
      expect(Object.keys(request)).not.toContain("path");
      expect(Object.keys(request)).not.toContain("locator");
      expect(JSON.stringify(request)).not.toContain("C:\\\\");
      expect(JSON.stringify(request)).not.toContain(".wav");
    }
  });

  it("maps fixed error envelopes and rejects malformed data or requests", async () => {
    const conflict = createTauriExportAssociationsAdapter(() =>
      Promise.resolve(errorEnvelope("conflict")),
    );
    await expect(
      conflict.confirmAssociation("assoc-1", "a".repeat(64)),
    ).rejects.toMatchObject({
      code: "conflict",
      retryable: true,
      message: messages["conflict"],
    });

    const unavailable = createTauriExportAssociationsAdapter(() =>
      Promise.resolve(errorEnvelope("unavailable")),
    );
    await expect(
      unavailable.listProjectAssociations(projectId, null),
    ).rejects.toMatchObject({ code: "unavailable", retryable: true });

    const badEnvelope = createTauriExportAssociationsAdapter(() =>
      Promise.resolve(
        failure("unavailable", "raw error C:\\private\\bounce.wav", true),
      ),
    );
    await expect(
      badEnvelope.listProjectAssociations(projectId, null),
    ).rejects.toMatchObject({ code: "internal" });

    const extraField = createTauriExportAssociationsAdapter(() =>
      Promise.resolve(
        ok({
          page: {
            items: [
              {
                ...makeAssociation({
                  id: "assoc-1",
                  projectFileId: projectId,
                  exportedAudioId: "audio-1",
                }),
                path: "C:\\Private\\bounce.wav",
              },
            ],
            nextCursor: null,
            hasMore: false,
          },
        }),
      ),
    );
    await expect(
      extraField.listProjectAssociations(projectId, null),
    ).rejects.toMatchObject({ code: "internal" });

    const wrongRoot = createTauriExportAssociationsAdapter(() =>
      Promise.resolve(
        ok({
          rootId: "other-root",
          page: { items: [], nextCursor: null, hasMore: false },
        }),
      ),
    );
    await expect(wrongRoot.listCandidates(rootId, null)).rejects.toMatchObject({
      code: "internal",
    });

    const wrongRemoval = createTauriExportAssociationsAdapter(() =>
      Promise.resolve(ok({ associationId: "other" })),
    );
    await expect(
      wrongRemoval.removeAssociation("assoc-1", "a".repeat(64)),
    ).rejects.toMatchObject({ code: "internal" });

    const transportFailure = createTauriExportAssociationsAdapter(() =>
      Promise.reject(new Error("raw transport C:\\private\\bounce.wav")),
    );
    await expect(
      transportFailure.listProjectAssociations(projectId, null),
    ).rejects.toMatchObject({ code: "unavailable" });

    const neverCalled = vi.fn();
    const strict = createTauriExportAssociationsAdapter(neverCalled);
    await expect(
      strict.confirmAssociation("bad/id", "a".repeat(64)),
    ).rejects.toBeInstanceOf(ExportAssociationsError);
    await expect(
      strict.associateManually(projectId, "audio-1", "not-a-fingerprint"),
    ).rejects.toMatchObject({ code: "invalid_request" });
    await expect(
      strict.listProjectAssociations("project\\path", null),
    ).rejects.toMatchObject({ code: "invalid_request" });
    await expect(
      strict.reconfirmReplacedExport(
        "assoc-1",
        "a".repeat(64),
        "audio/b",
        "b".repeat(64),
      ),
    ).rejects.toMatchObject({ code: "invalid_request" });
    expect(neverCalled).not.toHaveBeenCalled();
  });

  it("parses replacement and evidence metadata strictly", async () => {
    const item: ExportAssociationSummary = makeAssociation({
      id: "assoc-old",
      projectFileId: projectId,
      exportedAudioId: "audio-old",
      state: "confirmed",
      suggestion: {
        score: 100,
        algorithmVersion: "export-match-v1",
        evidence: makeEvidence(),
      },
      replacement: makeReplacement(),
      playbackGate: "replacement_reconfirmation_required",
    });
    const adapter = createTauriExportAssociationsAdapter(() =>
      Promise.resolve(
        ok({
          page: { items: [item], nextCursor: null, hasMore: false },
        }),
      ),
    );
    const page = await adapter.listProjectAssociations(projectId, null);
    expect(page.items[0]?.replacement?.identityChanged).toBe(true);
    expect(page.items[0]?.suggestion?.evidence.ruleVersion).toBe(
      "export-match-v1",
    );

    const badEvidence = createTauriExportAssociationsAdapter(() =>
      Promise.resolve(
        ok({
          page: {
            items: [
              {
                ...makeAssociation({
                  id: "assoc-1",
                  projectFileId: projectId,
                  exportedAudioId: "audio-1",
                }),
                suggestion: {
                  score: 100,
                  algorithmVersion: "export-match-v1",
                  evidence: {
                    ...makeEvidence(),
                    presentation: "confirmed",
                  },
                },
              },
            ],
            nextCursor: null,
            hasMore: false,
          },
        }),
      ),
    );
    await expect(
      badEvidence.listProjectAssociations(projectId, null),
    ).rejects.toMatchObject({ code: "internal" });
  });

  it("enumerates exports for an opaque root and rejects mismatched enumeration payloads", async () => {
    const invoke = vi.fn((command: string) => {
      switch (command) {
        case ENUMERATE_EXPORTS_COMMAND:
          return Promise.resolve(
            ok({
              rootId,
              outcome: "denied",
              authoritative: false,
              created: 0,
              updated: 0,
              replaced: 0,
              restored: 0,
              missingMarked: 0,
              offlineMarked: 0,
              permissionDeniedMarked: 2,
            }),
          );
        default:
          return Promise.reject(new Error(`unexpected command: ${command}`));
      }
    });
    const adapter = createTauriExportAssociationsAdapter(invoke);
    const result = await adapter.enumerateExports(rootId);
    expect(result).toEqual({
      outcome: "denied",
      authoritative: false,
      created: 0,
      updated: 0,
      replaced: 0,
      restored: 0,
      missingMarked: 0,
      offlineMarked: 0,
      permissionDeniedMarked: 2,
    });
    expect(invoke).toHaveBeenLastCalledWith(ENUMERATE_EXPORTS_COMMAND, {
      request: { schemaVersion: 1, rootId },
    });

    const wrongRoot = createTauriExportAssociationsAdapter(() =>
      Promise.resolve(
        ok({
          rootId: "another-root",
          outcome: "complete",
          authoritative: true,
          created: 0,
          updated: 0,
          replaced: 0,
          restored: 0,
          missingMarked: 0,
          offlineMarked: 0,
          permissionDeniedMarked: 0,
        }),
      ),
    );
    await expect(wrongRoot.enumerateExports(rootId)).rejects.toMatchObject({
      code: "internal",
    });

    const inconsistent = createTauriExportAssociationsAdapter(() =>
      Promise.resolve(
        ok({
          rootId,
          outcome: "partial",
          authoritative: true,
          created: 0,
          updated: 0,
          replaced: 0,
          restored: 0,
          missingMarked: 0,
          offlineMarked: 0,
          permissionDeniedMarked: 0,
        }),
      ),
    );
    await expect(inconsistent.enumerateExports(rootId)).rejects.toMatchObject(
      {
        code: "internal",
      },
    );
  });
});
