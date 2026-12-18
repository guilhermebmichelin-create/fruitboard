import { createContext, useContext } from "react";
import type { LibraryView } from "../library/contracts";
import type {
  BoardFilters,
  BoardPresence,
  BoardSortDirection,
  BoardSortKey,
} from "../board/contracts";

export type NavigationType = "POP" | "PUSH" | "REPLACE";

export interface ScrollSnapshot {
  readonly mainScrollTop: number;
  readonly windowY: number;
}

export type LibraryFocusTarget =
  | { readonly kind: "record-open"; readonly locationId: string }
  | { readonly kind: "plugins-jump" }
  | { readonly kind: "element"; readonly elementId: string };

export type BoardFocusTarget =
  | { readonly kind: "open-project"; readonly locationId: string }
  | { readonly kind: "board-action"; readonly locationId: string }
  | { readonly kind: "card"; readonly locationId: string }
  | { readonly kind: "lane"; readonly stageId: string };

export interface LibrarySessionState {
  readonly rootId: string | null;
  readonly view: LibraryView;
  readonly searchDraft: string;
  readonly noteSearchDraft?: string;
  readonly cursorHistory: readonly {
    readonly cursor: string | null;
    readonly snapshotId: string | null;
  }[];
  readonly pagePosition: {
    readonly cursor: string | null;
    readonly snapshotId: string | null;
  };
  readonly snapshotId: string | null;
  readonly scroll: ScrollSnapshot;
  readonly focus: LibraryFocusTarget | null;
}

export interface BoardSessionState {
  readonly filters?: BoardFilters;
  readonly searchDraft: string;
  readonly noteSearchDraft?: string;
  readonly presence: BoardPresence | null;
  readonly stageFilter: string | null;
  readonly favoritesOnly: boolean;
  readonly tagDraft: string;
  readonly sortKey: BoardSortKey;
  readonly sortDirection: BoardSortDirection;
  readonly scroll: ScrollSnapshot;
  readonly focus: BoardFocusTarget | null;
  readonly activeStageId: string | null;
}

export interface ProjectSelection {
  readonly projectId: string;
  readonly locationId: string | null;
}

export interface ShellStatusInfo {
  readonly rootLabel: string | null;
  readonly rootDetail: string | null;
  readonly lastScanAt: string | null;
  readonly state: "idle" | "loading" | "ready" | "working" | "unavailable";
}

export interface LocationSnapshot {
  readonly key: string;
  readonly pathname: string;
  readonly search: string;
  readonly navigationType: NavigationType;
  readonly initial: boolean;
}

export interface EntryOrigin {
  readonly key: string;
  readonly pathname: string;
  readonly search: string;
}

export interface LocationEntry {
  readonly key: string;
  readonly pathname: string;
  readonly search: string;
  readonly origin: EntryOrigin | null;
  readonly initial: boolean;
}

export interface PageMeta {
  readonly title?: string;
  readonly description?: string;
  readonly status?: string;
  readonly backLabel?: string;
  readonly showBack?: boolean;
}

export interface ShellSession {
  observeLocation(
    location: {
      readonly key: string;
      readonly pathname: string;
      readonly search: string;
    },
    navigationType: NavigationType,
  ): LocationSnapshot;
  currentNavigation(): LocationSnapshot;
  originForCurrent(): EntryOrigin | null;
  isInitialEntry(): boolean;
  library: LibrarySessionState | null;
  board: BoardSessionState | null;
  projectSelection: ProjectSelection | null;
  shellStatus: ShellStatusInfo | null;
  setLibrary(state: LibrarySessionState | null): void;
  setBoard(state: BoardSessionState | null): void;
  setProjectSelection(selection: ProjectSelection | null): void;
  setShellStatus(status: ShellStatusInfo | null): void;
  hasSavedFocusFor(pathname: string, search: string): boolean;
}

