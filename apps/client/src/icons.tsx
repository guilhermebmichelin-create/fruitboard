import type { ReactNode } from "react";

/**
 * Approved custom pictograms (DS-7a/b and DS-8a/b, 2026-12-16).
 *
 * The 32 control paths are copied from `docs/design/icons/*.svg` (24-unit
 * grid, 1.25px non-scaling strokes, round caps and joins). Tab and shared
 * action shapes come from `docs/design/fruitboard-visual-reference.html`.
 * Every drawing is decorative: visible labels and accessible names carry
 * the meaning. No stock icon library is used.
 */
export type IconTone = "idea" | "sketch" | "arrangement" | "mix" | "finalized";

export interface PictogramProps {
  readonly className?: string | undefined;
  readonly tone?: IconTone | undefined;
}

function PictogramSvg({
  children,
  className,
  tone,
}: {
  readonly children: ReactNode;
  readonly className?: string | undefined;
  readonly tone?: IconTone | undefined;
}) {
  return (
    <svg
      aria-hidden="true"
      className={
        className === undefined ? "pictogram" : `pictogram ${className}`
      }
      fill="none"
      focusable="false"
      height="1em"
      stroke={tone === undefined ? "currentColor" : `var(--icon-${tone})`}
      strokeLinecap="round"
      strokeLinejoin="round"
      strokeWidth={1.25}
      viewBox="0 0 24 24"
      width="1em"
      xmlns="http://www.w3.org/2000/svg"
    >
      {children}
    </svg>
  );
}

function StrokePath({ d }: { readonly d: string }) {
  return <path d={d} vectorEffect="non-scaling-stroke" />;
}

const APPROVED_CONTROL_PATHS = {
  access:
    "M3.75 11.25h15v9h-15z M6.75 11.25V7a5 5 0 0 1 10 0 M18.75 20.25l2.5-2.5v-9l-2.5 2.5",
  "album-flag": "M5.25 21V5l15.5 6-15.5 6 M5.25 5l3-2 13.5 5.75-1 2.25",
  archive: "M3 8.25h18v12H3z M3 8.25l3-4.5h12l3 4.5 M9 12.75h6",
  associate:
    "M8 10l-4.25 4.25a4.25 4.25 0 0 0 6 6L14 16a4.25 4.25 0 0 0 0-6 M16 14l4.25-4.25a4.25 4.25 0 0 0-6-6L10 8a4.25 4.25 0 0 0 0 6",
  branch: "M6.75 21V3 M6.75 16.5 19.5 3.75m-7 0h7v7",
  confirm: "M2.25 12.5 9 19.25 21.75 5.25 M2.25 12.5 5.25 11 11.1 16.95",
  cover:
    "M3.75 15.75V3.75h16.5v16.5H3.75l8.5-10 5 6 M12.25 10.25l2.75-1.5 5.25 6.25",
  current: "M5.25 21V5.25h13.5V21L12 15.75Z M5.25 5.25l2.5-2h13.5l-2.5 2",
  exports: "M12 15V2.5m-5 5 5-5 5 5 M5.75 12.75l-3 3v4.5h18.5v-4.5l-3-3",
  filter: "M2.25 5.25h19.5L14.25 14v5.25l-4.5 2V14Z M2.25 5.25l3-2h13.5l3 2",
  final:
    "M12 2l3.1 6.4 7.15 1-5.15 5 1.2 7.1-6.3-3.35-6.3 3.35 1.2-7.1-5.15-5 7.15-1Z M12 2v16.15",
  genre: "M4.5 18V9l2.5-2 M11.25 21V4.5l2.5-2 M18 16.5v-6l2.5-2",
  match:
    "M14.25 13.5a6 7.5 0 1 1-12 0 6 7.5 0 1 1 12 0Z M21.75 10.5a6 7.5 0 1 1-12 0 6 7.5 0 1 1 12 0Z",
  merge:
    "M2.25 4.5h3l7.5 7.5h9l-4.5-4.5 M2.25 19.5h3l7.5-7.5 M21.75 12l-4.5 4.5",
  move: "M15 7V3.75H3.75v16.5H15V17 M9.75 12h12l-4.5-4.5 M21.75 12l-4.5 4.5",
  notes: "M4.5 2.75h15V15l-6 6h-9z M13.5 21v-6h6 M8.25 8.25h7.5",
  order: "M6.75 20.25V3.75l-5 5 M17.25 3.75v16.5l5-5",
  pause: "M5.25 5.25 8.25 3v15.75l-3 2.25z M15.75 5.25l3-2.25v15.75l-3 2.25z",
  play: "M5.25 4.5v16.5L19.5 12.75Z M5.25 4.5 7.75 2.75 22 11l-2.5 1.75",
  ready: "M20.75 12a9 9 0 1 1-5.5-8.3 M8 11.75l3.75 3.75L22 4.75",
  recheck: "M3 3.75v6.5h6.5 M3 10.25a9 9 0 1 1 1.25 6",
  reject: "M4.5 4.5l15 15m0-15-15 15",
  releases:
    "M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0ZM15.5 12a3.5 3.5 0 1 1-7 0 3.5 3.5 0 0 1 7 0ZM5 11a7 7 0 0 1 6-6m8 8a7 7 0 0 1-6 6M12 12h.01",
  replace: "M2.75 8.25h18l-5-5 M21.25 15.75h-18l5 5",
  seek: "M2 12.75h9.25m3 0H22 M11.25 20.25V6l3-2.25v14.5l-3 2",
  stop: "M3.75 6.75h13.5v13.5H3.75z M3.75 6.75l3-3h13.5v13.5l-3 3",
  tag: "M3 3h9l9.5 9.5-9 9L3 12Z M6.75 9.75l3-3",
  track:
    "M9.75 16.5a4 3 0 1 1-8 0 4 3 0 1 1 8 0V6l11-3v10.5a4 3 0 1 1-8 0 4 3 0 1 1 8 0",
  unlink:
    "M5 11.5l-1.25 1.25a5.3 5.3 0 0 0 7.5 7.5L12.5 19 M19 12.5l1.25-1.25a5.3 5.3 0 1 0-7.5-7.5L11.5 5",
  unmerge: "M2.25 12H11l9-9 M14 3h6v6 M11 12l9 9m-6 0h6v-6",
  versions: "M2 8.25 12 3l10 5.25-10 5.25Z M2 15l10 5.25L22 15",
  volume:
    "M2.25 9h5l6-5.25v16.5l-6-5.25h-5z M13.25 3.75q6 8.25 0 16.5 M18.5 7.5q5 4.5 0 9",
} as const;

