import { useState } from "react";
import type { ProjectFact, ProjectFactKey } from "./projectDetails";

const decimal = new Intl.NumberFormat("en-US", {
  maximumFractionDigits: 3,
  useGrouping: false,
});
const calendar = new Intl.DateTimeFormat("en-GB", {
  day: "2-digit",
  month: "short",
  year: "numeric",
  timeZone: "UTC",
});

export function ProjectTimeline({
  facts,
}: {
  readonly facts: readonly ProjectFact[];
}) {
  const value = (key: ProjectFactKey) =>
    facts.find((fact) => fact.key === key)?.value ?? null;
  const ticks = value("playlistPatternEndTick");
  const bars = value("playlistPatternSpanBars");
  const seconds = value("playlistPatternNominalSeconds");
  const project = value("projectCreatedLocal");
  const file = value("filesystemCreatedAtMs");
  const counter = value("flStudioTimeSpentMs");
  const hasSpan = ticks !== null || bars !== null || seconds !== null;
  const hasDates = project !== null || file !== null || counter !== null;
  return (
    <>
      {facts.some((fact) => fact.provenance) && (
        <p className="timeline-warning">Partial or unverified data</p>
      )}
      <div className="saved-timeline">
        {hasSpan && (
          <PatternSpan
            end={ticks === null ? null : Number(ticks)}
            bars={bars === null ? null : Number(bars)}
            seconds={seconds === null ? null : Number(seconds)}
          />
        )}
        {hasDates && (
          <div className="timeline-origins">
            {(project !== null || file !== null) && (
              <dl className="timeline-dates">
                <CreationDate label="Project created" value={project} local />
                <CreationDate label="File created" value={file} />
              </dl>
            )}
            {counter !== null && <SavedCounter ms={Number(counter)} />}
          </div>
        )}
      </div>
    </>
  );
}

function CreationDate({
  label,
  value,
  local = false,
}: {
  readonly label: string;
  readonly value: string | null;
  readonly local?: boolean;
}) {
  // The FLP stores wall time with no zone. Use UTC only for formatting its
  // calendar fields, never to infer elapsed time between these two sources.
  const date =
    value === null ? null : new Date(local ? value + "Z" : Number(value));
  return (
    <div>
      <dt>{label}</dt>
      <dd>
        {value !== null && date && Number.isFinite(date.valueOf()) ? (
          <time dateTime={local ? value : date.toISOString()}>
            {calendar.format(date)}
            <span>
              {date.toISOString().slice(11, 16)} {local ? "local" : "UTC"}
            </span>
          </time>
        ) : (
          "Unavailable"
        )}
      </dd>
    </div>
  );
}

function SavedCounter({ ms }: { readonly ms: number }) {
  const seconds = Math.floor(ms / 1000);
  const clock = [
    Math.floor(seconds / 3600),
    Math.floor(seconds / 60) % 60,
    seconds % 60,
  ]
    .map((n) => String(n).padStart(2, "0"))
    .join(":");
  return (
    <div className="timeline-counter">
      <svg
        aria-hidden="true"
        viewBox="0 0 32 32"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.5"
      >
        <circle cx="16" cy="16" r="14" />
        <circle cx="16" cy="16" r="11" strokeDasharray="1 4.76" />
        <path d="M16 16V10" transform={`rotate(${seconds / 120} 16 16)`} />
        <path d="M16 16V7" transform={`rotate(${seconds / 10} 16 16)`} />
        <circle cx="16" cy="16" r="1" fill="currentColor" />
      </svg>
      <span>FL Studio counter</span>
      <strong>{clock}</strong>
    </div>
  );
}

function estimate(total: number | null, fraction: number) {
  if (total === null) return "—";
  const scaled = total * fraction;
  return scaled > 0 && scaled < 0.001 ? "<0.001" : decimal.format(scaled);
}

