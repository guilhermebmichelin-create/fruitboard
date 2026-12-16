import { NATIVE_COMMAND_SCHEMA_VERSION } from "../platform/contracts";

export const EXPORT_ASSOCIATION_PAGE_SIZE = 50;
export const EXPORT_CANDIDATE_PAGE_SIZE = 50;

export type ExportAssociationState = "suggested" | "confirmed" | "rejected";
export type ExportAssociationOrigin =
  "suggestion" | "manual_association" | "replacement_reconfirmation";
export type ExportAssociationPlaybackGate =
  | "not_confirmed"
  | "replacement_reconfirmation_required"
  | "subject_unavailable"
  | "refused_ambiguous_hardlink"
  | "confirmed_current";
export type ExportFormat = "wav" | "mp3" | "flac";
export type ExportPresence =
  "present" | "missing" | "offline" | "permission_denied";
export type ManualDecisionAction =
  "confirm" | "reject" | "manual_associate" | "replacement_reconfirm";

export type ExportMatchEvidenceCode =
  | "normalized_stem_exact"
  | "normalized_stem_exact_with_export_suffix"
  | "normalized_stem_token_overlap"
  | "export_version_suffix"
  | "same_folder"
  | "nested_export_folder"
  | "nearby_folder"
  | "distant_folder"
  | "different_root"
  | "modified_after_project"
  | "modified_before_project"
  | "tiny_file"
  | "stem_or_sample_like_name_unreviewed"
  | "ambiguous_hardlink_unreviewed"
  | "ambiguous_candidate_for_project"
  | "ambiguous_project_for_candidate";

export interface ExportMatchEvidenceClause {
  readonly code: ExportMatchEvidenceCode;
  readonly weight: number;
}

export interface ExportMatchEvidence {
  readonly evidenceVersion: 1;
  readonly ruleVersion: string;
  readonly reviewState: "unreviewed_suggestion";
  readonly presentation: "likely";
  readonly requiresExplicitConfirmation: true;
  readonly nameClassification:
    "stem_or_sample_like_name_heuristic_unreviewed" | "unclassified";
  readonly ambiguity:
    "unique" | "multiple_candidates" | "multiple_projects" | "both";
  readonly candidateLabel: string;
  readonly projectLabel: string;
  readonly clauses: readonly ExportMatchEvidenceClause[];
}

export interface ManualDecisionProvenance {
  readonly provenanceVersion: 1;
  readonly source: "explicit_user_action";
  readonly action: ManualDecisionAction;
  readonly decisionState: "confirmed" | "rejected";
  readonly previousState?: ExportAssociationState | undefined;
  readonly previousOrigin?: ExportAssociationOrigin | undefined;
  readonly previousScore?: number | undefined;
  readonly previousAlgorithmVersion?: string | undefined;
  readonly previousEvidenceSha256?: string | undefined;
  readonly decidedAtMs: number;
  readonly replacesAssociationId?: string | undefined;
  readonly previousFingerprint?: string | undefined;
  readonly replacementFingerprint?: string | undefined;
}

export interface ExportAssociationSuggestion {
  readonly score: number;
  readonly algorithmVersion: string;
  readonly evidence: ExportMatchEvidence;
}

export interface ExportAssociationReplacement {
  readonly replacementExportedAudioId: string;
  readonly replacementDisplayFilename: string;
  readonly replacementFormat: ExportFormat;
  readonly replacementPresence: ExportPresence;
  readonly replacementAmbiguousHardlink: boolean;
  readonly replacementRetired: boolean;
  readonly previousFingerprint: string;
  readonly replacementFingerprint: string;
  readonly identityChanged: boolean;
  readonly detectedAtMs: number;
  readonly reconfirmedByAssociationId: string | null;
}

export interface ExportAssociationSummary {
  readonly id: string;
  readonly projectFileId: string;
  readonly exportedAudioId: string;
  readonly projectDisplayFilename: string;
  readonly exportDisplayFilename: string;
  readonly state: ExportAssociationState;
  readonly origin: ExportAssociationOrigin;
  readonly suggestion: ExportAssociationSuggestion | null;
  readonly manualOverrideAtMs: number | null;
  readonly manualProvenance: ManualDecisionProvenance | null;
  readonly replacesAssociationId: string | null;
  readonly fingerprint: string;
  readonly presence: ExportPresence;
  readonly presenceSinceAtMs: number;
  readonly retired: boolean;
  readonly ambiguousHardlink: boolean;
  readonly replacement: ExportAssociationReplacement | null;
  readonly playbackGate: ExportAssociationPlaybackGate;
  readonly createdAtMs: number;
  readonly updatedAtMs: number;
}