type ApprovedControlName = keyof typeof APPROVED_CONTROL_PATHS;

function ApprovedControlIcon({
  className,
  name,
  tone,
}: PictogramProps & { readonly name: ApprovedControlName }) {
  return (
    <PictogramSvg className={className} tone={tone}>
      <StrokePath d={APPROVED_CONTROL_PATHS[name]} />
    </PictogramSvg>
  );
}

/** Export audio review: audio file container and tray. */
export function ExportsIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="exports" />;
}
/** Export review: two likely matching album/track outlines. */
export function MatchIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="match" />;
}
/** Export review: paired links. */
export function AssociateIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="associate" />;
}
/** Export review: accepted tick. */
export function ConfirmIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="confirm" />;
}
/** Export review: declined cross. */
export function RejectIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="reject" />;
}
/** Export review: swap/replace arrows. */
export function ReplaceIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="replace" />;
}
/** Export review: separated links. */
export function UnlinkIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="unlink" />;
}
/** Playback permission: open padlock. */
export function AccessIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="access" />;
}
/** Permission and recovery: check again. */
export function RecheckIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="recheck" />;
}
/** Releases and albums: vinyl record with a center label. */
export function ReleasesIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="releases" />;
}
/** Release image frame. */
export function CoverIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="cover" />;
}
/** Folded notes sheet. */
export function NotesIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="notes" />;
}
/** Layered version stack. */
export function VersionsIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="versions" />;
}
/** Current version marker. */
export function CurrentIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="current" />;
}
/** Final selection. */
export function FinalIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="final" />;
}
/** Combine versions. */
export function MergeIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="merge" />;
}
/** Restore separated versions. */
export function UnmergeIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="unmerge" />;
}
/** Duplicate forward branch. */
export function BranchIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="branch" />;
}
/** Start or resume playback. */
export function PlayIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="play" />;
}
/** Pause playback. */
export function PauseIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="pause" />;
}
/** Stop playback. */
export function StopIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="stop" />;
}
/** Move the playback position. */
export function SeekIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="seek" />;
}
/** Output level. */
export function VolumeIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="volume" />;
}
/** Album membership row: musical notes. */
export function TrackIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="track" />;
}
/** Reorder sequence. */
export function OrderIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="order" />;
}
/** Album membership flag. */
export function AlbumFlagIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="album-flag" />;
}
/** Genre marker. */
export function GenreIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="genre" />;
}
/** Ordinary tag. */
export function TagIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="tag" />;
}
/** Filter criteria. */
export function FilterIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="filter" />;
}
/** Archived member. */
export function ArchiveIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="archive" />;
}
/** Derived completion. */
export function ReadyIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="ready" />;
}
/** Move card handle. */
export function MoveIcon(props: PictogramProps) {
  return <ApprovedControlIcon {...props} name="move" />;
}

