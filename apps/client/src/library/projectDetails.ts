import { LibraryAdapterError, type PublishedFileLocation } from "./contracts";
import { parseProjectAnalysis, type ProjectAnalysis } from "./projectAnalysis";
import { parseProjectPatterns, type ProjectPatterns } from "./projectPatterns";
import {
  parseProjectMixerInserts,
  type ProjectMixerInserts,
} from "./projectMixerInserts";
import {
  parseProjectPatternNotes,
  type ProjectPatternNotes,
} from "./projectPatternNotes";
import {
  parseProjectNoteSequences,
  type ProjectNoteSequences,
} from "./projectNoteSequences";
import {
  parseProjectPlugins,
  type ProjectPluginReferences,
} from "./pluginReferences";
import {
  parseProjectSamples,
  type ProjectSampleReference,
} from "./sampleReferences";
import {
  parseProjectAnalysisRequest,
  type ProjectAnalysisRequest,
} from "./projectAnalysisRequest";

export const PROJECT_FACT_KEYS = [
  "savedVersion",
  "baseTempoBpm",
  "channelCount",
  "projectCreatedLocal",
  "filesystemCreatedAtMs",
  "flStudioTimeSpentMs",
  "playlistPatternEndTick",
  "playlistPatternSpanBars",
  "playlistPatternNominalSeconds",
] as const;
export type ProjectFactKey = (typeof PROJECT_FACT_KEYS)[number];
export interface ProjectFact {
  readonly key: ProjectFactKey;
  readonly status: "extracted" | "inferred" | "unavailable" | "unsupported";
  /** Bounded scalar display data; large integers remain decimal strings. */
  readonly value: string | null;
  readonly explanation: string | null;
  /** Trust marker, present only on snapshots promoted from an unverified build. */
  readonly provenance?: "partial" | "unverified";
}
export interface ChannelDetail {
  readonly status: "extracted" | "inferred" | "unavailable" | "unsupported";
  readonly value: string | null;
  readonly explanation: string | null;
  /** Trust marker, present only on snapshots promoted from an unverified build. */
  readonly provenance?: "partial" | "unverified";
}
/** Experimental partial signal or an explicitly registered era profile. */
export type ProjectProvenance =
  | {
      readonly state: "unverified-partial";
      readonly savedEra: "FL2024_TO_2025" | "FL2026";
      readonly warning: "UNVERIFIED_SAVED_BUILD";
      readonly profileBuild: "25.1.3.4922" | "26.1.0.5530";
    }
  | {
      readonly state: "promoted-profile";
      readonly contract: "era-profile-promotion-v1";
      readonly profileId: "FL21";
      readonly profileVersion: 1;
      readonly savedEra: "FL21_TO_23";
      readonly profileBuild: "21.2.2.3914";
    };
export interface ProjectChannel {
  /** One-based parser order, not FL Studio's saved numeric channel ID. */
  readonly position: number;
  readonly name: ChannelDetail;
  readonly instrument: ChannelDetail;
}
export type ProjectAutomationCounts =
  | {
      readonly state: "available";
      readonly objectCount: number;
      readonly pointCount: number;
    }
  | { readonly state: "unverified_build" | "unverified_layout" };

export type ProjectDetails = {
  readonly rootId: string;
  readonly locationId: string;
} & (
  | { readonly state: "disabled" }
  | {
      readonly state: "no_current";
      readonly analysis?: ProjectAnalysis;
      readonly analysisRequest?: ProjectAnalysisRequest;
    }
  | {
      readonly state: "available";
      readonly snapshotId: string;
      readonly outcome: "complete" | "partial";
      readonly facts: readonly ProjectFact[];
      readonly channels: readonly ProjectChannel[];
      readonly patterns?: ProjectPatterns;
      readonly patternNoteCounts?: ProjectPatternNotes;
      readonly patternNoteSequences?: ProjectNoteSequences;
      readonly mixerInserts?: ProjectMixerInserts;
      readonly automationCounts?: ProjectAutomationCounts;
      readonly sampleReferences?: readonly ProjectSampleReference[];
      readonly pluginReferences?: ProjectPluginReferences;
      readonly analysis?: ProjectAnalysis;
      readonly warnings?: readonly ("unverified_events" | "unverified_build")[];
      readonly provenance?: ProjectProvenance;
      readonly analysisRequest?: ProjectAnalysisRequest;
    }
);

