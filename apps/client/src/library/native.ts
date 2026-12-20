import { NATIVE_COMMAND_SCHEMA_VERSION } from "../platform/contracts";
import { validNoteSearch } from "../board/noteSearch";
import { parseProjectDetails } from "./projectDetails";
import { parseSampleCheckResult, sampleCheckArguments } from "./samplePresence";
import { parsePluginExplorer } from "./pluginExplorer";
import {
  inventoryQueryArguments,
  isInventoryId,
  parseInventorySnapshot,
  parseInventoryRefreshStarted,
  parseInventoryCancellation,
  parseInventoryClear,
  parseInventoryFolderAdd,
  parseInventoryFolderRemoval,
} from "./installedPlugins";
import {
  parseProjectAnalysisRequestResult,
  validAnalysisRequestKey,
} from "./projectAnalysisRequest";
import {
  validFlStudioVersionId,
  type FlStudioVersionAdapter,
  type FlStudioVersionList,
} from "./flStudioVersions";
import {
  LibraryAdapterError,
  MAX_LIBRARY_PAGE_LIMIT,
  MIN_LIBRARY_PAGE_LIMIT,
  LIBRARY_PAGE_LIMIT,
  extractModifiedAtFraction,
  validateByteSizeDecimal,
  validateSavedCompactFacts,
  type CancelScanResult,
  type LibraryErrorCode,
  type LibraryPage,
  type LibraryPageRequest,
  type LibraryView,
  type LibraryScanAdapter,
  type ProjectOpenAction,
  type ProjectOpenActionResult,
  type ProjectOpenRecord,
  type PublishedFileLocation,
  type ScanErrorCode,
  type ScanConsoleState,
  type ScanSubscriptionState,
  type ScanExecutionState,
  type ScanStartResult,
  type ScanStatus,
  type FinishedScanAttempt,
} from "./contracts";
import { parseScanRoot } from "../platform/contracts";

export const SCAN_NOW_COMMAND = "scan_now";
export const CANCEL_SCAN_COMMAND = "cancel_scan";
export const RETRY_SCAN_COMMAND = "retry_scan";
export const LIST_SCAN_STATUSES_COMMAND = "list_scan_statuses";
export const GET_LIBRARY_PAGE_COMMAND = "get_library_page";
export const GET_SCAN_CONSOLE_STATE_COMMAND = "get_scan_console_state";
export const GET_FL_STUDIO_VERSIONS_COMMAND = "get_fl_studio_versions";
export const OPEN_IN_FL_STUDIO_COMMAND = "open_in_fl_studio";
export const OPEN_CONTAINING_FOLDER_COMMAND = "open_containing_folder";
export const SCAN_STATUS_CHANGED_EVENT = "scan-status-changed";

function projectOpenArguments(
  record: ProjectOpenRecord,
  versionId?: string,
): Record<string, unknown> {
  const request: Record<string, unknown> = {
    schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
    rootId: record.rootId,
    locationId: record.locationId,
    expectedByteSize: record.byteSize,
    expectedModifiedAt: record.modifiedAt,
  };
  if (versionId !== undefined) request["versionId"] = versionId;
  return { request };
}

export type NativeInvoke = (
  command: string,
  args: Record<string, unknown>,
) => Promise<unknown>;

export type NativeListen = (
  event: string,
  handler: () => void,
) => Promise<() => void> | (() => void);

export interface NativeLibraryTransport {
  readonly invoke: NativeInvoke;
  readonly listen: NativeListen;
}

const LIBRARY_ERROR_MESSAGES: Readonly<Record<LibraryErrorCode, string>> = {
  access_denied: "The requested location could not be accessed.",
  unavailable: "The requested service is temporarily unavailable.",
  unsupported: "The requested operation is not supported for this location.",
  resource_limit: "The operation exceeded a resource limit.",
  conflict: "The request could not be completed because its state changed.",
  not_found: "The requested item is no longer available.",
  cancelled: "The operation was cancelled.",
  internal: "Fruitboard could not complete the request.",
  invalid_cursor:
    "The page continuation is not valid; start from the first page.",
  stale_cursor: "The list changed; start again from the first page.",
};

const LIBRARY_RETRYABLE = new Set<LibraryErrorCode>([
  "conflict",
  "unavailable",
]);

