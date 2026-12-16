import type { CompactFactStatus, SavedCompactFacts } from "./contracts";

/**
 * One ordered presentation model shared by Library rows, the routed
 * Project Detail header and folded Board cards: filtered ordinal (Library
 * only) -> filename/location (host heading) -> base tempo -> channels ->
 * patterns -> mixer inserts -> presence. Hosts keep their own heading
 * semantics; `ProjectStrip` renders the readings row every host shares.
 *
 * Direct saved values carry a solid `extracted` seal, calculations a dashed
 * `inferred` seal, and missing evidence an open-ended `unverified` seal
 * with no invented value. An absent projection is unverified evidence,
 * never zero.
 */
export type StripSeal = "extracted" | "inferred" | "unverified";

export interface StripReading {
  readonly label: string;
  readonly spokenUnit: string;
  readonly value: number | null;
  readonly unit?: string;
  readonly seal: StripSeal;
  /** Preserved saved status word for unverified readings. */
  readonly statusWord?: string;
}

const sealFor = (status: CompactFactStatus | undefined): StripSeal => {
  if (status === "inferred") return "inferred";
  if (status === "extracted") return "extracted";
  return "unverified";
};

const reading = (
  label: string,
  spokenUnit: string,
  unit: string | undefined,
  value: number | undefined,
  status: CompactFactStatus | undefined,
): StripReading => ({
  label,
  spokenUnit,
  value: value ?? null,
  ...(unit !== undefined ? { unit } : {}),
  seal: sealFor(status),
  ...(status !== undefined && sealFor(status) === "unverified"
    ? { statusWord: status }
    : {}),
});

/**
 * Builds the four shared readings from a record's compact projection.
 * Board's legacy `bpm` scalar is the same saved base tempo; it is used
 * only when no compact projection was supplied, so an unverified tempo in
 * the projection is never upgraded by a stale legacy value.
 */
export function stripReadings(
  facts: SavedCompactFacts | undefined,
  legacyBpm?: number | null,
): readonly StripReading[] {
  const tempoValue =
    facts?.baseTempoBpm ??
    (facts === undefined && legacyBpm !== undefined && legacyBpm !== null
      ? legacyBpm
      : undefined);
  const tempoStatus =
    facts?.baseTempoStatus ??
    (tempoValue !== undefined ? ("extracted" as const) : undefined);
  return [
    reading("base tempo", "beats per minute", "BPM", tempoValue, tempoStatus),
    reading(
      "channels",
      "channels",
      undefined,
      facts?.channelCount,
      facts?.channelCount !== undefined ? "extracted" : undefined,
    ),
    reading(
      "patterns",
      "patterns",
      undefined,
      facts?.patternCount,
      facts?.patternsStatus,
    ),
    reading(
      "mixer inserts",
      "mixer inserts",
      undefined,
      facts?.mixerInsertCount,
      facts?.mixerStatus,
    ),
  ];
}

/**
 * Qualifiers preserved from the saved snapshot, if the read carries any.
 * Partial coverage and unverified build are distinct labels: a partial
 * snapshot from a known build still says so here, while genuinely
 * extracted fields keep their own seals in the readings.
 */
export function stripQualifier(
  facts: SavedCompactFacts | undefined,
): string | undefined {
  const labels: string[] = [];
  if (facts?.snapshotOutcome === "partial") {
    labels.push("partial coverage");
  }
  if (facts?.provenanceState === "unverified-partial") {
    labels.push("unverified build");
  }
  return labels.length > 0 ? labels.join(" · ") : undefined;
}
