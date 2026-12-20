import type { ScanRoot, ScanRootAvailability } from "../platform/contracts";
import type { ArchiveScope, BoardFilters } from "../board/contracts";

/**
 * Per-root Library/scan seam used by the fake-adapter review harness.
 *
 * This mirrors §5 of the authoritative `PHASE_2_INTEGRATION_CONTRACT.md`
 * (storage owner, Agent 1): one root per query, opaque snapshot-bound
 * cursors, decimal-string numerics, and job/run scan identity. The native
 * PlatformPort must not grow these methods in this slice; the UI-only
 * proposal in docs/review/phase-2-library/CONTRACT_PROPOSAL.md is
 * superseded for pagination scope and numeric encoding.
 */
export const LIBRARY_PAGE_LIMIT = 4;
export const MIN_LIBRARY_PAGE_LIMIT = 1;
export const MAX_LIBRARY_PAGE_LIMIT = 200;

export type LibraryFilePresence = "present" | "missing";

/**
 * Identifies the surface that owns the Library rendering. The review harness
 * opts in explicitly; the native product surface is the default.
 */
export type LibraryRenderContext = "native" | "review-harness";

/**
 * Canonical unsigned decimal encoding of a Rust integer (u64/u128 bound).
 * No leading zeroes except `"0"` itself; never a JSON number, so values
 * beyond JavaScript's exact-integer range round-trip exactly.
 */
export type DecimalString = string;

/** Maximum Rust `u64` value, exact decimal. */
export const U64_MAX_DECIMAL: DecimalString = "18446744073709551615";
/** Maximum SQLite-backed byte size (`i64::MAX`), exact decimal. */
export const MAX_SQLITE_BYTE_SIZE_DECIMAL: DecimalString =
  "9223372036854775807";

const U64_MAX = BigInt(U64_MAX_DECIMAL);
const MAX_SQLITE_BYTE_SIZE = BigInt(MAX_SQLITE_BYTE_SIZE_DECIMAL);

const DECIMAL_PATTERN = /^\d+$/;
const CANONICAL_DECIMAL_PATTERN = /^(0|[1-9][0-9]*)$/;

export type ByteSizeValidationReason =
  "format" | "u64_overflow" | "sqlite_bound";

export type ByteSizeValidation =
  | { readonly ok: true; readonly value: bigint }
  | { readonly ok: false; readonly reason: ByteSizeValidationReason };

/**
 * Validates a canonical decimal byte size: `/^\d+$/` shape, no leading
 * zeroes (except `"0"`), Rust `u64` range, and the `<= i64::MAX` SQLite
 * boundary. Never converts through `Number`, so `u64::MAX` is exact.
 */
export function validateByteSizeDecimal(value: unknown): ByteSizeValidation {
  if (typeof value !== "string") return { ok: false, reason: "format" };
  if (!DECIMAL_PATTERN.test(value)) return { ok: false, reason: "format" };
  if (!CANONICAL_DECIMAL_PATTERN.test(value)) {
    return { ok: false, reason: "format" };
  }
  const parsed = BigInt(value);
  if (parsed > U64_MAX) return { ok: false, reason: "u64_overflow" };
  if (parsed > MAX_SQLITE_BYTE_SIZE) {
    return { ok: false, reason: "sqlite_bound" };
  }
  return { ok: true, value: parsed };
}

export function byteSizeValidationMessage(
  reason: ByteSizeValidationReason,
): string {
  if (reason === "u64_overflow") {
    return `the stored byte size exceeds the maximum u64 value (${groupDecimalDigits(U64_MAX_DECIMAL)} bytes).`;
  }
  if (reason === "sqlite_bound") {
    return `the stored byte size exceeds the maximum supported SQLite value (${groupDecimalDigits(MAX_SQLITE_BYTE_SIZE_DECIMAL)} bytes).`;
  }
  return "the stored byte size is not a canonical unsigned decimal string.";
}

/**
 * Groups ASCII decimal digits with `,` separators without passing through
 * `Number`, so values up to `u64::MAX` format exactly.
 */
