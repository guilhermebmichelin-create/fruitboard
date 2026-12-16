import { createElement, type ReactNode } from "react";
import { BoardFramesIcon } from "../board/icons";
import type { AppIconValue } from "./AppIcon";

// Original tab glyphs drawn on a 24-unit grid with round caps and joins in
// `currentColor`. They replace the earlier icons from "lucide-react" without
// changing labels, colored fins or the projected contours; see
// docs/design/fruitboard-design-system-reference.md §6.
interface TabIconProps {
  readonly className?: string | undefined;
  readonly strokeWidth?: number | string | undefined;
  readonly focusable?: number | string | boolean | undefined;
  readonly "aria-hidden"?: boolean | "true" | "false" | undefined;
}

function tabSvg(
  className: string | undefined,
  strokeWidth: number,
  children: readonly ReactNode[],
) {
  return createElement(
    "svg",
    {
      "aria-hidden": true,
      className,
      focusable: "false",
      viewBox: "0 0 24 24",
      fill: "none",
      stroke: "currentColor",
      strokeWidth,
      strokeLinecap: "round",
      strokeLinejoin: "round",
    },
    ...children,
  );
}

function tabPath(d: string, extra?: Record<string, string | number>) {
  return createElement("path", { d, key: d, ...extra });
}

/** Library mark: three spines, the last leaning. */
export function LibrarySpinesIcon({ className }: TabIconProps) {
  return tabSvg(className, 2.4, [
    tabPath("M5.5 4v16"),
    tabPath("M11 4v16"),
    tabPath("M16.5 4.5 19 20"),
  ]);
}

/** Project mark: two solid note heads with stems and a slanted beam. */
export function ProjectNotesIcon({ className }: TabIconProps) {
  return tabSvg(className, 2, [
    createElement("ellipse", {
      cx: "8",
      cy: "17.3",
      rx: "2.9",
      ry: "2.2",
      fill: "currentColor",
      stroke: "none",
      key: "head-1",
    }),
    createElement("ellipse", {
      cx: "16.3",
      cy: "15.3",
      rx: "2.9",
      ry: "2.2",
      fill: "currentColor",
      stroke: "none",
      key: "head-2",
    }),
    tabPath("M10.7 16.8V6.5L19 4.5v10.3"),
  ]);
}

/** Plugins mark: two prongs, a U body and a cable stub. */
export function PluginsPlugIcon({ className }: TabIconProps) {
  return tabSvg(className, 2, [
    tabPath("M9 3v5.5"),
    tabPath("M15 3v5.5"),
    tabPath("M7 8.5h10v4.5a5 5 0 0 1-10 0Z"),
    tabPath("M12 18v3"),
  ]);
}

export type PrimaryTabId = "library" | "project" | "board" | "plugins";

export interface NavigationItem {
  readonly id: PrimaryTabId;
  readonly number: "01" | "02" | "03" | "04";
  readonly path: string;
  readonly label: string;
  readonly subtitle: string;
  readonly title: string;
  readonly description: string;
  readonly colorToken: `--nav-${string}`;
  readonly icon: AppIconValue;
}

export const PLUGINS_VIEW_PATH = "/library?view=plugins";

export const navigationItems: readonly NavigationItem[] = [
  {
    id: "library",
    number: "01",
    path: "/library",
    label: "library",
    subtitle: "01 · collection",
    title: "library",
    description: "browse your FL Studio projects and inspect saved details.",
    colorToken: "--nav-library",
    icon: LibrarySpinesIcon,
  },
  {
    id: "project",
    number: "02",
    path: "/project",
    label: "project",
    subtitle: "02 · detail",
    title: "project",
    description:
      "inspect one project, its versions, dependencies, tasks, and timeline.",
    colorToken: "--nav-project",
    icon: ProjectNotesIcon,
  },
  {
    id: "board",
    number: "03",
    path: "/board",
    label: "board",
    subtitle: "03 · production",
    title: "board",
    description: "move projects through production stages.",
    colorToken: "--nav-board",
    icon: BoardFramesIcon,
  },
  {
    id: "plugins",
    number: "04",
    path: PLUGINS_VIEW_PATH,
    label: "plugins",
    subtitle: "04 · explorer",
    title: "plugins",
    description: "search saved plugin groups across library entries.",
    colorToken: "--nav-plugins",
    icon: PluginsPlugIcon,
  },
];

export type RouteId = "home" | PrimaryTabId | "preferences" | "not-found";

export interface RouteInfo {
  readonly id: RouteId;
  readonly title: string;
  readonly description: string;
}

const notFoundRoute: RouteInfo = {
  id: "not-found",
  title: "page not found",
  description: "",
};

const preferencesRoute: RouteInfo = {
  id: "preferences",
  title: "preferences",
  description: "choose where your local workspace opens and manage scan roots.",
};

const homeRoute: RouteInfo = {
  id: "home",
  title: "home",
  description: "discover projects and inspect saved FL Studio data.",
};

export function normalizePathname(pathname: string): string {
  return pathname.toLowerCase().replace(/\/+$/, "") || "/";
}

export function isPluginsView(pathname: string, search: string): boolean {
  if (normalizePathname(pathname) !== "/library") return false;
  const view = new URLSearchParams(search).get("view");
  return view?.toLowerCase() === "plugins";
}

export function getNavigationItem(pathname: string, search = ""): RouteInfo {
  const normalizedPath = normalizePathname(pathname);

  if (normalizedPath.startsWith("/project/") || normalizedPath === "/project") {
    const project = navigationItems.find((item) => item.id === "project");
    if (project !== undefined) {
      return {
        id: project.id,
        title: project.title,
        description: project.description,
      };
    }
  }

  if (normalizedPath === "/") return homeRoute;
  if (normalizedPath === "/preferences") return preferencesRoute;

  if (normalizedPath === "/library") {
    const id: PrimaryTabId = isPluginsView(pathname, search)
      ? "plugins"
      : "library";
    const item = navigationItems.find((candidate) => candidate.id === id);
    if (item !== undefined) {
      return {
        id: item.id,
        title: item.title,
        description: item.description,
      };
    }
  }

  if (normalizedPath === "/board") {
    const board = navigationItems.find((item) => item.id === "board");
    if (board !== undefined) {
      return {
        id: board.id,
        title: board.title,
        description: board.description,
      };
    }
  }

  return notFoundRoute;
}

export function isNavigationItemCurrent(
  item: NavigationItem,
  pathname: string,
  search: string,
): boolean {
  const normalizedPath = normalizePathname(pathname);
  if (item.id === "library") {
    return normalizedPath === "/library" && !isPluginsView(pathname, search);
  }
  if (item.id === "plugins") {
    return isPluginsView(pathname, search);
  }
  if (item.id === "project") {
    return (
      normalizedPath.startsWith("/project/") || normalizedPath === "/project"
    );
  }
  return normalizedPath === "/board";
}
