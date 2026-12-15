import {
  boardStageDisplayName,
  formatBoardTime,
  progressSegments,
  type BoardProject,
  type BoardStage,
  type ProjectDetailData,
} from "../board/contracts";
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
  return stage === undefined ? null : boardStageDisplayName(stage);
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
    return present === 1 ? "1 of 1 file present" : "File missing";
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
          : "Name not stored";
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

export interface SampleGroup {
  readonly label: string;
  readonly references: number;
}

/** Saved sample references aggregated by display text in parser order. */
export function aggregateSamples(
  samples: readonly ProjectSampleReference[] | undefined,
): readonly SampleGroup[] {
  if (samples === undefined) return [];
  const groups = new Map<string, { label: string; references: number }>();
  for (const sample of samples) {
    if (sample.status !== "extracted" || sample.value === null) continue;
    const label = channelLabel(sample.value);
    const existing = groups.get(label);
    if (existing === undefined) {
      groups.set(label, { label, references: 1 });
    } else {
      existing.references += 1;
    }
  }
  return [...groups.values()];
}

export function formatVersionSize(byteSize: string): string {
  try {
    return formatByteSizeDecimal(byteSize);
  } catch {
    return "Unavailable";
  }
}

export function referenceCountLabel(count: number): string {
  return `${count} ${count === 1 ? "reference" : "references"}`;
}

export function detailFromBoard(data: ProjectDetailData): ProjectDetailData {
  return data;
}