export function groupDecimalDigits(digits: string): string {
  const canonical = digits.replace(/^0+(?=\d)/, "");
  const body = canonical === "" ? "0" : canonical;
  let grouped = "";
  let count = 0;
  for (let index = body.length - 1; index >= 0; index -= 1) {
    const char = body[index];
    if (char === undefined || char < "0" || char > "9") {
      throw new LibraryAdapterError("internal");
    }
    if (count > 0 && count % 3 === 0) grouped = `,${grouped}`;
    grouped = `${char}${grouped}`;
    count += 1;
  }
  return grouped;
}

/**
 * Formats a canonical decimal byte size with `Intl`-style grouping and no
 * `Number()` precision loss. Accepts the full `u64` range (display only);
 * storage ingestion additionally enforces the SQLite bound.
 */
export function formatByteSizeDecimal(value: DecimalString): string {
  if (typeof value !== "string" || !CANONICAL_DECIMAL_PATTERN.test(value)) {
    throw new LibraryAdapterError("internal");
  }
  if (BigInt(value) > U64_MAX) throw new LibraryAdapterError("internal");
  return `${groupDecimalDigits(value)} bytes`;
}

/**
 * Extracts the retained nanosecond fraction (0-9 digits) from a UTC
 * RFC 3339 `modifiedAt` string without converting through `Date` or any
 * integer timestamp. Returns `null` when the value is malformed.
 */
export function extractModifiedAtFraction(value: string): string | null {
  const match =
    /^(\d{4})-(\d{2})-(\d{2})T(\d{2}):(\d{2}):(\d{2})(?:\.(\d{1,9}))?(Z|[+-](?:[01]\d|2[0-3]):[0-5]\d)$/.exec(
      value,
    );
  if (match === null) return null;
  const year = Number(match[1]);
  const month = Number(match[2]);
  const day = Number(match[3]);
  const hour = Number(match[4]);
  const minute = Number(match[5]);
  const second = Number(match[6]);
  const daysInMonth = [
    31,
    isLeapYear(year) ? 29 : 28,
    31,
    30,
    31,
    30,
    31,
    31,
    30,
    31,
    30,
    31,
  ][month - 1];
  if (
    daysInMonth === undefined ||
    day < 1 ||
    day > daysInMonth ||
    hour > 23 ||
    minute > 59 ||
    second > 59
  ) {
    return null;
  }
  return match[7] ?? "";
}

function isLeapYear(year: number): boolean {
  return year % 4 === 0 && (year % 100 !== 0 || year % 400 === 0);
}

export interface PublishedFileLocation {
  /**
   * Project file identity for the Project Detail route. Optional so older
   * payloads and review fixtures keep parsing; native Library pages send it.
   */
  readonly projectFileId?: string;
  readonly locationId: string;
  readonly rootId: string;
  readonly rootDisplayName: string;
  /** Management display only; never diagnostics or error text. */
  readonly rootCanonicalPath: string;
  readonly fileName: string;
  /** Display spelling only; never a key, ordering, or cursor input. */
  readonly relativePath: string;
  /** Canonical decimal string; exact up to `u64::MAX`. */
  readonly byteSize: DecimalString;
  /** UTC RFC 3339 with nanosecond precision retained. */
  readonly modifiedAt: string;
  readonly presence: LibraryFilePresence;
  /**
   * Bounded projection of already-saved compact facts from the file's
   * current metadata snapshot. Optional so older payloads keep parsing;
   * absence means unverified evidence, never zero.
   */
  readonly compactFacts?: SavedCompactFacts;
}

export type CompactFactStatus =
  "extracted" | "inferred" | "unavailable" | "unsupported";

export interface SavedCompactFacts {
  readonly baseTempoBpm?: number;
  readonly baseTempoStatus?: CompactFactStatus;
  readonly channelCount?: number;
  readonly patternCount?: number;
  readonly patternsStatus?: CompactFactStatus;
  readonly mixerInsertCount?: number;
  readonly mixerStatus?: CompactFactStatus;
  readonly snapshotOutcome?:
    "complete" | "partial" | "unsupported" | "failed" | "rejected";
  readonly provenanceState?: "unverified-partial" | "promoted-profile";
}

const COMPACT_FACT_STATUSES: readonly CompactFactStatus[] = [
  "extracted",
  "inferred",
  "unavailable",
  "unsupported",
];