const LIBRARY_ERROR_CODES = new Set<string>([
  "access_denied",
  "unavailable",
  "unsupported",
  "resource_limit",
  "conflict",
  "not_found",
  "cancelled",
  "internal",
  "invalid_cursor",
  "stale_cursor",
]);

function isLibraryErrorCode(code: string): code is LibraryErrorCode {
  return LIBRARY_ERROR_CODES.has(code);
}

function isScanExecutionState(state: string): state is ScanExecutionState {
  return SCAN_STATES.has(state as ScanExecutionState);
}

function isScanErrorCodeValue(code: string): code is ScanErrorCode {
  return SCAN_ERROR_CODES.has(code as ScanErrorCode);
}

const NATIVE_INVALID_REQUEST_MESSAGE = "The request was not valid.";

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null;

const isCorrelationId = (value: unknown): value is string =>
  typeof value === "string" && /^correlation_[0-9a-f]{32}$/.test(value);

const isNonEmptyString = (value: unknown): value is string =>
  typeof value === "string" && value.length > 0;

function unwrapLibraryEnvelope<T>(
  value: unknown,
  parseData: (data: unknown) => T,
): T {
  if (
    !isRecord(value) ||
    value["schemaVersion"] !== NATIVE_COMMAND_SCHEMA_VERSION ||
    !isCorrelationId(value["correlationId"])
  ) {
    throw new LibraryAdapterError("internal");
  }
  if (value["status"] === "error") {
    const error = value["error"];
    if (!isRecord(error)) {
      throw new LibraryAdapterError("internal");
    }
    const codeValue: unknown = error["code"];
    if (typeof codeValue !== "string") {
      throw new LibraryAdapterError("internal");
    }
    const code = codeValue;
    // `invalid_request` is not part of the library seam; a malformed
    // request can never be retried from the UI, so it surfaces as the
    // safe internal envelope instead of leaking a new code.
    if (code === "invalid_request") {
      if (
        error["message"] !== NATIVE_INVALID_REQUEST_MESSAGE ||
        error["retryable"] !== false
      ) {
        throw new LibraryAdapterError("internal");
      }
      throw new LibraryAdapterError("internal");
    }
    if (!isLibraryErrorCode(code)) {
      throw new LibraryAdapterError("internal");
    }
    const typed = code;
    if (
      error["message"] !== LIBRARY_ERROR_MESSAGES[typed] ||
      error["retryable"] !== LIBRARY_RETRYABLE.has(typed)
    ) {
      throw new LibraryAdapterError("internal");
    }
    throw new LibraryAdapterError(typed);
  }
  if (value["status"] !== "ok" || !("data" in value)) {
    throw new LibraryAdapterError("internal");
  }
  try {
    return parseData(value["data"]);
  } catch (error) {
    if (error instanceof LibraryAdapterError) throw error;
    throw new LibraryAdapterError("internal");
  }
}

function unwrapInventoryEnvelope<T>(
  value: unknown,
  parseData: (data: unknown) => T,
): T {
  if (!isRecord(value)) throw new LibraryAdapterError("internal");
  const keys =
    value["status"] === "ok"
      ? ["status", "schemaVersion", "correlationId", "data"]
      : ["status", "schemaVersion", "correlationId", "error"];
  if (
    Object.keys(value).length !== keys.length ||
    keys.some((key) => !Object.hasOwn(value, key))
  )
    throw new LibraryAdapterError("internal");
  if (
    value["status"] === "error" &&
    (!isRecord(value["error"]) ||
      Object.keys(value["error"]).length !== 3 ||
      !["code", "message", "retryable"].every((key) =>
        Object.hasOwn(value["error"] as object, key),
      ))
  )
    throw new LibraryAdapterError("internal");
  let serialized: string;
  try {
    serialized = JSON.stringify(value);
  } catch {
    throw new LibraryAdapterError("internal");
  }
  if (
    typeof serialized !== "string" ||
    new TextEncoder().encode(serialized).length > 1024 * 1024 + 1024
  )
    throw new LibraryAdapterError("internal");
  return unwrapLibraryEnvelope(value, parseData);
}

export const clampLibraryLimit = (limit: number): number => {
  const floored = Number.isFinite(limit)
    ? Math.floor(limit)
    : LIBRARY_PAGE_LIMIT;
  return Math.min(
    MAX_LIBRARY_PAGE_LIMIT,
    Math.max(MIN_LIBRARY_PAGE_LIMIT, floored),
  );
};

