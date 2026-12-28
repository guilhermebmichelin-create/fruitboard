import { memo } from "react";
import { graphicSeed } from "../app/graphicSeed";

// A drawing hint from the saved text only. Never used as a classification,
// vendor match or installation check.
function drawing(label: string) {
  if (/osc|wave|phase/i.test(label)) return "oscillator";
  if (/sampl|drum|pad|fpc|slicer|beat/i.test(label)) return "pads";
  if (/synth|keys|piano|organ|bass|sytrus|harmor|serum|flex/i.test(label))
    return "keys";
  if (/verb|space|room|hall/i.test(label)) return "space";
  if (/delay|echo|tape/i.test(label)) return "tape";
  if (/equal|eq|compress|limit|filter|mix/i.test(label)) return "mixer";
  return "rack";
}
const colors = {
  oscillator: "idea",
  pads: "mix",
  keys: "sketch",
  space: "finalized",
  tape: "arrangement",
  mixer: "idea",
  rack: "sketch",
} as const;
const range = (n: number) => Array.from({ length: n }, (_, i) => i);
export const PluginModel = memo(function PluginModel({
  name,
  identity,
}: {
  name: string;
  identity: string;
}) {
  const kind = drawing(name),
    seed = graphicSeed(identity);
  const hot = "var(--paper)";
  const panel = "var(--recess)";
  return (
    <svg
      className="plugin-model"
      data-model={kind}
      style={{ color: "var(--stage-" + colors[kind] + ")" }}
      aria-hidden="true"
      viewBox="0 0 84 74"
      stroke="currentColor"
      strokeWidth="1.1"
      strokeLinejoin="round"
      fill="none"
    >
      {kind === "oscillator" ? (
        <>
          {range(9).map((i) => (
            <path
              key={i}
              className="osc-line"
              style={{ animationDelay: i * 32 + "ms" }}
              transform={`translate(${3 + i * 2} ${41 - i * 2.75})`}
              d={`M0 0C10 -${24 + (seed % 11)} 20 -26 29 0S50 ${24 - (seed % 10)} 58 0`}
            />
          ))}
          <path d="m5 52 42 17 32-17M47 65v7" opacity=".45" />
        </>
      ) : kind === "space" ? (
        <>
          {range(9).map((i) => (
            <ellipse
              key={i}
              className="osc-line"
              style={{ animationDelay: i * 40 + "ms" }}
              cx={19 + i * 5.7}
              cy={45 - i * 2.3}
              rx="13"
              ry="24"
              transform={`rotate(-26 ${19 + i * 5.7} ${45 - i * 2.3})`}
            />
          ))}
        </>
      ) : kind === "rack" ? (
        range(3).map((i) => (
          <g key={i} transform={`translate(2 ${34 - i * 15})`}>
            <path d="M4 16 31 4l45 13v13L49 42 4 29z" fill={panel} />
            <path d="m4 16 45 13 27-12M49 29v13m5-6 17-8" />
            <path d="m10 24 21 6" strokeWidth="3" opacity=".6" />
            <circle
              cx={16 + ((seed + i * 7) % 16)}
              cy={26 + ((seed + i * 7) % 16) * 0.28}
              r="1"
              fill={hot}
              stroke={hot}
            />
            <ellipse cx="40" cy="32" rx="3" ry="3.2" />
          </g>
        ))
      ) : (
        <>
          <path d="M4 34 34 7l46 21v12L50 67 4 46Z" fill={panel} />
          <path d="M4 34 50 55l30-27M50 55v12m6-10 18-16M10 41l14 6m12 5 7 3" />
          <g className="module-face">
            <g transform="matrix(.82 .375 -.68 .61 34 7)" strokeWidth="1.4">
              <rect width="56" height="44" fill={panel} />
              {kind === "keys" ? (
                <>
                  <path d="M4 40V18h48v22zM4 5h18v8H4z" />
                  {range(7).map((i) => (
                    <path key={i} d={`M${10 + i * 6} 18v22`} />
                  ))}
                  {[10, 16, 28, 34, 40].map((x) => (
                    <path key={x} d={`M${x} 18v13`} strokeWidth="3.6" />
                  ))}
                  {[29, 38, 47].map((x) => (
                    <circle key={x} cx={x} cy="9" r="3" />
                  ))}
                  <path d="M6 10h3l3-3 2 4 3-2h3" stroke={hot} />
                </>
              ) : kind === "pads" ? (
                <>
                  {range(12).map((i) => (
                    <rect
                      key={i}
                      x={4 + (i % 4) * 10}
                      y={6 + Math.floor(i / 4) * 11}
                      width="8"
                      height="9"
                      fill={(seed + i) % 5 === 0 ? "currentColor" : "none"}
                    />
                  ))}
                  {range(3).map((i) => (
                    <circle key={i} cx="49" cy={10 + i * 11} r="3" />
                  ))}
                </>
              ) : kind === "tape" ? (
                <>
                  {[16, 40].map((x) => (
                    <g key={x}>
                      <circle cx={x} cy="16" r="10" />
                      <circle cx={x} cy="16" r="4" />
                    </g>
                  ))}
                  <path d="M8 22 16 34h24l8-12M21 30h14v8H21z" />
                </>
              ) : (
                range(6).map((i) => (
                  <g key={i}>
                    <circle cx={8 + 8 * i} cy="7" r="2.2" />
                    <path d={`M${8 + 8 * i} 13v26`} />
                    <rect
                      x={5 + 8 * i}
                      y={14 + ((i * 7 + seed) % 19)}
                      width="6"
                      height="4"
                      fill={i === 1 ? hot : panel}
                    />
                  </g>
                ))
              )}
            </g>
          </g>
        </>
      )}
    </svg>
  );
});