export interface ExportAssociationPage {
  readonly items: readonly ExportAssociationSummary[];
  readonly nextCursor: string | null;
  readonly hasMore: boolean;
}

export interface ExportCandidateSummary {
  readonly locationId: string;
  readonly exportedAudioId: string;
  readonly displayFilename: string;
  readonly format: ExportFormat;
  readonly byteSize: number;
  readonly modifiedAtNs: string;
  readonly presence: ExportPresence;
  readonly ambiguousHardlink: boolean;
  readonly contentReadPolicy:
    | "refused_not_present"
    | "refused_ambiguous_hardlink"
    | "refused_media_read_grant_required";
  readonly lastSeenAtMs: number | null;
  readonly fingerprint: string;
}

export interface ExportCandidatePage {
  readonly items: readonly ExportCandidateSummary[];
  readonly nextCursor: string | null;
  readonly hasMore: boolean;
}

export interface ExportAssociationApplySummary {
  readonly outcome: "complete" | "invalid" | "resource_limit";
  readonly authoritative: boolean;
  readonly algorithmVersion: string;
  readonly comparisons: number;
  readonly created: number;
  readonly updated: number;
  readonly unchanged: number;
  readonly preservedManual: number;
}

export type ExportAssociationsErrorCode =
  | "invalid_request"
  | "not_found"
  | "conflict"
  | "unavailable"
  | "access_denied"
  | "invalid_cursor"
  | "unsupported"
  | "resource_limit"
  | "internal";

export const EXPORT_ASSOCIATIONS_ERROR_MESSAGES: Readonly<
  Record<ExportAssociationsErrorCode, string>
> = {
  invalid_request: "The request was not valid.",
  not_found: "The requested item is no longer available.",
  conflict: "The request could not be completed because its state changed.",
  unavailable: "The requested service is temporarily unavailable.",
  access_denied: "The requested location could not be accessed.",
  invalid_cursor:
    "The page continuation is not valid; start from the first page.",
  unsupported: "The requested operation is not supported for this location.",
  resource_limit: "The operation exceeded a resource limit.",
  internal: "Fruitboard could not complete the request.",
};

const RETRYABLE = new Set<ExportAssociationsErrorCode>([
  "conflict",
  "unavailable",
]);

export class ExportAssociationsError extends Error {
  readonly code: ExportAssociationsErrorCode;
  readonly correlationId: string | null;
  readonly retryable: boolean;

  constructor(
    code: ExportAssociationsErrorCode,
    correlationId: string | null = null,
  ) {
    super(EXPORT_ASSOCIATIONS_ERROR_MESSAGES[code]);
    this.name = "ExportAssociationsError";
    this.code = code;
    this.correlationId = correlationId;
    this.retryable = RETRYABLE.has(code);
  }
}

export type ExportEnumerationOutcomeCode =
  | "complete"
  | "partial"
  | "denied"
  | "root_unavailable"
  | "cancelled"
  | "resource_limit"
  | "sink_failed"
  | "invalid"
  | "unsupported_filesystem";

/**
 * Path-free result of one authorized export re-observation inside an
 * already enabled root (issue #508). Counts only; no locator, filename,
 * or raw OS detail is exposed.
 */
export interface EnumerateExportsResult {
  readonly outcome: ExportEnumerationOutcomeCode;
  readonly authoritative: boolean;
  readonly created: number;
  readonly updated: number;
  readonly replaced: number;
  readonly restored: number;
  readonly missingMarked: number;
  readonly offlineMarked: number;
  readonly permissionDeniedMarked: number;
}

