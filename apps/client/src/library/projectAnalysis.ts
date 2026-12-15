import { LibraryAdapterError } from "./contracts";

const STATES = [
  "not_reported",
  "not_current",
  "queued",
  "running",
  "complete",
  "unsupported",
  "failed",
  "cancelled",
  "stale",
] as const;
const REASONS = [
  "interrupted",
  "source_unavailable",
  "source_changed",
  "parser_unavailable",
  "invalid_result",
  "cancelled",
  "unsupported_version",
  "resource_limit",
  "invalid_file",
  "unclassified",
] as const;
export interface ProjectAnalysis {
  readonly state: (typeof STATES)[number];
  readonly attempts: number | null;
  readonly reason: (typeof REASONS)[number] | null;
  /** Present only for a matching unsupported-version result; older hosts omit it. */
  readonly savedVersion?: string;
}
export const NO_REPORTED_ANALYSIS: ProjectAnalysis = {
  state: "not_reported",
  attempts: null,
  reason: null,
};

/** Only fixed categories cross the display boundary; never raw parser text. */
export function parseProjectAnalysis(value: unknown): ProjectAnalysis {
  const fail = (): never => {
    throw new LibraryAdapterError("internal");
  };
  if (typeof value !== "object" || value === null || Array.isArray(value))
    return fail();
  const entry = value as Record<string, unknown>;
  const state = entry["state"];
  const attempts = entry["attempts"];
  const reason = entry["reason"];
  const savedVersion = entry["savedVersion"];
  if (
    savedVersion !== undefined &&
    (state !== "unsupported" ||
      reason !== "unsupported_version" ||
      typeof savedVersion !== "string" ||
      savedVersion.length > 32 ||
      /[^0-9.]/.test(savedVersion) ||
      !/^\d+\.\d+\.\d+\.\d+$/.test(savedVersion))
  )
    return fail();
  if (
    !STATES.includes(state as ProjectAnalysis["state"]) ||
    (reason !== null &&
      !REASONS.includes(reason as NonNullable<ProjectAnalysis["reason"]>))
  )
    return fail();
  if (state === "not_reported" || state === "not_current") {
    if (attempts !== null || reason !== null) return fail();
  } else if (
    typeof attempts !== "number" ||
    !Number.isInteger(attempts) ||
    attempts < 0 ||
    attempts > 3 ||
    (["running", "complete", "unsupported"].includes(String(state)) &&
      attempts === 0)
  )
    return fail();
  return {
    state: state as ProjectAnalysis["state"],
    attempts,
    reason: reason as ProjectAnalysis["reason"],
    ...(savedVersion === undefined ? {} : { savedVersion }),
  };
}

export const ANALYSIS_LABELS: Readonly<
  Record<ProjectAnalysis["state"], string>
> = {
  not_reported: "no analysis attempt reported",
  not_current: "no status for this scanned file",
  queued: "waiting for analysis",
  running: "reading project",
  complete: "analysis finished",
  unsupported: "saved build unsupported",
  failed: "analysis failed",
  cancelled: "analysis cancelled",
  stale: "source changed",
};
export const ANALYSIS_NOTES: Readonly<
  Record<ProjectAnalysis["state"], string>
> = {
  not_reported:
    "no matching attempt was recorded for this file. saved facts may have been read by an older version of Fruitboard or through another file location.",
  not_current:
    "the file is missing, changed, or no longer available through this folder. refresh the library before checking again.",
  queued:
    "an attempt is waiting. this saved state does not confirm that analysis is currently active.",
  running:
    "an attempt was recorded as reading this file. this saved state does not confirm that it is still running.",
  complete:
    "the recorded attempt finished. only supported fields can be shown.",
  unsupported:
    "the saved FL Studio build is outside the parser's verified support. no new project facts were published by this attempt.",
  failed: "the recorded attempt could not produce new project facts.",
  cancelled:
    "the recorded attempt was cancelled before publishing new project facts.",
  stale:
    "the file changed during analysis. that attempt cannot provide current project facts.",
};
export const ANALYSIS_REASONS: Readonly<
  Record<NonNullable<ProjectAnalysis["reason"]>, string>
> = {
  interrupted:
    "analysis was interrupted. its started attempts still count toward the limit.",
  source_unavailable:
    "the file could not be read through its approved local folder.",
  source_changed: "the file changed while it was being read.",
  parser_unavailable: "the project reader could not complete its response.",
  invalid_result:
    "the project reader returned a result that could not be accepted safely.",
  cancelled: "cancellation was recorded for this attempt.",
  unsupported_version:
    "this saved FL Studio build has not been verified for project analysis.",
  resource_limit: "the project exceeds a supported analysis limit.",
  invalid_file: "the saved project data could not be understood safely.",
  unclassified: "a problem was recorded without a supported explanation.",
};
