import {
  displayBoardStageName,
  formatBoardTime,
  progressSegments,
  type BoardProject,
  type BoardStage,
  type JournalEntry,
  type ProjectDetailData,
} from "../board/contracts";
import type { TimelineEvent } from "../board/timeline";
import { channelLabel } from "../library/projectDetails";
import { formatByteSizeDecimal } from "../library/contracts";
import type { ProjectPluginReferences } from "../library/pluginReferences";
import type { ProjectSampleReference } from "../library/sampleReferences";

/**
 * Identity + fingerprint key for the selected location. Sections and open
 * eligibility are bound to this key so a result for one location or file
 * fingerprint is never attributed to another.
 */
export function locationFingerprint(
  projectFileId: string,
  entry: Pick<
    BoardProject,
    "locationId" | "rootId" | "byteSize" | "modifiedAt" | "presence"
  >,
): string {
  return [
    projectFileId,
    entry.locationId,
    entry.rootId,
    entry.byteSize,
    entry.modifiedAt,
    entry.presence,
  ].join("\u0000");
}

/** Stage position padded to at least two digits, from rank order. */
export function stagePosition(
  stages: readonly BoardStage[],
  stageId: string,
): string | null {
  const ordered = [...stages].sort((a, b) => a.rankKey - b.rankKey);
  const index = ordered.findIndex((stage) => stage.id === stageId);
  if (index === -1) return null;
  return String(index + 1).padStart(2, "0");
}

export function stageDisplayName(
  stages: readonly BoardStage[],
  stageId: string,
): string | null {
  const stage = stages.find((candidate) => candidate.id === stageId);
  return stage === undefined ? null : displayBoardStageName(stage);
}

/**
 * Presence summary derived from the version locations. An all-missing
 * current file still reads as a populated project with missing files.
 */
export function presenceSummary(versions: readonly BoardProject[]): string {
  const present = versions.filter(
    (entry) => entry.presence === "present",
  ).length;
  if (versions.length === 1) {
    return present === 1 ? "1 of 1 file present" : "file missing";
  }
  return `${present} of ${versions.length} locations present`;
}

/**
 * Versions order: the selected current file first, then the remaining
 * locations by modification time, newest first.
 */
export function orderedVersions(
  versions: readonly BoardProject[],
  currentLocationId: string,
): readonly BoardProject[] {
  const current = versions.filter(
    (entry) => entry.locationId === currentLocationId,
  );
  const rest = versions
    .filter((entry) => entry.locationId !== currentLocationId)
    .sort((a, b) => {
      const aTime = Date.parse(a.modifiedAt);
      const bTime = Date.parse(b.modifiedAt);
      if (Number.isFinite(aTime) && Number.isFinite(bTime) && aTime !== bTime) {
        return bTime - aTime;
      }
      return a.modifiedAt > b.modifiedAt
        ? -1
        : a.modifiedAt < b.modifiedAt
          ? 1
          : a.locationId < b.locationId
            ? -1
            : 1;
    });
  return [...current, ...rest];
}

export { progressSegments, formatBoardTime };

export interface PluginGroup {
  readonly label: string;
  readonly references: number;
}

/**
 * Saved plugin references aggregated by display name in parser order.
 * Duplicates from the snapshot collapse into one counted row; the count is
 * references, never a claim of unique plugins or installed state.
 */
export function aggregatePlugins(
  plugins: ProjectPluginReferences | undefined,
): readonly PluginGroup[] {
  if (plugins === undefined) return [];
  const groups = new Map<string, { label: string; references: number }>();
  for (const item of plugins.items) {
    const name = item.name.value;
    const className = item.className.value;
    const label =
      name !== null
        ? channelLabel(name)
        : className !== null
          ? channelLabel(className)
          : "name not stored";
    const key = `${label}\u0000${className ?? ""}`;
    const existing = groups.get(key);
    if (existing === undefined) {
      groups.set(key, { label, references: 1 });
    } else {
      existing.references += 1;
    }
  }
  return [...groups.values()];
}

export type SampleReferenceForm =
  "absolute" | "relative" | "data_path" | "unknown";

export interface SampleDisplay {
  /** Display basename only; directory components are never returned. */
  readonly label: string;
  readonly form: SampleReferenceForm;
}

/**
 * Projects a saved sample reference to the safe display pair required by the
 * Detail dependency list: basename plus reference form. Raw directory
 * components are never shown. Control and bidi characters stay visible as
 * escape codes through the existing display-label helper.
 */
export function sampleDisplay(value: string): SampleDisplay {
  const segments = value.split(/[\\/]/);
  const rawBase =
    [...segments].reverse().find((segment) => segment.length > 0) ?? value;
  const label = channelLabel(rawBase);
  return { label, form: sampleReferenceForm(value) };
}

