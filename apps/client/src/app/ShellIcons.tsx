import type { ReactNode, SVGProps } from "react";

interface ShellIconProps {
  readonly className?: string | undefined;
}

function ShellIcon({
  children,
  className,
  ...rest
}: ShellIconProps &
  SVGProps<SVGSVGElement> & { readonly children: ReactNode }) {
  return (
    <svg
      aria-hidden="true"
      className={className}
      fill="none"
      focusable="false"
      stroke="currentColor"
      strokeLinecap="round"
      strokeLinejoin="round"
      strokeWidth="2"
      viewBox="0 0 24 24"
      {...rest}
    >
      {children}
    </svg>
  );
}

export function FruitMarkIcon({ className }: ShellIconProps) {
  return (
    <ShellIcon className={className} strokeWidth="2.2">
      <circle cx="11" cy="14" r="7.5" />
      <path d="M11 6Q13 1 20 2Q17 7 11 6Z" />
    </ShellIcon>
  );
}

export function LibraryTabIcon({ className }: ShellIconProps) {
  return (
    <ShellIcon className={className} strokeWidth="2.4">
      <path d="M4 4v16M10 4v16M15 4l5 16" />
    </ShellIcon>
  );
}

export function ProjectTabIcon({ className }: ShellIconProps) {
  return (
    <ShellIcon className={className}>
      <path d="M8 17V6l12-3v12M8 9l12-3" />
      <g fill="currentColor" stroke="none">
        <ellipse cx="5" cy="18" rx="3" ry="2.5" />
        <ellipse cx="17" cy="16" rx="3" ry="2.5" />
      </g>
    </ShellIcon>
  );
}

export function BoardTabIcon({ className }: ShellIconProps) {
  return (
    <ShellIcon className={className}>
      <path d="M2 4h4v14H2zM18 4h4v10h-4z" />
      <rect
        fill="currentColor"
        height="17"
        stroke="none"
        width="4"
        x="10"
        y="4"
      />
    </ShellIcon>
  );
}

export function PluginsTabIcon({ className }: ShellIconProps) {
  return (
    <ShellIcon className={className}>
      <path d="M8 3v5m8-5v5M5 8h14v3a7 7 0 0 1-14 0ZM12 18v4" />
    </ShellIcon>
  );
}

export function SetupIcon({ className }: ShellIconProps) {
  return (
    <ShellIcon className={className}>
      <path d="M3 5h3m5 0h10M3 12h10m5 0h3M3 19h5m5 0h8" />
      <circle cx="8.5" cy="5" r="2.5" />
      <circle cx="15.5" cy="12" r="2.5" />
      <circle cx="10.5" cy="19" r="2.5" />
    </ShellIcon>
  );
}

export function FolderIcon({ className }: ShellIconProps) {
  return (
    <ShellIcon className={className}>
      <path d="M2 5h8l2 3h10v12H2ZM2 10h20" />
    </ShellIcon>
  );
}

export function InspectIcon({ className }: ShellIconProps) {
  return (
    <ShellIcon className={className} strokeWidth="2.2">
      <circle cx="10" cy="10" r="6.5" />
      <path d="m15 15 6 6" />
    </ShellIcon>
  );
}

export function AlertTriangleIcon({ className }: ShellIconProps) {
  return (
    <ShellIcon className={className}>
      <path d="M12 3 2 21h20ZM12 10v4m0 3v.1" />
    </ShellIcon>
  );
}

export function BackChevronIcon({ className }: ShellIconProps) {
  return (
    <ShellIcon className={className} strokeWidth="2.4">
      <path d="m15 4-8 8 8 8" />
    </ShellIcon>
  );
}

export function ForwardChevronIcon({ className }: ShellIconProps) {
  return (
    <ShellIcon className={className} strokeWidth="2.4">
      <path d="m9 4 8 8-8 8" />
    </ShellIcon>
  );
}

export function ProjectedCorner({ className }: ShellIconProps) {
  return (
    <svg
      aria-hidden="true"
      className={className}
      fill="none"
      focusable="false"
      stroke="currentColor"
      strokeWidth="1"
      viewBox="0 0 14 6"
    >
      <path d="M9 5L13 1H1V5" />
    </svg>
  );
}
