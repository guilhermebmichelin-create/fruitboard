import { memo } from "react";
import {
  displayBoardStageLabel,
  type BoardProject,
  type BoardStage,
} from "./contracts";
import { customStageStyle } from "./stageColor";

// Orthographic height field above a dotted reference plane. The central
// vertex is exactly the stage mean, from flat (0%) to full height (100%).
function mesh(height: number) {
  const lines: string[] = [];
  const points = Array.from({ length: 13 }, (_, i) => i - 6);
  for (const axis of [0, 1]) {
    for (const a of points) {
      lines.push(
        points
          .map((b) => {
            const [x, z] = axis === 0 ? [a, b] : [b, a];
            const h =
              height *
              Math.cos((x * Math.PI) / 12) ** 4 *
              Math.cos((z * Math.PI) / 12) ** 4;
            return (
              (b === -6 ? "M" : "L") +
              (48 + (x - z) * 3.75) +
              " " +
              (50 + (x + z) * 1.55 - h).toFixed(2)
            );
          })
          .join(""),
      );
    }
  }
  return lines.join("");
}
const grid = mesh(0);
const Hill = memo(function Hill({ value }: { value: number | null }) {
  return (
    <svg
      viewBox="0 0 96 84"
      stroke="currentColor"
      fill="none"
      strokeWidth="0.85"
      aria-hidden="true"
    >
      <path
        d={grid}
        opacity=".48"
        strokeDasharray="0.6 3.46"
        strokeLinecap="round"
        transform="translate(0 11)"
      />
      <path
        d={grid}
        opacity=".32"
        strokeDasharray="0.6 3.46"
        strokeLinecap="round"
        transform="translate(0 6)"
      />
      <g className="terrain-surface">
        <path
          d={value === null ? grid : mesh(value * 0.42)}
          opacity={value === null ? 0.35 : 0.94}
        />
        {value !== null && (
          <circle cx="48" cy={50 - value * 0.42} r="2.2" fill="currentColor" />
        )}
      </g>
    </svg>
  );
});

export function ProgressTerrain({
  stages,
  range,
  groups,
  target,
  jump,
}: {
  stages: readonly BoardStage[];
  range: { start: number; size: number } | undefined;
  groups: ReadonlyMap<string, readonly BoardProject[]>;
  target: string | null;
  jump: (id: string) => void;
}) {
  return (
    <nav
      aria-label="Average progress of listed projects by stage"
      className="progress-terrain"
    >
      <span className="terrain-label">
        Avg. progress<small>Listed cards</small>
      </span>
      <div className="terrain-tracks" data-wide={range ? true : undefined}>
        {(range
          ? stages.slice(range.start, range.start + range.size)
          : stages
        ).map((stage) => {
          const cards = groups.get(stage.id) ?? [];
          const values = cards.flatMap((card) => card.progressPercent ?? []);
          const mean = values.length
            ? Math.round(values.reduce((a, b) => a + b, 0) / values.length)
            : null;
          const name = displayBoardStageLabel(stage, stages);
          const description =
            mean === null
              ? "No progress set"
              : `${mean}% average progress · ${values.length} of ${cards.length} listed`;
          return (
            <button
              type="button"
              key={stage.id}
              data-stage={stage.builtInKey}
              style={customStageStyle(stage, stages)}
              data-target={stage.id === target || undefined}
              aria-label={`Jump to ${name} ${mean === null ? "— " : ""}${description}`}
              title={`${name} · ${description}`}
              onClick={() => jump(stage.id)}
            >
              <Hill value={mean} />
              <span>
                <bdi>{name}</bdi>{" "}
                <strong>{mean === null ? "—" : mean + "%"}</strong>
              </span>
            </button>
          );
        })}
      </div>
    </nav>
  );
}