/**
 * Validates an optional compact-facts projection. Returns the allowlisted
 * facts, or `null` when supplied data is malformed (callers reject the
 * payload). A value without its status, or an extracted/inferred status
 * without its value, is malformed; channel count carries no saved status.
 */
export function validateSavedCompactFacts(
  value: unknown,
): SavedCompactFacts | null {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    return null;
  }
  const record = value as Readonly<Record<string, unknown>>;
  const status = (key: string): CompactFactStatus | undefined | null => {
    const raw: unknown = record[key];
    if (raw === undefined) return undefined;
    return typeof raw === "string" &&
      (COMPACT_FACT_STATUSES as readonly string[]).includes(raw)
      ? (raw as CompactFactStatus)
      : null;
  };
  const tempo = record["baseTempoBpm"];
  const tempoStatus = status("baseTempoStatus");
  if (tempoStatus === null) return null;
  if (
    tempo !== undefined &&
    (typeof tempo !== "number" ||
      !Number.isFinite(tempo) ||
      tempo < 1 ||
      tempo > 999)
  ) {
    return null;
  }
  if (tempo !== undefined && tempoStatus === undefined) return null;
  if (
    (tempoStatus === "extracted" || tempoStatus === "inferred") &&
    tempo === undefined
  ) {
    return null;
  }
  if (
    (tempoStatus === "unavailable" || tempoStatus === "unsupported") &&
    tempo !== undefined
  ) {
    return null;
  }
  const channels = record["channelCount"];
  if (
    channels !== undefined &&
    (typeof channels !== "number" ||
      !Number.isInteger(channels) ||
      channels < 0 ||
      channels > 256)
  ) {
    return null;
  }
  const patterns = record["patternCount"];
  const patternsStatus = status("patternsStatus");
  if (patternsStatus === null) return null;
  if (
    patterns !== undefined &&
    (typeof patterns !== "number" ||
      !Number.isInteger(patterns) ||
      patterns < 0 ||
      patterns > 1024)
  ) {
    return null;
  }
  if (patterns !== undefined && patternsStatus === undefined) return null;
  if (
    (patternsStatus === "extracted" || patternsStatus === "inferred") &&
    patterns === undefined
  ) {
    return null;
  }
  if (
    (patternsStatus === "unavailable" || patternsStatus === "unsupported") &&
    patterns !== undefined
  ) {
    return null;
  }
  const mixer = record["mixerInsertCount"];
  const mixerStatus = status("mixerStatus");
  if (mixerStatus === null) return null;
  if (
    mixer !== undefined &&
    (typeof mixer !== "number" ||
      !Number.isInteger(mixer) ||
      mixer < 0 ||
      mixer > 1024)
  ) {
    return null;
  }
  if (mixer !== undefined && mixerStatus === undefined) return null;
  if (
    (mixerStatus === "extracted" || mixerStatus === "inferred") &&
    mixer === undefined
  ) {
    return null;
  }
  if (
    (mixerStatus === "unavailable" || mixerStatus === "unsupported") &&
    mixer !== undefined
  ) {
    return null;
  }
  const outcome = record["snapshotOutcome"];
  if (
    outcome !== undefined &&
    outcome !== "complete" &&
    outcome !== "partial" &&
    outcome !== "unsupported" &&
    outcome !== "failed" &&
    outcome !== "rejected"
  ) {
    return null;
  }
  const provenance = record["provenanceState"];
  if (
    provenance !== undefined &&
    provenance !== "unverified-partial" &&
    provenance !== "promoted-profile"
  ) {
    return null;
  }
  return {
    ...(typeof tempo === "number" ? { baseTempoBpm: tempo } : {}),
    ...(tempoStatus !== undefined ? { baseTempoStatus: tempoStatus } : {}),
    ...(typeof channels === "number" ? { channelCount: channels } : {}),
    ...(provenance === "promoted-profile"
      ? {}
      : {
          ...(typeof patterns === "number" ? { patternCount: patterns } : {}),
          ...(patternsStatus !== undefined ? { patternsStatus } : {}),
          ...(typeof mixer === "number" ? { mixerInsertCount: mixer } : {}),
          ...(mixerStatus !== undefined ? { mixerStatus } : {}),
        }),
    ...(typeof outcome === "string"
      ? {
          snapshotOutcome: outcome as NonNullable<
            SavedCompactFacts["snapshotOutcome"]
          >,
        }
      : {}),
    ...(provenance !== undefined ? { provenanceState: provenance } : {}),
  };
}

