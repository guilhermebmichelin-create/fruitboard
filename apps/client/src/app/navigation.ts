import {
  BoardColumnsIcon,
  HomeIcon,
  LibrarySpinesIcon,
  PluginsPlugIcon,
  ReleasesIcon,
  SetupSlidersIcon,
} from "../icons";
import type { AppIconValue } from "./AppIcon";

export type PrimaryTabId =
  "home" | "releases" | "board" | "library" | "plugins" | "preferences";

export interface NavigationItem {
  readonly id: PrimaryTabId;
  readonly number: "01" | "02" | "03" | "04" | "05" | "06";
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
    id: "home",
    number: "01",
    path: "/",
    label: "home",
    subtitle: "01 · workspace",
    title: "home",
    description: "discover projects and inspect saved FL Studio data.",
    colorToken: "--nav-home",
    icon: HomeIcon,
  },
  {
    id: "releases",
    number: "02",
    path: "/releases",
    label: "releases",
    subtitle: "02 · albums",
    title: "releases",
    description: "Albums, EPs, soundtracks and collections.",
    colorToken: "--nav-releases",
    icon: ReleasesIcon,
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
    icon: BoardColumnsIcon,
  },
  {
    id: "library",
    number: "04",
    path: "/library",
    label: "library",
    subtitle: "04 · collection",
    title: "library",
    description: "browse your FL Studio projects and inspect saved details.",
    colorToken: "--nav-library",
    icon: LibrarySpinesIcon,
  },
  {
    id: "plugins",
    number: "05",
    path: PLUGINS_VIEW_PATH,
    label: "plugins",
    subtitle: "05 · explorer",
    title: "plugins",
    description: "search saved plugin groups across library entries.",
    colorToken: "--nav-plugins",
    icon: PluginsPlugIcon,
  },
  {
    id: "preferences",
    number: "06",
    path: "/preferences",
    label: "preferences",
    subtitle: "06 · setup",
    title: "preferences",
    description:
      "choose where your local workspace opens and manage scan roots.",
    colorToken: "--nav-preferences",
    icon: SetupSlidersIcon,
  },
];

export type RouteId = PrimaryTabId | "project-detail" | "not-found";

export interface RouteInfo {
  readonly id: RouteId;
  readonly title: string;
  readonly description: string;
}

type NavigationOrigin = {
  readonly pathname: string;
  readonly search: string;
};

const notFoundRoute: RouteInfo = {
  id: "not-found",
  title: "page not found",
  description: "",
};

const projectDetailRoute: RouteInfo = {
  id: "project-detail",
  title: "project",
  description:
    "inspect one project, its versions, dependencies, tasks, and timeline.",
};

function routeForTab(id: PrimaryTabId): RouteInfo {
  const item = navigationItems.find((candidate) => candidate.id === id);
  if (item === undefined) return notFoundRoute;
  return {
    id: item.id,
    title: item.title,
    description: item.description,
  };
}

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

  if (normalizedPath.startsWith("/project/")) return projectDetailRoute;
  if (normalizedPath === "/") return routeForTab("home");
  if (normalizedPath === "/releases") return routeForTab("releases");
  if (normalizedPath === "/board") return routeForTab("board");
  if (normalizedPath === "/preferences") return routeForTab("preferences");

  if (normalizedPath === "/library") {
    return routeForTab(isPluginsView(pathname, search) ? "plugins" : "library");
  }

  return notFoundRoute;
}

function isProjectDetailPath(pathname: string): boolean {
  return normalizePathname(pathname).startsWith("/project/");
}

export function isNavigationItemCurrent(
  item: NavigationItem,
  pathname: string,
  search: string,
  origin: NavigationOrigin | null = null,
): boolean {
  if (isProjectDetailPath(pathname)) {
    const source =
      origin !== null && !isProjectDetailPath(origin.pathname)
        ? origin
        : { pathname: "/library", search: "" };
    return isNavigationItemCurrent(item, source.pathname, source.search);
  }

  const normalizedPath = normalizePathname(pathname);
  if (item.id === "library") {
    return normalizedPath === "/library" && !isPluginsView(pathname, search);
  }
  if (item.id === "plugins") {
    return isPluginsView(pathname, search);
  }
  return normalizedPath === normalizePathname(item.path);
}
