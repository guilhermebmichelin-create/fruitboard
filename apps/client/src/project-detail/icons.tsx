export {
  ProjectDetailGlyph,
  ProjectDetailIcon,
  type ProjectDetailIconKind,
} from "../icons";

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
