import { LibraryAdapterError } from "./contracts";

// Native inventory identifiers are opaque and must never be paths.
export function isInventoryId(value: unknown): value is string {
  return typeof value === "string" && /^[A-Za-z0-9_-]{1,128}$/.test(value);
}

export function isInventoryCursor(value: unknown): value is string {
  if (typeof value !== "string" || value.length > 256) return false;
  const generation = "(?:0|[1-9][0-9]{0,18})";
  const tag = "[0-9a-f]{16}";
  const artifact = new RegExp(
    `^pi1\\|${generation}\\|${tag}\\|(present|missing)\\|(vst2|vst3|clap)\\|[A-Za-z0-9_-]{1,128}$`,
  );
  const classes = new RegExp(
    `^pic1\\|${generation}\\|${tag}\\|vst3:[0-9A-F]{32}$`,
  );
  if (!artifact.test(value) && !classes.test(value)) return false;
  return BigInt(value.split("|")[1] ?? "0") <= 9223372036854775807n;
}

const invalid = (): never => {
  throw new LibraryAdapterError("internal");
};

function objectWithKeys(
  value: unknown,
  keys: readonly string[],
): Record<string, unknown> {
  if (typeof value !== "object" || value === null || Array.isArray(value))
    return invalid();
  const record = value as Record<string, unknown>;
  if (
    Object.keys(record).length !== keys.length ||
    keys.some((key) => !Object.hasOwn(record, key))
  )
    return invalid();
  return record;
}

function nonnegativeInteger(value: unknown): number {
  if (typeof value !== "number" || !Number.isSafeInteger(value) || value < 0)
    return invalid();
  return value;
}

export type InventoryFormat = "vst2" | "vst3" | "clap";
export type InventoryPresence = "present" | "missing";
export interface InventoryArtifact {
  readonly id: string;
  readonly format: InventoryFormat;
  readonly artifactKind: "file" | "bundle";
  readonly displayLabel: string;
  readonly verification: "metadata_backed" | "filename_only";
  readonly metadataStatus:
    | "not_applicable"
    | "valid"
    | "absent"
    | "malformed"
    | "oversized"
    | "changed"
    | "unreadable";
  readonly presence: InventoryPresence;
  readonly vendor: string | null;
  readonly version: string | null;
  readonly kind: "instrument" | "effect" | "unknown";
  readonly classCount: number;
  readonly sharedVst3Class: boolean;
}

export interface InventoryQuery {
  readonly format?: InventoryFormat;
  readonly presence?: InventoryPresence;
  readonly cursor?: string;
  readonly artifactId?: string;
}
export type InventorySourceKind =
  | "vst3-standard"
  | "vst2-standard"
  | "vst2-registry"
  | "clap-standard"
  | "clap-path-env"
  | "fl-studio-registry"
  | "user-folder";
export interface InventoryRoot {
  readonly id: string;
  readonly sourceKind: InventorySourceKind;
  readonly displayLabel: string;
  readonly active: boolean;
  readonly lastOutcome: "scanned" | "missing" | "deduplicated" | null;
}
export interface InventoryClass {
  readonly id: string;
  readonly artifactId: string;
  readonly format: InventoryFormat;
  readonly displayName: string | null;
  readonly vendor: string | null;
  readonly version: string | null;
  readonly category: string;
  readonly subCategories: readonly string[];
  readonly kind: "instrument" | "effect" | "unknown";
  readonly metadataSource: "resources" | "legacy";
  readonly inventoryVersion: 1;
  readonly normalizationVersion: 1;
  readonly sharedVst3Class: boolean;
}
export interface InventoryPage<T> {
  readonly items: readonly T[];
  readonly nextCursor: string | null;
  readonly hasMore: boolean;
}
export interface InventoryCounts {
  readonly rootsSeen: number;
  readonly rootsScanned: number;
  readonly rootsMissing: number;
  readonly rootsDeduplicated: number;
  readonly visitedEntries: number;
  readonly candidateArtifacts: number;
  readonly declaredClasses: number;
  readonly totalPathUtf16: number;
  readonly elapsedMs: number;
}
export interface InventoryRefreshSummary {
  readonly id: string;
  readonly generation: number;
  readonly outcome: "complete" | "partial" | "limited" | "cancelled" | "failed";
  readonly reasonCode:
    | "access_denied"
    | "offline_or_recall"
    | "reparse_point"
    | "cycle_detected"
    | "unreadable"
    | "replaced"
    | "missing_root"
    | "invalid_root_path"
    | "invalid_entry_name"
    | "root_limit"
    | "depth_limit"
    | "entry_limit"
    | "artifact_limit"
    | "path_limit"
    | "time_limit"
    | "cancelled"
    | "invalid_budget"
    | null;
  readonly startedAtMs: number;
  readonly completedAtMs: number;
  readonly counts: InventoryCounts;
  readonly budgetExceeded: boolean;
  readonly inventoryVersion: 1;
  readonly normalizationVersion: 1;
}
export interface InventorySnapshot {
  readonly generation: number;
  readonly activeRefresh: {
    readonly requestId: string;
    readonly generation: number;
    readonly startedAtMs: number;
    readonly cancellationRequested: boolean;
  } | null;
  readonly latestRefresh: InventoryRefreshSummary | null;
  readonly sourceKinds: readonly InventorySourceKind[];
  readonly roots: readonly InventoryRoot[];
  readonly artifacts: InventoryPage<InventoryArtifact> | null;
  readonly classes: InventoryPage<InventoryClass> | null;
}
export type InventoryFolderAddResult =
  | { readonly status: "cancelled"; readonly root: null }
  | { readonly status: "added"; readonly root: InventoryRoot };