const record = (v: unknown): v is Record<string, unknown> =>
  typeof v === "object" && v !== null && !Array.isArray(v);
const fail = (): never => {
  throw new LibraryAdapterError("internal");
};

/** Optional per-field trust marker; anything else is a malformed projection. */
function parseFieldProvenance(
  value: unknown,
): "partial" | "unverified" | undefined {
  if (value === undefined) return undefined;
  if (value !== "partial" && value !== "unverified") return fail();
  return value;
}

/**
 * Optional experimental promotion signal or explicit era-profile signal. The
 * profile build drives structural gates; explicit profiles are accepted only
 * with the exact registered contract/profile/version/build and no blanket
 * experimental warning.
 */
function parseProvenance(value: unknown): ProjectProvenance | undefined {
  if (value === undefined) return undefined;
  if (!record(value)) return fail();
  if (value["state"] === "promoted-profile") {
    if (
      Object.keys(value).length !== 6 ||
      value["contract"] !== "era-profile-promotion-v1" ||
      value["profileId"] !== "FL21" ||
      value["profileVersion"] !== 1 ||
      value["savedEra"] !== "FL21_TO_23" ||
      value["profileBuild"] !== "21.2.2.3914"
    )
      return fail();
    return {
      state: "promoted-profile",
      contract: "era-profile-promotion-v1",
      profileId: "FL21",
      profileVersion: 1,
      savedEra: "FL21_TO_23",
      profileBuild: "21.2.2.3914",
    };
  }
  if (Object.keys(value).length !== 4) return fail();
  if (
    value["state"] !== "unverified-partial" ||
    value["warning"] !== "UNVERIFIED_SAVED_BUILD"
  )
    return fail();
  const era = value["savedEra"];
  const profile = value["profileBuild"];
  if (
    (era === "FL2024_TO_2025" && profile === "25.1.3.4922") ||
    (era === "FL2026" && profile === "26.1.0.5530")
  )
    return {
      state: "unverified-partial",
      savedEra: era,
      warning: "UNVERIFIED_SAVED_BUILD",
      profileBuild: profile,
    };
  return fail();
}

