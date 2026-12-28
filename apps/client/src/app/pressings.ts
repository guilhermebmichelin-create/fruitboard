import { type CSSProperties } from "react";

export const presses = [
  ["#081622", "#62c5ff", "#ff438a"],
  ["#153b30", "#faf1d5", "#d5ff68"],
  ["#f38a94", "#20172f", "#68d8c2"],
  ["#160e22", "#ceb3ff", "#a376ff"],
  ["#eee7d8", "#161921", "#ff542a"],
  ["#0d151c", "#ff8f45", "#94c9ff"],
] as const;
export function ink(variant: number): CSSProperties {
  const [paper, line, spot] = presses[variant % presses.length]!;
  return {
    "--sleeve": paper,
    "--print": line,
    "--label": spot,
  } as CSSProperties;
}