export interface ExportAssociationsAdapter {
  enumerateExports(rootId: string): Promise<EnumerateExportsResult>;
  listProjectAssociations(
    projectFileId: string,
    cursor: string | null,
  ): Promise<ExportAssociationPage>;
  listCandidates(
    rootId: string,
    cursor: string | null,
  ): Promise<ExportCandidatePage>;
  recomputeAssociations(): Promise<ExportAssociationApplySummary>;
  confirmAssociation(
    associationId: string,
    expectedFingerprint: string,
  ): Promise<ExportAssociationSummary>;
  rejectAssociation(
    associationId: string,
    expectedFingerprint: string,
  ): Promise<ExportAssociationSummary>;
  associateManually(
    projectFileId: string,
    exportedAudioId: string,
    expectedFingerprint: string,
  ): Promise<ExportAssociationSummary>;
  reconfirmReplacedExport(
    associationId: string,
    expectedAssociationFingerprint: string,
    replacementExportedAudioId: string,
    expectedReplacementFingerprint: string,
  ): Promise<ExportAssociationSummary>;
  removeAssociation(
    associationId: string,
    expectedFingerprint: string,
  ): Promise<string>;
  createPlaybackSession(
    associationId: string,
    expectedFingerprint: string,
  ): Promise<PlaybackSession>;
  stopPlaybackSession(sessionId: string): Promise<PlaybackSessionStop>;
}

/**
 * One ephemeral playback capability. `mediaSrc` is the sole approved
 * token transport (A6): the token appears only in that URL's query.
 */
export interface PlaybackSession {
  readonly sessionId: string;
  readonly mediaSrc: string;
  readonly expiresAtMs: number;
  readonly format: "wav" | "mp3" | "flac";
}

export interface PlaybackSessionStop {
  readonly sessionId: string;
  readonly revoked: boolean;
}

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null && !Array.isArray(value);

const asRecord = (value: unknown): Record<string, unknown> => {
  if (!isRecord(value)) throw new Error("Expected object.");
  return value;
};

const exactKeys = (
  value: Record<string, unknown>,
  required: readonly string[],
  optional: readonly string[] = [],
) => {
  const keys = Object.keys(value);
  for (const key of required) {
    if (!Object.hasOwn(value, key)) throw new Error("Missing field.");
  }
  const allowed = new Set([...required, ...optional]);
  if (keys.some((key) => !allowed.has(key)))
    throw new Error("Unexpected field.");
};

const asString = (value: unknown, maxLength = 1024): string => {
  if (
    typeof value !== "string" ||
    value.length === 0 ||
    value.length > maxLength
  ) {
    throw new Error("Expected bounded string.");
  }
  return value;
};

const asSafeInteger = (value: unknown, minimum = 0): number => {
  if (
    typeof value !== "number" ||
    !Number.isSafeInteger(value) ||
    value < minimum
  ) {
    throw new Error("Expected safe integer.");
  }
  return value;
};

const asPositiveSafeInteger = (value: unknown): number =>
  asSafeInteger(value, 1);

const asNullableTimestamp = (value: unknown): number | null => {
  if (value === null) return null;
  return asPositiveSafeInteger(value);
};

const asTimestamp = (value: unknown): number => asPositiveSafeInteger(value);

const asBoolean = (value: unknown): boolean => {
  if (typeof value !== "boolean") throw new Error("Expected boolean.");
  return value;
};

const asFingerprint = (value: unknown): string => {
  if (typeof value !== "string" || !/^[0-9a-f]{64}$/.test(value)) {
    throw new Error("Expected fingerprint.");
  }
  return value;
};

const asOpaqueId = (value: unknown): string => {
  if (typeof value !== "string" || !/^[A-Za-z0-9_-]{1,128}$/.test(value)) {
    throw new Error("Expected opaque id.");
  }
  return value;
};

const asBoundedLabel = (value: unknown, maxLength = 255): string => {
  if (
    typeof value !== "string" ||
    value.length === 0 ||
    value.length > maxLength
  ) {
    throw new Error("Expected bounded label.");
  }
  return value;
};

const exportStates = new Set<ExportAssociationState>([
  "suggested",
  "confirmed",
  "rejected",
]);
const origins = new Set<ExportAssociationOrigin>([
  "suggestion",
  "manual_association",
  "replacement_reconfirmation",
]);
const actions = new Set<ManualDecisionAction>([
  "confirm",
  "reject",
  "manual_associate",
  "replacement_reconfirm",
]);
const formats = new Set<ExportFormat>(["wav", "mp3", "flac"]);
const presences = new Set<ExportPresence>([
  "present",
  "missing",
  "offline",
  "permission_denied",
]);
const gates = new Set<ExportAssociationPlaybackGate>([
  "not_confirmed",
  "replacement_reconfirmation_required",
  "subject_unavailable",
  "refused_ambiguous_hardlink",
  "confirmed_current",
]);
const contentReadPolicies = new Set<
  ExportCandidateSummary["contentReadPolicy"]