export interface InventoryCancelResult {
  readonly requestId: string;
  readonly status: "cancelling";
}
export interface InventoryClearResult {
  readonly cleared: boolean;
  readonly generation: number;
}
export interface InventoryFolderRemoveResult {
  readonly rootId: string;
  readonly removed: boolean;
}

export const INVENTORY_SOURCE_KINDS = [
  "vst3-standard",
  "vst2-standard",
  "vst2-registry",
  "clap-standard",
  "clap-path-env",
  "fl-studio-registry",
  "user-folder",
] as const;

export function inventoryQueryArguments(
  query: InventoryQuery,
): Record<string, unknown> {
  if (
    typeof query !== "object" ||
    query === null ||
    Array.isArray(query) ||
    Object.keys(query).some(
      (key) => !["format", "presence", "cursor", "artifactId"].includes(key),
    )
  )
    return invalid();
  const { format, presence, cursor, artifactId } = query;
  if (
    (format !== undefined && !["vst2", "vst3", "clap"].includes(format)) ||
    (presence !== undefined && !["present", "missing"].includes(presence)) ||
    (artifactId !== undefined &&
      (!isInventoryId(artifactId) ||
        format !== undefined ||
        presence !== undefined)) ||
    (cursor !== undefined &&
      (!isInventoryCursor(cursor) ||
        !cursor.startsWith(artifactId === undefined ? "pi1|" : "pic1|")))
  )
    return invalid();
  return {
    pageSize: 100,
    ...(format === undefined ? {} : { format }),
    ...(presence === undefined ? {} : { presence }),
    ...(cursor === undefined ? {} : { cursor }),
    ...(artifactId === undefined ? {} : { artifactId }),
  };
}

function member<T extends string>(value: unknown, options: readonly T[]): T {
  if (typeof value !== "string" || !options.includes(value as T))
    return invalid();
  return value as T;
}

function display(value: unknown, nullable: false): string;
function display(value: unknown, nullable: true): string | null;
function display(value: unknown, nullable: boolean): string | null {
  if (nullable && value === null) return null;
  if (
    typeof value !== "string" ||
    (!nullable && value.length === 0) ||
    value.includes("\0") ||
    value.length > 128 ||
    new TextEncoder().encode(value).length > 256
  )
    return invalid();
  return value;
}