const SCAN_STATES = new Set<ScanExecutionState>([
  "idle",
  "queued",
  "running",
  "completed",
  "cancelled",
  "failed",
  "interrupted",
]);

const SCAN_ERROR_CODES = new Set<ScanErrorCode>([
  "access_denied",
  "unavailable",
  "unsupported",
  "resource_limit",
  "conflict",
  "not_found",
  "cancelled",
  "internal",
]);

const SCAN_START_OUTCOMES = new Set([
  "queued",
  "already_queued",
  "already_running",
]);

const CANCEL_OUTCOMES = new Set([
  "cancelled",
  "cancellation_requested",
  "already_cancelled",
  "already_completed",
  "already_failed",
  "not_found",
]);

function parseOptionalId(value: unknown): string | null {
  if (value === null) return null;
  if (isNonEmptyString(value)) return value;
  throw new LibraryAdapterError("internal");
}

function parseCounters(value: unknown): ScanStatus["counters"] {
  if (!isRecord(value)) throw new LibraryAdapterError("internal");
  const filesObservedValue: unknown = value["filesObserved"];
  const directoriesVisitedValue: unknown = value["directoriesVisited"];
  const totalFilesValue: unknown = value["totalFiles"];
  const isSafeCount = (entry: unknown): entry is number =>
    typeof entry === "number" && Number.isSafeInteger(entry) && entry >= 0;
  if (
    !isSafeCount(filesObservedValue) ||
    !isSafeCount(directoriesVisitedValue)
  ) {
    throw new LibraryAdapterError("internal");
  }
  let totalFiles: number | null;
  if (totalFilesValue === null) {
    totalFiles = null;
  } else if (isSafeCount(totalFilesValue)) {
    totalFiles = totalFilesValue;
  } else {
    throw new LibraryAdapterError("internal");
  }
  return {
    filesObserved: filesObservedValue,
    directoriesVisited: directoriesVisitedValue,
    totalFiles,
  };
}

function parseOptionalTimestamp(value: unknown): string | null {
  if (value === null) return null;
  if (typeof value !== "string" || value.length === 0) {
    throw new LibraryAdapterError("internal");
  }
  // RFC 3339 with up to nanosecond precision; retained verbatim for
  // display. Rejects integer timestamps and over-precise fractions.
  if (extractModifiedAtFraction(value) === null) {
    // The native millisecond formatter trims trailing zeroes and always
    // emits `Z`; accept exactly that shape. Anything else is untrusted.
    throw new LibraryAdapterError("internal");
  }
  return value;
}

function parseScanErrorCode(value: unknown): ScanErrorCode | null {
  if (value === null) return null;
  if (typeof value === "string" && isScanErrorCodeValue(value)) {
    return value;
  }
  throw new LibraryAdapterError("internal");
}

function parseFinishedAttempt(value: unknown): FinishedScanAttempt | null {
  if (value === undefined || value === null) return null;
  if (!isRecord(value)) throw new LibraryAdapterError("internal");
  const jobId = parseOptionalId(value["jobId"]);
  const runId = parseOptionalId(value["runId"]);
  const state = value["state"];
  const finishedAt = parseOptionalTimestamp(value["finishedAt"]);
  const errorCode = parseScanErrorCode(value["errorCode"]);
  if (
    jobId === null ||
    runId === null ||
    finishedAt === null ||
    (state !== "completed" &&
      state !== "failed" &&
      state !== "cancelled" &&
      state !== "interrupted") ||
    (state === "completed" && errorCode !== null)
  )
    throw new LibraryAdapterError("internal");
  return { jobId, runId, state, finishedAt, errorCode };
}

