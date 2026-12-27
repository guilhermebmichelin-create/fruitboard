import { LibraryAdapterError } from "./contracts";
import type { ProjectPatterns } from "./projectPatterns";
import type { ProjectPatternNotes } from "./projectPatternNotes";

export interface SavedNoteRecord {
  readonly ordinal: number;
  readonly channelIndex: number;
  readonly savedKey: number;
  readonly startTick: number;
  readonly durationTick: number;
  readonly storedVelocityByte: number;
}
export type SavedNoteSequence =
  | {
      readonly status: "extracted";
      readonly records: readonly SavedNoteRecord[];
      readonly omittedCount?: number;
    }
  | { readonly status: "unavailable"; readonly reason: "no_stored_notes" }
  | {
      readonly status: "unsupported";
      readonly reason:
        | "unverified_layout"
        | "multiple_payloads"
        | "limit_exceeded"
        | "unqualified_record";
    };
export type ProjectNoteSequences =
  | {
      readonly state: "available";
      readonly coverage: "stored-pattern-note-records";
      readonly coordinateSystem: "pattern-local-ticks";
      readonly ppq: 96;
      readonly items: readonly {
        readonly patternId: number;
        readonly sequence: SavedNoteSequence;
      }[];
    }
  | { readonly state: "unavailable"; readonly reason: "no_stored_patterns" }
  | {
      readonly state: "unsupported";
      readonly reason:
        | "not_saved"
        | "unverified_build"
        | "unverified_binding"
        | "limit_exceeded"
        | "unverified_ppq"
        | "unverified_channels";
    };

const record = (v: unknown): v is Record<string, unknown> =>
  typeof v === "object" && v !== null && !Array.isArray(v);
const fail = (): never => {
  throw new LibraryAdapterError("internal");
};
function shape(
  value: unknown,
  keys: readonly string[],
): asserts value is Record<string, unknown> {
  if (
    !record(value) ||
    Object.keys(value).length !== keys.length ||
    keys.some((key) => !Object.hasOwn(value, key))
  )
    fail();
}
function integer(value: unknown): number {
  if (typeof value !== "number" || !Number.isSafeInteger(value) || value < 0)
    return fail();
  return value;
}

