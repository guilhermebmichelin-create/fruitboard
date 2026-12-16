import type { ReactNode } from "react";

/**
 * Shared Fruitboard pictograms drawn on one 24 × 24 grid in `currentColor`.
 * Each drawing owns its stroke weight (normally 2) with round caps and joins.
 * Roots are decorative (`aria-hidden`, `focusable="false"`): visible labels,
 * button names and control state carry the meaning. See
 * docs/design/fruitboard-design-system-reference.md §6.
 */
export interface PictogramProps {
  readonly className?: string | undefined;
  readonly focusable?: number | string | boolean | undefined;
  readonly "aria-hidden"?: boolean | "true" | "false" | undefined;
}

function PictogramSvg({
  className,
  strokeWidth = 2,
  children,
}: {
  readonly className?: string | undefined;
  readonly strokeWidth?: number | undefined;
  readonly children: ReactNode;
}) {
  return (
    <svg
      aria-hidden="true"
      className={className}
      fill="none"
      focusable="false"
      stroke="currentColor"
      strokeLinecap="round"
      strokeLinejoin="round"
      strokeWidth={strokeWidth}
      viewBox="0 0 24 24"
    >
      {children}
    </svg>
  );
}

function paths(pathData: readonly string[]) {
  return pathData.map((d) => <path d={d} key={d} />);
}

/** Wordmark mark: a radius 7.5 fruit circle under a curved leaf, stroke 2.2. */
export function FruitIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className} strokeWidth={2.2}>
      <circle cx="11" cy="14" r="7.5" />
      <path d="M11 6Q13 1 20 2Q17 7 11 6Z" />
    </PictogramSvg>
  );
}

/** Home mark: a house outline under a roof chevron with a doorway. */
export function HomeIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <path d="M2 11 12 3l10 8M5 9v12h14V9M10 21v-7h4v7" />
    </PictogramSvg>
  );
}

/** Library mark: three spines, the last leaning, stroke 2.4. */
export function LibrarySpinesIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className} strokeWidth={2.4}>
      {paths(["M5.5 4v16", "M11 4v16", "M16.5 4.5 19 20"])}
    </PictogramSvg>
  );
}

/** Project mark: two solid note heads with stems and a slanted beam. */
export function ProjectNotesIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <ellipse
        cx="8"
        cy="17.3"
        fill="currentColor"
        rx="2.9"
        ry="2.2"
        stroke="none"
      />
      <ellipse
        cx="16.3"
        cy="15.3"
        fill="currentColor"
        rx="2.9"
        ry="2.2"
        stroke="none"
      />
      <path d="M10.7 16.8V6.5L19 4.5v10.3" />
    </PictogramSvg>
  );
}

/** Board mark: three top-aligned unequal columns with the middle filled. */
export function BoardColumnsIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <path d="M2 4h4v14H2zM18 4h4v10h-4z" />
      <rect fill="currentColor" height="17" width="4" x="10" y="4" />
    </PictogramSvg>
  );
}

/** Plugins mark: two prongs, a U body and a cable stub. */
export function PluginsPlugIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      {paths([
        "M9 3v5.5",
        "M15 3v5.5",
        "M7 8.5h10v4.5a5 5 0 0 1-10 0Z",
        "M12 18v3",
      ])}
    </PictogramSvg>
  );
}

/** Setup mark: three horizontal sliders with ring handles. */
export function SetupSlidersIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      {paths([
        "M3 6h5.4",
        "M13.6 6H21",
        "M3 12h9.4",
        "M17.6 12H21",
        "M3 18h2.4",
        "M10.6 18H21",
      ])}
      <circle cx="11" cy="6" r="2.6" />
      <circle cx="15" cy="12" r="2.6" />
      <circle cx="8" cy="18" r="2.6" />
    </PictogramSvg>
  );
}

/** Back mark: a left chevron, stroke 2.4. */
export function BackChevronIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className} strokeWidth={2.4}>
      <path d="M14.5 5 8 12l6.5 7" />
    </PictogramSvg>
  );
}

/** Forward mark: a right chevron mirroring Back, stroke 2.4. */
export function ForwardChevronIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className} strokeWidth={2.4}>
      <path d="M9.5 5 16 12l-6.5 7" />
    </PictogramSvg>
  );
}

/** Alert mark: a triangle with a stem and a solid dot. */
export function AlertTriangleIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <path d="M12 3.5 21 20H3Z" />
      <path d="M12 9.5v4.5" />
      <circle cx="12" cy="16.8" fill="currentColor" r="1.2" stroke="none" />
    </PictogramSvg>
  );
}

/** Search mark: radius 6.5 lens with a 45 degree handle, stroke 2.2. */
export function SearchIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className} strokeWidth={2.2}>
      <circle cx="10" cy="10" r="6.5" />
      <path d="M15 15 21 21" />
    </PictogramSvg>
  );
}