/** Allowlisted display projection; never returns raw JSON or extra properties. */
export function parseProjectDetails(
  value: unknown,
  file: Pick<PublishedFileLocation, "rootId" | "locationId">,
): ProjectDetails {
  if (
    !record(value) ||
    value["rootId"] !== file.rootId ||
    value["locationId"] !== file.locationId
  )
    return fail();
  const identity = { rootId: file.rootId, locationId: file.locationId };
  const state = value["state"];
  if (state === "disabled" || state === "no_current") {
    if (
      value["facts"] !== undefined ||
      value["snapshotId"] !== undefined ||
      value["channels"] !== undefined ||
      value["patterns"] !== undefined ||
      value["patternNoteCounts"] !== undefined ||
      value["patternNoteSequences"] !== undefined ||
      value["mixerInserts"] !== undefined ||
      value["automationCounts"] !== undefined ||
      value["sampleReferences"] !== undefined ||
      value["pluginReferences"] !== undefined ||
      value["warnings"] !== undefined ||
      (state === "disabled" && value["analysis"] !== undefined) ||
      (state === "disabled" && value["analysisRequest"] !== undefined)
    )
      return fail();
    if (state === "disabled") return { ...identity, state };
    return {
      ...identity,
      state,
      ...(value["analysis"] === undefined
        ? {}
        : { analysis: parseProjectAnalysis(value["analysis"]) }),
      ...(value["analysisRequest"] === undefined
        ? {}
        : {
            analysisRequest: parseProjectAnalysisRequest(
              value["analysisRequest"],
            ),
          }),
    };
  }
  if (
    state !== "available" ||
    typeof value["snapshotId"] !== "string" ||
    !/^[0-9a-f-]{36}$/.test(value["snapshotId"]) ||
    !["complete", "partial"].includes(String(value["outcome"])) ||
    !Array.isArray(value["facts"]) ||
    value["facts"].length !== PROJECT_FACT_KEYS.length
  )
    return fail();
  const provenance = parseProvenance(value["provenance"]);
  const facts = value["facts"].map(
    (entry: unknown, index: number): ProjectFact => {
      if (!record(entry)) return fail();
      const key = PROJECT_FACT_KEYS[index];
      if (key === undefined || entry["key"] !== key) return fail();
      const fieldProvenance = parseFieldProvenance(entry["provenance"]);
      if (
        provenance?.state === "promoted-profile" &&
        fieldProvenance !== undefined
      )
        return fail();
      const status = entry["status"];
      const text = entry["value"];
      const explanation = entry["explanation"];
      if (
        explanation !== null &&
        (typeof explanation !== "string" ||
          explanation.length === 0 ||
          explanation.length > 320 ||
          [...explanation].some(
            (char) => char.charCodeAt(0) < 32 || char.charCodeAt(0) === 127,
          ))
      )
        return fail();
      if (status === "unavailable" || status === "unsupported") {
        if (
          text !== null ||
          explanation === null ||
          key === "savedVersion" ||
          key === "channelCount"
        )
          return fail();
        return {
          key,
          status,
          value: null,
          explanation,
          ...(fieldProvenance === undefined
            ? {}
            : { provenance: fieldProvenance }),
        };
      }
      if (
        (status !== "extracted" && status !== "inferred") ||
        typeof text !== "string" ||
        text.length > 64 ||
        text.length === 0
      )
        return fail();
      const estimate =
        key === "playlistPatternSpanBars" ||
        key === "playlistPatternNominalSeconds";
      if (
        (status === "inferred") !== estimate ||
        (status === "inferred" ? explanation === null : explanation !== null)
      )
        return fail();
      if (key === "savedVersion") {
        if (!/^\d+\.\d+\.\d+\.\d+$/.test(text)) return fail();
      } else if (key === "projectCreatedLocal") {
        if (
          !/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d{3}$/.test(text) ||
          !validLocalDate(text)
        )
          return fail();
      } else if (
        [
          "filesystemCreatedAtMs",
          "flStudioTimeSpentMs",
          "playlistPatternEndTick",
          "channelCount",
        ].includes(key)
      ) {
        if (!/^(0|[1-9]\d*)$/.test(text)) return fail();
        const maximum =
          key === "channelCount"
            ? 256n
            : key === "playlistPatternEndTick"
              ? 4294967295n
              : key === "flStudioTimeSpentMs"
                ? 255611462399999n
                : 18446744073709551615n;
        if (BigInt(text) > maximum) return fail();
      } else {
        if (!/^(0|[1-9]\d*)(\.\d+)?(e[+-]?\d+)?$/.test(text)) return fail();
        const number = Number(text);
        const maximum =
          key === "baseTempoBpm"
            ? 999
            : key === "playlistPatternSpanBars"
              ? 4294967295
              : 4294967295 * 60;
        if (
          !Number.isFinite(number) ||
          number < (key === "baseTempoBpm" ? 1 : 0) ||
          number > maximum
        )
          return fail();
      }
      return {
        key,
        status,
        value: text,
        explanation,
        ...(fieldProvenance === undefined
          ? {}
          : { provenance: fieldProvenance }),
      };
    },
  );
  const fl21Profile = provenance?.state === "promoted-profile";
  const savedVersion = facts.find((fact) => fact.key === "savedVersion")?.value;
  if ((savedVersion === "21.2.2.3914") !== fl21Profile) return fail();
  const displayedFacts = fl21Profile
    ? facts.filter(
        (fact) =>
          fact.key === "savedVersion" ||
          fact.key === "baseTempoBpm" ||
          fact.key === "channelCount",
      )
    : facts;
  const channels = value["channels"];
  const count = Number(
    displayedFacts.find((fact) => fact.key === "channelCount")?.value,
  );
  const build = provenance?.profileBuild ?? savedVersion;
  if (!Array.isArray(channels) || channels.length !== count) return fail();
  const pluginReferences =
    fl21Profile || value["pluginReferences"] === undefined
      ? undefined
      : parseProjectPlugins(value["pluginReferences"], build ?? "");
  const pluginNames = new Set(
    pluginReferences?.items
      .filter((plugin) => plugin.name.status === "extracted")
      .map((plugin) => plugin.name.value),
  );
  let inferredNames = 0;
  let inferredNameStyle: "literal" | "numbered" | undefined;
  const selectedChannels = channels.map(
    (entry: unknown, index: number): ProjectChannel => {
      if (!record(entry) || entry["position"] !== index + 1) return fail();
      const name = parseChannelDetail(entry["name"], false);
      const instrument = fl21Profile
        ? {
            status: "unsupported" as const,
            value: null,
            explanation:
              "Instrument names are outside this promoted profile's qualified scope.",
          }
        : parseChannelDetail(entry["instrument"], true);
      if (
        instrument.status === "extracted" &&
        instrument.value !== "3x Osc" &&
        !pluginNames.has(instrument.value)
      )
        return fail();
      if (name.status === "inferred") {
        inferredNames++;
        // Older immutable results may retain their numbered inference. The
        // native projection explains that legacy value; new results use Sampler.
        const legacy =
          inferredNames === 1 ? "Sampler" : `Sampler ${inferredNames}`;
        if (
          !["25.1.3.4922", "26.1.0.5530"].includes(build ?? "") ||
          (name.value !== "Sampler" && name.value !== legacy)
        )
          return fail();
        if (inferredNames > 1) {
          const style = name.value === "Sampler" ? "literal" : "numbered";
          if (inferredNameStyle !== undefined && inferredNameStyle !== style)
            return fail();
          inferredNameStyle = style;
        }
      }
      if (instrument.status !== "unsupported" && build !== "26.1.0.5530")
        return fail();
      return { position: index + 1, name, instrument };
    },
  );
  if (
    provenance?.state === "promoted-profile" &&
    selectedChannels.some(
      (channel) =>
        channel.name.provenance !== undefined ||
        channel.instrument.provenance !== undefined,
    )
  )
    return fail();
  const warnings = value["warnings"];
  if (
    warnings !== undefined &&
    (!Array.isArray(warnings) ||
      warnings.length > 2 ||
      new Set(warnings).size !== warnings.length ||
      warnings.some(
        (v: unknown) => v !== "unverified_events" && v !== "unverified_build",
      ))
  )
    return fail();
  if (
    provenance?.state === "promoted-profile" &&
    Array.isArray(warnings) &&
    warnings.includes("unverified_build")
  )
    return fail();
  const patterns =
    fl21Profile || value["patterns"] === undefined
      ? undefined
      : parseProjectPatterns(value["patterns"], build ?? "");
  const patternNoteCounts =
    fl21Profile || value["patternNoteCounts"] === undefined
      ? undefined
      : parseProjectPatternNotes(
          value["patternNoteCounts"],
          build ?? "",
          patterns,
        );
  const patternNoteSequences =
    fl21Profile || value["patternNoteSequences"] === undefined
      ? undefined
      : parseProjectNoteSequences(
          value["patternNoteSequences"],
          build ?? "",
          patterns,
          patternNoteCounts,
          selectedChannels.length,
        );
  const sampleReferences =
    value["sampleReferences"] === undefined
      ? undefined
      : parseProjectSamples(value["sampleReferences"], selectedChannels.length);
  if (
    provenance?.state === "promoted-profile" &&
    sampleReferences?.some((item) => item.provenance !== undefined)
  )
    return fail();
  return {
    ...identity,
    state,
    snapshotId: value["snapshotId"],
    outcome: value["outcome"] as "complete" | "partial",
    facts: displayedFacts,
    channels: selectedChannels,
    ...(pluginReferences === undefined ? {} : { pluginReferences }),
    ...(patterns === undefined ? {} : { patterns }),
    ...(fl21Profile || value["mixerInserts"] === undefined
      ? {}
      : {
          mixerInserts: parseProjectMixerInserts(
            value["mixerInserts"],
            build ?? "",
          ),
        }),
    ...(fl21Profile || value["automationCounts"] === undefined
      ? {}
      : {
          automationCounts: parseAutomationCounts(
            value["automationCounts"],
            build,
            count,
          ),
        }),
    ...(patternNoteCounts === undefined ? {} : { patternNoteCounts }),
    ...(patternNoteSequences === undefined ? {} : { patternNoteSequences }),
    ...(sampleReferences === undefined ? {} : { sampleReferences }),
    ...(value["analysisRequest"] === undefined
      ? {}
      : {
          analysisRequest: parseProjectAnalysisRequest(
            value["analysisRequest"],
          ),
        }),
    ...(value["analysis"] === undefined
      ? {}
      : { analysis: parseProjectAnalysis(value["analysis"]) }),
    ...(fl21Profile || warnings === undefined
      ? {}
      : {
          warnings: warnings as ("unverified_events" | "unverified_build")[],
        }),
    ...(provenance === undefined ? {} : { provenance }),
  };
}