export type LibrarySort =
  | "path"
  | "name"
  | "newest"
  | "oldest"
  | "largest"
  | "createdNewest"
  | "createdOldest";
export interface LibraryView {
  readonly archiveScope?: ArchiveScope | undefined;
  readonly search: string;
  readonly presence: LibraryFilePresence | null;
  readonly sort: LibrarySort;
  readonly filters?: BoardFilters | null;
  readonly createdFrom?: string | null;
  readonly createdTo?: string | null;
}
export const DEFAULT_LIBRARY_VIEW: LibraryView = {
  search: "",
  presence: null,
  sort: "path",
};

export interface LibraryPageRequest {
  readonly view?: LibraryView;
  /** The single root this page reads; pages never mix roots. */
  readonly rootId: string;
  /** Requested page size; the native boundary clamps to 1..200. */
  readonly limit: number;
  /**
   * Opaque cursor binding root + committed snapshot + locator + location.
   * Null starts the current committed root snapshot.
   */
  readonly cursor: string | null;
}

export interface LibraryPage {
  /** The single root this page was read from. */
  readonly rootId: string;
  /** Opaque identity of the committed root snapshot used for this page. */
  readonly snapshotId: string;
  readonly records: readonly PublishedFileLocation[];
  readonly nextCursor: string | null;
}

export type ScanExecutionState =
  | "idle"
  | "queued"
  | "running"
  | "completed"
  | "cancelled"
  | "failed"
  | "interrupted";

export type ScanErrorCode =
  | "access_denied"
  | "unavailable"
  | "unsupported"
  | "resource_limit"
  | "conflict"
  | "not_found"
  | "cancelled"
  | "internal";

export type LibraryErrorCode =
  ScanErrorCode | "invalid_cursor" | "stale_cursor";

export interface ScanProgressCounters {
  readonly filesObserved: number;
  readonly directoriesVisited: number;
  readonly totalFiles: number | null;
}

export interface FinishedScanAttempt {
  readonly jobId: string;
  readonly runId: string;
  readonly state: Exclude<ScanExecutionState, "idle" | "queued" | "running">;
  readonly finishedAt: string;
  readonly errorCode: ScanErrorCode | null;
}

export interface ScanStatus {
  readonly root: ScanRoot;
  readonly state: ScanExecutionState;
  /** A queued job exists before a worker leases a run. */
  readonly jobId: string | null;
  /**
   * A run is allocated when queued work is leased. Terminal history may no
   * longer retain its run after bounded cleanup, and a queued cancellation
   * can finish before any run exists.
   */
  readonly runId: string | null;
  /** Durably set once a leased cancellation is requested. */
  readonly cancellationRequested: boolean;
  /** True only for an enabled failed job below its durable retry budget. */
  readonly retryAvailable: boolean;
  readonly counters: ScanProgressCounters;
  readonly lastSuccessfulScanAt: string | null;
  readonly lastOutcomeAt: string | null;
  readonly errorCode: ScanErrorCode | null;
  /** Optional on older hosts; describes history, never the current job. */
  readonly lastFinishedAttempt?: FinishedScanAttempt | null;
}

export type ScanStartOutcome = "queued" | "already_queued" | "already_running";

export interface ScanStartResult {
  readonly rootId: string;
  readonly jobId: string;
  /** Null while queued; set only after a worker leases the attempt. */
  readonly runId: string | null;
  readonly outcome: ScanStartOutcome;
}

export type CancelScanOutcome =
  | "cancelled"
  | "cancellation_requested"
  | "already_cancelled"
  | "already_completed"
  | "already_failed"
  | "not_found";

export interface CancelScanResult {
  readonly rootId: string;
  readonly jobId: string;
  readonly runId: string | null;
  readonly outcome: CancelScanOutcome;
}