>([
  "refused_not_present",
  "refused_ambiguous_hardlink",
  "refused_media_read_grant_required",
]);
const evidenceCodes = new Set<ExportMatchEvidenceCode>([
  "normalized_stem_exact",
  "normalized_stem_exact_with_export_suffix",
  "normalized_stem_token_overlap",
  "export_version_suffix",
  "same_folder",
  "nested_export_folder",
  "nearby_folder",
  "distant_folder",
  "different_root",
  "modified_after_project",
  "modified_before_project",
  "tiny_file",
  "stem_or_sample_like_name_unreviewed",
  "ambiguous_hardlink_unreviewed",
  "ambiguous_candidate_for_project",
  "ambiguous_project_for_candidate",
]);
const nameClassifications = new Set<ExportMatchEvidence["nameClassification"]>([
  "stem_or_sample_like_name_heuristic_unreviewed",
  "unclassified",
]);
const ambiguities = new Set<ExportMatchEvidence["ambiguity"]>([
  "unique",
  "multiple_candidates",
  "multiple_projects",
  "both",
]);

const parseEnum = <Value extends string>(
  value: unknown,
  allowed: ReadonlySet<Value>,
): Value => {
  if (typeof value !== "string" || !allowed.has(value as Value)) {
    throw new Error("Unexpected enum value.");
  }
  return value as Value;
};

export function parseExportMatchEvidence(value: unknown): ExportMatchEvidence {
  const record = asRecord(value);
  exactKeys(record, [
    "evidenceVersion",
    "ruleVersion",
    "reviewState",
    "presentation",
    "requiresExplicitConfirmation",
    "nameClassification",
    "ambiguity",
    "candidateLabel",
    "projectLabel",
    "clauses",
  ]);
  if (record["evidenceVersion"] !== 1) throw new Error("Bad evidence version.");
  if (record["reviewState"] !== "unreviewed_suggestion") {
    throw new Error("Bad review state.");
  }
  if (record["presentation"] !== "likely") throw new Error("Bad presentation.");
  if (record["requiresExplicitConfirmation"] !== true) {
    throw new Error("Missing explicit confirmation requirement.");
  }
  const clausesValue = record["clauses"];
  if (
    !Array.isArray(clausesValue) ||
    clausesValue.length === 0 ||
    clausesValue.length > 16
  ) {
    throw new Error("Bad evidence clauses.");
  }
  const clauses = clausesValue.map((entry): ExportMatchEvidenceClause => {
    const clause = asRecord(entry);
    exactKeys(clause, ["code", "weight"]);
    const weight = clause["weight"];
    if (
      typeof weight !== "number" ||
      !Number.isSafeInteger(weight) ||
      weight < -100 ||
      weight > 100
    ) {
      throw new Error("Bad evidence weight.");
    }
    return {
      code: parseEnum(clause["code"], evidenceCodes),
      weight,
    };
  });
  return {
    evidenceVersion: 1,
    ruleVersion: asString(record["ruleVersion"], 64),
    reviewState: "unreviewed_suggestion",
    presentation: "likely",
    requiresExplicitConfirmation: true,
    nameClassification: parseEnum(
      record["nameClassification"],
      nameClassifications,
    ),
    ambiguity: parseEnum(record["ambiguity"], ambiguities),
    candidateLabel: asBoundedLabel(record["candidateLabel"], 256),
    projectLabel: asBoundedLabel(record["projectLabel"], 256),
    clauses,
  };
}