function parseChannelDetail(
  value: unknown,
  instrument: boolean,
): ChannelDetail {
  if (!record(value)) return fail();
  const status = value["status"];
  const text = value["value"];
  const explanation = value["explanation"];
  const provenance = parseFieldProvenance(value["provenance"]);
  if (
    explanation !== null &&
    (typeof explanation !== "string" ||
      explanation.length === 0 ||
      explanation.length > 320 ||
      [...explanation].some(displayControl))
  )
    return fail();
  if (status === "unavailable" || status === "unsupported") {
    if (
      (instrument ? status !== "unsupported" : status !== "unavailable") ||
      text !== null ||
      explanation === null
    )
      return fail();
    return {
      status,
      value: null,
      explanation,
      ...(provenance === undefined ? {} : { provenance }),
    };
  }
  if (
    (status !== "extracted" && status !== "inferred") ||
    typeof text !== "string" ||
    text.length > 4095 ||
    new TextEncoder().encode(text).length > 12285 ||
    text.includes("\0") ||
    (status === "inferred" ? explanation === null : explanation !== null)
  )
    return fail();
  if (
    instrument &&
    (status === "extracted" ? text.length === 0 : text !== "Sampler")
  )
    return fail();
  return {
    status,
    value: text,
    explanation,
    ...(provenance === undefined ? {} : { provenance }),
  };
}