/**
 * Shared action and tab drawings from the approved reference sheet. They use
 * the same 24-unit grid, round joins and 1.25px non-scaling linework.
 */

/** Wordmark mark: a radius 7.5 fruit circle under a curved leaf. */
export function FruitIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <circle cx="11" cy="14" r="7.5" vectorEffect="non-scaling-stroke" />
      <StrokePath d="M11 6Q13 1 20 2Q17 7 11 6Z" />
    </PictogramSvg>
  );
}

/** Home tab: house outline with roof and doorway. */
export function HomeIcon({ className, tone }: PictogramProps) {
  return (
    <PictogramSvg className={className} tone={tone}>
      <StrokePath d="M2 11 12 3l10 8M5 9v12h14V9M10 21v-7h4v7" />
    </PictogramSvg>
  );
}

/** Library tab: three spines, the last leaning. */
export function LibrarySpinesIcon({ className, tone }: PictogramProps) {
  return (
    <PictogramSvg className={className} tone={tone}>
      <StrokePath d="M4 4v16M10 4v16M15 4l5 16" />
    </PictogramSvg>
  );
}

/** Project tab: paired note heads with stems and a slanted beam. */
export function ProjectNotesIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <StrokePath d="M8 17V6l12-3v12M8 9l12-3" />
      <ellipse
        cx="5"
        cy="18"
        fill="currentColor"
        rx="3"
        ry="2.5"
        stroke="none"
      />
      <ellipse
        cx="17"
        cy="16"
        fill="currentColor"
        rx="3"
        ry="2.5"
        stroke="none"
      />
    </PictogramSvg>
  );
}

/** Board tab: project cards and a move across three lanes. */
export function BoardColumnsIcon({ className, tone }: PictogramProps) {
  return (
    <PictogramSvg className={className} tone={tone}>
      <rect
        x="1.5"
        y="3"
        width="21"
        height="18"
        rx="2.25"
        vectorEffect="non-scaling-stroke"
      />
      <g fill={tone ? `var(--icon-${tone})` : "currentColor"} stroke="none">
        <rect x="4" y="6" width="4" height="5" rx=".65" />
        <rect x="10" y="6" width="4" height="5" rx=".65" />
        <rect x="16" y="6" width="4" height="5" rx=".65" />
        <rect x="4" y="13" width="4" height="5" rx=".65" />
      </g>
      <StrokePath d="M10 15.5h9m-2.5-2.5 2.5 2.5-2.5 2.5" />
    </PictogramSvg>
  );
}

/** Plugins tab: two prongs, a U body and a cable stub. */
export function PluginsPlugIcon({ className, tone }: PictogramProps) {
  return (
    <PictogramSvg className={className} tone={tone}>
      <StrokePath d="M8 3v5m8-5v5M5 8h14v3a7 7 0 0 1-14 0ZM12 18v4" />
    </PictogramSvg>
  );
}

/** Setup/preferences tab: three horizontal sliders with ring handles. */
export function SetupSlidersIcon({ className, tone }: PictogramProps) {
  return (
    <PictogramSvg className={className} tone={tone}>
      <StrokePath d="M3 5h3m5 0h10M3 12h10m5 0h3M3 19h5m5 0h8" />
      <circle cx="8.5" cy="5" r="2.5" vectorEffect="non-scaling-stroke" />
      <circle cx="15.5" cy="12" r="2.5" vectorEffect="non-scaling-stroke" />
      <circle cx="10.5" cy="19" r="2.5" vectorEffect="non-scaling-stroke" />
    </PictogramSvg>
  );
}

/** Search: radius 6.5 lens with a 45-degree handle. */
export function SearchIcon({ className, tone }: PictogramProps) {
  return (
    <PictogramSvg className={className} tone={tone}>
      <circle cx="10" cy="10" r="6.5" vectorEffect="non-scaling-stroke" />
      <StrokePath d="m15 15 6 6" />
    </PictogramSvg>
  );
}