function sampleReferenceForm(value: string): SampleReferenceForm {
  const trimmed = value.trim();
  if (/^data:/i.test(trimmed)) return "data_path";
  if (
    /^[a-zA-Z]:[\\/]/.test(trimmed) ||
    trimmed.startsWith("\\\\") ||
    trimmed.startsWith("/") ||
    trimmed.startsWith("\\")
  ) {
    return "absolute";
  }
  if (
    (trimmed.includes("\\") || trimmed.includes("/")) &&
    !trimmed.includes("%") &&
    !trimmed.includes("$")
  ) {
    return "relative";
  }
  return "unknown";
}

export function sampleFormLabel(form: SampleReferenceForm): string {
  switch (form) {
    case "absolute":
      return "absolute reference";
    case "relative":
      return "relative reference";
    case "data_path":
      return "data path";
    case "unknown":
      return "reference, form unknown";
  }
}

export interface SampleGroup {
  readonly label: string;
  readonly form: SampleReferenceForm;
  readonly references: number;
  readonly positions: readonly number[];
  readonly provenance: readonly ("partial" | "unverified")[];
}

/** Saved sample references grouped by display basename and reference form. */
export function aggregateSamples(
  samples: readonly ProjectSampleReference[] | undefined,
): readonly SampleGroup[] {
  if (samples === undefined) return [];
  const groups = new Map<
    string,
    {
      label: string;
      form: SampleReferenceForm;
      references: number;
      positions: number[];
      provenance: ("partial" | "unverified")[];
    }
  >();
  for (const sample of samples) {
    if (sample.status !== "extracted" || sample.value === null) continue;
    const display = sampleDisplay(sample.value);
    const key = `${display.label}\u0000${display.form}`;
    const existing = groups.get(key);
    if (existing === undefined) {
      groups.set(key, {
        label: display.label,
        form: display.form,
        references: 1,
        positions: [sample.position],
        provenance: sample.provenance === undefined ? [] : [sample.provenance],
      });
    } else {
      existing.references += 1;
      existing.positions.push(sample.position);
      if (
        sample.provenance !== undefined &&
        !existing.provenance.includes(sample.provenance)
      ) {
        existing.provenance.push(sample.provenance);
      }
    }
  }
  return [...groups.values()];
}

export interface JournalFeedEntry {
  readonly kind: "journal";
  readonly id: string;
  readonly occurredAtMs: number;
  readonly occurredAt: string;
  readonly body: string;
  readonly edited: boolean;
}

export interface ActivityFeedEntry {
  readonly kind: "activity";
  readonly id: string;
  readonly occurredAtMs: number;
  readonly occurredAt: string;
  readonly event: TimelineEvent;
}

export type TimelineFeedEntry = JournalFeedEntry | ActivityFeedEntry;

/**
 * Deliberately merges dated active journal entries with semantic activity
 * events, newest first. Deleted journal entries are filtered out before
 * merging so they disappear from the timeline and never create or replace an
 * activity event; restore returns them at their journal date. Equal instants
 * are stable: journal entries sort before activity events, then descending id
 * matches the native activity keyset order.
 */
export function mergeTimelineFeed(
  journals: readonly JournalEntry[],
  events: readonly TimelineEvent[],
): readonly TimelineFeedEntry[] {
  const entries: TimelineFeedEntry[] = [
    ...journals
      .filter((entry) => entry.deletedAtMs === null)
      .map((entry): JournalFeedEntry => {
        const occurredAt = Number.isFinite(entry.occurredAtMs)
          ? new Date(entry.occurredAtMs).toISOString()
          : "";
        return {
          kind: "journal",
          id: entry.id,
          occurredAtMs: entry.occurredAtMs,
          occurredAt,
          body: entry.body,
          edited: entry.updatedAtMs !== entry.createdAtMs,
        };
      }),
    ...events.map((event): ActivityFeedEntry => {
      const parsed = Date.parse(event.occurredAt);
      return {
        kind: "activity",
        id: event.id,
        occurredAtMs: Number.isFinite(parsed) ? parsed : 0,
        occurredAt: event.occurredAt,
        event,
      };
    }),
  ];
  return entries.sort((left, right) => {
    if (left.occurredAtMs !== right.occurredAtMs) {
      return right.occurredAtMs - left.occurredAtMs;
    }
    if (left.kind !== right.kind) return left.kind === "journal" ? -1 : 1;
    return left.id < right.id ? 1 : left.id > right.id ? -1 : 0;
  });
}

/** One-line bounded journal excerpt for the Timeline list. */
export function journalExcerpt(body: string, maxLength = 180): string {
  const singleLine = body.replace(/\s+/g, " ").trim();
  if (singleLine.length <= maxLength) return singleLine;
  return `${singleLine.slice(0, maxLength - 1)}…`;
}

export function formatVersionSize(byteSize: string): string {
  try {
    return formatByteSizeDecimal(byteSize);
  } catch {
    return "unavailable";
  }
}

export function referenceCountLabel(count: number): string {
  return `${count} ${count === 1 ? "reference" : "references"}`;
}

export function detailFromBoard(data: ProjectDetailData): ProjectDetailData {
  return data;
}