/** Keep control/bidi characters visible rather than letting them alter labels. */
export function channelLabel(value: string): string {
  if (value.length === 0) return "empty saved label";
  return [...value]
    .map((char) =>
      displayControl(char)
        ? `\\u${char.charCodeAt(0).toString(16).padStart(4, "0")}`
        : char,
    )
    .join("");
}

function displayControl(char: string): boolean {
  const code = char.charCodeAt(0);
  return (
    code < 32 ||
    (code >= 127 && code <= 159) ||
    code === 1564 ||
    code === 8206 ||
    code === 8207 ||
    (code >= 8232 && code <= 8238) ||
    (code >= 8294 && code <= 8297)
  );
}

function validLocalDate(value: string): boolean {
  const date = new Date(`${value}Z`);
  return (
    Number(value.slice(0, 4)) >= 1900 &&
    Number.isFinite(date.valueOf()) &&
    date.toISOString().slice(0, 23) === value
  );
}

export const FACT_LABELS: Readonly<Record<ProjectFactKey, string>> = {
  savedVersion: "saved FL Studio version",
  baseTempoBpm: "base tempo",
  channelCount: "channels",
  projectCreatedLocal: "project created",
  filesystemCreatedAtMs: "file created",
  flStudioTimeSpentMs: "FL Studio saved time counter",
  playlistPatternEndTick: "pattern clip endpoint",
  playlistPatternSpanBars: "pattern clip span",
  playlistPatternNominalSeconds: "pattern clip time estimate",
};
export const FACT_NOTES: Partial<Readonly<Record<ProjectFactKey, string>>> = {
  baseTempoBpm: "saved base tempo; tempo automation may change playback.",
  projectCreatedLocal: "saved local date and time; timezone unspecified.",
  filesystemCreatedAtMs:
    "filesystem creation time; copying a file can change it.",
  flStudioTimeSpentMs:
    "FL Studio’s saved counter; Fruitboard has not measured your work time.",
  playlistPatternEndTick: "latest verified pattern clip endpoint, in ticks.",
  playlistPatternSpanBars:
    "verified pattern clips only; excludes unverified clip kinds.",
  playlistPatternNominalSeconds:
    "an estimate for verified pattern clips, not the finished song’s length.",
};