export function parseScanStatus(value: unknown): ScanStatus {
  if (!isRecord(value)) throw new LibraryAdapterError("internal");
  const root = parseScanRootSafe(value["root"]);
  const stateValue: unknown = value["state"];
  if (typeof stateValue !== "string" || !isScanExecutionState(stateValue)) {
    throw new LibraryAdapterError("internal");
  }
  const state = stateValue;
  const jobId = parseOptionalId(value["jobId"]);
  const runId = parseOptionalId(value["runId"]);
  // Queued work has a job but no run yet; running work carries both. A
  // terminal job can lack a run if it was cancelled before leasing or its
  // old run was removed by bounded history retention.
  let identityIsValid: boolean;
  switch (state) {
    case "idle":
      identityIsValid = jobId === null && runId === null;
      break;
    case "queued":
      identityIsValid = jobId !== null && runId === null;
      break;
    case "running":
      identityIsValid = jobId !== null && runId !== null;
      break;
    case "completed":
    case "cancelled":
    case "failed":
    case "interrupted":
      identityIsValid = jobId !== null;
      break;
    default:
      identityIsValid = false;
  }
  if (!identityIsValid) {
    throw new LibraryAdapterError("internal");
  }
  const cancellationValue: unknown = value["cancellationRequested"];
  if (cancellationValue !== true && cancellationValue !== false) {
    throw new LibraryAdapterError("internal");
  }
  const retryAvailableValue: unknown = value["retryAvailable"];
  if (retryAvailableValue !== true && retryAvailableValue !== false) {
    throw new LibraryAdapterError("internal");
  }
  if (
    retryAvailableValue === true &&
    (state !== "failed" || jobId === null || !root.enabled)
  ) {
    throw new LibraryAdapterError("internal");
  }
  const counters = parseCounters(value["counters"]);
  const lastSuccessfulScanAt = parseOptionalTimestamp(
    value["lastSuccessfulScanAt"],
  );
  const lastOutcomeAt = parseOptionalTimestamp(value["lastOutcomeAt"]);
  const errorCode = parseScanErrorCode(value["errorCode"]);
  const lastFinishedAttempt = parseFinishedAttempt(
    value["lastFinishedAttempt"],
  );
  if (
    runId !== null &&
    lastFinishedAttempt?.runId === runId &&
    (lastFinishedAttempt.jobId !== jobId || state === "running")
  ) {
    throw new LibraryAdapterError("internal");
  }
  // Queued/running/idle attempts have no outcome yet.
  if (
    (state === "queued" || state === "running" || state === "idle") &&
    errorCode !== null
  ) {
    throw new LibraryAdapterError("internal");
  }
  return {
    root,
    state,
    jobId,
    runId,
    cancellationRequested: cancellationValue,
    retryAvailable: retryAvailableValue,
    counters,
    lastSuccessfulScanAt,
    lastOutcomeAt,
    errorCode,
    ...(Object.hasOwn(value, "lastFinishedAttempt")
      ? { lastFinishedAttempt }
      : {}),
  };
}

function parseScanRootSafe(value: unknown): ScanStatus["root"] {
  try {
    return parseScanRoot(value);
  } catch {
    throw new LibraryAdapterError("internal");
  }
}

export function parseScanStatusList(value: unknown): readonly ScanStatus[] {
  if (!Array.isArray(value)) throw new LibraryAdapterError("internal");
  // Per-root only: the adapter never merges or sorts; native order is kept.
  return value.map(parseScanStatus);
}

export function parseProjectOpenActionResult(
  value: unknown,
  action: ProjectOpenAction,
): ProjectOpenActionResult {
  if (
    !isRecord(value) ||
    Object.keys(value).length !== 1 ||
    value["action"] !== action
  ) {
    throw new LibraryAdapterError("internal");
  }
  return { action };
}

export function parseFlStudioVersionList(value: unknown): FlStudioVersionList {
  if (
    !isRecord(value) ||
    Object.keys(value).length !== 2 ||
    !Array.isArray(value["versions"])
  ) {
    throw new LibraryAdapterError("internal");
  }
  const versionsValue = value["versions"];
  if (versionsValue.length > 64) throw new LibraryAdapterError("internal");
  const ids = new Set<string>();
  const versions = versionsValue.map(
    (version): FlStudioVersionList["versions"][number] => {
      if (
        !isRecord(version) ||
        Object.keys(version).length !== 2 ||
        typeof version["id"] !== "string" ||
        !validFlStudioVersionId(version["id"]) ||
        typeof version["name"] !== "string" ||
        version["name"].length === 0 ||
        version["name"].length > 256 ||
        ids.has(version["id"])
      ) {
        throw new LibraryAdapterError("internal");
      }
      ids.add(version["id"]);
      return { id: version["id"], name: version["name"] };
    },
  );
  const lastSelectedVersionId: unknown = value["lastSelectedVersionId"];
  if (
    lastSelectedVersionId !== null &&
    (typeof lastSelectedVersionId !== "string" ||
      !validFlStudioVersionId(lastSelectedVersionId))
  ) {
    throw new LibraryAdapterError("internal");
  }
  return { versions, lastSelectedVersionId };
}