export function parseInventoryArtifact(value: unknown): InventoryArtifact {
  const r = objectWithKeys(value, [
    "id",
    "format",
    "artifactKind",
    "displayLabel",
    "verification",
    "metadataStatus",
    "presence",
    "vendor",
    "version",
    "kind",
    "classCount",
    "sharedVst3Class",
  ]);
  if (!isInventoryId(r["id"]) || typeof r["sharedVst3Class"] !== "boolean")
    return invalid();
  const format = member(r["format"], ["vst2", "vst3", "clap"] as const);
  const verification = member(r["verification"], [
    "metadata_backed",
    "filename_only",
  ] as const);
  const metadataStatus = member(r["metadataStatus"], [
    "not_applicable",
    "valid",
    "absent",
    "malformed",
    "oversized",
    "changed",
    "unreadable",
  ] as const);
  const presence = member(r["presence"], ["present", "missing"] as const);
  const vendor = display(r["vendor"], true);
  const version = display(r["version"], true);
  const kind = member(r["kind"], ["instrument", "effect", "unknown"] as const);
  const classCount = nonnegativeInteger(r["classCount"]);
  if (
    classCount > 256 ||
    (verification === "filename_only" &&
      (vendor !== null ||
        version !== null ||
        kind !== "unknown" ||
        classCount !== 0)) ||
    (r["sharedVst3Class"] &&
      (format !== "vst3" || presence !== "present" || classCount === 0))
  )
    return invalid();
  if (
    format === "vst3"
      ? (metadataStatus === "valid") !== (verification === "metadata_backed") ||
        metadataStatus === "not_applicable"
      : verification !== "filename_only" || metadataStatus !== "not_applicable"
  )
    return invalid();
  return {
    id: r["id"],
    format,
    artifactKind: member(r["artifactKind"], ["file", "bundle"] as const),
    displayLabel: display(r["displayLabel"], false),
    verification,
    metadataStatus,
    presence,
    vendor,
    version,
    kind,
    classCount,
    sharedVst3Class: r["sharedVst3Class"],
  };
}