export function parseManualDecisionProvenance(
  value: unknown,
): ManualDecisionProvenance {
  const record = asRecord(value);
  exactKeys(
    record,
    ["provenanceVersion", "source", "action", "decisionState", "decidedAtMs"],
    [
      "previousState",
      "previousOrigin",
      "previousScore",
      "previousAlgorithmVersion",
      "previousEvidenceSha256",
      "replacesAssociationId",
      "previousFingerprint",
      "replacementFingerprint",
    ],
  );
  if (record["provenanceVersion"] !== 1)
    throw new Error("Bad provenance version.");
  if (record["source"] !== "explicit_user_action") {
    throw new Error("Bad provenance source.");
  }
  const action = parseEnum(record["action"], actions);
  const decisionState = parseEnum(
    record["decisionState"],
    new Set(["confirmed", "rejected"] as const),
  );
  if (decisionState !== "confirmed" && decisionState !== "rejected") {
    throw new Error("Bad decision state.");
  }
  const previousStateValue = record["previousState"];
  const previousState =
    previousStateValue === undefined
      ? undefined
      : parseEnum(previousStateValue, exportStates);
  const previousOriginValue = record["previousOrigin"];
  const previousOrigin =
    previousOriginValue === undefined
      ? undefined
      : parseEnum(previousOriginValue, origins);
  const previousScoreValue = record["previousScore"];
  let previousScore: number | undefined;
  if (previousScoreValue !== undefined) {
    if (
      typeof previousScoreValue !== "number" ||
      !Number.isSafeInteger(previousScoreValue) ||
      previousScoreValue < 0 ||
      previousScoreValue > 100
    ) {
      throw new Error("Bad previous score.");
    }
    previousScore = previousScoreValue;
  }
  const previousFingerprintValue = record["previousFingerprint"];
  const replacementFingerprintValue = record["replacementFingerprint"];
  if (action === "replacement_reconfirm") {
    if (
      previousFingerprintValue === undefined ||
      replacementFingerprintValue === undefined ||
      record["replacesAssociationId"] === undefined
    ) {
      throw new Error(
        "Replacement re-confirmation requires both fingerprints.",
      );
    }
    if (
      asFingerprint(previousFingerprintValue) ===
      asFingerprint(replacementFingerprintValue)
    ) {
      throw new Error("Replacement fingerprints must differ.");
    }
  } else if (
    previousFingerprintValue !== undefined ||
    replacementFingerprintValue !== undefined
  ) {
    throw new Error("Unexpected replacement fingerprints.");
  }
  return {
    provenanceVersion: 1,
    source: "explicit_user_action",
    action,
    decisionState,
    ...(previousState === undefined ? {} : { previousState }),
    ...(previousOrigin === undefined ? {} : { previousOrigin }),
    ...(previousScore === undefined ? {} : { previousScore }),
    ...(record["previousAlgorithmVersion"] === undefined
      ? {}
      : {
          previousAlgorithmVersion: asString(
            record["previousAlgorithmVersion"],
            64,
          ),
        }),
    ...(record["previousEvidenceSha256"] === undefined
      ? {}
      : {
          previousEvidenceSha256: asFingerprint(
            record["previousEvidenceSha256"],
          ),
        }),
    decidedAtMs: asTimestamp(record["decidedAtMs"]),
    ...(record["replacesAssociationId"] === undefined
      ? {}
      : {
          replacesAssociationId: asOpaqueId(record["replacesAssociationId"]),
        }),
    ...(previousFingerprintValue === undefined
      ? {}
      : { previousFingerprint: asFingerprint(previousFingerprintValue) }),
    ...(replacementFingerprintValue === undefined
      ? {}
      : {
          replacementFingerprint: asFingerprint(replacementFingerprintValue),
        }),
  };
}

