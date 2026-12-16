import type { ReactNode } from "react";
import type { CompactFactStatus, SavedCompactFacts } from "./contracts";

/**
 * One ordered presentation model shared by Library rows, the routed
 * Project Detail header and folded Board cards: filtered ordinal (Library
 * only) -> filename/location (host heading) -> base tempo -> channels ->
 * patterns -> mixer inserts -> presence. Hosts keep their own heading
 * semantics; this component renders the readings row every host shares.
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
    reading(
      "base tempo",
      "beats per minute",
      "BPM",
      tempoValue,
      tempoStatus,
    ),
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

/** Qualifier preserved from the saved snapshot, if the read carries one. */
export function stripQualifier(
  facts: SavedCompactFacts | undefined,
): string | undefined {
  if (facts?.provenanceState === "unverified-partial") {
    return "unverified build";
  }
  return undefined;
}

const sealWord = (readingValue: StripReading): string =>
  readingValue.seal === "unverified"
    ? (readingValue.statusWord ?? "unverified")
    : readingValue.seal;

export function ProjectStrip({
  ordinal,
  readings,
  qualifier,
  secondary,
  title,
  variant,
}: {
  readonly ordinal?: string | undefined;
  readonly readings: readonly StripReading[];
  readonly qualifier?: string | undefined;
  readonly secondary?: ReactNode;
  readonly title?: string | undefined;
  readonly variant: "row" | "expanded" | "folded";
}) {
  return (
    <div className={`project-strip project-strip--${variant}`} title={title}>
      {ordinal !== undefined && (
        <span className="project-strip__ordinal" aria-hidden="true">
          {ordinal}
        </span>
      )}
      <ul className="project-strip__readings">
        {readings.map((item) => (
          <li className="project-strip__reading" key={item.label}>
            <span className="project-strip__label">{item.label}</span>{" "}
            <span className="project-strip__value">
              {item.value === null ? (
                <>
                  —
                  <span className="library-visually-hidden">
                    {" "}
                    no verified value, {sealWord(item)}
                  </span>
                </>
              ) : (
                <>
                  {item.value}
                  {item.unit !== undefined && (
                    <>
                      {" "}
                      <span aria-hidden="true">{item.unit}</span>
                      <span className="library-visually-hidden">
                        {" "}
                        {item.spokenUnit}
                      </span>
                    </>
                  )}
                </>
              )}
            </span>{" "}
            <span
              className={`project-strip__seal project-strip__seal--${item.seal}`}
            >
              {sealWord(item)}
            </span>
          </li>
        ))}
      </ul>
      {qualifier !== undefined && (
        <span className="project-strip__qualifier">{qualifier}</span>
      )}
      {secondary}
    </div>
  );
}