export interface ScanConsoleState {
  /** Whether this binary was built with the scan-console feature. */
  readonly enabled: boolean;
  /** Whether its scanner worker is still available in this process. */
  readonly runtimeAvailable: boolean;
}

export type ProjectOpenAction = "flStudio" | "containingFolder";

export interface ProjectOpenActionResult {
  readonly action: ProjectOpenAction;
}

/** Identity plus displayed fingerprint only; never a filesystem path. */
export type ProjectOpenRecord = Pick<
  PublishedFileLocation,
  "rootId" | "locationId" | "byteSize" | "modifiedAt"
>;

export interface LibraryScanAdapter {
  /** Inventory reads never start discovery; the native picker owns paths. */
  getInstalledPlugins?(
    query: import("./installedPlugins").InventoryQuery,
  ): Promise<import("./installedPlugins").InventorySnapshot>;
  refreshInstalledPlugins?(): Promise<
    import("./installedPlugins").InventoryRefreshStarted
  >;
  cancelInstalledPlugins?(
    requestId: string,
  ): Promise<import("./installedPlugins").InventoryCancelResult>;
  clearInstalledPlugins?(): Promise<
    import("./installedPlugins").InventoryClearResult
  >;
  addPluginSearchFolder?(): Promise<
    import("./installedPlugins").InventoryFolderAddResult
  >;
  removePluginSearchFolder?(
    rootId: string,
  ): Promise<import("./installedPlugins").InventoryFolderRemoveResult>;
  /** Explicit metadata check; the local projection is decoder context only. */
  checkSavedSamples?(
    request: import("./samplePresence").SampleCheckRequest,
    samples: readonly import("./sampleReferences").ProjectSampleReference[],
  ): Promise<import("./samplePresence").SampleCheckResult>;
  cancelSampleCheck?(
    request: import("./samplePresence").SampleCheckRequest,
  ): Promise<import("./samplePresence").SampleCheckResult>;
  /** Read-only saved-reference aggregate. Never opens sources or plugins. */
  getPluginExplorer?(
    rootId: string,
  ): Promise<import("./pluginExplorer").PluginExplorerResult>;
  /** Explicit native request; IDs, displayed fingerprint and opaque key only. */
  requestProjectAnalysis?(
    record: Pick<
      PublishedFileLocation,
      "rootId" | "locationId" | "byteSize" | "modifiedAt"
    >,
    requestKey: string,
  ): Promise<import("./projectAnalysisRequest").ProjectAnalysisRequestResult>;
  /** Explicit OS open action. Native code resolves and validates the path. */
  openInFlStudio?(record: ProjectOpenRecord): Promise<ProjectOpenActionResult>;
  openContainingFolder?(
    record: ProjectOpenRecord,
  ): Promise<ProjectOpenActionResult>;
  /** Optional for older/review adapters. Never parses or opens a source. */
  getProjectDetails?(
    record: Pick<
      PublishedFileLocation,
      "rootId" | "locationId" | "byteSize" | "modifiedAt"
    >,
  ): Promise<import("./projectDetails").ProjectDetails>;
  getConsoleState(): Promise<ScanConsoleState>;
  getLibraryPage(request: LibraryPageRequest): Promise<LibraryPage>;
  listScanStatuses(): Promise<readonly ScanStatus[]>;
  scanNow(rootId: string): Promise<ScanStartResult>;
  cancelScan(jobId: string): Promise<CancelScanResult>;
  retryScan(jobId: string): Promise<ScanStartResult>;
  subscribe(
    listener: () => void,
    onStateChange?: (state: ScanSubscriptionState) => void,
  ): () => void;
}

export type ScanSubscriptionState = "attached" | "unavailable";

export class LibraryAdapterError extends Error {
  readonly code: LibraryErrorCode;

  constructor(code: LibraryErrorCode) {
    super(code);
    this.name = "LibraryAdapterError";
    this.code = code;
  }
}

export function isScanAvailabilityUnavailable(
  availability: ScanRootAvailability,
): boolean {
  return availability === "unavailable";
}

export function isScanAvailabilityUnknown(
  availability: ScanRootAvailability,
): boolean {
  return availability === "unknown";
}