/** Folder mark: one tabbed folder with a horizontal lip. Also `root`. */
export function FolderIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <path d="M2 5h8l2 3h10v12H2ZM2 10h20" />
    </PictogramSvg>
  );
}

/** Folder search mark: tabbed folder beside the shared lens construction. */
export function FolderSearchIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <path d="M2 4.5h3.5l1.7 2.2H11v7.8H2ZM2 8.5h9" />
      <circle cx="17" cy="17" r="3.2" />
      <path d="M19.3 19.3 22 22" />
    </PictogramSvg>
  );
}

/** Scan mark: four corner brackets and one horizontal sweep line, stroke 2.2. */
export function ScanIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className} strokeWidth={2.2}>
      <path d="M3 8V3h5m8 0h5v5m0 8v5h-5m-8 0H3v-5m0-4h18" />
    </PictogramSvg>
  );
}

/** Play mark: a solid right-pointing triangle. */
export function PlayIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <path d="M6 3v18l15-9z" fill="currentColor" />
    </PictogramSvg>
  );
}

/** Stop mark: a solid square. */
export function StopIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <path d="M4 4h16v16H4z" fill="currentColor" />
    </PictogramSvg>
  );
}

/** Previous mark: a solid left triangle facing a separate end bar. */
export function PreviousIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <path d="M4 4v16" />
      <path d="M20 4v16L8 12z" fill="currentColor" />
    </PictogramSvg>
  );
}

/** Next mark: a solid right triangle facing a separate end bar. */
export function NextIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <path d="M20 4v16" />
      <path d="M4 4v16l12-8z" fill="currentColor" />
    </PictogramSvg>
  );
}

/** Advance mark: a horizontal shaft ending in a right chevron, stroke 2.2. */
export function AdvanceIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className} strokeWidth={2.2}>
      <path d="M3 12h16M13 6l6 6-6 6" />
    </PictogramSvg>
  );
}

/** Present mark: a complete tick, stroke 2.6. */
export function CheckIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className} strokeWidth={2.6}>
      <path d="M4 12l5 5L20 6" />
    </PictogramSvg>
  );
}

/** Missing mark: the same tick with a visible gap in its rising arm. */
export function MissingCheckIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className} strokeWidth={2.6}>
      <path d="M4 12l5 5 1-1M13 13 20 6" />
    </PictogramSvg>
  );
}

/** Freshness mark: two vertical measures with short end ticks. */
export function FreshnessTicksIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <path d="M7 4v16M17 4v16" />
      <path d="M4 4h6M4 20h6M14 4h6M14 20h6" />
    </PictogramSvg>
  );
}

/** Unavailable mark: an outlined frame crossed by a diagonal slash. */
export function UnavailableFrameIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <rect height="16" width="16" x="4" y="4" />
      <path d="M8 16 16 8" />
    </PictogramSvg>
  );
}

/** Cancel mark: a diagonal cross. */
export function CancelIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <path d="M6 6l12 12M18 6 6 18" />
    </PictogramSvg>
  );
}

/** Refresh mark: an open circular return ending in a right arrowhead. */
export function RefreshIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <path d="M19 12a7 7 0 1 1-7-7M9.2 2.2 12 5l-2.8 2.8" />
    </PictogramSvg>
  );
}

/** Disclosure mark: one downward hinge, rotated by CSS while expanded. */
export function DisclosureIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <path d="M6 9l6 6 6-6" />
    </PictogramSvg>
  );
}

const STAR_PATH =
  "M12 3.5 14.29 8.84 20.08 9.37 15.71 13.21 17 18.88 12 15.9 7 18.88 8.29 13.21 3.92 9.37 9.71 8.84Z";

/** Rating and favorite mark: one closed five-point contour, outline or filled. */
export function StarIcon({
  className,
  filled = false,
}: PictogramProps & { readonly filled?: boolean }) {
  return (
    <PictogramSvg className={className}>
      <path d={STAR_PATH} fill={filled ? "currentColor" : "none"} />
    </PictogramSvg>
  );
}

/** Move-up mark: a centered vertical shaft with an open upward head. */
export function MoveUpIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <path d="M12 19V5M6 11l6-6 6 6" />
    </PictogramSvg>
  );
}

/** Move-down mark: the reflected vertical shaft with an open downward head. */
export function MoveDownIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <path d="M12 5v14M6 13l6 6 6-6" />
    </PictogramSvg>
  );
}

/** Add mark: equal horizontal and vertical arms crossing at the center. */
export function AddIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <path d="M12 4v16M4 12h16" />
    </PictogramSvg>
  );
}