export function createShellSession(): ShellSession {
  const entries = new Map<string, LocationEntry>();
  let current: LocationSnapshot = {
    key: "initial",
    pathname: "/",
    search: "",
    navigationType: "POP",
    initial: true,
  };
  let seenLocation = false;

  const session: ShellSession = {
    library: null,
    board: null,
    projectSelection: null,
    shellStatus: null,
    observeLocation(location, navigationType) {
      if (!seenLocation) {
        seenLocation = true;
        const entry: LocationEntry = {
          key: location.key,
          pathname: location.pathname,
          search: location.search,
          origin: null,
          initial: true,
        };
        entries.set(location.key, entry);
        current = {
          key: location.key,
          pathname: location.pathname,
          search: location.search,
          navigationType,
          initial: true,
        };
        return current;
      }

      if (entries.has(location.key) && current.key === location.key) {
        return current;
      }

      const previous = entries.get(current.key);
      let origin: EntryOrigin | null;
      if (navigationType === "PUSH") {
        origin = {
          key: current.key,
          pathname: current.pathname,
          search: current.search,
        };
      } else if (navigationType === "REPLACE") {
        origin = previous?.origin ?? null;
      } else {
        origin = entries.get(location.key)?.origin ?? null;
      }

      const entry: LocationEntry = {
        key: location.key,
        pathname: location.pathname,
        search: location.search,
        origin,
        initial: false,
      };
      entries.set(location.key, entry);
      current = {
        key: location.key,
        pathname: location.pathname,
        search: location.search,
        navigationType,
        initial: false,
      };
      return current;
    },
    currentNavigation() {
      return current;
    },
    originForCurrent() {
      return entries.get(current.key)?.origin ?? null;
    },
    isInitialEntry() {
      return entries.get(current.key)?.initial ?? true;
    },
    setLibrary(state) {
      session.library = state;
    },
    setBoard(state) {
      session.board = state;
    },
    setProjectSelection(selection) {
      session.projectSelection = selection;
    },
    setShellStatus(status) {
      session.shellStatus = status;
    },
    hasSavedFocusFor(pathname, search) {
      if (pathname === "/library" && !isPluginsPath(pathname, search)) {
        return session.library?.focus !== null && session.library !== null;
      }
      if (pathname === "/board") {
        return session.board?.focus !== null && session.board !== null;
      }
      return false;
    },
  };

  return session;
}

function isPluginsPath(pathname: string, search: string): boolean {
  return (
    pathname.toLowerCase().replace(/\/+$/, "") === "/library" &&
    new URLSearchParams(search).get("view")?.toLowerCase() === "plugins"
  );
}

export function captureScrollSnapshot(): ScrollSnapshot {
  const main = document.querySelector<HTMLElement>(".main-content");
  const documentScroll =
    document.scrollingElement?.scrollTop ??
    document.documentElement.scrollTop ??
    0;
  return {
    mainScrollTop: main?.scrollTop ?? 0,
    windowY:
      typeof window !== "undefined" && Number.isFinite(window.scrollY)
        ? window.scrollY
        : documentScroll,
  };
}

export function restoreScrollSnapshot(snapshot: ScrollSnapshot): void {
  const main = document.querySelector<HTMLElement>(".main-content");
  if (main !== null) main.scrollTop = snapshot.mainScrollTop;
  if (document.scrollingElement != null) {
    document.scrollingElement.scrollTop = snapshot.windowY;
  }
  if (document.documentElement != null) {
    document.documentElement.scrollTop = snapshot.windowY;
  }
  if (document.body != null) {
    document.body.scrollTop = snapshot.windowY;
  }
  const isJsdom =
    typeof navigator !== "undefined" && /jsdom/i.test(navigator.userAgent);
  if (
    !isJsdom &&
    typeof window !== "undefined" &&
    typeof window.scrollTo === "function"
  ) {
    try {
      window.scrollTo(0, snapshot.windowY);
    } catch {
      // Embedded engines may not implement scrollTo.
    }
  }
}

export interface ShellSessionContextValue {
  readonly session: ShellSession;
  readonly navigation: LocationSnapshot;
  readonly selectedProject: ProjectSelection | null;
  readonly shellStatus: ShellStatusInfo | null;
  readonly pageMeta: PageMeta;
  readonly setPageMeta: (meta: PageMeta | null) => void;
  readonly setSelectedProject: (selection: ProjectSelection | null) => void;
  readonly setShellStatus: (status: ShellStatusInfo | null) => void;
  readonly goBack: () => void;
}

const fallbackContext: ShellSessionContextValue | null = null;

export const ShellSessionContext =
  createContext<ShellSessionContextValue | null>(fallbackContext);

export function useShellSession(): ShellSessionContextValue | null {
  return useContext(ShellSessionContext);
}