/** Scan: four corner brackets and one horizontal sweep line. */
export function ScanIcon({ className, tone }: PictogramProps) {
  return (
    <PictogramSvg className={className} tone={tone}>
      <StrokePath d="M3 8V3h5m8 0h5v5m0 8v5h-5m-8 0H3v-5m0-4h18" />
    </PictogramSvg>
  );
}

/** Back: left chevron. */
export function BackChevronIcon({ className, tone }: PictogramProps) {
  return (
    <PictogramSvg className={className} tone={tone}>
      <StrokePath d="m15 4-8 8 8 8" />
    </PictogramSvg>
  );
}

/** Forward: right chevron. */
export function ForwardChevronIcon({ className, tone }: PictogramProps) {
  return (
    <PictogramSvg className={className} tone={tone}>
      <StrokePath d="m9 4 8 8-8 8" />
    </PictogramSvg>
  );
}

/** Previous: left-pointing triangle facing an end bar. */
export function PreviousIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <StrokePath d="M4 4v16" />
      <path
        d="M20 4v16L8 12z"
        fill="currentColor"
        stroke="none"
        vectorEffect="non-scaling-stroke"
      />
    </PictogramSvg>
  );
}

/** Next: right-pointing triangle facing an end bar. */
export function NextIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <StrokePath d="M20 4v16" />
      <path
        d="M4 4v16l12-8z"
        fill="currentColor"
        stroke="none"
        vectorEffect="non-scaling-stroke"
      />
    </PictogramSvg>
  );
}

/** Advance: horizontal shaft ending in a right chevron. */
export function AdvanceIcon({ className, tone }: PictogramProps) {
  return (
    <PictogramSvg className={className} tone={tone}>
      <StrokePath d="M2 12h19m-7-7 7 7-7 7" />
    </PictogramSvg>
  );
}

/** Folder and scan-root mark. */
export function FolderIcon({ className, tone }: PictogramProps) {
  return (
    <PictogramSvg className={className} tone={tone}>
      <StrokePath d="M2 5h8l2 3h10v12H2ZM2 10h20" />
    </PictogramSvg>
  );
}

/** Complete tick. */
export function CheckIcon({ className, tone }: PictogramProps) {
  return (
    <PictogramSvg className={className} tone={tone}>
      <StrokePath d="m4 12 5 5L20 6" />
    </PictogramSvg>
  );
}

/** Warning triangle with stem and dot. */
export function AlertTriangleIcon({ className, tone }: PictogramProps) {
  return (
    <PictogramSvg className={className} tone={tone}>
      <StrokePath d="M12 3 2 21h20ZM12 10v4m0 3v.1" />
    </PictogramSvg>
  );
}

/** Audio reference: five-peak waveform. */
export function AudioIcon({ className, tone }: PictogramProps) {
  return (
    <PictogramSvg className={className} tone={tone}>
      <StrokePath d="M2 12h2l1-4 2 9 2-14 2 18 2-16 2 13 2-10 2 7 1-3h2" />
    </PictogramSvg>
  );
}

/** Tempo reference: full clock circle with two hands. */
export function TempoIcon({ className, tone }: PictogramProps) {
  return (
    <PictogramSvg className={className} tone={tone}>
      <circle cx="12" cy="12" r="9" vectorEffect="non-scaling-stroke" />
      <StrokePath d="M12 6v6l4 2" />
    </PictogramSvg>
  );
}

/** Disclosure: one downward hinge, rotated by CSS while expanded. */
export function DisclosureIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <StrokePath d="M6 9l6 6 6-6" />
    </PictogramSvg>
  );
}

const STAR_PATH =
  "M12 3.5 14.29 8.84 20.08 9.37 15.71 13.21 17 18.88 12 15.9 7 18.88 8.29 13.21 3.92 9.37 9.71 8.84Z";

/** Rating and favorite mark: outlined five-point star. */
export function StarIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <StrokePath d={STAR_PATH} />
    </PictogramSvg>
  );
}

/** Rating and favorite mark: filled five-point star. */
export function StarFilledIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <path
        d={STAR_PATH}
        fill="currentColor"
        stroke="currentColor"
        vectorEffect="non-scaling-stroke"
      />
    </PictogramSvg>
  );
}

