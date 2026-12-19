export type PlatformRuntime = "desktop" | "web";

export const NATIVE_COMMAND_SCHEMA_VERSION = 1;
export const STARTUP_VIEWS = [
  "home",
  "library",
  "board",
  "preferences",
] as const;

export type StartupView = (typeof STARTUP_VIEWS)[number];

export type NativeErrorCode =
  | "invalid_request"
  | "cancelled"
  | "not_found"
  | "conflict"
  | "unavailable"
  | "internal";

export interface AppHealth {
  readonly status: "ok";
  readonly runtime: PlatformRuntime;
  readonly version: string;
  /** Null means an older host did not report playback availability. */
  readonly mediaPlaybackAvailable: boolean | null;
}

export interface StartupViewPreference {
  readonly startupView: StartupView;
}

/**
 * Result of a manual backup. Only the finished file name crosses IPC; the
 * native storage directory stays in Rust and is never shown to the user.
 */
export interface BackupNowResult {
  readonly backupFileName: string;
}

export type ScanRootAvailability = "available" | "unavailable" | "unknown";
export type ScanRootMode = "localNtfs" | "driveVirtual";

export interface ScanRoot {
  readonly id: string;
  readonly displayName: string;
  readonly canonicalPath: string;
  readonly mode: ScanRootMode;
  readonly enabled: boolean;
  readonly availability: ScanRootAvailability;
  readonly lastErrorCode: string | null;
  /**
   * A1 (issue #506): explicit media-read authority is separate from scan
   * configuration. Existing roots report `false` until the owner grants.
   */
  readonly mediaReadGranted: boolean;
  readonly mediaReadGrantedAtMs: number | null;
}

export interface MediaReadGrant {
  readonly scanRootId: string;
  readonly mediaReadGranted: boolean;
  readonly mediaReadGrantedAtMs: number | null;
}

export interface PlatformPort {
  getAppHealth(): Promise<AppHealth>;
  getStartupView(): Promise<StartupViewPreference>;
  setStartupView(startupView: StartupView): Promise<StartupViewPreference>;
  createBackupNow(): Promise<BackupNowResult>;
  pickScanRootDirectory(): Promise<string | null>;
  listScanRoots(): Promise<readonly ScanRoot[]>;
  addScanRoot(
    displayName: string,
    path: string,
    mode?: ScanRootMode,
  ): Promise<ScanRoot>;
  removeScanRoot(id: string): Promise<string>;
  updateScanRootDisplayName(id: string, displayName: string): Promise<ScanRoot>;
  setScanRootEnabled(id: string, enabled: boolean): Promise<ScanRoot>;
  grantScanRootMediaRead(id: string): Promise<MediaReadGrant>;
  revokeScanRootMediaRead(id: string): Promise<MediaReadGrant>;
}

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null;

const errorMessages: Readonly<Record<NativeErrorCode, string>> = {
  invalid_request: "The request was not valid.",
  cancelled: "The operation was cancelled.",
  not_found: "The requested item is no longer available.",
  conflict: "The request could not be completed because its state changed.",
  unavailable: "The requested service is temporarily unavailable.",
  internal: "Fruitboard could not complete the request.",
};

const retryableCodes = new Set<NativeErrorCode>(["conflict", "unavailable"]);
const nativeErrorCodes = new Set<NativeErrorCode>([
  "invalid_request",
  "cancelled",
  "not_found",
  "conflict",
  "unavailable",
  "internal",
]);
const startupViews = new Set<StartupView>(STARTUP_VIEWS);

const isNativeErrorCode = (value: unknown): value is NativeErrorCode =>
  typeof value === "string" && nativeErrorCodes.has(value as NativeErrorCode);

const isOpaqueId = (
  value: unknown,
  prefix: "correlation" | "job",
): value is string =>
  typeof value === "string" &&
  new RegExp(`^${prefix}_[0-9a-f]{32}$`).test(value);

export class PlatformError extends Error {
  readonly code: NativeErrorCode;
  readonly correlationId: string | null;
  readonly retryable: boolean;

  constructor(code: NativeErrorCode, correlationId: string | null = null) {
    super(errorMessages[code]);
    this.name = "PlatformError";
    this.code = code;
    this.correlationId = correlationId;
    this.retryable = retryableCodes.has(code);
  }
}

export function unwrapCommandEnvelope<T>(
  value: unknown,
  parseData: (data: unknown) => T,
): T {
  if (
    !isRecord(value) ||
    value["schemaVersion"] !== NATIVE_COMMAND_SCHEMA_VERSION ||
    !isOpaqueId(value["correlationId"], "correlation")
  ) {
    throw new PlatformError("internal");
  }

  const correlationId = value["correlationId"];

  if (value["status"] === "error") {
    const error = value["error"];
    if (!isRecord(error) || !isNativeErrorCode(error["code"])) {
      throw new PlatformError("internal", correlationId);
    }

    const code = error["code"];
    if (
      error["message"] !== errorMessages[code] ||
      error["retryable"] !== retryableCodes.has(code)
    ) {
      throw new PlatformError("internal", correlationId);
    }

    throw new PlatformError(code, correlationId);
  }

  if (value["status"] !== "ok" || !("data" in value)) {
    throw new PlatformError("internal", correlationId);
  }

  try {
    return parseData(value["data"]);
  } catch {
    throw new PlatformError("internal", correlationId);
  }
}

