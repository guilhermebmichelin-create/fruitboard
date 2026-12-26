// Instrument families are illustrated from the instrument field only.
// These are symbols, not measured audio or the user's parameter settings.
export function InstrumentFigure({
  instrument,
}: {
  readonly instrument: string | null;
}) {
  return (
    <svg
      aria-hidden="true"
      className="instrument-figure"
      viewBox="0 0 96 68"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.45"
      strokeLinejoin="round"
      strokeLinecap="round"
    >
      <path
        d="M3 42 49 65 93 43M4 31 47 9 92 31"
        strokeDasharray="2 4"
        opacity=".48"
      />
      {instrument === null ? (
        <Unidentified />
      ) : instrument === "Sampler" ? (
        <PadBank />
      ) : instrument === "3x Osc" ? (
        <Oscillators />
      ) : (
        <Keyboard />
      )}
    </svg>
  );
}

function Oscillators() {
  return (
    <>
      <path d="m9 38 38 19 40-20v6L47 63 9 44zM47 57v6" />
      {[0, 1, 2].map((i) => (
        <g key={i} transform={`translate(0 ${i * 10})`}>
          <path d="M9 18 49 1l38 17-40 19z" fill="var(--deck)" />
          <path
            d="M18 18 48 5l30 13-31 14zM32 12l30 13M32 25l31-13"
            opacity=".45"
          />
          <path
            className="instrument-trace"
            d="M24 18c8 0 7-9 14-9s11 17 19 17 7-8 15-8"
            strokeWidth="2.1"
          />
        </g>
      ))}
    </>
  );
}

function PadBank() {
  return (
    <>
      <path
        d="M6 29 48 7l42 22v10L48 61 6 39ZM6 29l42 22 42-22M48 51v10"
        fill="currentColor"
        fillOpacity=".06"
      />
      <path d="m12 37 8 4m3 1.5 2 1m40 3 18-9" />
      <g transform="matrix(1 .52 -1 .52 48 10)">
        {Array.from({ length: 16 }, (_, i) => (
          <rect
            className="instrument-pad"
            x={(i % 4) * 9.5}
            y={Math.floor(i / 4) * 9.5}
            width="7"
            height="7"
            rx="1"
            key={i}
            fill="currentColor"
            fillOpacity=".2"
          />
        ))}
      </g>
    </>
  );
}

function Keyboard() {
  return (
    <>
      <path d="m5 36 55-28 31 16v9L36 61 5 45zM5 36l31 16 55-28M36 52v9M14 41l55-28" />
      <g transform="matrix(1 -.51 1 .51 15 40)">
        {Array.from({ length: 9 }, (_, i) => (
          <path d={`M${i * 6} 0v20`} key={i} />
        ))}
        {[1, 2, 4, 5, 6, 8].map((i) => (
          <rect
            key={i}
            x={i * 6 - 1.5}
            width="3"
            height="12"
            fill="currentColor"
          />
        ))}
      </g>
    </>
  );
}

function Unidentified() {
  return (
    <>
      <path
        d="M16 23 48 7l32 16v21L48 60 16 44zM48 39v21"
        strokeDasharray="4 4"
      />
      <path d="m16 23 32 16 32-16M43 20c0-6 12-6 12 0 0 4-7 3-7 7m0 3v.5" />
    </>
  );
}