/** Same-result pattern/count/channel relationships; raw saved values only. */
export function parseProjectNoteSequences(
  value: unknown,
  build: string,
  patterns: ProjectPatterns | undefined,
  counts: ProjectPatternNotes | undefined,
  channelCount: number,
): ProjectNoteSequences {
  if (!record(value)) return fail();
  const state = value["state"];
  const qualified = build === "26.1.0.5530";
  if (state !== "available") {
    shape(value, ["state", "reason"]);
    const reason = value["reason"];
    if (
      state === "unavailable" &&
      reason === "no_stored_patterns" &&
      qualified &&
      patterns?.state === "unavailable" &&
      counts?.state === "unavailable"
    )
      return { state, reason };
    if (
      state === "unsupported" &&
      (reason === "not_saved" ||
        (reason === "unverified_build" &&
          !qualified &&
          counts?.state === "unsupported" &&
          counts.reason === reason) ||
        (qualified && reason === "limit_exceeded") ||
        (qualified &&
          reason === "unverified_binding" &&
          counts?.state === "unsupported" &&
          counts.reason === reason) ||
        (qualified &&
          (reason === "unverified_ppq" || reason === "unverified_channels") &&
          counts?.state === "available"))
    )
      return { state, reason };
    return fail();
  }
  shape(value, ["state", "coverage", "coordinateSystem", "ppq", "items"]);
  const items = value["items"];
  if (
    !qualified ||
    value["coverage"] !== "stored-pattern-note-records" ||
    value["coordinateSystem"] !== "pattern-local-ticks" ||
    value["ppq"] !== 96 ||
    !Number.isInteger(channelCount) ||
    channelCount < 1 ||
    channelCount > 2 ||
    patterns?.state !== "available" ||
    counts?.state !== "available" ||
    !Array.isArray(items) ||
    items.length < 1 ||
    items.length > 1024 ||
    items.length !== patterns.count ||
    items.length !== counts.items.length
  )
    return fail();
  let total = 0;
  const selected = items.map((item: unknown, index) => {
    shape(item, ["patternId", "sequence"]);
    const patternId = integer(item["patternId"]);
    const count = counts.items[index];
    if (
      patternId !== patterns.items[index]?.patternId ||
      patternId !== count?.patternId
    )
      return fail();
    const sequence = item["sequence"];
    if (!record(sequence)) return fail();
    let chosen: SavedNoteSequence;
    const noteCount = count.noteCount;
    if (noteCount.status === "unavailable") {
      shape(sequence, ["status", "reason"]);
      if (
        sequence["status"] !== "unavailable" ||
        sequence["reason"] !== "no_stored_notes"
      )
        return fail();
      chosen = { status: "unavailable", reason: "no_stored_notes" };
    } else if (noteCount.status === "unsupported") {
      shape(sequence, ["status", "reason"]);
      if (
        sequence["status"] !== "unsupported" ||
        sequence["reason"] !== noteCount.reason
      )
        return fail();
      chosen = { status: "unsupported", reason: noteCount.reason };
    } else {
      if (sequence["status"] === "unsupported") {
        shape(sequence, ["status", "reason"]);
        const reason =
          sequence["reason"] === "limit_exceeded"
            ? "limit_exceeded"
            : "unqualified_record";
        if (sequence["reason"] !== reason) return fail();
        chosen = { status: "unsupported", reason };
      } else {
        const hasOmissions = Object.hasOwn(sequence, "omittedCount");
        shape(
          sequence,
          hasOmissions
            ? ["status", "records", "omittedCount"]
            : ["status", "records"],
        );
        const omitted = hasOmissions ? integer(sequence["omittedCount"]) : 0;
        const preview = Math.min(noteCount.value, 512);
        const records = sequence["records"];
        if (
          sequence["status"] !== "extracted" ||
          !Array.isArray(records) ||
          (hasOmissions && omitted === 0) ||
          records.length + omitted !== preview ||
          records.length < 1 ||
          records.length > 512
        )
          return fail();
        total += records.length;
        if (total > 2048) return fail();
        let previous = -1;
        const selectedRecords = records.map((note: unknown) => {
          shape(note, [
            "ordinal",
            "channelIndex",
            "savedKey",
            "startTick",
            "durationTick",
            "storedVelocityByte",
          ]);
          const sourceOrdinal = integer(note["ordinal"]);
          const channelIndex = integer(note["channelIndex"]);
          const savedKey = integer(note["savedKey"]);
          const startTick = integer(note["startTick"]);
          const durationTick = integer(note["durationTick"]);
          const storedVelocityByte = integer(note["storedVelocityByte"]);
          if (
            sourceOrdinal <= previous ||
            sourceOrdinal >= preview ||
            channelIndex >= channelCount ||
            ![60, 62, 64, 67].includes(savedKey) ||
            ![0, 24, 48, 96].includes(startTick) ||
            ![24, 48, 96].includes(durationTick) ||
            ![74, 89, 128].includes(storedVelocityByte) ||
            startTick + durationTick > 0xffffffff
          )
            return fail();
          previous = sourceOrdinal;
          return {
            ordinal: sourceOrdinal,
            channelIndex,
            savedKey,
            startTick,
            durationTick,
            storedVelocityByte,
          };
        });
        chosen = {
          status: "extracted",
          records: selectedRecords,
          ...(omitted ? { omittedCount: omitted } : {}),
        };
      }
    }
    return { patternId, sequence: chosen };
  });
  const result: ProjectNoteSequences = {
    state: "available",
    coverage: "stored-pattern-note-records",
    coordinateSystem: "pattern-local-ticks",
    ppq: 96,
    items: selected,
  };
  // All selected sequence keys/reasons are ASCII and values are bounded integers.
  if (JSON.stringify(result).length > 256 * 1024) return fail();
  return result;
}

export const NOTE_SEQUENCE_REASONS = {
  not_saved:
    "note sequence details were not saved with this result. analyze the project again to add them.",
  no_stored_patterns:
    "note sequences are unknown because no pattern data was stored.",
  no_stored_notes:
    "no note payload was stored for this pattern. this does not prove it has zero notes.",
  unverified_build:
    "note sequences are not verified for this saved FL Studio build.",
  unverified_binding:
    "saved note data could not be safely matched to patterns.",
  unverified_layout:
    "the saved note layout is not verified, so no sequence is shown.",
  multiple_payloads:
    "multiple note payloads were stored for this pattern, so no sequence is shown.",
  limit_exceeded:
    "note sequence details exceeded the supported detail limit. no shortened sequence is shown.",
  unverified_ppq:
    "the saved tick resolution is not verified for note sequences.",
  unverified_channels:
    "the saved channel layout is not verified for note sequences.",
  unqualified_record:
    "this pattern contains an unqualified note record. the complete sequence is unavailable; its saved note count remains separate.",
} as const;