export function parseAppHealth(value: unknown): AppHealth {
  if (
    !isRecord(value) ||
    value["status"] !== "ok" ||
    (value["runtime"] !== "desktop" && value["runtime"] !== "web") ||
    typeof value["version"] !== "string" ||
    value["version"].length === 0 ||
    (value["mediaPlaybackAvailable"] !== undefined &&
      typeof value["mediaPlaybackAvailable"] !== "boolean")
  ) {
    throw new Error("The platform returned an invalid health response.");
  }

  return {
    status: value["status"],
    runtime: value["runtime"],
    version: value["version"],
    mediaPlaybackAvailable: value["mediaPlaybackAvailable"] ?? null,
  };
}

export function parseStartupViewPreference(
  value: unknown,
): StartupViewPreference {
  if (
    !isRecord(value) ||
    Object.keys(value).length !== 1 ||
    typeof value["startupView"] !== "string" ||
    !startupViews.has(value["startupView"] as StartupView)
  ) {
    throw new Error("The platform returned an invalid startup preference.");
  }

  return { startupView: value["startupView"] as StartupView };
}

const backupFileNamePattern =
  /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}\.backup\.db$/;

export function parseBackupNowResult(value: unknown): BackupNowResult {
  if (
    !isRecord(value) ||
    Object.keys(value).length !== 1 ||
    typeof value["backupFileName"] !== "string" ||
    !backupFileNamePattern.test(value["backupFileName"])
  ) {
    throw new Error("The platform returned an invalid backup result.");
  }

  return { backupFileName: value["backupFileName"] };
}

const scanRootAvailabilities = new Set<ScanRootAvailability>([
  "available",
  "unavailable",
  "unknown",
]);
const scanRootModes = new Set<ScanRootMode>(["localNtfs", "driveVirtual"]);

export function parseScanRoot(value: unknown): ScanRoot {
  if (
    !isRecord(value) ||
    typeof value["id"] !== "string" ||
    value["id"].length === 0 ||
    typeof value["displayName"] !== "string" ||
    value["displayName"].length === 0 ||
    typeof value["canonicalPath"] !== "string" ||
    value["canonicalPath"].length === 0 ||
    typeof value["mode"] !== "string" ||
    !scanRootModes.has(value["mode"] as ScanRootMode) ||
    typeof value["enabled"] !== "boolean" ||
    typeof value["availability"] !== "string" ||
    !scanRootAvailabilities.has(
      value["availability"] as ScanRootAvailability,
    ) ||
    (value["lastErrorCode"] !== null &&
      typeof value["lastErrorCode"] !== "string") ||
    typeof value["mediaReadGranted"] !== "boolean" ||
    (value["mediaReadGrantedAtMs"] !== null &&
      (typeof value["mediaReadGrantedAtMs"] !== "number" ||
        !Number.isSafeInteger(value["mediaReadGrantedAtMs"]) ||
        value["mediaReadGrantedAtMs"] <= 0)) ||
    (value["mediaReadGranted"] === false &&
      value["mediaReadGrantedAtMs"] !== null) ||
    (value["mediaReadGranted"] === true &&
      value["mediaReadGrantedAtMs"] === null)
  ) {
    throw new Error("The platform returned an invalid scan root.");
  }

  return {
    id: value["id"],
    displayName: value["displayName"],
    canonicalPath: value["canonicalPath"],
    mode: value["mode"] as ScanRootMode,
    enabled: value["enabled"],
    availability: value["availability"] as ScanRootAvailability,
    lastErrorCode: value["lastErrorCode"],
    mediaReadGranted: value["mediaReadGranted"],
    mediaReadGrantedAtMs: value["mediaReadGrantedAtMs"],
  };
}

const opaqueIdPattern = /^[A-Za-z0-9_-]{1,128}$/;

export function parseMediaReadGrant(
  scanRootId: string,
  value: unknown,
): MediaReadGrant {
  if (
    !isRecord(value) ||
    value["scanRootId"] !== scanRootId ||
    !opaqueIdPattern.test(scanRootId) ||
    typeof value["mediaReadGranted"] !== "boolean" ||
    (value["mediaReadGranted"] === false &&
      value["mediaReadGrantedAtMs"] !== null) ||
    (value["mediaReadGranted"] === true &&
      (typeof value["mediaReadGrantedAtMs"] !== "number" ||
        !Number.isSafeInteger(value["mediaReadGrantedAtMs"]) ||
        value["mediaReadGrantedAtMs"] <= 0))
  ) {
    throw new Error("The platform returned an invalid media-read grant.");
  }
  return {
    scanRootId,
    mediaReadGranted: value["mediaReadGranted"],
    mediaReadGrantedAtMs: value["mediaReadGrantedAtMs"] as number | null,
  };
}

export function parseScanRootList(value: unknown): readonly ScanRoot[] {
  if (!Array.isArray(value)) {
    throw new Error("The platform returned an invalid scan-root list.");
  }

  return value.map(parseScanRoot);
}
