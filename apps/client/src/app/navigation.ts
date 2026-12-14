import { House, LibraryBig, SlidersHorizontal } from "lucide-react";
import { BoardFramesIcon } from "../board/icons";
import type { AppIconValue } from "./AppIcon";

export interface NavigationItem {
  readonly path: string;
  readonly label: string;
  readonly title: string;
  readonly description: string;
  readonly icon: AppIconValue;
}

export const navigationItems: readonly NavigationItem[] = [
  {
    path: "/",
    label: "Home",
    title: "Home",
    description: "Discover projects and inspect saved FL Studio data.",
    icon: House,
  },
  {
    path: "/library",
    label: "Library",
    title: "Library",
    description: "Browse your FL Studio projects and inspect saved details.",
    icon: LibraryBig,
  },
  {
    path: "/board",
    label: "Board",
    title: "Board",
    description: "Move projects through production stages.",
    icon: BoardFramesIcon,
  },
  {
    path: "/preferences",
    label: "Preferences",
    title: "Preferences",
    description:
      "Choose where your local workspace opens and manage scan roots.",
    icon: SlidersHorizontal,
  },
];

const notFoundRoute: NavigationItem = {
  path: "/",
  label: "Home",
  title: "Page not found",
  description: "This location is not part of the Fruitboard shell.",
  icon: House,
};

const projectDetailRoute: NavigationItem = {
  path: "/project",
  label: "Board",
  title: "Project",
  description:
    "Inspect one project, its versions, dependencies, tasks, and timeline.",
  icon: BoardFramesIcon,
};

export function getNavigationItem(pathname: string): NavigationItem {
  const normalizedPath = pathname.toLowerCase().replace(/\/+$/, "") || "/";

  if (normalizedPath.startsWith("/project/")) return projectDetailRoute;

  return (
    navigationItems.find((item) => item.path === normalizedPath) ??
    notFoundRoute
  );
}
