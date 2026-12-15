import type { ReactNode } from "react";

interface BoardSvgProps {
  readonly className?: string | undefined;
  readonly strokeWidth?: number | string;
  readonly focusable?: number | string | boolean;
  readonly "aria-hidden"?: boolean | "true" | "false";
}

function BoardSvg({
  className,
  children,
}: {
  readonly className?: string | undefined;
  readonly children: ReactNode;
}) {
  return (
    <svg
      aria-hidden="true"
      className={className}
      focusable="false"
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.5}
      strokeLinecap="square"
      strokeLinejoin="miter"
    >
      {children}
    </svg>
  );
}

/** Board navigation mark: three parallel open stage frames. */
export function BoardFramesIcon({ className }: BoardSvgProps) {
  return (
    <BoardSvg className={className}>
      <path d="M1.5 2.5 H5.5 V13.5 H1.5" />
      <path d="M6.5 2.5 H10.5 V13.5 H6.5" />
      <path d="M11.5 2.5 H14.5 V13.5 H11.5" />
    </BoardSvg>
  );
}

/** Board search mark: a square inspection frame with a diagonal stem. */
export function SearchFrameIcon({ className }: BoardSvgProps) {
  return (
    <BoardSvg className={className}>
      <rect x="2" y="2" width="8.5" height="8.5" />
      <path d="M8.5 8.5 L14.5 14.5" />
    </BoardSvg>
  );
}

/** Board advance mark: a shaft ending at the next vertical tick. */
export function AdvanceShaftIcon({ className }: BoardSvgProps) {
  return (
    <BoardSvg className={className}>
      <path d="M1.5 8 H10.5" />
      <path d="M8 5.5 L10.5 8 L8 10.5" />
      <path d="M13.5 4.5 V11.5" />
    </BoardSvg>
  );
}

/** Board disconnected mark: a stepped folder with a projected back edge. */
export function SteppedFolderIcon({ className }: BoardSvgProps) {
  return (
    <BoardSvg className={className}>
      <path d="M4 6.5 V4 H11.5 L13 5.5" />
      <path d="M1.5 6.5 H9 L10.5 8 V13.5 H1.5 Z" />
    </BoardSvg>
  );
}

/** Board freshness mark: an amber double tick for attention states. */
export function FreshnessTicksIcon({ className }: BoardSvgProps) {
  return (
    <BoardSvg className={className}>
      <path d="M4.5 3.5 V12.5" />
      <path d="M3 3.5 H6" />
      <path d="M3 12.5 H6" />
      <path d="M10.5 3.5 V12.5" />
      <path d="M9 3.5 H12" />
      <path d="M9 12.5 H12" />
    </BoardSvg>
  );
}

/** Board presence mark: a broken end tick for missing files. */
export function MissingTickIcon({ className }: BoardSvgProps) {
  return (
    <BoardSvg className={className}>
      <path d="M2.5 9 L6.5 12.5" />
      <path d="M9.5 9.5 L13.5 3.5" />
    </BoardSvg>
  );
}
