import { BoardAdapterError } from "./contracts";

export type TimelineEventType =
  | "discovered"
  | "scan_missing"
  | "scan_restored"
  | "stage_changed"
  | "progress_changed";

export type TimelineActor = "local_user" | "scanner";

export interface TimelineStageDetail {
  readonly kind: "stage_changed";
  readonly fromStageId: string;
  readonly toStageId: string;
}

export interface TimelineProgressDetail {
  readonly kind: "progress_changed";
  readonly fromProgress: number | null;
  readonly toProgress: number | null;
}

export interface TimelineScanDetail {
  readonly kind: "discovered" | "scan_missing" | "scan_restored";
}

export type TimelineDetail =
  TimelineStageDetail | TimelineProgressDetail | TimelineScanDetail;

export interface TimelineEvent {
  readonly id: string;
  readonly projectFileId: string;
  readonly eventType: TimelineEventType;
  readonly occurredAt: string;
  readonly actor: TimelineActor;
  readonly detail: TimelineDetail;
  readonly sourceId: string | null;
}

export interface TimelinePage {
  readonly events: readonly TimelineEvent[];
  readonly totalCount: number;
  readonly hasMore: boolean;
}

export interface TimelineCursor {
  readonly occurredAtMs: string;
  readonly id: string;
}

export interface TimelineReader {
  getTimeline(
    projectFileId: string,
    cursor?: TimelineCursor,
  ): Promise<TimelinePage>;
}

const TIMELINE_EVENT_TYPES: ReadonlySet<string> = new Set([
  "discovered",
  "scan_missing",
  "scan_restored",
  "stage_changed",
  "progress_changed",
]);

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null;

const isNonEmptyString = (value: unknown): value is string =>
  typeof value === "string" && value.length > 0;

const isTimestamp = (value: unknown): value is string =>
  typeof value === "string" &&
  value.length > 0 &&
  Number.isFinite(Date.parse(value));

const isCanonicalMs = (value: unknown): value is string =>
  typeof value === "string" &&
  /^(0|[1-9]\d*)$/.test(value) &&
  Number.isSafeInteger(Number(value)) &&
  Number(value) > 0;

function parseTimelineDetail(
  eventType: TimelineEventType,
  value: unknown,
): TimelineDetail {
  if (!isRecord(value)) throw new BoardAdapterError("internal");
  if (eventType === "stage_changed") {
    const { fromStageId, toStageId } = value;
    if (!isNonEmptyString(fromStageId) || !isNonEmptyString(toStageId)) {
      throw new BoardAdapterError("internal");
    }
    return { kind: "stage_changed", fromStageId, toStageId };
  }
  if (eventType === "progress_changed") {
    const { fromProgress, toProgress } = value;
    for (const progress of [fromProgress, toProgress]) {
      if (
        progress !== null &&
        (typeof progress !== "number" ||
          !Number.isInteger(progress) ||
          progress < 0 ||
          progress > 100)
      ) {
        throw new BoardAdapterError("internal");
      }
    }
    return {
      kind: "progress_changed",
      fromProgress: (fromProgress as number | null) ?? null,
      toProgress: (toProgress as number | null) ?? null,
    };
  }
  return { kind: eventType };
}

export function parseTimelineEvent(value: unknown): TimelineEvent {
  if (!isRecord(value)) throw new BoardAdapterError("internal");
  const { id, projectFileId, eventType, occurredAt, actor, detail, sourceId } =
    value;
  if (
    !isNonEmptyString(id) ||
    !isNonEmptyString(projectFileId) ||
    typeof eventType !== "string" ||
    !TIMELINE_EVENT_TYPES.has(eventType) ||
    !isTimestamp(occurredAt) ||
    (actor !== "local_user" && actor !== "scanner") ||
    (sourceId !== null && !isNonEmptyString(sourceId))
  ) {
    throw new BoardAdapterError("internal");
  }
  const typed = eventType as TimelineEventType;
  return {
    id,
    projectFileId,
    eventType: typed,
    occurredAt,
    actor,
    detail: parseTimelineDetail(typed, detail),
    sourceId,
  };
}

export function parseTimelinePage(value: unknown): TimelinePage {
  if (!isRecord(value)) throw new BoardAdapterError("internal");
  const { events, totalCount, hasMore } = value;
  if (
    !Array.isArray(events) ||
    typeof totalCount !== "number" ||
    !Number.isSafeInteger(totalCount) ||
    totalCount < 0 ||
    typeof hasMore !== "boolean"
  ) {
    throw new BoardAdapterError("internal");
  }
  const parsed = events.map(parseTimelineEvent);
  if (parsed.length > totalCount) throw new BoardAdapterError("internal");
  return { events: parsed, totalCount, hasMore };
}

export function parseTimelineCursor(value: unknown): TimelineCursor {
  if (!isRecord(value)) throw new BoardAdapterError("internal");
  const { occurredAtMs, id } = value;
  if (!isCanonicalMs(occurredAtMs) || !isNonEmptyString(id)) {
    throw new BoardAdapterError("internal");
  }
  return { occurredAtMs, id };
}

/** The keyset cursor for the next page: the exact stamp and identity of the
 *  last entry shown. Millisecond stamps round-trip as canonical decimals so
 *  no calendar parsing stands between pages. */
export function timelineCursorFor(event: TimelineEvent): TimelineCursor {
  return { occurredAtMs: String(Date.parse(event.occurredAt)), id: event.id };
}

function progressLabel(progress: number | null): string {
  return progress === null ? "unset" : `${progress}%`;
}

/**
 * One neutral history sentence per entry. Stage names resolve through the
 * Board snapshot; unknown lanes fall back to their stable IDs so a tampered
 * ledger still renders instead of hiding history.
 */
export function describeTimelineEvent(
  event: TimelineEvent,
  stageNameOf: (stageId: string) => string,
): string {
  switch (event.detail.kind) {
    case "discovered":
      return "discovered by scan";
    case "scan_missing":
      return "file went missing during scan";
    case "scan_restored":
      return "file reappeared during scan";
    case "stage_changed":
      return `moved from ${stageNameOf(event.detail.fromStageId)} to ${stageNameOf(event.detail.toStageId)}`;
    case "progress_changed":
      if (event.detail.fromProgress === null) {
        return `progress set to ${progressLabel(event.detail.toProgress)}`;
      }
      return `progress changed from ${progressLabel(event.detail.fromProgress)} to ${progressLabel(event.detail.toProgress)}`;
  }
}