export function parseScanConsoleState(value: unknown): ScanConsoleState {
  if (!isRecord(value)) throw new LibraryAdapterError("internal");
  const enabled: unknown = value["enabled"];
  const runtimeAvailable: unknown = value["runtimeAvailable"];
  if (
    (enabled !== true && enabled !== false) ||
    (runtimeAvailable !== true && runtimeAvailable !== false) ||
    (!enabled && runtimeAvailable)
  ) {
    throw new LibraryAdapterError("internal");
  }
  return { enabled, runtimeAvailable };
}

type ScanStartOutcomeValue = ScanStartResult["outcome"];
type CancelOutcomeValue = CancelScanResult["outcome"];

function isScanStartOutcome(outcome: string): outcome is ScanStartOutcomeValue {
  return SCAN_START_OUTCOMES.has(outcome);
}

function isCancelOutcome(outcome: string): outcome is CancelOutcomeValue {
  return CANCEL_OUTCOMES.has(outcome);
}

export function parseScanStartResult(value: unknown): ScanStartResult {
  if (!isRecord(value)) throw new LibraryAdapterError("internal");
  const rootId: unknown = value["rootId"];
  const jobId: unknown = value["jobId"];
  const runId: unknown = value["runId"];
  const outcomeValue: unknown = value["outcome"];
  if (!isNonEmptyString(rootId) || !isNonEmptyString(jobId)) {
    throw new LibraryAdapterError("internal");
  }
  if (typeof outcomeValue !== "string" || !isScanStartOutcome(outcomeValue)) {
    throw new LibraryAdapterError("internal");
  }
  const outcome = outcomeValue;
  let parsedRunId: string | null;
  if (outcome === "already_running") {
    if (!isNonEmptyString(runId)) throw new LibraryAdapterError("internal");
    parsedRunId = runId;
  } else if (runId === null) {
    parsedRunId = null;
  } else {
    // `queued` and `already_queued` never carry a run; null while queued.
    throw new LibraryAdapterError("internal");
  }
  return {
    rootId,
    jobId,
    runId: parsedRunId,
    outcome,
  };
}

export function parseCancelScanResult(value: unknown): CancelScanResult {
  if (!isRecord(value)) throw new LibraryAdapterError("internal");
  const rootId: unknown = value["rootId"];
  const jobId: unknown = value["jobId"];
  const runId: unknown = value["runId"];
  const outcomeValue: unknown = value["outcome"];
  if (!isNonEmptyString(rootId) || !isNonEmptyString(jobId)) {
    throw new LibraryAdapterError("internal");
  }
  if (typeof outcomeValue !== "string" || !isCancelOutcome(outcomeValue)) {
    throw new LibraryAdapterError("internal");
  }
  const outcome = outcomeValue;
  let parsedRunId: string | null;
  if (runId === null) {
    parsedRunId = null;
  } else if (isNonEmptyString(runId)) {
    parsedRunId = runId;
  } else {
    throw new LibraryAdapterError("internal");
  }
  return {
    rootId,
    jobId,
    runId: parsedRunId,
    outcome,
  };
}