function boolean(value: unknown): boolean {
  return typeof value === "boolean" ? value : invalid();
}
function id(value: unknown): string {
  return isInventoryId(value) ? value : invalid();
}
function version(value: unknown): 1 {
  return value === 1 ? 1 : invalid();
}
function parseRoot(value: unknown): InventoryRoot {
  const r = objectWithKeys(value, [
    "id",
    "sourceKind",
    "displayLabel",
    "active",
    "lastOutcome",
  ]);
  return {
    id: id(r["id"]),
    sourceKind: member(r["sourceKind"], INVENTORY_SOURCE_KINDS),
    displayLabel: display(r["displayLabel"], false),
    active: boolean(r["active"]),
    lastOutcome:
      r["lastOutcome"] === null
        ? null
        : member(r["lastOutcome"], [
            "scanned",
            "missing",
            "deduplicated",
          ] as const),
  };
}
function parseClass(value: unknown, artifactId: string): InventoryClass {
  const r = objectWithKeys(value, [
    "id",
    "artifactId",
    "format",
    "displayName",
    "vendor",
    "version",
    "category",
    "subCategories",
    "kind",
    "metadataSource",
    "inventoryVersion",
    "normalizationVersion",
    "sharedVst3Class",
  ]);
  if (
    r["artifactId"] !== artifactId ||
    r["format"] !== "vst3" ||
    !Array.isArray(r["subCategories"]) ||
    r["subCategories"].length > 64
  )
    return invalid();
  return {
    id: id(r["id"]),
    artifactId,
    format: "vst3",
    displayName: display(r["displayName"], true),
    vendor: display(r["vendor"], true),
    version: display(r["version"], true),
    category: display(r["category"], false),
    subCategories: r["subCategories"].map(
      (v: unknown) => display(v, true) ?? invalid(),
    ),
    kind: member(r["kind"], ["instrument", "effect", "unknown"] as const),
    metadataSource: member(r["metadataSource"], [
      "resources",
      "legacy",
    ] as const),
    inventoryVersion: version(r["inventoryVersion"]),
    normalizationVersion: version(r["normalizationVersion"]),
    sharedVst3Class: boolean(r["sharedVst3Class"]),
  };
}
function parsePage<T>(
  value: unknown,
  parse: (item: unknown) => T,
  cursorPrefix: string,
): InventoryPage<T> {
  const r = objectWithKeys(value, ["items", "nextCursor", "hasMore"]);
  if (
    !Array.isArray(r["items"]) ||
    r["items"].length > 100 ||
    typeof r["hasMore"] !== "boolean" ||
    (r["nextCursor"] !== null &&
      (!isInventoryCursor(r["nextCursor"]) ||
        !r["nextCursor"].startsWith(cursorPrefix))) ||
    r["hasMore"] !== (r["nextCursor"] !== null) ||
    (r["hasMore"] && r["items"].length === 0)
  )
    return invalid();
  const items = r["items"].map(parse);
  if (
    new Set(items.map((item) => (item as { id: string }).id)).size !==
    items.length
  )
    return invalid();
  return {
    items,
    hasMore: r["hasMore"],
    nextCursor: r["nextCursor"] as string | null,
  };
}
const REASONS = [
  "access_denied",
  "offline_or_recall",
  "reparse_point",
  "cycle_detected",
  "unreadable",
  "replaced",
  "missing_root",
  "invalid_root_path",
  "invalid_entry_name",
  "root_limit",
  "depth_limit",
  "entry_limit",
  "artifact_limit",
  "path_limit",
  "time_limit",
  "cancelled",
  "invalid_budget",
] as const;
function parseCounts(value: unknown): InventoryCounts {
  const r = objectWithKeys(value, [
    "rootsSeen",
    "rootsScanned",
    "rootsMissing",
    "rootsDeduplicated",
    "visitedEntries",
    "candidateArtifacts",
    "declaredClasses",
    "totalPathUtf16",
    "elapsedMs",
  ]);
  const result = {
    rootsSeen: nonnegativeInteger(r["rootsSeen"]),
    rootsScanned: nonnegativeInteger(r["rootsScanned"]),
    rootsMissing: nonnegativeInteger(r["rootsMissing"]),
    rootsDeduplicated: nonnegativeInteger(r["rootsDeduplicated"]),
    visitedEntries: nonnegativeInteger(r["visitedEntries"]),
    candidateArtifacts: nonnegativeInteger(r["candidateArtifacts"]),
    declaredClasses: nonnegativeInteger(r["declaredClasses"]),
    totalPathUtf16: nonnegativeInteger(r["totalPathUtf16"]),
    elapsedMs: nonnegativeInteger(r["elapsedMs"]),
  };
  if (
    result.rootsSeen > 128 ||
    result.visitedEntries > 100001 ||
    result.candidateArtifacts > 10000 ||
    result.declaredClasses > result.candidateArtifacts * 256 ||
    result.totalPathUtf16 > 4 * 1024 * 1024 ||
    result.rootsScanned + result.rootsMissing + result.rootsDeduplicated >
      result.rootsSeen
  )
    return invalid();
  return result;
}
function parseSummary(value: unknown): InventoryRefreshSummary {
  const r = objectWithKeys(value, [
    "id",
    "generation",
    "outcome",
    "reasonCode",
    "startedAtMs",
    "completedAtMs",
    "counts",
    "budgetExceeded",
    "inventoryVersion",
    "normalizationVersion",
  ]);
  const outcome = member(r["outcome"], [
    "complete",
    "partial",
    "limited",
    "cancelled",
    "failed",
  ] as const);
  const reasonCode =
    r["reasonCode"] === null ? null : member(r["reasonCode"], REASONS);
  const startedAtMs = nonnegativeInteger(r["startedAtMs"]),
    completedAtMs = nonnegativeInteger(r["completedAtMs"]);
  if (
    (outcome === "complete") !== (reasonCode === null) ||
    completedAtMs < startedAtMs
  )
    return invalid();
  return {
    id: id(r["id"]),
    generation: nonnegativeInteger(r["generation"]),
    outcome,
    reasonCode,
    startedAtMs,
    completedAtMs,
    counts: parseCounts(r["counts"]),
    budgetExceeded: boolean(r["budgetExceeded"]),
    inventoryVersion: version(r["inventoryVersion"]),
    normalizationVersion: version(r["normalizationVersion"]),
  };
}
export function parseInventorySnapshot(
  value: unknown,
  query: InventoryQuery,
): InventorySnapshot {
  let serialized: string;
  try {
    serialized = JSON.stringify(value);
  } catch {
    return invalid();
  }
  if (
    typeof serialized !== "string" ||
    new TextEncoder().encode(serialized).length > 1024 * 1024
  )
    return invalid();
  const r = objectWithKeys(value, [
    "generation",
    "activeRefresh",
    "latestRefresh",
    "sourceKinds",
    "roots",
    "artifacts",
    "classes",
  ]);
  if (
    !Array.isArray(r["sourceKinds"]) ||
    r["sourceKinds"].length !== INVENTORY_SOURCE_KINDS.length ||
    !INVENTORY_SOURCE_KINDS.every(
      (kind, index) =>
        r["sourceKinds"] instanceof Array && r["sourceKinds"][index] === kind,
    ) ||
    !Array.isArray(r["roots"]) ||
    r["roots"].length > 64
  )
    return invalid();
  const roots = r["roots"].map(parseRoot);
  if (new Set(roots.map((root) => root.id)).size !== roots.length)
    return invalid();
  let activeRefresh: InventorySnapshot["activeRefresh"] = null;
  if (r["activeRefresh"] !== null) {
    const a = objectWithKeys(r["activeRefresh"], [
      "requestId",
      "generation",
      "startedAtMs",
      "cancellationRequested",
    ]);
    activeRefresh = {
      requestId: id(a["requestId"]),
      generation: nonnegativeInteger(a["generation"]),
      startedAtMs: nonnegativeInteger(a["startedAtMs"]),
      cancellationRequested: boolean(a["cancellationRequested"]),
    };
  }
  const artifactId = query.artifactId;
  if (
    (artifactId === undefined &&
      (r["artifacts"] === null || r["classes"] !== null)) ||
    (artifactId !== undefined &&
      (r["artifacts"] !== null || r["classes"] === null))
  )
    return invalid();
  const artifacts =
    artifactId === undefined
      ? parsePage(r["artifacts"], parseInventoryArtifact, "pi1|")
      : null;
  if (
    artifacts?.items.some(
      (item) =>
        (query.format !== undefined && item.format !== query.format) ||
        (query.presence !== undefined && item.presence !== query.presence),
    )
  )
    return invalid();
  const classes =
    artifactId === undefined
      ? null
      : parsePage(
          r["classes"],
          (item) => parseClass(item, artifactId),
          "pic1|",
        );
  const generation = nonnegativeInteger(r["generation"]);
  const cursor = artifacts?.nextCursor ?? classes?.nextCursor;
  if (
    cursor !== null &&
    cursor !== undefined &&
    cursor.split("|")[1] !== String(generation)
  )
    return invalid();
  if (artifacts?.nextCursor) {
    const last = artifacts.items.at(-1);
    const parts = artifacts.nextCursor.split("|");
    if (
      last === undefined ||
      parts[3] !== last.presence ||
      parts[4] !== last.format ||
      parts[5] !== last.id
    )
      return invalid();
  }
  return {
    generation,
    activeRefresh,
    latestRefresh:
      r["latestRefresh"] === null ? null : parseSummary(r["latestRefresh"]),
    sourceKinds: [...INVENTORY_SOURCE_KINDS],
    roots,
    artifacts,
    classes,
  };
}
export function parseInventoryFolderAdd(
  value: unknown,
): InventoryFolderAddResult {
  const r = objectWithKeys(value, ["status", "root"]);
  if (r["status"] === "cancelled" && r["root"] === null)
    return { status: "cancelled", root: null };
  if (r["status"] === "added") {
    const root = parseRoot(r["root"]);
    if (root.sourceKind === "user-folder" && root.active)
      return { status: "added", root };
  }
  return invalid();
}