export function parseExportAssociationSummary(
  value: unknown,
): ExportAssociationSummary {
  const record = asRecord(value);
  exactKeys(record, [
    "id",
    "projectFileId",
    "exportedAudioId",
    "projectDisplayFilename",
    "exportDisplayFilename",
    "state",
    "origin",
    "suggestion",
    "manualOverrideAtMs",
    "manualProvenance",
    "replacesAssociationId",
    "fingerprint",
    "presence",
    "presenceSinceAtMs",
    "retired",
    "ambiguousHardlink",
    "replacement",
    "playbackGate",
    "createdAtMs",
    "updatedAtMs",
  ]);
  const state = parseEnum(record["state"], exportStates);
  let suggestion: ExportAssociationSuggestion | null = null;
  if (record["suggestion"] !== null) {
    const suggestionRecord = asRecord(record["suggestion"]);
    exactKeys(suggestionRecord, ["score", "algorithmVersion", "evidence"]);
    suggestion = {
      score: asSafeInteger(suggestionRecord["score"], 0),
      algorithmVersion: asString(suggestionRecord["algorithmVersion"], 64),
      evidence: parseExportMatchEvidence(suggestionRecord["evidence"]),
    };
    if (suggestion.score > 100) throw new Error("Bad score.");
  }
  const provenance =
    record["manualProvenance"] === null
      ? null
      : parseManualDecisionProvenance(record["manualProvenance"]);
  const manualOverrideAtMs = asNullableTimestamp(record["manualOverrideAtMs"]);
  if (state === "suggested") {
    if (
      manualOverrideAtMs !== null ||
      provenance !== null ||
      record["replacesAssociationId"] !== null
    ) {
      throw new Error("Suggestion cannot carry manual decision state.");
    }
  } else if (manualOverrideAtMs === null || provenance === null) {
    throw new Error("Manual decision requires provenance and timestamp.");
  }
  if (
    provenance !== null &&
    (provenance.decisionState !== state ||
      provenance.decidedAtMs !== manualOverrideAtMs)
  ) {
    throw new Error("Decision provenance mismatch.");
  }
  const replacesAssociationId =
    record["replacesAssociationId"] === null
      ? null
      : asOpaqueId(record["replacesAssociationId"]);
  if (
    provenance !== null &&
    (provenance.replacesAssociationId ?? null) !== replacesAssociationId
  ) {
    throw new Error("Replacement link mismatch.");
  }
  const replacement =
    record["replacement"] === null
      ? null
      : (() => {
          const replacementRecord = asRecord(record["replacement"]);
          exactKeys(replacementRecord, [
            "replacementExportedAudioId",
            "replacementDisplayFilename",
            "replacementFormat",
            "replacementPresence",
            "replacementAmbiguousHardlink",
            "replacementRetired",
            "previousFingerprint",
            "replacementFingerprint",
            "identityChanged",
            "detectedAtMs",
            "reconfirmedByAssociationId",
          ]);
          return {
            replacementExportedAudioId: asOpaqueId(
              replacementRecord["replacementExportedAudioId"],
            ),
            replacementDisplayFilename: asBoundedLabel(
              replacementRecord["replacementDisplayFilename"],
            ),
            replacementFormat: parseEnum(
              replacementRecord["replacementFormat"],
              formats,
            ),
            replacementPresence: parseEnum(
              replacementRecord["replacementPresence"],
              presences,
            ),
            replacementAmbiguousHardlink: asBoolean(
              replacementRecord["replacementAmbiguousHardlink"],
            ),
            replacementRetired: asBoolean(
              replacementRecord["replacementRetired"],
            ),
            previousFingerprint: asFingerprint(
              replacementRecord["previousFingerprint"],
            ),
            replacementFingerprint: asFingerprint(
              replacementRecord["replacementFingerprint"],
            ),
            identityChanged: asBoolean(replacementRecord["identityChanged"]),
            detectedAtMs: asTimestamp(replacementRecord["detectedAtMs"]),
            reconfirmedByAssociationId:
              replacementRecord["reconfirmedByAssociationId"] === null
                ? null
                : asOpaqueId(replacementRecord["reconfirmedByAssociationId"]),
          };
        })();
  return {
    id: asOpaqueId(record["id"]),
    projectFileId: asOpaqueId(record["projectFileId"]),
    exportedAudioId: asOpaqueId(record["exportedAudioId"]),
    projectDisplayFilename: asBoundedLabel(record["projectDisplayFilename"]),
    exportDisplayFilename: asBoundedLabel(record["exportDisplayFilename"]),
    state,
    origin: parseEnum(record["origin"], origins),
    suggestion,
    manualOverrideAtMs,
    manualProvenance: provenance,
    replacesAssociationId,
    fingerprint: asFingerprint(record["fingerprint"]),
    presence: parseEnum(record["presence"], presences),
    presenceSinceAtMs: asTimestamp(record["presenceSinceAtMs"]),
    retired: asBoolean(record["retired"]),
    ambiguousHardlink: asBoolean(record["ambiguousHardlink"]),
    replacement,
    playbackGate: parseEnum(record["playbackGate"], gates),
    createdAtMs: asTimestamp(record["createdAtMs"]),
    updatedAtMs: asTimestamp(record["updatedAtMs"]),
  };
}

export function parseExportAssociationPage(
  value: unknown,
): ExportAssociationPage {
  const record = asRecord(value);
  exactKeys(record, ["items", "nextCursor", "hasMore"]);
  if (!Array.isArray(record["items"])) throw new Error("Bad items.");
  const items = record["items"].map(parseExportAssociationSummary);
  const hasMore = asBoolean(record["hasMore"]);
  const nextCursor =
    record["nextCursor"] === null ? null : asString(record["nextCursor"], 32);
  if (hasMore && nextCursor === null) throw new Error("Missing next cursor.");
  if (!hasMore && nextCursor !== null)
    throw new Error("Unexpected next cursor.");
  return { items, nextCursor, hasMore };
}

export function parseExportAssociationResponse(
  value: unknown,
): ExportAssociationSummary {
  const record = asRecord(value);
  exactKeys(record, ["association"]);
  return parseExportAssociationSummary(record["association"]);
}

