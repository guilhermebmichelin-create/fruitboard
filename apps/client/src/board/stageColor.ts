import type { CSSProperties } from "react";
import type { BoardStage } from "./contracts";

// Space custom hues around the wheel in ID order so renames and reordering
// don't shuffle the colors. The same stage list is available in each view.
export function customStageStyle(
  stage: BoardStage,
  stages: readonly BoardStage[],
) {
  if (stage.builtInKey !== null) return undefined;
  const index = stages.filter(
    (entry) => entry.builtInKey === null && entry.id < stage.id,
  ).length;
  const hue = (178 + index * 137.508) % 360;
  return {
    "--stage-color": `hsl(${hue.toFixed(2)} 76% 73%)`,
  } as CSSProperties & { "--stage-color": string };
}