/** History mark: an open-rim clock with two hands and a short rim return. */
export function HistoryClockIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <path d="M19.73 9.93A8 8 0 1 1 17.66 6.34" />
      <path d="M17.66 6.34 15.96 8.04" />
      <path d="M12 7.5V12l3.5 2.2" />
    </PictogramSvg>
  );
}

/** File mark: a folded sheet carrying two text rules. */
export function ProjectFileIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <path d="M5 3h8.5L19 8.5V21H5Z" />
      <path d="M13.5 3v5.5H19" />
      <path d="M9 13h6M9 17h6" />
    </PictogramSvg>
  );
}

/** Sort mark: three shortening rules with left end ticks. */
export function SortIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <path d="M4 5h16M4 12h11M4 19h6" />
      <path d="M4 5v3M4 12v3M4 19v3" />
    </PictogramSvg>
  );
}

/** Open project mark: a diagonal shaft leaving an open frame corner. */
export function OpenProjectIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <path d="M10 4H4v16h16v-6" />
      <path d="M12 12 20 4" />
      <path d="M15 4h5v5" />
    </PictogramSvg>
  );
}

/** Timeline scale mark: a ruled date scale with measured ticks. */
export function TimelineScaleIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <path d="M3 9h18" />
      <path d="M6 9v4M10 9v6M14 9v4M18 9v6" />
    </PictogramSvg>
  );
}

/** Channels mark: three vertical channel lines with short cross ticks. */
export function ChannelsIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <path d="M6 4v16M12 4v16M18 4v16" />
      <path d="M4 9h4M10 14h4M16 8h4" />
    </PictogramSvg>
  );
}

/** Patterns mark: one divided pattern grid. */
export function PatternsIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <rect height="16" width="16" x="4" y="4" />
      <path d="M4 12h16M12 4v16" />
    </PictogramSvg>
  );
}

/** Automation mark: a stepped envelope. */
export function AutomationIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <path d="M3 18h4v-4h4V8h5V5h5" />
    </PictogramSvg>
  );
}

/** Mixer mark: two vertical tracks with staggered faders. */
export function MixerIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <path d="M7 4v16M17 4v16" />
      <path d="M4 9h6M14 15h6" />
    </PictogramSvg>
  );
}

/** Samples mark: a five-peak sample waveform. */
export function SamplesIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <path d="M2 12h2l1-4 2 9 2-14 2 18 2-16 2 13 2-10 2 7 1-3h2" />
    </PictogramSvg>
  );
}

/** Audio reference mark: the shared five-peak waveform. */
export const AudioIcon = SamplesIcon;

/** Tempo reference mark: a full clock circle with two hands. */
export function TempoIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <circle cx="12" cy="12" r="8.5" />
      <path d="M12 7v5l3.5 2" />
    </PictogramSvg>
  );
}

/** Empty projected frame confined to placeholder sections. */
export function PlaceholderFrameIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <path d="M4 6h11v14H4Z" />
      <path d="M15 6l4-4v12" />
      <path d="M19 2H9" />
    </PictogramSvg>
  );
}

export type ProjectDetailIconKind =
  | "header"
  | "metadata"
  | "versions"
  | "dependencies"
  | "exports"
  | "tasks"
  | "timeline";

const PROJECT_DETAIL_PATHS: Readonly<
  Record<ProjectDetailIconKind, readonly string[]>
> = {
  header: ["M9 8V3h10v13h-4", "M5 8h10v13H5Z"],
  metadata: ["M4 4h12v12H4Z", "M16 16l4.5 4.5", "M16 11h4v5"],
  versions: [
    "M9 8V3h5.5L18 6.5V16",
    "M5 8h5.5L14 11.5V21H5Z",
    "M10.5 8v3.5H14",
  ],
  dependencies: [
    "M9.5 3h5v5h-5Z",
    "M3.5 16h5v5h-5Z",
    "M15.5 16h5v5h-5Z",
    "M12 8v4M12 12H6v4M12 12h6v4",
  ],
  exports: ["M3 20h18", "M5 12v8M8.5 7v13M12 14v6M15.5 5v15M19 10v10"],
  tasks: ["M4 4h14v16H4Z", "M7 12l3 3 4.5-6", "M21 4v16"],
  timeline: ["M6 3v18", "M6 6h13M6 12h9M6 18h13"],
};

/** Project Detail section marks: structural glyphs on the same 24 grid. */
export function ProjectDetailIcon({
  className = "project-detail-icon",
  kind,
}: PictogramProps & { readonly kind: ProjectDetailIconKind }) {
  return (
    <PictogramSvg className={className}>
      {paths(PROJECT_DETAIL_PATHS[kind])}
    </PictogramSvg>
  );
}

export const ProjectDetailGlyph = ProjectDetailIcon;

export type LibraryIconProps = PictogramProps;