export function parseRemovedExportAssociationResponse(
  expectedId: string,
  value: unknown,
): string {
  const record = asRecord(value);
  exactKeys(record, ["associationId"]);
  const id = asOpaqueId(record["associationId"]);
  if (id !== expectedId) throw new Error("Unexpected removed association.");
  return id;
}

// The one approved media URL shape (A6): the protocol origin below with
// path exactly /play and the token only in the query. Assembled from
// parts so shared sources never contain a navigable URL literal.
const MEDIA_SRC_PREFIX = [
  "http",
  "fruitboard-media.localhost/play?token=",
].join("://");
const MEDIA_TOKEN_PATTERN = /^[0-9a-f]{64}$/;

export function parsePlaybackSessionResponse(value: unknown): PlaybackSession {
  const record = asRecord(value);
  exactKeys(record, ["sessionId", "mediaSrc", "expiresAtMs", "format"]);
  const sessionId = asOpaqueId(record["sessionId"]);
  const mediaSrc = asString(record["mediaSrc"], 256);
  if (
    !mediaSrc.startsWith(MEDIA_SRC_PREFIX) ||
    !MEDIA_TOKEN_PATTERN.test(mediaSrc.slice(MEDIA_SRC_PREFIX.length))
  ) {
    throw new Error("Unexpected media source.");
  }
  const expiresAtMs = record["expiresAtMs"];
  if (
    typeof expiresAtMs !== "number" ||
    !Number.isSafeInteger(expiresAtMs) ||
    expiresAtMs <= 0
  ) {
    throw new Error("Unexpected playback expiry.");
  }
  const format = parseEnum(
    record["format"],
    new Set(["wav", "mp3", "flac"] as const),
  );
  return { sessionId, mediaSrc, expiresAtMs, format };
}

export function parsePlaybackSessionStopResponse(
  expectedSessionId: string,
  value: unknown,
): PlaybackSessionStop {
  const record = asRecord(value);
  exactKeys(record, ["sessionId", "revoked"]);
  const sessionId = asOpaqueId(record["sessionId"]);
  if (sessionId !== expectedSessionId) {
    throw new Error("Unexpected stopped session.");
  }
  return { sessionId, revoked: asBoolean(record["revoked"]) };
}

export function parseExportAssociationApplySummary(
  value: unknown,
): ExportAssociationApplySummary {
  const record = asRecord(value);
  exactKeys(record, [
    "outcome",
    "authoritative",
    "algorithmVersion",
    "comparisons",
    "created",
    "updated",
    "unchanged",
    "preservedManual",
  ]);
  const outcome = parseEnum(
    record["outcome"],
    new Set(["complete", "invalid", "resource_limit"] as const),
  );
  return {
    outcome,
    authoritative: asBoolean(record["authoritative"]),
    algorithmVersion: asString(record["algorithmVersion"], 64),
    comparisons: asSafeInteger(record["comparisons"], 0),
    created: asSafeInteger(record["created"], 0),
    updated: asSafeInteger(record["updated"], 0),
    unchanged: asSafeInteger(record["unchanged"], 0),
    preservedManual: asSafeInteger(record["preservedManual"], 0),
  };
}

export function parseExportCandidateSummary(
  value: unknown,
): ExportCandidateSummary {
  const record = asRecord(value);
  exactKeys(record, [
    "locationId",
    "exportedAudioId",
    "displayFilename",
    "format",
    "byteSize",
    "modifiedAtNs",
    "presence",
    "ambiguousHardlink",
    "contentReadPolicy",
    "lastSeenAtMs",
    "fingerprint",
  ]);
  const modifiedAtNs = record["modifiedAtNs"];
  if (typeof modifiedAtNs !== "string" || !/^-?\d+$/.test(modifiedAtNs)) {
    throw new Error("Bad modifiedAtNs.");
  }
  return {
    locationId: asOpaqueId(record["locationId"]),
    exportedAudioId: asOpaqueId(record["exportedAudioId"]),
    displayFilename: asBoundedLabel(record["displayFilename"]),
    format: parseEnum(record["format"], formats),
    byteSize: asSafeInteger(record["byteSize"], 0),
    modifiedAtNs,
    presence: parseEnum(record["presence"], presences),
    ambiguousHardlink: asBoolean(record["ambiguousHardlink"]),
    contentReadPolicy: parseEnum(
      record["contentReadPolicy"],
      contentReadPolicies,
    ),
    lastSeenAtMs: asNullableTimestamp(record["lastSeenAtMs"]),
    fingerprint: asFingerprint(record["fingerprint"]),
  };
}