function PatternSpan({
  end,
  bars,
  seconds,
}: {
  readonly end: number | null;
  readonly bars: number | null;
  readonly seconds: number | null;
}) {
  const [cursor, setCursor] = useState<number | null>(null);
  const tick = end === null ? null : Math.min(cursor ?? end, end);
  const fraction = end && tick !== null ? tick / end : 1;
  const bar = estimate(bars, fraction);
  const time = estimate(seconds, fraction);
  const canInspect = end !== null && end > 0;
  const position = [
    `${tick} ${tick === 1 ? "tick" : "ticks"}`,
    bars !== null && `about ${bar} ${bar === "1" ? "bar" : "bars"}`,
    seconds !== null && `about ${time} ${time === "1" ? "second" : "seconds"}`,
  ]
    .filter(Boolean)
    .join(", ");
  return (
    <div className="pattern-span">
      <div className="pattern-span__heading">
        <strong>Pattern span</strong>
        {canInspect && <span>Drag to inspect</span>}
      </div>
      {canInspect && (
        <div className="pattern-span__ruler">
          <div className="pattern-span__scale" aria-hidden="true">
            <span>0</span>
            {end % 2 === 0 && end < 1_000_000 && <span>{end / 2}</span>}
            <span>{end}</span>
          </div>
          <SpanGrid fraction={fraction} />
          <input
            aria-label="Pattern position in ticks"
            aria-valuetext={position}
            type="range"
            min={0}
            max={end}
            step={1}
            value={tick ?? end}
            onChange={(event) => setCursor(event.currentTarget.valueAsNumber)}
          />
        </div>
      )}
      <dl className="pattern-span__values">
        <div>
          <dt>Ticks</dt>
          <dd>{tick ?? "—"}</dd>
        </div>
        <div>
          <dt>Est. bars</dt>
          <dd>{bar}</dd>
        </div>
        <div>
          <dt>Est. sec</dt>
          <dd>{time}</dd>
        </div>
      </dl>
    </div>
  );
}

// Divisions mark distance, not individual clips. Keep the static grid out
// of the slider's update path so only the fill and cursor move on drag.
const graduations = Array.from(
  { length: 65 },
  (_, i) => `M${i * 5} 1v${i % 8 === 0 ? 11 : i % 4 === 0 ? 7 : 3}`,
).join("");
const columns = Array.from({ length: 33 }, (_, i) => `M${i * 10} 61V29l10 -10`);
const majorGrid = columns.filter((_, i) => i % 4 === 0).join("");
const minorGrid = columns.filter((_, i) => i % 4 !== 0).join("");

function SpanGrid({ fraction }: { readonly fraction: number }) {
  const x = 320 * fraction;
  return (
    <svg
      className="pattern-span__grid"
      aria-hidden="true"
      viewBox="0 0 320 78"
      preserveAspectRatio="none"
      fill="none"
    >
      <path d={graduations} stroke="var(--muted)" />
      <path d="M0 29H320V61H0Z" fill="currentColor" fillOpacity=".06" />
      <rect
        y="29"
        width={x}
        height="32"
        fill="currentColor"
        fillOpacity=".21"
      />
      <path
        d="M0 29L10 19H330L320 29ZM320 29L330 19V51L320 61Z"
        fill="currentColor"
        fillOpacity=".12"
        stroke="currentColor"
      />
      <path d={majorGrid} stroke="currentColor" />
      <path d={minorGrid} stroke="currentColor" opacity=".35" />
      <path d="M0 29H320V61H0Z" stroke="currentColor" />
      <path
        d="M0 37H320M0 45H320M0 53H320M5 24H325"
        stroke="currentColor"
        opacity=".35"
      />
      <path d="M0 70H320" stroke="var(--guide)" strokeDasharray="2 3" />
      <path
        transform={`translate(${x} 0)`}
        d="M-6 0H6V7L1 12V75H-1V12L-6 7Z"
        fill="var(--signal)"
      />
    </svg>
  );
}
