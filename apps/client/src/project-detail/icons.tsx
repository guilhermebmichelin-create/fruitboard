/**
 * Custom-drawn 16 x 16 section glyphs for Project Detail. Every glyph uses
 * 1.5-unit strokes, square caps, and `currentColor`, and is decorative
 * (`aria-hidden`): the visible text label beside each glyph carries the
 * meaning.
 */
export type ProjectDetailIconKind =
  | "header"
  | "metadata"
  | "versions"
  | "dependencies"
  | "exports"
  | "tasks"
  | "timeline";

const PATHS: Readonly<Record<ProjectDetailIconKind, readonly string[]>> = {
  // Three parallel open frames, the header family from the Board design.
  header: ["M5 2 H13 V12 H5 Z", "M3 5 H11 V15 H3 Z", "M3 15 H5 M11 15 H13"],
  // Square inspection frame with a diagonal stem.
  metadata: ["M2 2 H11 V11 H2 Z", "M11 11 L14 14", "M11 8 H14 V11"],
  // Two offset file frames sharing one edge.
  versions: ["M2 5 H9 V14 H2 Z", "M7 2 H14 V11 H9"],
  // Three nodes joined by one measured link line.
  dependencies: [
    "M2 5 H6 V9 H2 Z",
    "M10 2 H14 V6 H10 Z",
    "M10 10 H14 V14 H10 Z",
    "M6 7 H10 M6 12 H10",
  ],
  // Three measured export bars with a baseline tick.
  exports: [
    "M2 4 V12",
    "M5 2 V12",
    "M8 6 V12",
    "M11 3 V12",
    "M14 7 V12",
    "M1 13 H15",
  ],
  // Square cell with a check shaft meeting the next vertical tick.
  tasks: ["M2 3 H10 V13 H2 Z", "M4 8 L6.5 10.5 L10 5", "M13 3 V13"],
  // Vertical rail with three tick marks at measured intervals.
  timeline: ["M5 2 V14", "M5 4 H13", "M5 8 H11", "M5 12 H13"],
};

export function ProjectDetailIcon({
  kind,
}: {
  readonly kind: ProjectDetailIconKind;
}) {
  return (
    <svg
      aria-hidden="true"
      className="project-detail-icon"
      focusable="false"
      height="16"
      viewBox="0 0 16 16"
      width="16"
    >
      {PATHS[kind].map((d) => (
        <path
          d={d}
          fill="none"
          key={d}
          stroke="currentColor"
          strokeLinecap="square"
          strokeLinejoin="miter"
          strokeWidth="1.5"
        />
      ))}
    </svg>
  );
}

export const ProjectDetailGlyph = ProjectDetailIcon;

/**
 * The approved projected corner, drawn once inside a section rule: a front
 * edge, a corner projected 4 px right and 4 px up, a 12 px return, and a
 * 4 px vertical end tick. Color is applied by the caller only where it
 * carries meaning (stage accent, danger, warning).
 */
export function ProjectDetailCorner({
  className = "",
  tone,
}: {
  readonly className?: string;
  readonly tone?: "stage" | "danger" | "warning" | "neutral" | undefined;
}) {
  return (
    <svg
      aria-hidden="true"
      className={`project-detail-corner ${tone !== undefined ? `project-detail-corner--${tone}` : ""} ${className}`.trim()}
      focusable="false"
      height="8"
      viewBox="0 0 24 8"
      width="24"
    >
      <path
        d="M1 7 H7 L11 3 H23 M23 3 V7"
        fill="none"
        stroke="currentColor"
        strokeLinecap="square"
        strokeLinejoin="miter"
        strokeWidth="1"
      />
    </svg>
  );
}