export function parseExportCandidatePage(value: unknown): ExportCandidatePage {
  const record = asRecord(value);
  exactKeys(record, ["items", "nextCursor", "hasMore"]);
  if (!Array.isArray(record["items"])) throw new Error("Bad candidate items.");
  const items = record["items"].map(parseExportCandidateSummary);
  const hasMore = asBoolean(record["hasMore"]);
  const nextCursor =
    record["nextCursor"] === null ? null : asString(record["nextCursor"], 256);
  if (hasMore && nextCursor === null) throw new Error("Missing next cursor.");
  if (!hasMore && nextCursor !== null)
    throw new Error("Unexpected next cursor.");
  return { items, nextCursor, hasMore };
}

export function parseListAssociationsResponse(
  value: unknown,
): ExportAssociationPage {
  const record = asRecord(value);
  exactKeys(record, ["page"]);
  return parseExportAssociationPage(record["page"]);
}

export function parseListCandidatesResponse(
  expectedRootId: string,
  value: unknown,
): ExportCandidatePage {
  const record = asRecord(value);
  exactKeys(record, ["rootId", "page"]);
  if (record["rootId"] !== expectedRootId) throw new Error("Wrong root.");
  return parseExportCandidatePage(record["page"]);
}

const enumerationOutcomes = new Set([
  "complete",
  "partial",
  "denied",
  "root_unavailable",
  "cancelled",
  "resource_limit",
  "sink_failed",
  "invalid",
  "unsupported_filesystem",
] as const);

export function parseEnumerateExportsResult(
  expectedRootId: string,
  value: unknown,
): EnumerateExportsResult {
  const record = asRecord(value);
  exactKeys(record, [
    "rootId",
    "outcome",
    "authoritative",
    "created",
    "updated",
    "replaced",
    "restored",
    "missingMarked",
    "offlineMarked",
    "permissionDeniedMarked",
  ]);
  if (record["rootId"] !== expectedRootId) throw new Error("Wrong root.");
  const outcome = parseEnum(record["outcome"], enumerationOutcomes);
  const authoritative = asBoolean(record["authoritative"]);
  if (authoritative !== (outcome === "complete")) {
    throw new Error("Inconsistent enumeration outcome.");
  }
  return {
    outcome,
    authoritative,
    created: asSafeInteger(record["created"], 0),
    updated: asSafeInteger(record["updated"], 0),
    replaced: asSafeInteger(record["replaced"], 0),
    restored: asSafeInteger(record["restored"], 0),
    missingMarked: asSafeInteger(record["missingMarked"], 0),
    offlineMarked: asSafeInteger(record["offlineMarked"], 0),
    permissionDeniedMarked: asSafeInteger(
      record["permissionDeniedMarked"],
      0,
    ),
  };
}

const isNativeErrorCode = (
  value: unknown,
): value is ExportAssociationsErrorCode =>
  typeof value === "string" &&
  Object.hasOwn(EXPORT_ASSOCIATIONS_ERROR_MESSAGES, value);

export function unwrapExportEnvelope<T>(
  value: unknown,
  parseData: (data: unknown) => T,
): T {
  if (
    !isRecord(value) ||
    value["schemaVersion"] !== NATIVE_COMMAND_SCHEMA_VERSION ||
    typeof value["correlationId"] !== "string" ||
    !/^correlation_[0-9a-f]{32}$/.test(value["correlationId"])
  ) {
    throw new ExportAssociationsError("internal");
  }
  const correlationId = value["correlationId"];
  if (value["status"] === "error") {
    const error = value["error"];
    if (!isRecord(error) || !isNativeErrorCode(error["code"])) {
      throw new ExportAssociationsError("internal", correlationId);
    }
    const code = error["code"];
    if (
      error["message"] !== EXPORT_ASSOCIATIONS_ERROR_MESSAGES[code] ||
      error["retryable"] !== RETRYABLE.has(code)
    ) {
      throw new ExportAssociationsError("internal", correlationId);
    }
    throw new ExportAssociationsError(code, correlationId);
  }
  if (value["status"] !== "ok" || !("data" in value)) {
    throw new ExportAssociationsError("internal", correlationId);
  }
  try {
    return parseData(value["data"]);
  } catch {
    throw new ExportAssociationsError("internal", correlationId);
  }
}
