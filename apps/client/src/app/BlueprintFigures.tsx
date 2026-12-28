import type { PrimaryTabId } from "./navigation";

function ProductionBoardFigure() {
  // One axonometric projection for all three lanes. The (4, 6) depth
  // offset projects straight down, including at the right-hand corners.
  return (
    <g
      transform="matrix(.66 .33 -.44 .495 24.3 6)"
      strokeWidth="2"
      strokeLinecap="round"
    >
      {["idea", "sketch", "finalized"].map((stage, index) => (
        <g
          key={stage}
          transform={`translate(${25 * index} 0)`}
          color={`var(--color-stage-${stage})`}
          stroke="currentColor"
        >
          <path
            d="M0 50l4 6h19V12l-4-6M19 50l4 6"
            strokeWidth="1.6"
            fill="currentColor"
            fillOpacity=".12"
          />
          <path d="M0 6h19v44H0z" fill="var(--deck)" strokeWidth="1.6" />
          <path d="M0 6V0h12l4 6Z" fill="currentColor" />
          <rect x="3.5" y="13" width="12" height="10" rx="1.2" />
          <path d="M6.5 17h5" />
          {stage === "idea" && (
            <>
              <rect x="3.5" y="29" width="12" height="10" rx="1.2" />
              <path d="M6.5 33h5" />
            </>
          )}
          {stage === "finalized" && (
            <path d="M3.5 34h12m-5-5 5 5-5 5" strokeWidth="2.8" />
          )}
        </g>
      ))}
      <g
        className="board-figure-card"
        stroke="var(--color-stage-sketch)"
        fill="var(--color-stage-sketch)"
      >
        <rect x="28.5" y="29" width="12" height="10" rx="1.2" />
        <path d="M31.5 33h5" stroke="var(--deck)" />
      </g>
    </g>
  );
}

// Small orthographic studies for the different work areas.
export function SectionFigure({
  route,
}: {
  route: Exclude<PrimaryTabId, "home">;
}) {
  return (
    <svg
      className="section-figure"
      viewBox="0 0 72 64"
      stroke="currentColor"
      fill="none"
      strokeWidth="1.5"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      {route === "library" &&
        [0, 1, 2].map((i) => (
          <g key={i} transform={`translate(0 ${18 - i * 9})`}>
            <path d="M6 23 36 8l30 15-30 15Z" fill="var(--deck)" />
            <path d="M6 23v4l30 15 30-15v-4M36 38v4" fill="var(--deck)" />
            {i === 2 && (
              <path d="m20 23 16-8 16 8-16 8Z" stroke="var(--signal)" />
            )}
          </g>
        ))}
      {route === "board" && <ProductionBoardFigure />}
      {route === "preferences" &&
        [0, 1, 2].map((i) => (
          <g key={i} transform={`translate(4 ${18 + i * 17})`}>
            <path d="M0 0h64M0 -4v8m64-8v8" />
            <g transform={`translate(${[19, 47, 31][i]} 0)`} fill="var(--deck)">
              <path d="M-7-7h14v14H-7zM-7-7l4-4h14v14L7 7M7-7l4-4" />
              <path d="M0-5v10" stroke="var(--signal)" />
            </g>
          </g>
        ))}
      {route === "plugins" && (
        <g transform="matrix(.9 .22 -.43 .67 21 8)">
          <path
            d="M0 0h53v46H0z M0 46v7h53v-7 M53 53l3-3V4L53 0"
            fill="var(--deck)"
          />
          <path d="M4 5h18v11H4zM6 11h3l2-3 3 5 2-2h4" stroke="var(--signal)" />
          {[28, 37, 46].map((x) => (
            <circle key={x} cx={x} cy="10" r="3" />
          ))}
          <path d="M4 21h45v21H4z" />
          {Array.from({ length: 8 }, (_, i) => (
            <path key={i} d={`M${9 + i * 5} 21v21`} />
          ))}
          {[9, 14, 24, 29, 34, 44].map((x) => (
            <path key={x} d={`M${x} 21v12`} strokeWidth="3.5" />
          ))}
        </g>
      )}
      {route === "releases" && (
        <g>
          <g className="release-disc">
            <circle cx="47" cy="32" r="22" fill="var(--deck)" />
            <path d="M48 14a18 18 0 0 1 17 16M49 18a14 14 0 0 1 12 10M64 38a18 18 0 0 1-15 12M60 38a14 14 0 0 1-11 8" />
            <circle
              cx="47"
              cy="32"
              r="7.5"
              fill="var(--signal)"
              stroke="none"
            />
            <circle cx="47" cy="32" r="2" fill="var(--deck)" stroke="none" />
          </g>
          <g transform="skewY(-7) translate(3 12)" fill="var(--deck)">
            <path d="M0 0h37v46H0zM4 0v46M37 0l2.5 2v43L37 46" />
            <path
              d="M9 34v-3m4 3V20m4 14V12m4 22V24m4 10V17m4 17V10m4 24V22"
              strokeWidth="2"
            />
          </g>
        </g>
      )}
    </svg>
  );
}

export function TapeDeck({ progress = 0 }: { progress?: number }) {
  // Tape length is proportional to the area wound around each hub.
  const radius = (fraction: number) =>
    Math.sqrt(19 ** 2 + (39 ** 2 - 19 ** 2) * fraction);
  return (
    <svg
      aria-hidden="true"
      className="tape-deck"
      viewBox="0 0 300 118"
      stroke="currentColor"
      fill="none"
      strokeWidth="1.5"
    >
      <path
        d="m34 83 69 22h94l69-22M97 99l-2 11h110l-2-11"
        stroke="var(--guide)"
      />
      {[66, 234].map((x, i) => (
        <g key={x} transform={`translate(${x} 50)`}>
          <circle r="44" />
          <circle
            r={radius(i === 0 ? 1 - progress : progress)}
            stroke="var(--blueprint)"
          />
          <g
            className="reel-spokes"
            style={{
              transform:
                "rotate(" +
                (i === 0 ? 39 - radius(1 - progress) : radius(progress) - 19) *
                  90 +
                "deg)",
            }}
          >
            {[0, 120, 240].map((a) => (
              <path key={a} d="M0 -16v-21" transform={`rotate(${a})`} />
            ))}
            <circle r="15" />
            <circle r="8" />
            <circle r="3" fill="currentColor" />
          </g>
        </g>
      ))}
      <path
        d="M110 50h19l6-10 6 26 8-36 8 30 7-10h26M150 96v17"
        stroke="var(--signal)"
        strokeWidth="2"
      />
      <path d="M10 115h280" stroke="var(--rule)" />
      <path d={`M10 115h${280 * progress}`} stroke="var(--result)" />
    </svg>
  );
}