export function parseRecord(value: unknown): PublishedFileLocation {
  if (!isRecord(value)) throw new LibraryAdapterError("internal");
  const locationId: unknown = value["locationId"];
  const rootId: unknown = value["rootId"];
  const rootDisplayName: unknown = value["rootDisplayName"];
  const rootCanonicalPath: unknown = value["rootCanonicalPath"];
  const fileName: unknown = value["fileName"];
  const relativePath: unknown = value["relativePath"];
  const byteSize: unknown = value["byteSize"];
  const modifiedAt: unknown = value["modifiedAt"];
  const presence: unknown = value["presence"];
  const projectFileId: unknown = value["projectFileId"];
  if (projectFileId !== undefined && !isNonEmptyString(projectFileId)) {
    throw new LibraryAdapterError("internal");
  }
  if (
    !isNonEmptyString(locationId) ||
    !isNonEmptyString(rootId) ||
    !isNonEmptyString(rootDisplayName) ||
    !isNonEmptyString(rootCanonicalPath) ||
    !isNonEmptyString(fileName) ||
    !isNonEmptyString(relativePath)
  ) {
    throw new LibraryAdapterError("internal");
  }
  // Decimal-string byte sizes round-trip exactly; never a JSON number.
  if (
    typeof byteSize !== "string" ||
    validateByteSizeDecimal(byteSize).ok !== true
  ) {
    throw new LibraryAdapterError("internal");
  }
  // A valid calendar timestamp with RFC 3339 offset and nanoseconds retained.
  if (
    typeof modifiedAt !== "string" ||
    extractModifiedAtFraction(modifiedAt) === null
  ) {
    throw new LibraryAdapterError("internal");
  }
  if (presence !== "present" && presence !== "missing") {
    throw new LibraryAdapterError("internal");
  }
  const compactFacts: unknown = value["compactFacts"];
  const validatedCompactFacts =
    compactFacts === undefined
      ? undefined
      : validateSavedCompactFacts(compactFacts);
  if (compactFacts !== undefined && validatedCompactFacts === null) {
    throw new LibraryAdapterError("internal");
  }
  return {
    ...(typeof projectFileId === "string" ? { projectFileId } : {}),
    locationId,
    rootId,
    rootDisplayName,
    rootCanonicalPath,
    fileName,
    relativePath,
    byteSize,
    modifiedAt,
    presence,
    ...(validatedCompactFacts ? { compactFacts: validatedCompactFacts } : {}),
  };
}

export function parseLibraryPage(value: unknown): LibraryPage {
  if (!isRecord(value)) throw new LibraryAdapterError("internal");
  const rootId: unknown = value["rootId"];
  const snapshotId: unknown = value["snapshotId"];
  const records: unknown = value["records"];
  const nextCursor: unknown = value["nextCursor"];
  if (!isNonEmptyString(rootId) || !isNonEmptyString(snapshotId)) {
    throw new LibraryAdapterError("internal");
  }
  if (!Array.isArray(records)) throw new LibraryAdapterError("internal");
  // Per-root only: records are returned verbatim, never merged or sorted.
  const parsed = records.map(parseRecord);
  if (parsed.some((record) => record.rootId !== rootId)) {
    throw new LibraryAdapterError("internal");
  }
  let parsedCursor: string | null;
  if (nextCursor === null) {
    parsedCursor = null;
  } else if (isNonEmptyString(nextCursor)) {
    parsedCursor = nextCursor;
  } else {
    throw new LibraryAdapterError("internal");
  }
  return {
    rootId,
    snapshotId,
    records: parsed,
    nextCursor: parsedCursor,
  };
}

export function createScanNowArguments(rootId: string) {
  return Object.freeze({
    request: Object.freeze({
      schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
      rootId,
    }),
  });
}

export function createCancelScanArguments(jobId: string) {
  return Object.freeze({
    request: Object.freeze({
      schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
      jobId,
    }),
  });
}

export function createRetryScanArguments(jobId: string) {
  return Object.freeze({
    request: Object.freeze({
      schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
      jobId,
    }),
  });
}

export const LIST_SCAN_STATUSES_ARGUMENTS = Object.freeze({
  request: Object.freeze({ schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION }),
});

export function createGetLibraryPageArguments(
  rootId: string,
  limit: number,
  cursor: string | null,
  view?: LibraryView,
) {
  return Object.freeze({
    request: Object.freeze({
      schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
      rootId,
      limit: clampLibraryLimit(limit),
      ...(view && { view }),
      cursor,
      snapshotId: null,
    }),
  });
}

export const GET_SCAN_CONSOLE_STATE_ARGUMENTS = Object.freeze({
  request: Object.freeze({ schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION }),
});

/**
 * Native `LibraryScanAdapter` behind the scan-console IPC surface.
 *
 * Maps 1:1 to `docs/review/phase-2-ipc/README.md` §2-§4: queued work keeps
 * `jobId` with a null `runId`, `already_queued`/`already_running` coalesce,
 * terminal cancel `already_*` outcomes are no-ops carrying the recorded
 * `runId`, and `invalid_cursor`/`stale_cursor` surface for the renderer's
 * page-one restart (`cursor: null`, same `rootId`). The adapter clamps
 * `limit` to 1..200, validates decimal-string `byteSize` and RFC 3339-ns
 * `modifiedAt` without numeric conversion, and never merges or sorts
 * across roots.
 *
 * Transport is injected so unit tests can drive typed envelopes without a
 * Tauri runtime; production wires the real `invoke`/`listen` in
 * `apps/client/src/platform/tauri.ts`.
 */