export function formatProjectFact(fact: ProjectFact): string {
  if (fact.value === null)
    return fact.status === "unsupported" ? "unsupported" : "unavailable";
  const text = fact.value;
  switch (fact.key) {
    case "baseTempoBpm":
      return `${text} BPM`;
    case "projectCreatedLocal":
      return `${text.replace("T", " ")} (local)`;
    case "filesystemCreatedAtMs": {
      if (BigInt(text) > 8640000000000000n)
        return "outside the supported date range";
      return `${new Date(Number(text)).toISOString().replace("T", " ").replace(".000Z", " UTC").replace(/Z$/, " UTC")}`;
    }
    case "flStudioTimeSpentMs": {
      const ms = BigInt(text);
      return `${ms / 3600000n} h ${(ms / 60000n) % 60n} min ${(ms / 1000n) % 60n} s`;
    }
    case "playlistPatternEndTick":
      return `${text} ticks`;
    case "playlistPatternSpanBars":
      return `${text} bars`;
    case "playlistPatternNominalSeconds":
      return `${text} seconds`;
    default:
      return text;
  }
}

function parseAutomationCounts(
  value: unknown,
  build: string | null | undefined,
  channelCount: number,
): ProjectAutomationCounts {
  if (!record(value)) return fail();

  const state = value["state"];
  const verifiedBuild = build === "26.1.0.5530";
  if (
    Object.keys(value).length === 1 &&
    ((state === "unverified_build" && !verifiedBuild) ||
      (state === "unverified_layout" && verifiedBuild))
  )
    return { state };

  const objectCount = value["objectCount"];
  const pointCount = value["pointCount"];
  if (
    state !== "available" ||
    !verifiedBuild ||
    Object.keys(value).length !== 3 ||
    typeof objectCount !== "number" ||
    !Number.isInteger(objectCount) ||
    objectCount < 0 ||
    objectCount > channelCount ||
    (objectCount === 0 && channelCount !== 1) ||
    typeof pointCount !== "number" ||
    !Number.isInteger(pointCount) ||
    pointCount < objectCount ||
    pointCount > Math.min(objectCount * 87_375, 2_796_202)
  )
    return fail();

  return { state, objectCount, pointCount };
}
