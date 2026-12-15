import type { ComponentType } from "react";
import {
  BoardTabIcon,
  LibraryTabIcon,
  PluginsTabIcon,
  ProjectTabIcon,
} from "./ShellIcons";

export type PrimaryTabId = "library" | "project" | "board" | "plugins";

export interface NavigationItem {
  readonly id: PrimaryTabId;
  readonly number: "01" | "02" | "03" | "04";
  readonly path: string;
  readonly label: string;
  readonly subtitle: string;
  readonly title: string;
  readonly description: string;
  readonly finToken: `--nav-${string}`;
  readonly icon: ComponentType<{ readonly className?: string }>;
}

export const PLUGINS_VIEW_PATH = "/library?view=plugins";

export const navigationItems: readonly NavigationItem[] = [
  {
    id: "library",
    number: "01",
    path: "/library",
    label: "library",
    subtitle: "01 · collection",
    title: "Library",
    description: "Browse your FL Studio projects and inspect saved details.",
    finToken: "--nav-library",
    icon: LibraryTabIcon,
  },
  {
    id: "project",
    number: "02",
    path: "/project",
    label: "project",
    subtitle: "02 · detail",
    title: "Project",
    description:
      "Inspect one project, its versions, dependencies, tasks, and timeline.",
    finToken: "--nav-project",
    icon: ProjectTabIcon,
  },
  {
    id: "board",
    number: "03",
    path: "/board",
    label: "board",
    subtitle: "03 · production",
    title: "Board",
    description: "Move projects through production stages.",
    finToken: "--nav-board",
    icon: BoardTabIcon,
  },
  {
    id: "plugins",
    number: "04",
    path: PLUGINS_VIEW_PATH,
    label: "plugins",
    subtitle: "04 · explorer",
    title: "Plugins",
    description: "Search saved plugin groups across Library entries.",
    finToken: "--nav-plugins",
    icon: PluginsTabIcon,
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
  title: "Page not found",
  description: "",
};

const preferencesRoute: RouteInfo = {
  id: "preferences",
  title: "Preferences",
  description: "Choose where your local workspace opens and manage scan roots.",
};

const homeRoute: RouteInfo = {
  id: "home",
  title: "Home",
  description: "Discover projects and inspect saved FL Studio data.",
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