export function createNativeLibraryScanAdapter(
  transport: NativeLibraryTransport,
): LibraryScanAdapter & FlStudioVersionAdapter {
  const execute = async <Result>(
    command: string,
    args: Record<string, unknown>,
    parseData: (data: unknown) => Result,
  ): Promise<Result> => {
    let envelope: unknown;
    try {
      envelope = await transport.invoke(command, args);
    } catch {
      // Never surface invoke diagnostics (paths, tokens); the UI treats a
      // transport failure as a recoverable unavailable state.
      throw new LibraryAdapterError("unavailable");
    }
    return unwrapLibraryEnvelope(envelope, parseData);
  };

  const executeInventory = async <Result>(
    command: string,
    request: Record<string, unknown>,
    parse: (value: unknown) => Result,
  ): Promise<Result> => {
    let envelope: unknown;
    try {
      envelope = await transport.invoke(command, {
        request: { schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION, ...request },
      });
    } catch {
      throw new LibraryAdapterError("unavailable");
    }
    return unwrapInventoryEnvelope(envelope, parse);
  };

  return {
    async getInstalledPlugins(query) {
      const args = inventoryQueryArguments(query);
      return executeInventory("get_plugin_inventory", args, (value) =>
        parseInventorySnapshot(value, query),
      );
    },
    async refreshInstalledPlugins() {
      return executeInventory(
        "refresh_plugin_inventory",
        {},
        parseInventoryRefreshStarted,
      );
    },
    async cancelInstalledPlugins(requestId) {
      if (!isInventoryId(requestId)) throw new LibraryAdapterError("internal");
      return executeInventory(
        "cancel_plugin_inventory_refresh",
        { requestId },
        (value) => parseInventoryCancellation(value, requestId),
      );
    },
    async clearInstalledPlugins() {
      return executeInventory(
        "clear_plugin_inventory",
        {},
        parseInventoryClear,
      );
    },
    async addPluginSearchFolder() {
      return executeInventory(
        "add_plugin_search_folder",
        {},
        parseInventoryFolderAdd,
      );
    },
    async removePluginSearchFolder(rootId) {
      if (!isInventoryId(rootId)) throw new LibraryAdapterError("internal");
      return executeInventory(
        "remove_plugin_search_folder",
        { rootId },
        (value) => parseInventoryFolderRemoval(value, rootId),
      );
    },
    async getFlStudioVersions() {
      return execute(
        GET_FL_STUDIO_VERSIONS_COMMAND,
        { request: { schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION } },
        parseFlStudioVersionList,
      );
    },
    async openInFlStudio(record) {
      return execute(
        OPEN_IN_FL_STUDIO_COMMAND,
        projectOpenArguments(record),
        (value) => parseProjectOpenActionResult(value, "flStudio"),
      );
    },
    async openInFlStudioVersion(record, versionId) {
      if (!validFlStudioVersionId(versionId))
        throw new LibraryAdapterError("internal");
      return execute(
        OPEN_IN_FL_STUDIO_COMMAND,
        projectOpenArguments(record, versionId),
        (value) => parseProjectOpenActionResult(value, "flStudio"),
      );
    },
    async openContainingFolder(record) {
      return execute(
        OPEN_CONTAINING_FOLDER_COMMAND,
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            rootId: record.rootId,
            locationId: record.locationId,
            expectedByteSize: record.byteSize,
            expectedModifiedAt: record.modifiedAt,
          },
        },
        (value) => parseProjectOpenActionResult(value, "containingFolder"),
      );
    },
    async requestProjectAnalysis(record, requestKey) {
      if (!validAnalysisRequestKey(requestKey))
        throw new LibraryAdapterError("internal");
      return execute(
        "request_project_analysis",
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            rootId: record.rootId,
            locationId: record.locationId,
            expectedByteSize: record.byteSize,
            expectedModifiedAt: record.modifiedAt,
            requestKey,
          },
        },
        (value) => parseProjectAnalysisRequestResult(value, record),
      );
    },
    async checkSavedSamples(request, samples) {
      return execute(
        "check_saved_samples",
        sampleCheckArguments(request),
        (value) => parseSampleCheckResult(value, request, samples),
      );
    },
    async cancelSampleCheck(request) {
      return execute(
        "cancel_sample_check",
        sampleCheckArguments(request),
        (value) => parseSampleCheckResult(value, request, [], true),
      );
    },
    async getPluginExplorer(rootId) {
      if (rootId.length === 0 || rootId.length > 128 || rootId.includes("\0"))
        throw new LibraryAdapterError("internal");
      return execute(
        "get_plugin_explorer",
        {
          request: { schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION, rootId },
        },
        (value) => parsePluginExplorer(value, rootId, parseRecord),
      );
    },
    async getProjectDetails(
      record: Pick<
        PublishedFileLocation,
        "rootId" | "locationId" | "byteSize" | "modifiedAt"
      >,
    ) {
      return execute(
        "get_project_details",
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            rootId: record.rootId,
            locationId: record.locationId,
            expectedByteSize: record.byteSize,
            expectedModifiedAt: record.modifiedAt,
          },
        },
        (value) => parseProjectDetails(value, record),
      );
    },
    async getConsoleState(): Promise<ScanConsoleState> {
      return execute(
        GET_SCAN_CONSOLE_STATE_COMMAND,
        GET_SCAN_CONSOLE_STATE_ARGUMENTS as unknown as Record<string, unknown>,
        parseScanConsoleState,
      );
    },

    async getLibraryPage(request: LibraryPageRequest): Promise<LibraryPage> {
      if (request.rootId === "") throw new LibraryAdapterError("not_found");
      if (!validNoteSearch(request.view?.filters?.noteSearch)) {
        throw new LibraryAdapterError("internal");
      }
      return execute(
        GET_LIBRARY_PAGE_COMMAND,
        createGetLibraryPageArguments(
          request.rootId,
          request.limit,
          request.cursor,
          request.view,
        ) as unknown as Record<string, unknown>,
        parseLibraryPage,
      );
    },

    async listScanStatuses(): Promise<readonly ScanStatus[]> {
      return execute(
        LIST_SCAN_STATUSES_COMMAND,
        LIST_SCAN_STATUSES_ARGUMENTS as unknown as Record<string, unknown>,
        parseScanStatusList,
      );
    },

    async scanNow(rootId: string) {
      if (rootId === "") throw new LibraryAdapterError("not_found");
      return execute(
        SCAN_NOW_COMMAND,
        createScanNowArguments(rootId) as unknown as Record<string, unknown>,
        parseScanStartResult,
      );
    },

    async cancelScan(jobId: string): Promise<CancelScanResult> {
      if (jobId === "") throw new LibraryAdapterError("not_found");
      return execute(
        CANCEL_SCAN_COMMAND,
        createCancelScanArguments(jobId) as unknown as Record<string, unknown>,
        parseCancelScanResult,
      );
    },

    async retryScan(jobId: string) {
      if (jobId === "") throw new LibraryAdapterError("not_found");
      return execute(
        RETRY_SCAN_COMMAND,
        createRetryScanArguments(jobId) as unknown as Record<string, unknown>,
        parseScanStartResult,
      );
    },

    subscribe(
      listener: () => void,
      onStateChange?: (state: ScanSubscriptionState) => void,
    ): () => void {
      let disposed = false;
      let unlisten: (() => void) | null = null;
      const reportState = (state: ScanSubscriptionState) => {
        if (!disposed) onStateChange?.(state);
      };
      try {
        const pending = transport.listen(SCAN_STATUS_CHANGED_EVENT, () => {
          if (!disposed) listener();
        });
        if (typeof pending === "function") {
          unlisten = pending;
          reportState("attached");
        } else {
          void pending.then(
            (resolved) => {
              if (disposed) {
                resolved();
              } else {
                unlisten = resolved;
                reportState("attached");
              }
            },
            () => reportState("unavailable"),
          );
        }
      } catch {
        reportState("unavailable");
        return () => {
          disposed = true;
        };
      }
      return () => {
        disposed = true;
        // When the async listen has not resolved yet, the pending
        // continuation above calls the resolver exactly once; no second
        // attach here, so dispose-before-resolve unlistens exactly once.
        if (unlisten !== null) unlisten();
      };
    },
  };
}
