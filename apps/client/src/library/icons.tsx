import type { ReactNode } from "react";

export interface LibraryIconProps {
  readonly className?: string | undefined;
}

function LibrarySvg({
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

/** Library index mark: stacked open project frames with a projected corner. */
export function LibraryIndexIcon({ className }: LibraryIconProps) {
  return (
    <LibrarySvg className={className}>
      <path d="M2 4.5 H10.5 V13.5 H2 Z" />
      <path d="M4.5 2.5 H12.5 V10.5" />
      <path d="M12.5 2.5 L14.5 0.5" />
      <path d="M14.5 0.5 V3.5" />
    </LibrarySvg>
  );
}

/** Project file mark: one sheet with a projected top-right wireframe edge. */
export function ProjectFileIcon({ className }: LibraryIconProps) {
  return (
    <LibrarySvg className={className}>
      <path d="M2.5 2.5 H10.5 V13.5 H2.5 Z" />
      <path d="M10.5 2.5 L13.5 5.5 H10.5" />
      <path d="M4.5 7.5 H8.5" />
      <path d="M4.5 10 H8.5" />
    </LibrarySvg>
  );
}

/** Scan root mark: stepped folder with a projected back edge. */
export function FolderFrameIcon({ className }: LibraryIconProps) {
  return (
    <LibrarySvg className={className}>
      <path d="M4 6.5 V4 H11.5 L13 5.5" />
      <path d="M1.5 6.5 H9 L10.5 8 V13.5 H1.5 Z" />
    </LibrarySvg>
  );
}

/** Search mark: square inspection frame with diagonal stem. */
export function SearchFrameIcon({ className }: LibraryIconProps) {
  return (
    <LibrarySvg className={className}>
      <rect x="2" y="2" width="8.5" height="8.5" />
      <path d="M8.5 8.5 L14.5 14.5" />
    </LibrarySvg>
  );
}

/** Empty search mark: stepped folder with an inspection stem. */
export function FolderSearchIcon({ className }: LibraryIconProps) {
  return (
    <LibrarySvg className={className}>
      <path d="M4 6 V3.5 H9.5 L11 5" />
      <path d="M1.5 6 H8 L9.5 7.5 V13.5 H1.5 Z" />
      <path d="M10.5 10.5 L14.5 14.5" />
      <rect x="9.5" y="8.5" width="4" height="4" />
    </LibrarySvg>
  );
}

/** Sort mark: three dimension lines with end ticks. */
export function SortTicksIcon({ className }: LibraryIconProps) {
  return (
    <LibrarySvg className={className}>
      <path d="M2 3.5 H14" />
      <path d="M2 3.5 V5.5" />
      <path d="M2 8 H11" />
      <path d="M2 8 V10" />
      <path d="M2 12.5 H7.5" />
      <path d="M2 12.5 V14.5" />
    </LibrarySvg>
  );
}

/** Plugin mark: open frame with two saved signal bars. */
export function PluginSignalIcon({ className }: LibraryIconProps) {
  return (
    <LibrarySvg className={className}>
      <path d="M2 3 H14 V12 H2" />
      <path d="M5 9.5 V7" />
      <path d="M8 10.5 V5.5" />
      <path d="M11 9 V6.5" />
    </LibrarySvg>
  );
}

/** Scan mark: corner brackets and a measured scan line. */
export function ScanFrameIcon({ className }: LibraryIconProps) {
  return (
    <LibrarySvg className={className}>
      <path d="M2.5 5.5 V2.5 H5.5" />
      <path d="M10.5 2.5 H13.5 V5.5" />
      <path d="M13.5 10.5 V13.5 H10.5" />
      <path d="M5.5 13.5 H2.5 V10.5" />
      <path d="M4 8 H12" />
    </LibrarySvg>
  );
}

/** Present mark: open frame with a completed tick. */
export function PresentFrameIcon({ className }: LibraryIconProps) {
  return (
    <LibrarySvg className={className}>
      <path d="M2 2.5 H14 V13.5 H2 Z" />
      <path d="M4.5 8.5 L7 11 L11.5 5.5" />
    </LibrarySvg>
  );
}

/** Missing mark: broken end tick with a disconnected frame edge. */
export function MissingFrameIcon({ className }: LibraryIconProps) {
  return (
    <LibrarySvg className={className}>
      <path d="M2 2.5 H9.5" />
      <path d="M12.5 2.5 H14 V13.5 H2 V5" />
      <path d="M4.5 9.5 L7 12" />
      <path d="M9.5 9 L12 5" />
    </LibrarySvg>
  );
}

/** Unavailable root mark: open frame with a measured slash. */
export function UnavailableFrameIcon({ className }: LibraryIconProps) {
  return (
    <LibrarySvg className={className}>
      <path d="M2 3 H14 V13 H2 Z" />
      <path d="M4 11 L12 5" />
      <path d="M12 2 L14 0" />
      <path d="M14 0 V2" />
    </LibrarySvg>
  );
}

/** Cancel mark: open frame with a measured cross. */
export function CancelFrameIcon({ className }: LibraryIconProps) {
  return (
    <LibrarySvg className={className}>
      <path d="M2 2.5 H14 V13.5 H2 Z" />
      <path d="M5 5.5 L11 10.5" />
      <path d="M11 5.5 L5 10.5" />
    </LibrarySvg>
  );
}

/** Alert mark: open frame with an exclamation tick. */
export function AlertFrameIcon({ className }: LibraryIconProps) {
  return (
    <LibrarySvg className={className}>
      <path d="M2 2.5 H14 V13.5 H2 Z" />
      <path d="M8 5 V9.5" />
      <path d="M8 11.5 V11.75" />
    </LibrarySvg>
  );
}

/** Freshness mark: amber double tick for attention states. */
export function FreshnessTicksIcon({ className }: LibraryIconProps) {
  return (
    <LibrarySvg className={className}>
      <path d="M4.5 3.5 V12.5" />
      <path d="M3 3.5 H6" />
      <path d="M3 12.5 H6" />
      <path d="M10.5 3.5 V12.5" />
      <path d="M9 3.5 H12" />
      <path d="M9 12.5 H12" />
    </LibrarySvg>
  );
}

/** Refresh mark: open frame with a return tick. */
export function RefreshFrameIcon({ className }: LibraryIconProps) {
  return (
    <LibrarySvg className={className}>
      <path d="M13 5.5 V2.5 H10" />
      <path d="M12.5 3.5 C11.5 2 9.5 1.5 8 1.5 C4.5 1.5 2 4.2 2 8 C2 11.8 4.5 14.5 8 14.5 C10.5 14.5 12.6 13.2 13.5 11" />
      <path d="M8 14.5 V12.5" />
    </LibrarySvg>
  );
}

/** Disclosure mark: a measured V hinge. */
export function DisclosureIcon({ className }: LibraryIconProps) {
  return (
    <LibrarySvg className={className}>
      <path d="M3.5 6 L8 10.5 L12.5 6" />
    </LibrarySvg>
  );
}

/** Previous mark: shaft ending at the left vertical tick. */
export function PreviousTickIcon({ className }: LibraryIconProps) {
  return (
    <LibrarySvg className={className}>
      <path d="M14.5 8 H5.5" />
      <path d="M8 5.5 L5.5 8 L8 10.5" />
      <path d="M2.5 4.5 V11.5" />
    </LibrarySvg>
  );
}

/** Next mark: shaft ending at the right vertical tick. */
export function NextTickIcon({ className }: LibraryIconProps) {
  return (
    <LibrarySvg className={className}>
      <path d="M1.5 8 H10.5" />
      <path d="M8 5.5 L10.5 8 L8 10.5" />
      <path d="M13.5 4.5 V11.5" />
    </LibrarySvg>
  );
}

/** Project timeline section mark. */
export function TimelineFrameIcon({ className }: LibraryIconProps) {
  return (
    <LibrarySvg className={className}>
      <path d="M2 3 H14 V13 H2 Z" />
      <path d="M2 6.5 H14" />
      <path d="M5 6.5 V10" />
      <path d="M8 6.5 V11.5" />
      <path d="M11 6.5 V9" />
    </LibrarySvg>
  );
}

/** Channels and instruments section mark. */
export function ChannelsFrameIcon({ className }: LibraryIconProps) {
  return (
    <LibrarySvg className={className}>
      <path d="M2 3 H14 V13 H2 Z" />
      <path d="M5 6 V10" />
      <path d="M8 5 V11" />
      <path d="M11 6 V10" />
      <path d="M4 8 H6" />
      <path d="M10 8 H12" />
    </LibrarySvg>
  );
}

/** Patterns and notes section mark. */
export function PatternsFrameIcon({ className }: LibraryIconProps) {
  return (
    <LibrarySvg className={className}>
      <path d="M2 3 H14 V13 H2 Z" />
      <path d="M2 8 H14" />
      <path d="M5 3 V8" />
      <path d="M8 3 V8" />
      <path d="M11 3 V8" />
      <path d="M8 8 V13" />
    </LibrarySvg>
  );
}

/** Automation section mark: a measured step envelope. */
export function AutomationFrameIcon({ className }: LibraryIconProps) {
  return (
    <LibrarySvg className={className}>
      <path d="M2 3 H14 V13 H2 Z" />
      <path d="M3.5 10.5 H6 V7 H9 V4.5 H12.5" />
      <path d="M12.5 4.5 V6" />
    </LibrarySvg>
  );
}

/** Mixer inserts section mark: two vertical fader tracks. */
export function MixerFrameIcon({ className }: LibraryIconProps) {
  return (
    <LibrarySvg className={className}>
      <path d="M2 3 H14 V13 H2 Z" />
      <path d="M5.5 4.5 V11.5" />
      <path d="M4 6 H7" />
      <path d="M10.5 4.5 V11.5" />
      <path d="M9 9.5 H12" />
    </LibrarySvg>
  );
}

/** Samples and plugins section mark: open waveform frame. */
export function SamplesFrameIcon({ className }: LibraryIconProps) {
  return (
    <LibrarySvg className={className}>
      <path d="M2 3 H14 V13 H2 Z" />
      <path d="M3.5 8 H5 L6 5.5 L7.5 10.5 L9 6.5 L10 9.5 L11 8 H12.5" />
    </LibrarySvg>
  );
}

/** Future section mark: empty projected frame. */
export function PlaceholderFrameIcon({ className }: LibraryIconProps) {
  return (
    <LibrarySvg className={className}>
      <path d="M2 3 H12 V13 H2 Z" />
      <path d="M12 3 L14 1 V11" />
      <path d="M14 1 H4" />
    </LibrarySvg>
  );
}

/** Open project mark: arrow leaving a projected frame. */
export function OpenProjectIcon({ className }: LibraryIconProps) {
  return (
    <LibrarySvg className={className}>
      <path d="M7 2.5 H2.5 V13.5 H13.5 V9" />
      <path d="M9 2.5 H13.5 V7" />
      <path d="M13.5 2.5 L6.5 9.5" />
    </LibrarySvg>
  );
}

/** Open folder mark: stepped folder with a projected back edge. */
export function OpenFolderIcon({ className }: LibraryIconProps) {
  return (
    <LibrarySvg className={className}>
      <path d="M4 6.5 V4 H11.5 L13 5.5" />
      <path d="M1.5 6.5 H9 L10.5 8 V13.5 H1.5 Z" />
      <path d="M6.5 10 L8.5 11.5 L11.5 8.5" />
    </LibrarySvg>
  );
}
