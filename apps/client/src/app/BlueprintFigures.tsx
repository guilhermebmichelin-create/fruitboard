import type { PrimaryTabId } from "./navigation";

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
      {route === "board" &&
        [12, 28, 42].map((h, i) => (
          <g key={i} transform={`translate(${5 + i * 19} ${38 + i * 5})`}>
            <path
              d={`M0 0v-${h}l10-5 12 6v${h}l-10 5Z M0 -${h}l12 6 10-5M12 6v-${h}`}
              fill="var(--deck)"
            />
            {i === 2 && (
              <path d={`M0 -${h}l10-5 12 6-10 5Z`} stroke="var(--result)" />
            )}
          </g>
        ))}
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
        <g>
          <path d="m9 38 25-13 25 13-25 13ZM9 38v7l25 13 25-13v-7M34 51v7" />
          <path d="M21 16v18a13 7 0 0 0 26 0V16" fill="var(--deck)" />
          <ellipse cx="34" cy="16" rx="13" ry="7" fill="var(--deck)" />
          <path d="M29 16V4m10 12V4" stroke="var(--signal)" strokeWidth="3" />
        </g>
      )}
      {route === "releases" && (
        <g>
          <circle cx="36" cy="32" r="27" />
          <circle cx="36" cy="32" r="22" />
          <circle cx="36" cy="32" r="13" />
          <circle cx="36" cy="32" r="5" stroke="var(--signal)" />
          <path d="M36 5v11m0 32v11M9 32h11m32 0h11" />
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
