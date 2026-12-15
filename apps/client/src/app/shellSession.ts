import { createContext, useContext } from "react";
import type { LibraryView } from "../library/contracts";
import type {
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
  readonly searchDraft: string;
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
  storageKey: string;
}

const STORAGE_KEY = "fruitboard.step1.shellSession.v1";

function readStorage(): Record<string, unknown> {
  try {
    if (typeof window === "undefined" || !window.sessionStorage) return {};
    const raw = window.sessionStorage.getItem(STORAGE_KEY);
    if (raw === null) return {};
    const parsed: unknown = JSON.parse(raw);
    return typeof parsed === "object" && parsed !== null
      ? (parsed as Record<string, unknown>)
      : {};
  } catch {
    return {};
  }
}

function writeStorage(session: ShellSession): void {
  try {
    if (typeof window === "undefined" || !window.sessionStorage) return;
    window.sessionStorage.setItem(
      STORAGE_KEY,
      JSON.stringify({
        library: session.library,
        board: session.board,
        projectSelection: session.projectSelection,
        shellStatus: session.shellStatus,
      }),
    );
  } catch {
    // Session memory is best-effort; in-memory state still drives Back.
  }
}

export function createShellSession(): ShellSession {
  try {
    if (typeof window !== "undefined" && window.sessionStorage) {
      window.sessionStorage.removeItem(STORAGE_KEY);
    }
  } catch {
    // Ignore unavailable storage (private mode or test environment).
  }

  const entries = new Map<string, LocationEntry>();
  let current: LocationSnapshot = {
    key: "initial",
    pathname: "/",
    search: "",
    navigationType: "POP",
    initial: true,
  };
  let seenLocation = false;

  const initialStored = readStorage();

  const session: ShellSession = {
    storageKey: STORAGE_KEY,
    library: isValidLibraryState(initialStored["library"])
      ? initialStored["library"]
      : null,
    board: isValidBoardState(initialStored["board"])
      ? initialStored["board"]
      : null,
    projectSelection: isValidProjectSelection(initialStored["projectSelection"])
      ? initialStored["projectSelection"]
      : null,
    shellStatus: isValidShellStatus(initialStored["shellStatus"])
      ? initialStored["shellStatus"]
      : null,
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
      writeStorage(session);
    },
    setBoard(state) {
      session.board = state;
      writeStorage(session);
    },
    setProjectSelection(selection) {
      session.projectSelection = selection;
      writeStorage(session);
    },
    setShellStatus(status) {
      session.shellStatus = status;
      writeStorage(session);
    },
    hasSavedFocusFor(pathname, search) {
      if (pathname === "/library" && !isPluginsPath(pathname, search)) {
        return session.library?.focus !== null && session.library !== null;
      }
      if (pathname === "/library" && isPluginsPath(pathname, search)) {
        return true;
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

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function isValidLibraryState(value: unknown): value is LibrarySessionState {
  if (!isRecord(value)) return false;
  return (
    (value["rootId"] === null || typeof value["rootId"] === "string") &&
    typeof value["view"] === "object" &&
    value["view"] !== null &&
    typeof value["snapshotId"] === "string"
  );
}

function isValidBoardState(value: unknown): value is BoardSessionState {
  if (!isRecord(value)) return false;
  return (
    typeof value["searchDraft"] === "string" &&
    typeof value["sortKey"] === "string" &&
    typeof value["sortDirection"] === "string"
  );
}

function isValidProjectSelection(value: unknown): value is ProjectSelection {
  return (
    isRecord(value) &&
    typeof value["projectId"] === "string" &&
    (value["locationId"] === null || typeof value["locationId"] === "string")
  );
}

function isValidShellStatus(value: unknown): value is ShellStatusInfo {
  return isRecord(value) && typeof value["state"] === "string";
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