export interface InventoryRefreshStarted {
  readonly requestId: string;
  readonly generation: number;
  readonly status: "started";
  readonly startedAtMs: number;
}

export function parseInventoryRefreshStarted(
  value: unknown,
): InventoryRefreshStarted {
  const record = objectWithKeys(value, [
    "requestId",
    "generation",
    "status",
    "startedAtMs",
  ]);
  if (!isInventoryId(record["requestId"]) || record["status"] !== "started")
    return invalid();
  return {
    requestId: record["requestId"],
    generation: nonnegativeInteger(record["generation"]),
    status: "started",
    startedAtMs: nonnegativeInteger(record["startedAtMs"]),
  };
}

export function parseInventoryCancellation(
  value: unknown,
  requestId: string,
): { readonly requestId: string; readonly status: "cancelling" } {
  const record = objectWithKeys(value, ["requestId", "status"]);
  if (
    !isInventoryId(requestId) ||
    record["requestId"] !== requestId ||
    record["status"] !== "cancelling"
  )
    return invalid();
  return { requestId, status: "cancelling" };
}

export function parseInventoryClear(value: unknown): {
  readonly cleared: boolean;
  readonly generation: number;
} {
  const record = objectWithKeys(value, ["cleared", "generation"]);
  if (record["cleared"] !== true) return invalid();
  return {
    cleared: record["cleared"],
    generation: nonnegativeInteger(record["generation"]),
  };
}

export function parseInventoryFolderRemoval(
  value: unknown,
  rootId: string,
): { readonly rootId: string; readonly removed: boolean } {
  const record = objectWithKeys(value, ["rootId", "removed"]);
  if (
    !isInventoryId(rootId) ||
    record["rootId"] !== rootId ||
    record["removed"] !== true
  )
    return invalid();
  return { rootId, removed: record["removed"] };
}