/** Move-up mark: centered vertical shaft with an upward head. */
export function MoveUpIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <StrokePath d="M12 19V5M6 11l6-6 6 6" />
    </PictogramSvg>
  );
}

/** Move-down mark: centered vertical shaft with a downward head. */
export function MoveDownIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <StrokePath d="M12 5v14M6 13l6 6 6-6" />
    </PictogramSvg>
  );
}

/** Add mark: equal horizontal and vertical arms. */
export function AddIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <StrokePath d="M12 4v16M4 12h16" />
    </PictogramSvg>
  );
}

/** History mark: open-rim clock with two hands and a short rim return. */
export function HistoryClockIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <StrokePath d="M19.73 9.93A8 8 0 1 1 17.66 6.34 M17.66 6.34 15.96 8.04 M12 7.5V12l3.5 2.2" />
    </PictogramSvg>
  );
}

/** Open project: diagonal arrow leaving an open frame corner. */
export function OpenProjectIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <StrokePath d="M10 4H4v16h16v-6 M12 12 20 4 M15 4h5v5" />
    </PictogramSvg>
  );
}

/** Channels and instruments section mark. */
export function ChannelsFrameIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <StrokePath d="M6 4v16M12 4v16M18 4v16 M4 9h4M10 14h4M16 8h4" />
    </PictogramSvg>
  );
}

/** Patterns and notes section mark: divided grid. */
export function PatternsFrameIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <rect
        height="16"
        vectorEffect="non-scaling-stroke"
        width="16"
        x="4"
        y="4"
      />
      <StrokePath d="M4 12h16M12 4v16" />
    </PictogramSvg>
  );
}

/** Automation section mark: stepped envelope. */
export function AutomationFrameIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <StrokePath d="M3 18h4v-4h4V8h5V5h5" />
    </PictogramSvg>
  );
}

/** Mixer inserts section mark: two fader tracks. */
export function MixerFrameIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <StrokePath d="M7 4v16M17 4v16 M4 9h6M14 15h6" />
    </PictogramSvg>
  );
}

/** Samples and waveform section mark. */
export function SamplesFrameIcon({ className }: PictogramProps) {
  return <AudioIcon className={className} />;
}

/** Timeline scale mark. */
export function TimelineFrameIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <StrokePath d="M3 9h18 M6 9v4M10 9v6M14 9v4M18 9v6" />
    </PictogramSvg>
  );
}

/** Empty projected frame for placeholder sections. */
export function PlaceholderFrameIcon({ className }: PictogramProps) {
  return (
    <PictogramSvg className={className}>
      <StrokePath d="M4 6h11v14H4Z M15 6l4-4v12 M19 2H9" />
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

/** Project Detail section marks on the same 24-unit grid. */
export function ProjectDetailIcon({
  className = "project-detail-icon",
  kind,
}: PictogramProps & { readonly kind: ProjectDetailIconKind }) {
  return (
    <PictogramSvg className={className}>
      {PROJECT_DETAIL_PATHS[kind].map((d) => (
        <StrokePath d={d} key={d} />
      ))}
    </PictogramSvg>
  );
}

export const ProjectDetailGlyph = ProjectDetailIcon;

/** Re-exported names used by existing views. */
export const BoardFramesIcon = BoardColumnsIcon;
export const SearchFrameIcon = SearchIcon;
export const ScanFrameIcon = ScanIcon;
export const PreviousTickIcon = PreviousIcon;
export const NextTickIcon = NextIcon;
export const AdvanceShaftIcon = AdvanceIcon;
export const FolderFrameIcon = FolderIcon;
export const SteppedFolderIcon = FolderIcon;
export const AlertFrameIcon = AlertTriangleIcon;
export const RefreshFrameIcon = RecheckIcon;
export const CancelFrameIcon = RejectIcon;
export const MissingTickIcon = RejectIcon;
export const FreshnessTicksIcon = AlertTriangleIcon;
export const UnavailableFrameIcon = AlertTriangleIcon;
export const MissingCheckIcon = RejectIcon;
export const FolderSearchIcon = FolderIcon;
export const ProjectFileIcon = NotesIcon;
export const PresentFrameIcon = ReadyIcon;
export const MissingFrameIcon = RejectIcon;
export const LibraryIndexIcon = LibrarySpinesIcon;
export const PluginSignalIcon = PluginsPlugIcon;
export const SortTicksIcon = OrderIcon;
export const OpenFolderIcon = FolderIcon;
