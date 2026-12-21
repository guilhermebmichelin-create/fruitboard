import { FavoriteField, FilterGroup, FilterTray } from "../app/FilterTray";
import { Cover } from "../app/Cover";
import {
  useCallback,
  useEffect,
  useId,
  useMemo,
  useRef,
  useState,
} from "react";
import { Link, useNavigate, useSearchParams } from "react-router";
import { useFocusAfterCommit } from "../app/useFocusAfterCommit";
import {
  EMPTY_BOARD_FILTERS,
  displayBoardStageLabel,
  type BoardStage,
  type BoardAdapter,
  type BoardFilters,
} from "../board/contracts";
import { useProjectArchive } from "../board/useProjectArchive";
import {
  hasNoteSearch,
  NOTE_SEARCH_DEBOUNCE_MS,
  NOTE_SEARCH_MAX_CHARACTERS,
  subscribeProjectNoteChanges,
  validNoteSearch,
} from "../board/noteSearch";
import {
  captureScrollSnapshot,
  restoreScrollSnapshot,
  useShellSession,
  type LibraryFocusTarget,
  type LibrarySessionState,
  type ScrollSnapshot,
} from "../app/shellSession";
import { ProjectDetailsPanel } from "./ProjectDetailsPanel";
import { ProjectStrip } from "./ProjectStrip";
import { stripQualifier, stripReadings } from "./projectStripModel";
import { PluginExplorerPanel } from "./PluginExplorerPanel";
import { InstalledPluginsPanel } from "./InstalledPluginsPanel";
import {
  AlertFrameIcon,
  CancelFrameIcon,
  FolderFrameIcon,
  FolderSearchIcon,
  FreshnessTicksIcon,
  LibraryIndexIcon,
  NextTickIcon,
  PluginSignalIcon,
  PreviousTickIcon,
  RefreshFrameIcon,
  ScanFrameIcon,
  SearchFrameIcon,
  SortTicksIcon,
  UnavailableFrameIcon,
} from "./icons";
import {
  LIBRARY_PAGE_LIMIT,
  DEFAULT_LIBRARY_VIEW,
  type LibraryView,
  LibraryAdapterError,
  formatByteSizeDecimal,
  isScanAvailabilityUnavailable,
  isScanAvailabilityUnknown,
  type LibraryRenderContext,
  type DecimalString,
  type LibraryPage as LibraryPageData,
  type LibraryScanAdapter,
  type PublishedFileLocation,
  type ScanErrorCode,
  type ScanStatus,
} from "./contracts";

type PageState =
  | { readonly kind: "loading" }
  | { readonly kind: "error" }
  | {
      readonly kind: "ready";
      readonly page: LibraryPageData;
      readonly hasArchivedProjects: boolean;
      readonly refreshError: boolean;
    };

type PagePosition = {
  readonly cursor: string | null;
  readonly snapshotId: string | null;
};

type StatusState =
  | { readonly kind: "loading" }
  | { readonly kind: "error" }
  | {
      readonly kind: "ready";
      readonly statuses: readonly ScanStatus[];
      readonly refreshError: boolean;
    };

type ActionState =
  | { readonly kind: "idle" }
  | {
      readonly kind: "working";
      readonly rootId: string;
      readonly message: string;
    }
  | {
      readonly kind: "error";
      readonly rootId: string;
      readonly message: string;
    };

const terminalStates = new Set(["cancelled", "failed", "interrupted"]);

const cancelUnavailableMessage =
  "the scan could not be cancelled safely. refresh and try again.";

const restartPaginationCooldownMs = 250;
const activeScanRefreshIntervalMs = 5_000;
const eventRefreshCoalesceMs = 75;

type CoalescedRefresh = {
  adapter: LibraryScanAdapter;
  requestId: number;
  rerun: boolean;
  promise: Promise<void>;
};

type RuntimeHealthRefresh = {
  adapter: LibraryScanAdapter;
  promise: Promise<void>;
};

const scanErrorMessages: Readonly<Record<ScanErrorCode, string>> = {
  access_denied:
    "the folder could not be read. previous committed results were kept.",
  unavailable:
    "the folder is unavailable. previous committed results were kept.",
  unsupported:
    "this folder is not supported for scanning yet. previous committed results were kept.",
  resource_limit:
    "the scan reached a safe resource limit. previous committed results were kept.",
  conflict: "the scan state changed. refresh the status and try again.",
  not_found:
    "that folder is no longer tracked. refresh preferences to confirm.",
  cancelled: "the scan was cancelled. no new results were published.",
  internal:
    "the scan could not complete safely. previous committed results were kept.",
};

const formatDateTime = (value: string | null): string => {
  if (value === null) return "never";
  const date = new Date(value);
  if (Number.isNaN(date.valueOf())) return "unavailable";
  return `${new Intl.DateTimeFormat("en-US", {
    dateStyle: "medium",
    timeStyle: "short",
    timeZone: "UTC",
  }).format(date)} UTC`;
};

const formatBytes = (bytes: DecimalString): string => {
  try {
    return formatByteSizeDecimal(bytes);
  } catch {
    return "unavailable";
  }
};

const formatAvailability = (
  availability: ScanStatus["root"]["availability"],
) => {
  if (availability === "available") return "available";
  if (availability === "unavailable") return "unavailable";
  return "availability unknown";
};

const formatExecution = (status: ScanStatus): string => {
  if (status.state === "idle") return "not scanned yet";
  if (status.state === "queued") return "queued";
  if (status.state === "running") return "running";
  if (status.state === "completed") return "completed";
  if (status.state === "cancelled") return "cancelled";
  if (status.state === "failed") return "failed";
  return "interrupted";
};

const rootControlName = (
  status: ScanStatus,
  duplicateDisplayNames: ReadonlySet<string>,
): string =>
  duplicateDisplayNames.has(status.root.displayName)
    ? `${status.root.displayName} (${status.root.canonicalPath})`
    : status.root.displayName;

const statusNeedsPreviousResults = (status: ScanStatus): boolean =>
  terminalStates.has(status.state) ||
  status.state === "queued" ||
  status.state === "running" ||
  isScanAvailabilityUnavailable(status.root.availability);

const isStaleCursorError = (error: unknown): boolean =>
  error instanceof LibraryAdapterError && error.code === "stale_cursor";

const isInvalidCursorError = (error: unknown): boolean =>
  error instanceof LibraryAdapterError && error.code === "invalid_cursor";

const adapterKeys = new WeakMap<object, number>();
let nextAdapterKey = 0;

const getAdapterKey = (adapter: LibraryScanAdapter): number => {
  const existing = adapterKeys.get(adapter);
  if (existing !== undefined) return existing;
  nextAdapterKey += 1;
  adapterKeys.set(adapter, nextAdapterKey);
  return nextAdapterKey;
};

function LibraryIntegrationDisabled({
  variant,
}: {
  readonly variant: "no-adapter" | "feature-disabled";
}) {
  const featureDisabled = variant === "feature-disabled";
  return (
    <section
      aria-labelledby="library-disabled-title"
      className="state-panel state-panel--empty"
      data-library-state="disabled"
    >
      <div className="state-panel__icon">
        <FolderSearchIcon className="app-icon app-icon--large" />
      </div>
      <p className="eyebrow">
        {featureDisabled ? "build capability" : "desktop adapter"}
      </p>
      <h2 id="library-disabled-title" tabIndex={-1}>
        {featureDisabled
          ? "library scanning is not enabled in this build"
          : "library scanning is not enabled"}
      </h2>
      <p className="state-panel__description">
        {featureDisabled
          ? "the library list and scan controls are unavailable here."
          : "the desktop scanning adapter is not connected in this build. the library list and scan controls are unavailable here."}
      </p>
      <Link className="inline-action" to="/preferences">
        review scan roots
      </Link>
    </section>
  );
}

export function LibraryPage({
  adapter,
  boardAdapter,
  renderContext = "native",
}: {
  readonly adapter: LibraryScanAdapter | undefined;
  readonly boardAdapter?: BoardAdapter | undefined;
  readonly renderContext?: LibraryRenderContext;
}) {
  if (adapter === undefined)
    return <LibraryIntegrationDisabled variant="no-adapter" />;
  return (
    <ConnectedLibraryPage
      adapter={adapter}
      boardAdapter={boardAdapter}
      key={getAdapterKey(adapter)}
      renderContext={renderContext}
    />
  );
}

function ConnectedLibraryPage({
  adapter,
  boardAdapter,
  renderContext,
}: {
  readonly adapter: LibraryScanAdapter;
  readonly boardAdapter: BoardAdapter | undefined;
  readonly renderContext: LibraryRenderContext;
}) {
  const shell = useShellSession();
  const shellSession = shell?.session ?? null;
  const navigation = shell?.navigation ?? null;
  const setShellStatusCallback = shell?.setShellStatus ?? null;
  const [searchParams] = useSearchParams();
  const navigate = useNavigate();
  const pluginsView = searchParams.get("view")?.toLowerCase() === "plugins";
  const savedLibrary = shellSession?.library ?? null;
  const restoringOnMount =
    shell !== null && shell.navigation.navigationType === "POP";
  const [selectedRootId, setSelectedRootId] = useState<string | null>(
    savedLibrary?.rootId ?? null,
  );
  const [pagePosition, setPagePosition] = useState<PagePosition>(
    savedLibrary?.pagePosition ?? {
      cursor: null,
      snapshotId: null,
    },
  );
  const [view, setView] = useState<LibraryView>(
    savedLibrary?.view ?? DEFAULT_LIBRARY_VIEW,
  );
  const archived = view.archiveScope === "archived";
  const archive = useProjectArchive(boardAdapter);
  // Fetch the board's stage names only once the advanced controls are used.
  const [filtersUsed, setFiltersUsed] = useState(false);
  const [filterStages, setFilterStages] = useState<
    readonly BoardStage[] | null
  >(null);
  useEffect(() => {
    if (!filtersUsed || !boardAdapter) return;
    let active = true;
    void boardAdapter.getBoard().then(
      ({ stages }) => {
        if (active) setFilterStages(stages);
      },
      () => {
        if (active) setFilterStages([]);
      },
    );
    return () => {
      active = false;
    };
  }, [boardAdapter, filtersUsed]);
  const archiveScopeButton = useRef<HTMLButtonElement>(null);
  const [searchDraft, setSearchDraft] = useState(
    savedLibrary?.searchDraft ?? "",
  );
  const [noteSearchDraft, setNoteSearchDraft] = useState(
    savedLibrary?.noteSearchDraft ??
      savedLibrary?.view.filters?.noteSearch ??
      "",
  );
  const [loadedSnapshotId, setLoadedSnapshotId] = useState<string | null>(
    savedLibrary?.snapshotId ?? null,
  );
  const searchInput = useRef<HTMLInputElement>(null);
  const [cursorHistory, setCursorHistory] = useState<readonly PagePosition[]>(
    savedLibrary?.cursorHistory ?? [],
  );
  const focusTargetRef = useRef<LibraryFocusTarget | null>(
    savedLibrary?.focus ?? null,
  );
  const latestScrollRef = useRef<ScrollSnapshot>(
    savedLibrary?.scroll ?? { mainScrollTop: 0, windowY: 0 },
  );
  const returnFocusPending = useRef<LibraryFocusTarget | null>(
    restoringOnMount ? (savedLibrary?.focus ?? null) : null,
  );
  const returnScrollRef = useRef<ScrollSnapshot | null>(
    restoringOnMount ? (savedLibrary?.scroll ?? null) : null,
  );
  const restoredSnapshotRef = useRef<string | null>(
    restoringOnMount
      ? (savedLibrary?.snapshotId ??
          savedLibrary?.pagePosition.snapshotId ??
          null)
      : null,
  );
  const restoredScrollApplied = useRef(false);
  const lastPluginFocusKey = useRef<string | null>(null);
  const previousNavigationKey = useRef<string | null>(
    shell?.navigation.key ?? null,
  );
  const latestLibraryState = useRef<LibrarySessionState | null>(null);
  const [pageState, setPageState] = useState<PageState>({ kind: "loading" });
  // Project filtering and paging can temporarily clear the current page.
  const [explorerSnapshot, setExplorerSnapshot] = useState<Pick<
    LibraryPageData,
    "rootId" | "snapshotId"
  > | null>(null);
  const [statusState, setStatusState] = useState<StatusState>({
    kind: "loading",
  });
  const statusKind = useRef<StatusState["kind"]>("loading");
  const [pageAttempt, setPageAttempt] = useState(0);
  const [statusAttempt, setStatusAttempt] = useState(0);
  const [paginationNotice, setPaginationNotice] = useState<string | null>(null);
  const [pageAnnouncement, setPageAnnouncement] = useState("");
  const [scanNotice, setScanNotice] = useState("");
  const [scanAlert, setScanAlert] = useState("");
  const announcedStatuses = useRef<readonly ScanStatus[] | null>(null);
  const announcementRoot = useRef<string | null>(null);
  const lastPageAnnouncement = useRef("");
  const [actionState, setActionState] = useState<ActionState>({ kind: "idle" });
  const mounted = useRef(true);
  const pageRequestSequence = useRef(0);
  const statusRequestSequence = useRef(0);
  const actionSequence = useRef(0);
  const initialPageReadStarted = useRef(false);
  const initialStatusReadStarted = useRef(false);
  const pageRefreshes = useRef(new Map<string, CoalescedRefresh>());
  const statusRefresh = useRef<CoalescedRefresh | null>(null);
  const runtimeHealthRefresh = useRef<RuntimeHealthRefresh | null>(null);
  const loadPageReference = useRef<
    ((ensureFresh?: boolean) => Promise<void>) | null
  >(null);
  const loadStatusesReference = useRef<
    ((ensureFresh?: boolean) => Promise<void>) | null
  >(null);
  const refreshRuntimeHealthReference = useRef<(() => Promise<void>) | null>(
    null,
  );
  const reconcileTimer = useRef<number | null>(null);
  const reconcileLibraryPage = useRef(false);
  const pageFollowUpTimer = useRef<number | null>(null);
  const statusFollowUpTimer = useRef<number | null>(null);

  const { prepareFocus, cancelPendingFocus } = useFocusAfterCommit();
  const pendingPageFocus = useRef<ReturnType<typeof prepareFocus> | null>(null);
  const listHeadingReference = useRef<HTMLHeadingElement | null>(null);
  const scanButtonReferences = useRef(new Map<string, HTMLButtonElement>());
  const cancelButtonReferences = useRef(new Map<string, HTMLButtonElement>());
  const retryButtonReferences = useRef(new Map<string, HTMLButtonElement>());
  const unavailableRootActionReference = useRef<HTMLButtonElement | null>(null);
  const unavailableRootActionBusy = useRef(false);
  const [unavailableRootPending, setUnavailableRootPending] = useState(false);

  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
      if (pageFollowUpTimer.current !== null) {
        window.clearTimeout(pageFollowUpTimer.current);
        pageFollowUpTimer.current = null;
      }
      if (statusFollowUpTimer.current !== null) {
        window.clearTimeout(statusFollowUpTimer.current);
        statusFollowUpTimer.current = null;
      }
    };
  }, []);

  /**
   * The native console reports whether scanning is compiled into this
   * build separately from runtime worker health. Feature-off builds hide the
   * unsupported integration. Feature-enabled builds can keep showing saved
   * Library data after their worker stops. A probe failure is advisory: the
   * normal surfaces report their own recoverable states.
   */
  const [consoleState, setConsoleState] = useState<
    "unknown" | "enabled" | "disabled"
  >("unknown");
  const [runtimeAvailable, setRuntimeAvailable] = useState(true);
  const [subscriptionStateForAdapter, setSubscriptionStateForAdapter] =
    useState<{
      adapter: LibraryScanAdapter;
      state: "attached" | "unavailable";
    } | null>(null);
  const subscriptionState =
    subscriptionStateForAdapter?.adapter === adapter
      ? subscriptionStateForAdapter.state
      : "connecting";

  const refreshRuntimeHealth = useCallback(() => {
    const pending = runtimeHealthRefresh.current;
    if (pending?.adapter === adapter) {
      return pending.promise;
    }
    const refresh: RuntimeHealthRefresh = {
      adapter,
      promise: Promise.resolve(),
    };
    const request = Promise.resolve().then(async () => {
      try {
        const state = await adapter.getConsoleState();
        if (!mounted.current || runtimeHealthRefresh.current !== refresh)
          return;
        setConsoleState(state.enabled ? "enabled" : "disabled");
        setRuntimeAvailable(state.runtimeAvailable);
      } catch {
        // The saved Library page and last known scan health remain useful when
        // the advisory health probe itself cannot be reached.
        if (mounted.current && runtimeHealthRefresh.current === refresh) {
          setConsoleState((current) =>
            current === "unknown" ? "enabled" : current,
          );
        }
      } finally {
        if (runtimeHealthRefresh.current === refresh) {
          runtimeHealthRefresh.current = null;
        }
      }
    });
    refresh.promise = request;
    runtimeHealthRefresh.current = refresh;
    return request;
  }, [adapter]);

  useEffect(() => {
    refreshRuntimeHealthReference.current = refreshRuntimeHealth;
  }, [refreshRuntimeHealth]);

  useEffect(() => {
    void refreshRuntimeHealth();
  }, [refreshRuntimeHealth]);

  const statuses = useMemo(
    () => (statusState.kind === "ready" ? statusState.statuses : []),
    [statusState],
  );

  /**
   * The page always reads exactly one root. An explicit user choice wins
   * while it is still tracked; otherwise the first tracked root is read.
   * Derived during render so no effect needs to synchronize selection.
   */
  const resolvedRootId =
    selectedRootId !== null &&
    statuses.some((status) => status.root.id === selectedRootId)
      ? selectedRootId
      : (statuses[0]?.root.id ?? null);
  const resolvedRootIdReference = useRef<string | null>(resolvedRootId);
  const lastKnownStatuses = useRef<readonly ScanStatus[] | null>(null);

  useEffect(() => {
    resolvedRootIdReference.current = resolvedRootId;
  }, [resolvedRootId]);

  useEffect(() => {
    if (announcementRoot.current !== resolvedRootId) {
      if (announcementRoot.current !== null) {
        setScanNotice("");
        setScanAlert("");
      }
      announcementRoot.current = resolvedRootId;
    }
  }, [resolvedRootId]);

  useEffect(() => {
    if (statusState.kind !== "ready") return;
    const previous = announcedStatuses.current;
    announcedStatuses.current = statusState.statuses;
    if (previous === null) return;
    const names = new Map<string, number>();
    for (const { root } of statusState.statuses) {
      names.set(root.displayName, (names.get(root.displayName) ?? 0) + 1);
    }
    const changes = statusState.statuses.filter((status) => {
      const before = previous.find((item) => item.root.id === status.root.id);
      return (
        before !== undefined &&
        before.state !== status.state &&
        status.state !== "idle"
      );
    });
    const describe = (status: ScanStatus) => {
      const name =
        (names.get(status.root.displayName) ?? 0) > 1
          ? `${status.root.displayName} (${status.root.canonicalPath})`
          : status.root.displayName;
      return `scan for ${name} ${status.state}.`;
    };
    const polite = changes.filter(
      (status) => status.state !== "failed" && status.state !== "interrupted",
    );
    const urgent = changes.filter(
      (status) => status.state === "failed" || status.state === "interrupted",
    );
    if (polite.length) {
      if (!urgent.length) setScanAlert("");
      setScanNotice(polite.map(describe).join(" "));
    }
    if (urgent.length) {
      if (!polite.length) setScanNotice("");
      setScanAlert(urgent.map(describe).join(" "));
    }
  }, [statusState]);

  // Action progress and failures render (and announce) only in the scan
  // panel regions; the hidden regions carry scan transitions alone.
  const updateActionState = (next: ActionState) => {
    setActionState(next);
  };

  const hasNoRoots = statusState.kind === "ready" && statuses.length === 0;

  const duplicateDisplayNames = useMemo(() => {
    const counts = new Map<string, number>();
    const trackedRootIds = new Set<string>();
    for (const status of statuses) {
      trackedRootIds.add(status.root.id);
      counts.set(
        status.root.displayName,
        (counts.get(status.root.displayName) ?? 0) + 1,
      );
    }
    if (pageState.kind === "ready") {
      for (const record of pageState.page.records) {
        // Records whose root is tracked are already counted through the
        // status list; only detached historical records (removed roots)
        // add a second source, so their colliding names disambiguate.
        if (trackedRootIds.has(record.rootId)) continue;
        counts.set(
          record.rootDisplayName,
          (counts.get(record.rootDisplayName) ?? 0) + 1,
        );
      }
    }
    return new Set(
      [...counts.entries()]
        .filter(([, count]) => count > 1)
        .map(([name]) => name),
    );
  }, [pageState, statuses]);

  const lastRestartAtReference = useRef(0);
  const restartTimerReference = useRef<number | null>(null);
  const pendingRestartNoticeReference = useRef<string | undefined>(undefined);

  const performPaginationRestart = useCallback(
    (notice?: string, restorePageFocus = true) => {
      pageRequestSequence.current += 1;
      pendingPageFocus.current = restorePageFocus ? prepareFocus() : null;
      setPagePosition({ cursor: null, snapshotId: null });
      setCursorHistory([]);
      setPageState({ kind: "loading" });
      setExplorerSnapshot(null);
      setPaginationNotice(
        notice ??
          "the library results changed. pagination restarted at page 1.",
      );
      setPageAttempt((attempt) => attempt + 1);
    },
    [prepareFocus],
  );

  const restartPagination = useCallback(
    (notice?: string) => {
      if (restartTimerReference.current !== null) {
        pendingRestartNoticeReference.current = notice;
        return;
      }
      const elapsed = Date.now() - lastRestartAtReference.current;
      if (elapsed >= restartPaginationCooldownMs) {
        lastRestartAtReference.current = Date.now();
        performPaginationRestart(notice);
        return;
      }
      pendingRestartNoticeReference.current = notice;
      restartTimerReference.current = window.setTimeout(() => {
        restartTimerReference.current = null;
        if (!mounted.current) return;
        lastRestartAtReference.current = Date.now();
        const pendingNotice = pendingRestartNoticeReference.current;
        pendingRestartNoticeReference.current = undefined;
        performPaginationRestart(pendingNotice);
      }, restartPaginationCooldownMs - elapsed);
    },
    [performPaginationRestart],
  );

  const selectRoot = useCallback(
    (rootId: string) => {
      if (rootId === resolvedRootId) return;
      pageRequestSequence.current += 1;
      pendingPageFocus.current = null;
      cancelPendingFocus();
      resolvedRootIdReference.current = rootId;
      setSelectedRootId(rootId);
      setPagePosition({ cursor: null, snapshotId: null });
      setCursorHistory([]);
      setPaginationNotice(null);
      setPageState({ kind: "loading" });
      setPageAttempt((attempt) => attempt + 1);
    },
    [cancelPendingFocus, resolvedRootId],
  );

  const changeView = useCallback(
    (next: LibraryView) => {
      pageRequestSequence.current += 1;
      cancelPendingFocus();
      pendingPageFocus.current = null;
      setCursorHistory([]);
      setPagePosition({ cursor: null, snapshotId: null });
      setPaginationNotice(null);
      setPageState({ kind: "loading" });
      setView(next);
    },
    [cancelPendingFocus],
  );

  useEffect(() => {
    const search = searchDraft.trim();
    if (search === view.search) return;
    const timer = window.setTimeout(() => changeView({ ...view, search }), 180);
    return () => window.clearTimeout(timer);
  }, [changeView, searchDraft, view]);

  const noteSearch = view.filters?.noteSearch ?? "";
  const noteSearchValid = validNoteSearch(noteSearchDraft);
  const noteSearchTooLong =
    Array.from(noteSearchDraft).length > NOTE_SEARCH_MAX_CHARACTERS;
  const requestedNoteSearch = noteSearchValid
    ? hasNoteSearch(noteSearchDraft)
      ? noteSearchDraft
      : ""
    : noteSearch;
  const noteFilters = useMemo(() => {
    const filters = {
      ...(view.filters ?? EMPTY_BOARD_FILTERS),
      noteSearch: requestedNoteSearch || undefined,
    };
    return JSON.stringify(filters) === JSON.stringify(EMPTY_BOARD_FILTERS)
      ? null
      : filters;
  }, [requestedNoteSearch, view.filters]);
  useEffect(() => {
    if (requestedNoteSearch === noteSearch) return;
    const timer = window.setTimeout(() => {
      changeView({ ...view, filters: noteFilters });
    }, NOTE_SEARCH_DEBOUNCE_MS);
    return () => window.clearTimeout(timer);
  }, [changeView, noteFilters, noteSearch, requestedNoteSearch, view]);

  useEffect(() => {
    if (noteSearch === "") return;
    return subscribeProjectNoteChanges(() =>
      performPaginationRestart("Note search results updated.", false),
    );
  }, [noteSearch, performPaginationRestart]);

  const clearFilters = () => {
    setSearchDraft("");
    setNoteSearchDraft("");
    changeView({
      ...view,
      search: "",
      presence: null,
      filters: null,
      createdFrom: null,
      createdTo: null,
    });
    searchInput.current?.focus();
  };
  const filtered =
    view.search !== "" ||
    view.presence !== null ||
    view.filters != null ||
    !!view.createdFrom ||
    !!view.createdTo;
  const libraryFilters = view.filters ?? EMPTY_BOARD_FILTERS;
  const setLibraryFilter = (patch: Partial<BoardFilters>) =>
    changeView({ ...view, filters: { ...libraryFilters, ...patch } });

  const loadPage = useCallback(
    async (ensureFresh = false) => {
      const requestPosition = pagePosition;
      const requestRootId = resolvedRootId;
      if (requestRootId === null) return;
      const loadKey = JSON.stringify([
        requestRootId,
        view,
        requestPosition.cursor,
        requestPosition.snapshotId,
      ]);
      const pending = pageRefreshes.current.get(loadKey);
      if (pending !== undefined) {
        if (
          pending.adapter !== adapter &&
          pending.requestId === pageRequestSequence.current
        ) {
          pageRequestSequence.current += 1;
        }
        if (
          ensureFresh ||
          pending.adapter !== adapter ||
          pending.requestId !== pageRequestSequence.current
        ) {
          pending.rerun = true;
        }
        return pending.promise;
      }

      const requestId = ++pageRequestSequence.current;
      const refresh: CoalescedRefresh = {
        adapter,
        requestId,
        rerun: false,
        promise: Promise.resolve(),
      };
      pageRefreshes.current.set(loadKey, refresh);
      const isCurrentRequest = () =>
        mounted.current && pageRequestSequence.current === requestId;

      const promise = (async () => {
        try {
          const page = await adapter.getLibraryPage({
            rootId: requestRootId,
            cursor: requestPosition.cursor,
            limit: LIBRARY_PAGE_LIMIT,
            ...((archived || filtered || view.sort !== "path") && {
              view,
            }),
          });
          if (!isCurrentRequest()) return;
          if (page.rootId !== requestRootId) {
            // A page for a different root is a contract violation, not a
            // pagination problem. Restarting here re-allocates `pagePosition`,
            // which re-fires this effect and re-issues the same request, so the
            // restart can never terminate on its own. Fail terminally instead and
            // let the existing "Try again" action be the only way forward.
            setPaginationNotice(null);
            setPageState((previous) =>
              previous.kind === "ready"
                ? { ...previous, refreshError: true }
                : { kind: "error" },
            );
            return;
          }
          // A snapshot change is a genuine concurrent publication. This branch is
          // self-limiting: `performPaginationRestart` clears the cursor, and the
          // check below requires a non-null cursor, so it cannot re-fire.
          if (
            requestPosition.cursor !== null &&
            (requestPosition.snapshotId === null ||
              page.snapshotId !== requestPosition.snapshotId)
          ) {
            restartPagination();
            return;
          }
          const hasArchivedProjects =
            boardAdapter !== undefined &&
            !archived &&
            !filtered &&
            requestPosition.cursor === null &&
            page.records.length === 0 &&
            (await adapter
              .getLibraryPage({
                rootId: requestRootId,
                limit: 1,
                cursor: null,
                view: { ...DEFAULT_LIBRARY_VIEW, archiveScope: "archived" },
              })
              .then(
                (archivePage) =>
                  archivePage.rootId === requestRootId &&
                  archivePage.snapshotId === page.snapshotId &&
                  archivePage.records.length > 0,
                () => false,
              ));
          if (!isCurrentRequest()) return;
          setPageState({
            kind: "ready",
            page,
            hasArchivedProjects,
            refreshError: false,
          });
          setLoadedSnapshotId(page.snapshotId);
          const expectedSnapshot = restoredSnapshotRef.current;
          if (expectedSnapshot !== null) {
            restoredSnapshotRef.current = null;
            if (page.snapshotId !== expectedSnapshot) {
              setPaginationNotice(
                "the committed library snapshot changed. pagination restarted at page 1.",
              );
            }
          }
          setExplorerSnapshot({
            rootId: page.rootId,
            snapshotId: page.snapshotId,
          });
        } catch (error) {
          if (!isCurrentRequest()) return;
          if (
            (isStaleCursorError(error) || isInvalidCursorError(error)) &&
            requestPosition.cursor !== null
          ) {
            restartPagination(
              isInvalidCursorError(error)
                ? "the saved library position was invalid. pagination restarted at page 1."
                : undefined,
            );
            return;
          }
          setPageState((previous) =>
            previous.kind === "ready"
              ? { ...previous, refreshError: true }
              : { kind: "error" },
          );
        } finally {
          if (pageRefreshes.current.get(loadKey) === refresh) {
            pageRefreshes.current.delete(loadKey);
          }
          if (
            refresh.rerun &&
            mounted.current &&
            pageFollowUpTimer.current === null
          ) {
            pageFollowUpTimer.current = window.setTimeout(() => {
              pageFollowUpTimer.current = null;
              if (mounted.current) void loadPageReference.current?.(true);
            }, 0);
          }
        }
      })();
      refresh.promise = promise;
      return promise;
    },
    [
      adapter,
      archived,
      boardAdapter,
      filtered,
      pagePosition,
      resolvedRootId,
      restartPagination,
      view,
    ],
  );

  const loadStatuses = useCallback(
    (ensureFresh = false) => {
      const pending = statusRefresh.current;
      if (pending !== null) {
        if (
          pending.adapter !== adapter &&
          pending.requestId === statusRequestSequence.current
        ) {
          statusRequestSequence.current += 1;
        }
        if (
          ensureFresh ||
          pending.adapter !== adapter ||
          pending.requestId !== statusRequestSequence.current
        ) {
          pending.rerun = true;
        }
        return pending.promise;
      }
      const refresh: CoalescedRefresh = {
        adapter,
        requestId: statusRequestSequence.current + 1,
        rerun: false,
        promise: Promise.resolve(),
      };
      statusRefresh.current = refresh;
      const requestId = ++statusRequestSequence.current;
      const isCurrentRequest = () =>
        mounted.current && statusRequestSequence.current === requestId;

      const promise = (async () => {
        try {
          const statuses = await adapter.listScanStatuses();
          if (!isCurrentRequest()) return;
          const previousStatuses = lastKnownStatuses.current;
          lastKnownStatuses.current = statuses;
          statusKind.current = "ready";
          setStatusState({ kind: "ready", statuses, refreshError: false });
          const selectedRootPublished = statuses.some((status) => {
            if (
              status.root.id !== resolvedRootIdReference.current ||
              status.state !== "completed"
            ) {
              return false;
            }
            const previous = previousStatuses?.find(
              (candidate) => candidate.root.id === status.root.id,
            );
            return previous !== undefined && previous.state !== "completed";
          });
          if (selectedRootPublished) {
            void loadPageReference.current?.(true);
          }
        } catch {
          if (!isCurrentRequest()) return;
          // The scan panel's persistent alert renders this failure once.
          if (statusKind.current !== "ready") statusKind.current = "error";
          setStatusState((previous) =>
            previous.kind === "ready"
              ? { ...previous, refreshError: true }
              : { kind: "error" },
          );
        } finally {
          if (statusRefresh.current === refresh) statusRefresh.current = null;
          if (
            refresh.rerun &&
            mounted.current &&
            statusFollowUpTimer.current === null
          ) {
            statusFollowUpTimer.current = window.setTimeout(() => {
              statusFollowUpTimer.current = null;
              if (mounted.current) void loadStatusesReference.current?.();
            }, 0);
          }
        }
      })();
      refresh.promise = promise;
      return promise;
    },
    [adapter],
  );

  useEffect(() => {
    loadStatusesReference.current = loadStatuses;
  }, [loadStatuses]);

  useEffect(() => {
    loadPageReference.current = loadPage;
  }, [loadPage]);

  const scheduleReconciliation = useCallback((includeLibraryPage: boolean) => {
    reconcileLibraryPage.current ||= includeLibraryPage;
    if (reconcileTimer.current !== null) return;
    reconcileTimer.current = window.setTimeout(() => {
      reconcileTimer.current = null;
      const refreshPage = reconcileLibraryPage.current;
      reconcileLibraryPage.current = false;
      if (!mounted.current) return;
      void refreshRuntimeHealthReference.current?.();
      void loadStatusesReference.current?.(true);
      if (refreshPage) void loadPageReference.current?.(true);
    }, eventRefreshCoalesceMs);
  }, []);

  useEffect(() => {
    if (consoleState !== "enabled") return;
    const timer = window.setTimeout(() => {
      initialPageReadStarted.current = true;
      void loadPage();
    }, 0);
    return () => window.clearTimeout(timer);
  }, [consoleState, loadPage, pageAttempt]);

  useEffect(() => {
    if (consoleState !== "enabled") return;
    const timer = window.setTimeout(() => {
      initialStatusReadStarted.current = true;
      void loadStatuses();
    }, 0);
    return () => window.clearTimeout(timer);
  }, [consoleState, loadStatuses, statusAttempt]);

  useEffect(() => {
    if (consoleState !== "enabled") return;
    let active = true;
    const unsubscribe = adapter.subscribe(
      () => {
        if (active) scheduleReconciliation(true);
      },
      (state) => {
        if (!active) return;
        setSubscriptionStateForAdapter({ adapter, state });
        // If registration resolves after a snapshot has started, re-read so
        // no transition is lost in the gap. If it resolves first, the initial
        // snapshots will run after attachment. A failed listener also needs a
        // fresh activity decision for bounded fallback polling.
        if (
          state === "unavailable" ||
          initialPageReadStarted.current ||
          initialStatusReadStarted.current
        ) {
          scheduleReconciliation(true);
        }
      },
    );
    const reconcileOnFocus = () => {
      if (!active) return;
      scheduleReconciliation(true);
    };
    const reconcileWhenVisible = () => {
      if (document.visibilityState === "visible") reconcileOnFocus();
    };
    window.addEventListener("focus", reconcileOnFocus);
    document.addEventListener("visibilitychange", reconcileWhenVisible);
    return () => {
      active = false;
      window.removeEventListener("focus", reconcileOnFocus);
      document.removeEventListener("visibilitychange", reconcileWhenVisible);
      if (reconcileTimer.current !== null) {
        window.clearTimeout(reconcileTimer.current);
        reconcileTimer.current = null;
      }
      reconcileLibraryPage.current = false;
      unsubscribe();
    };
  }, [adapter, consoleState, scheduleReconciliation]);

  const hasActiveScan = statuses.some(
    (status) => status.state === "queued" || status.state === "running",
  );

  useEffect(() => {
    if (consoleState !== "enabled" || !hasActiveScan) return;
    if (!runtimeAvailable) return;
    const timer = window.setInterval(() => {
      void refreshRuntimeHealth();
      if (subscriptionState !== "attached") void loadStatuses();
    }, activeScanRefreshIntervalMs);
    return () => window.clearInterval(timer);
  }, [
    consoleState,
    hasActiveScan,
    loadStatuses,
    refreshRuntimeHealth,
    runtimeAvailable,
    subscriptionState,
  ]);

  useEffect(() => {
    if (pageState.kind !== "loading" && pendingPageFocus.current) {
      const restoreFocus = pendingPageFocus.current;
      pendingPageFocus.current = null;
      restoreFocus(() => listHeadingReference.current);
    }
  }, [pageState]);

  const pageNumber = cursorHistory.length + 1;
  useEffect(() => {
    if (pageState.kind !== "ready") return;
    const count = pageState.page.records.length;
    const announcement =
      count === 0
        ? `no projects to show on page ${pageNumber}.`
        : `${count} committed ${count === 1 ? "location" : "locations"} on page ${pageNumber}`;
    const key = `${resolvedRootId}:${pageNumber}:${announcement}`;
    if (lastPageAnnouncement.current === key) return;
    const timer = window.setTimeout(() => {
      lastPageAnnouncement.current = key;
      if (mounted.current) setPageAnnouncement(announcement);
    }, 0);
    return () => window.clearTimeout(timer);
  }, [pageState, pageNumber, resolvedRootId]);

  const refreshAfterAction = useCallback(
    async (requestId: number) => {
      const isCurrentAction = () =>
        mounted.current && actionSequence.current === requestId;
      if (!isCurrentAction()) return false;
      await refreshRuntimeHealth();
      if (!isCurrentAction()) return false;
      await loadStatuses(true);
      if (!isCurrentAction()) return false;
      await loadPageReference.current?.(true);
      return isCurrentAction();
    },
    [loadStatuses, refreshRuntimeHealth],
  );

  const runScan = async (
    status: ScanStatus,
    action: "retry" | "scan-now",
    focusOrigin?: () => HTMLElement | null,
  ) => {
    if (status.state === "queued" || status.state === "running") return;
    const retry = action === "retry";
    const restoreFocus = prepareFocus();
    const requestId = ++actionSequence.current;
    const isCurrentAction = () =>
      mounted.current && actionSequence.current === requestId;
    const rootId = status.root.id;
    const name = rootControlName(status, duplicateDisplayNames);
    updateActionState({
      kind: "working",
      rootId,
      message: retry ? `retrying ${name}…` : `queueing a scan for ${name}…`,
    });
    try {
      if (retry) {
        let revived = false;
        if (status.jobId !== null) {
          try {
            await adapter.retryScan(status.jobId);
            revived = true;
          } catch (retryError) {
            // A status snapshot can race a terminal transition (the chain was
            // cancelled or its retry budget exhausted after the control
            // rendered). The durable ledger never revives a terminal chain,
            // so a conflict falls back to a fresh explicit scan — the same
            // user intent — instead of dead-ending on "state changed". Other
            // typed failures still surface their own safe copy.
            if (
              !(retryError instanceof LibraryAdapterError) ||
              retryError.code !== "conflict"
            ) {
              throw retryError;
            }
          }
        }
        if (!revived) {
          await adapter.scanNow(rootId);
        }
      } else {
        await adapter.scanNow(rootId);
      }
      if (!isCurrentAction()) return;
      if (!(await refreshAfterAction(requestId))) return;
      updateActionState({ kind: "idle" });
      restoreFocus(
        () =>
          cancelButtonReferences.current.get(rootId) ??
          focusOrigin?.() ??
          unavailableRootActionReference.current ??
          null,
        isCurrentAction,
      );
    } catch (error) {
      if (!isCurrentAction()) return;
      await refreshAfterAction(requestId);
      if (!isCurrentAction()) return;
      const code =
        error instanceof LibraryAdapterError &&
        error.code !== "stale_cursor" &&
        error.code !== "invalid_cursor"
          ? error.code
          : "internal";
      updateActionState({
        kind: "error",
        rootId,
        message:
          code === "unavailable"
            ? "scanning is unavailable. restart Fruitboard to continue; saved library results are still available."
            : scanErrorMessages[code],
      });
      restoreFocus(
        () =>
          focusOrigin?.() ??
          retryButtonReferences.current.get(rootId) ??
          scanButtonReferences.current.get(rootId) ??
          unavailableRootActionReference.current ??
          null,
        isCurrentAction,
      );
    }
  };

  const cancelScan = async (status: ScanStatus) => {
    const restoreFocus = prepareFocus();
    const rootId = status.root.id;
    if (status.jobId === null) {
      updateActionState({
        kind: "error",
        rootId,
        message: cancelUnavailableMessage,
      });
      restoreFocus(() => cancelButtonReferences.current.get(rootId) ?? null);
      void loadStatuses();
      return;
    }
    const requestId = ++actionSequence.current;
    const isCurrentAction = () =>
      mounted.current && actionSequence.current === requestId;
    const name = rootControlName(status, duplicateDisplayNames);
    updateActionState({
      kind: "working",
      rootId,
      message: `cancelling the scan for ${name}…`,
    });
    try {
      await adapter.cancelScan(status.jobId);
      if (!isCurrentAction()) return;
      if (!(await refreshAfterAction(requestId))) return;
      updateActionState({ kind: "idle" });
      restoreFocus(
        () =>
          retryButtonReferences.current.get(rootId) ??
          scanButtonReferences.current.get(rootId) ??
          null,
        isCurrentAction,
      );
    } catch {
      if (!isCurrentAction()) return;
      await refreshAfterAction(requestId);
      if (!isCurrentAction()) return;
      updateActionState({
        kind: "error",
        rootId,
        message: cancelUnavailableMessage,
      });
      restoreFocus(
        () => cancelButtonReferences.current.get(rootId) ?? null,
        isCurrentAction,
      );
    }
  };

  const goToNextPage = () => {
    if (pageState.kind !== "ready" || pageState.page.nextCursor === null)
      return;
    pageRequestSequence.current += 1;
    pendingPageFocus.current = prepareFocus();
    setPaginationNotice(null);
    setPageState({ kind: "loading" });
    setCursorHistory((history) => [...history, pagePosition]);
    setPagePosition({
      cursor: pageState.page.nextCursor,
      snapshotId: pageState.page.snapshotId,
    });
  };

  const goToPreviousPage = () => {
    if (cursorHistory.length === 0) return;
    const previousPosition = cursorHistory[cursorHistory.length - 1];
    if (previousPosition === undefined) return;
    pageRequestSequence.current += 1;
    pendingPageFocus.current = prepareFocus();
    setPaginationNotice(null);
    setPageState({ kind: "loading" });
    setCursorHistory((history) => history.slice(0, -1));
    setPagePosition(previousPosition);
  };

  useEffect(() => {
    latestLibraryState.current = {
      rootId: selectedRootId,
      view,
      searchDraft,
      noteSearchDraft,
      cursorHistory,
      pagePosition,
      snapshotId: loadedSnapshotId,
      scroll: latestScrollRef.current,
      focus: focusTargetRef.current,
    };
    if (shellSession === null || latestLibraryState.current === null) return;
    shellSession.setLibrary({
      ...latestLibraryState.current,
      scroll: latestScrollRef.current,
      focus: focusTargetRef.current,
    });
  }, [
    cursorHistory,
    loadedSnapshotId,
    pagePosition,
    searchDraft,
    noteSearchDraft,
    selectedRootId,
    shellSession,
    view,
  ]);

  useEffect(() => {
    const main = document.querySelector<HTMLElement>(".main-content");
    const onScroll = () => {
      latestScrollRef.current = captureScrollSnapshot();
      if (shellSession !== null && latestLibraryState.current !== null) {
        shellSession.setLibrary({
          ...latestLibraryState.current,
          scroll: latestScrollRef.current,
          focus: focusTargetRef.current,
        });
      }
    };
    window.addEventListener("scroll", onScroll, { passive: true });
    main?.addEventListener("scroll", onScroll, { passive: true });
    return () => {
      window.removeEventListener("scroll", onScroll);
      main?.removeEventListener("scroll", onScroll);
      if (shellSession !== null && latestLibraryState.current !== null) {
        latestScrollRef.current = captureScrollSnapshot();
        shellSession.setLibrary({
          ...latestLibraryState.current,
          scroll: latestScrollRef.current,
          focus: focusTargetRef.current,
        });
      }
    };
  }, [shellSession]);

  useEffect(() => {
    if (shell === null || navigation === null) return;
    if (previousNavigationKey.current === navigation.key) return;
    previousNavigationKey.current = navigation.key;
    if (navigation.navigationType === "POP") {
      const saved = shell.session.library;
      if (!pluginsView && saved?.focus) {
        returnFocusPending.current = saved.focus;
        returnScrollRef.current = saved.scroll;
        restoredScrollApplied.current = false;
      } else if (pluginsView) {
        returnFocusPending.current = null;
        returnScrollRef.current = saved?.scroll ?? null;
        restoredScrollApplied.current = false;
      }
    }
  }, [navigation, pluginsView, shell]);

  useEffect(() => {
    if (shell === null) return;
    const snapshot = returnScrollRef.current;
    if (
      !restoredScrollApplied.current &&
      snapshot !== null &&
      navigation?.navigationType === "POP" &&
      pageState.kind === "ready"
    ) {
      restoreScrollSnapshot(snapshot);
      restoredScrollApplied.current = true;
    }

    const target = returnFocusPending.current;
    if (target === null) return;

    let element: HTMLElement | null;
    if (target.kind === "record-open") {
      if (pageState.kind === "loading" && consoleState !== "disabled") return;
      element =
        pageState.kind === "ready" ? findRecordLink(target.locationId) : null;
    } else if (target.kind === "plugins-jump") {
      if (statusState.kind !== "ready" || resolvedRootId === null) return;
      element = document.getElementById("library-plugins-jump");
    } else {
      element = document.getElementById(target.elementId);
    }

    if (element !== null) {
      if (snapshot !== null) restoreScrollSnapshot(snapshot);
      element.focus({ preventScroll: true });
      if (snapshot !== null) restoreScrollSnapshot(snapshot);
      returnFocusPending.current = null;
      return;
    }

    if (
      target.kind === "record-open" &&
      (pageState.kind !== "loading" || consoleState === "disabled")
    ) {
      const heading =
        document.getElementById("library-list-title") ??
        document.getElementById("library-no-matches") ??
        document.getElementById("library-empty-title") ??
        document.getElementById("library-error-title") ??
        document.getElementById("library-disabled-title");
      if (heading !== null) {
        heading.focus({ preventScroll: true });
        returnFocusPending.current = null;
      }
    }
  }, [
    consoleState,
    navigation,
    pageState,
    pluginsView,
    resolvedRootId,
    shell,
    statusState,
  ]);

  useEffect(() => {
    if (shell === null || !pluginsView || statusState.kind === "loading") {
      return;
    }
    const entry = shell.navigation;
    if (!(
      entry.navigationType === "PUSH" ||
      entry.navigationType === "POP" ||
      entry.initial
    )) {
      return;
    }
    const focusKey = `${entry.key}:${entry.navigationType}`;
    if (lastPluginFocusKey.current === focusKey) return;
    const heading = document.getElementById("plugin-explorer-title");
    if (heading === null) return;
    lastPluginFocusKey.current = focusKey;
    heading.focus({ preventScroll: true });
  }, [pageState, pluginsView, resolvedRootId, shell, statusState]);

  useEffect(() => {
    if (setShellStatusCallback === null) return;
    if (statusState.kind === "loading") {
      setShellStatusCallback({
        rootLabel: null,
        rootDetail: null,
        lastScanAt: null,
        state: "loading",
      });
      return;
    }
    if (statusState.kind === "error") {
      setShellStatusCallback({
        rootLabel: null,
        rootDetail: null,
        lastScanAt: null,
        state: "unavailable",
      });
      return;
    }
    const currentStatuses = statusState.statuses;
    if (currentStatuses.length === 0 || resolvedRootId === null) {
      setShellStatusCallback({
        rootLabel: "no scan roots",
        rootDetail: "add a folder in preferences",
        lastScanAt: null,
        state: "idle",
      });
      return;
    }
    const status = currentStatuses.find(
      (candidate) => candidate.root.id === resolvedRootId,
    );
    if (status === undefined) return;
    const duplicateName =
      currentStatuses.filter(
        (candidate) => candidate.root.displayName === status.root.displayName,
      ).length > 1;
    setShellStatusCallback({
      rootLabel: duplicateName
        ? `${status.root.displayName} (${status.root.canonicalPath})`
        : status.root.displayName,
      rootDetail: `${status.root.enabled ? "enabled" : "disabled"} · ${
        status.root.mode === "driveVirtual" ? "virtual drive" : "local folder"
      } · ${formatAvailability(status.root.availability)}`,
      lastScanAt: status.lastSuccessfulScanAt,
      state:
        status.root.availability === "unavailable"
          ? "unavailable"
          : status.state === "queued" || status.state === "running"
            ? "working"
            : "ready",
    });
  }, [resolvedRootId, setShellStatusCallback, statusState]);

  const persistLibraryMemory = (focus?: LibraryFocusTarget) => {
    if (focus !== undefined) focusTargetRef.current = focus;
    latestScrollRef.current = captureScrollSnapshot();
    if (shellSession !== null && latestLibraryState.current !== null) {
      shellSession.setLibrary({
        ...latestLibraryState.current,
        scroll: latestScrollRef.current,
        focus: focusTargetRef.current,
      });
    }
  };

  const rememberPluginsJump = () => {
    persistLibraryMemory({ kind: "plugins-jump" });
  };

  if (consoleState === "disabled") {
    return (
      <>
        <LibraryIntegrationDisabled variant="feature-disabled" />
        {pluginsView && (
          <div className="library-page">
            <div className="library-results">
              <h2>Saved references</h2>
              <p>
                These lists are independent. Fruitboard does not match files to
                saved references.
              </p>
            </div>
            <InstalledPluginsPanel adapter={adapter} />
          </div>
        )}
      </>
    );
  }

  if (pageState.kind === "loading" && statusState.kind === "loading") {
    return (
      <section
        aria-busy="true"
        aria-labelledby="library-loading-title"
        className="library-page library-page--loading"
        data-library-state="loading"
      >
        <p className="eyebrow">committed file locations</p>
        <div aria-hidden="true" className="library-loading-frame" />
        <h2 id="library-loading-title" tabIndex={-1}>
          loading your library
        </h2>
        <p aria-live="polite" className="library-loading-copy" role="status">
          reading committed results and scan status…
        </p>
      </section>
    );
  }

  const page = pageState.kind === "ready" ? pageState.page : null;
  const pageHasRecords = page !== null && page.records.length > 0;
  const hasArchivedProjects =
    pageState.kind === "ready" && pageState.hasArchivedProjects;
  const selectedStatus =
    resolvedRootId === null
      ? null
      : (statuses.find((status) => status.root.id === resolvedRootId) ?? null);
  const staleResults =
    selectedStatus !== null && statusNeedsPreviousResults(selectedStatus);
  const rootUnavailable =
    selectedStatus !== null &&
    isScanAvailabilityUnavailable(selectedStatus.root.availability);
  const showEmptyForMissingRoots = hasNoRoots && pageState.kind !== "error";
  const libraryState =
    pageState.kind === "error"
      ? "error"
      : showEmptyForMissingRoots
        ? "empty"
        : page === null
          ? "loading"
          : pageHasRecords && staleResults
            ? "stale-results"
            : !pageHasRecords && rootUnavailable
              ? "unavailable"
              : !pageHasRecords && staleResults
                ? "stale-results"
                : !pageHasRecords
                  ? "empty"
                  : "populated";

  const selectedRootLabel =
    selectedStatus === null
      ? null
      : rootControlName(selectedStatus, duplicateDisplayNames);
  const unavailableRootActiveScan =
    selectedStatus !== null &&
    (selectedStatus.state === "queued" || selectedStatus.state === "running");
  const unavailableRootRetry = selectedStatus?.retryAvailable ?? false;
  const unavailableRootBusy =
    unavailableRootPending ||
    (selectedStatus !== null &&
      actionState.kind === "working" &&
      actionState.rootId === selectedStatus.root.id);
  const unavailableRootDisabledReason =
    selectedStatus === null
      ? null
      : unavailableRootBusy
        ? "a scan action is already in progress for this root."
        : unavailableRootActiveScan
          ? `a scan is already ${selectedStatus.state} for this root.`
          : !selectedStatus.root.enabled
            ? "enable this root in preferences."
            : !runtimeAvailable
              ? "restart Fruitboard to resume scanning."
              : null;
  const unavailableRootDisabled = unavailableRootDisabledReason !== null;
  const announcedPage = pageAnnouncement;

  return (
    <div
      className="library-page"
      data-library-state={libraryState}
      data-review-adapter={
        renderContext === "review-harness" ? "fake-or-proposed" : "native"
      }
    >
      <p
        aria-atomic="true"
        aria-live="polite"
        className="library-visually-hidden"
        role="status"
      >
        {announcedPage}
      </p>
      <p
        aria-atomic="true"
        className="library-visually-hidden library-scan-announcement"
        role="status"
      >
        {scanNotice}
      </p>
      <p
        aria-atomic="true"
        className="library-visually-hidden library-scan-alert"
        role="alert"
      >
        {scanAlert}
      </p>
      <p
        aria-atomic="true"
        className={
          archive.error === null
            ? "library-visually-hidden"
            : "library-inline-error"
        }
        role="alert"
      >
        {archive.error ?? ""}
      </p>
      <section
        className="library-toolbar"
        aria-labelledby="library-content-title"
      >
        <header className="library-index-heading">
          <h2
            id="library-content-title"
            className={
              !archived && statuses.length > 0
                ? "library-visually-hidden"
                : undefined
            }
          >
            <LibraryIndexIcon className="app-icon" />
            {pluginsView
              ? "Reference folder"
              : archived
                ? "Archive"
                : "project index"}
          </h2>
          {statusState.kind === "ready" && statuses.length > 0 && (
            <label
              className="index-field library-folder"
              htmlFor="library-root-select"
            >
              <span>
                <FolderFrameIcon className="app-icon app-icon--small" />
                scan root
              </span>
              <select
                id="library-root-select"
                onChange={(event) => selectRoot(event.target.value)}
                value={resolvedRootId ?? ""}
              >
                {statuses.map((status) => (
                  <option key={status.root.id} value={status.root.id}>
                    {rootControlName(status, duplicateDisplayNames)}
                  </option>
                ))}
              </select>
            </label>
          )}
          <div className="library-jumps">
            {!pluginsView && (
              <>
                <button
                  aria-disabled={archive.pending}
                  aria-pressed={archived}
                  className="library-button library-button--secondary"
                  onClick={() => {
                    if (!archive.pending) {
                      changeView({
                        ...view,
                        archiveScope: archived ? undefined : "archived",
                        ...(requestedNoteSearch !== noteSearch && {
                          filters: noteFilters,
                        }),
                      });
                    }
                  }}
                  ref={archiveScopeButton}
                  type="button"
                >
                  Archive
                </button>
                {selectedStatus && (
                  <Link
                    className="library-jumps__link"
                    id="library-plugins-jump"
                    onClick={rememberPluginsJump}
                    to="/library?view=plugins"
                  >
                    <PluginSignalIcon className="app-icon app-icon--small" />
                    plugins
                  </Link>
                )}
              </>
            )}
            <button
              type="button"
              onClick={() =>
                document.getElementById("scan-status-title")?.focus()
              }
            >
              <ScanFrameIcon className="app-icon app-icon--small" />
              scan status
            </button>
          </div>
        </header>
        {renderContext === "review-harness" && (
          <span className="library-review-badge">
            review harness · fake adapter
          </span>
        )}
        {!pluginsView && selectedStatus !== null && (
          <SelectedRootScanBar
            actionState={actionState}
            cancelButtonReferences={cancelButtonReferences}
            duplicateDisplayNames={duplicateDisplayNames}
            onCancel={() => {
              void cancelScan(selectedStatus);
            }}
            onRun={(action) => {
              void runScan(selectedStatus, action);
            }}
            retryButtonReferences={retryButtonReferences}
            runtimeAvailable={runtimeAvailable}
            scanButtonReferences={scanButtonReferences}
            status={selectedStatus}
          />
        )}
        {!pluginsView &&
          statusState.kind === "ready" &&
          statuses.length > 0 && (
            <div className="library-controls">
              <label className="index-field" htmlFor="library-search">
                <span>
                  <SearchFrameIcon className="app-icon app-icon--small" />
                  find a project
                </span>
                <input
                  id="library-search"
                  type="search"
                  ref={searchInput}
                  placeholder="name or folder…"
                  maxLength={160}
                  value={searchDraft}
                  onChange={(event) => setSearchDraft(event.target.value)}
                />
              </label>
              <label className="index-field" htmlFor="library-note-search">
                <span id="library-note-search-label">Search notes</span>
                <input
                  id="library-note-search"
                  placeholder="words or phrases…"
                  type="search"
                  aria-labelledby="library-note-search-label"
                  aria-describedby="library-note-search-hint"
                  aria-invalid={!noteSearchValid || undefined}
                  value={noteSearchDraft}
                  onChange={(event) => setNoteSearchDraft(event.target.value)}
                />
                <small
                  className={
                    noteSearchValid ? "library-visually-hidden" : undefined
                  }
                  id="library-note-search-hint"
                  aria-live="polite"
                >
                  {noteSearchTooLong
                    ? `Use ${NOTE_SEARCH_MAX_CHARACTERS} characters or fewer.`
                    : noteSearchValid
                      ? `${NOTE_SEARCH_MAX_CHARACTERS} character limit.`
                      : `Use plain text, up to ${NOTE_SEARCH_MAX_CHARACTERS} characters.`}
                </small>
              </label>
              <label className="index-field" htmlFor="library-sort">
                <span>
                  <SortTicksIcon className="app-icon app-icon--small" />
                  sort by
                </span>
                <select
                  id="library-sort"
                  value={view.sort}
                  onChange={(event) =>
                    changeView({
                      ...view,
                      search: searchDraft.trim(),
                      sort: event.target.value as LibraryView["sort"],
                    })
                  }
                >
                  <option value="path">folder order</option>
                  <option value="name">name a–z</option>
                  <option value="newest">newest modified</option>
                  <option value="oldest">oldest modified</option>
                  <option value="largest">largest first</option>
                  <option value="createdNewest">newest project creation</option>
                  <option value="createdOldest">oldest project creation</option>
                </select>
              </label>
              <FilterTray
                activeCount={
                  [
                    view.presence,
                    view.createdFrom,
                    view.createdTo,
                    libraryFilters.query?.trim(),
                    libraryFilters.stageId,
                    libraryFilters.favoritesOnly,
                    libraryFilters.rating,
                    libraryFilters.priority,
                    libraryFilters.disposition,
                    libraryFilters.tags.length,
                  ].filter(Boolean).length
                }
                onReset={clearFilters}
                onOpen={() => setFiltersUsed(true)}
                unavailable={
                  <>
                    {["albums", "genres"].map((field) => (
                      <div key={field} className="inactive-field">
                        <label className="index-field">
                          <span>{field}</span>
                          <input disabled />
                        </label>
                        <label className="index-field">
                          <span>{field} matching</span>
                          <select disabled>
                            <option>all</option>
                          </select>
                        </label>
                      </div>
                    ))}
                  </>
                }
              >
                <FilterGroup title="Files">
                  <label className="index-field" htmlFor="library-presence">
                    <span>file status</span>
                    <select
                      id="library-presence"
                      value={view.presence ?? ""}
                      onChange={(event) =>
                        changeView({
                          ...view,
                          search: searchDraft.trim(),
                          presence:
                            (event.target.value as LibraryView["presence"]) ||
                            null,
                        })
                      }
                    >
                      <option value="">all files</option>
                      <option value="present">present files</option>
                      <option value="missing">missing files</option>
                    </select>
                  </label>
                  {boardAdapter && filterStages?.length !== 0 ? (
                    <label
                      className="index-field"
                      htmlFor="library-stage-filter"
                    >
                      <span>stage</span>
                      <select
                        id="library-stage-filter"
                        value={libraryFilters.stageId ?? ""}
                        disabled={!filterStages}
                        onChange={(event) =>
                          setLibraryFilter({
                            stageId: event.target.value || null,
                          })
                        }
                      >
                        <option value="">all stages</option>
                        {libraryFilters.stageId &&
                          !filterStages?.some(
                            ({ id }) => id === libraryFilters.stageId,
                          ) && (
                            <option value={libraryFilters.stageId}>
                              {libraryFilters.stageId}
                            </option>
                          )}
                        {filterStages?.map((stage) => (
                          <option key={stage.id} value={stage.id}>
                            {displayBoardStageLabel(stage, filterStages)}
                          </option>
                        ))}
                      </select>
                    </label>
                  ) : (
                    <label className="index-field">
                      <span>stage ID</span>
                      <input
                        placeholder="Stage ID"
                        value={libraryFilters.stageId ?? ""}
                        onChange={(event) =>
                          setLibraryFilter({
                            stageId: event.target.value || null,
                          })
                        }
                      />
                    </label>
                  )}
                  <label className="index-field">
                    <span>created from</span>
                    <input
                      type="date"
                      value={view.createdFrom ?? ""}
                      onChange={(event) =>
                        changeView({
                          ...view,
                          createdFrom: event.target.value || null,
                        })
                      }
                    />
                  </label>
                  <label className="index-field">
                    <span>created to</span>
                    <input
                      type="date"
                      value={view.createdTo ?? ""}
                      onChange={(event) =>
                        changeView({
                          ...view,
                          createdTo: event.target.value || null,
                        })
                      }
                    />
                  </label>
                </FilterGroup>
                <FilterGroup title="Projects">
                  <FavoriteField
                    id="library-favorites-only"
                    checked={libraryFilters.favoritesOnly}
                    onChange={(favoritesOnly) =>
                      setLibraryFilter({ favoritesOnly })
                    }
                  />
                  <label className="index-field">
                    <span>rating</span>
                    <select
                      value={libraryFilters.rating ?? ""}
                      onChange={(event) =>
                        setLibraryFilter({
                          rating: event.target.value
                            ? Number(event.target.value)
                            : null,
                        })
                      }
                    >
                      <option value="">all ratings</option>
                      {[1, 2, 3, 4, 5].map((rating) => (
                        <option key={rating} value={rating}>
                          {rating}
                        </option>
                      ))}
                    </select>
                  </label>
                  <label className="index-field">
                    <span>priority</span>
                    <select
                      value={libraryFilters.priority ?? ""}
                      onChange={(event) =>
                        setLibraryFilter({
                          priority: (event.target.value || null) as Exclude<
                            BoardFilters["priority"],
                            undefined
                          >,
                        })
                      }
                    >
                      <option value="">all priorities</option>
                      {["none", "low", "medium", "high"].map((value) => (
                        <option key={value} value={value}>
                          {value}
                        </option>
                      ))}
                    </select>
                  </label>
                  <label className="index-field">
                    <span>disposition</span>
                    <select
                      value={libraryFilters.disposition ?? ""}
                      onChange={(event) =>
                        setLibraryFilter({
                          disposition: (event.target.value || null) as Exclude<
                            BoardFilters["disposition"],
                            undefined
                          >,
                        })
                      }
                    >
                      <option value="">all dispositions</option>
                      {["normal", "abandoned", "deprecated"].map((value) => (
                        <option key={value} value={value}>
                          {value}
                        </option>
                      ))}
                    </select>
                  </label>
                </FilterGroup>
                <FilterGroup title="Matching">
                  <label className="index-field">
                    <span>tags</span>
                    <input
                      key={libraryFilters.tags.join(", ")}
                      defaultValue={libraryFilters.tags.join(", ")}
                      placeholder="demo, live"
                      onBlur={(event) =>
                        setLibraryFilter({
                          tags: event.target.value
                            .split(",")
                            .map((value) => value.trim())
                            .filter(Boolean),
                        })
                      }
                    />
                  </label>
                  <label className="index-field">
                    <span>tags matching</span>
                    <select
                      value={libraryFilters.tagMode ?? "and"}
                      onChange={(event) =>
                        setLibraryFilter({
                          tagMode: event.target.value as "and" | "or",
                        })
                      }
                    >
                      <option value="and">all</option>
                      <option value="or">any</option>
                    </select>
                  </label>
                  <label className="index-field filter-query">
                    <span>query</span>
                    <input
                      value={libraryFilters.query ?? ""}
                      onChange={(event) =>
                        setLibraryFilter({ query: event.target.value })
                      }
                      placeholder={"name:word tag:word"}
                    />
                  </label>
                </FilterGroup>
              </FilterTray>
            </div>
          )}
      </section>

      {pageState.kind === "error" && (
        <section
          aria-labelledby="library-error-title"
          className="library-state-panel library-state-panel--error"
          data-library-state="error"
        >
          <AlertFrameIcon className="library-state-panel__icon" />
          <div role="alert">
            <h2
              id="library-error-title"
              ref={listHeadingReference}
              tabIndex={-1}
            >
              library results unavailable
            </h2>
            <p>
              the committed list could not be read. no files were marked
              missing.
            </p>
          </div>
          <button
            className="library-button library-button--primary"
            onClick={() => {
              pageRequestSequence.current += 1;
              setPaginationNotice(null);
              setPageState({ kind: "loading" });
              setPageAttempt((attempt) => attempt + 1);
            }}
            type="button"
          >
            try again
          </button>
        </section>
      )}

      <p
        aria-atomic="true"
        aria-live="polite"
        className={
          paginationNotice === null
            ? "library-visually-hidden"
            : "library-inline-notice"
        }
        role="status"
      >
        {paginationNotice}
      </p>
      <p
        aria-live="polite"
        aria-atomic="true"
        className="library-visually-hidden"
        role="status"
      >
        {noteSearch !== "" && page !== null
          ? page.records.length === 0
            ? "No matching projects."
            : `${page.records.length} ${page.records.length === 1 ? "match" : "matches"} on page ${cursorHistory.length + 1}.`
          : ""}
      </p>

      <p
        aria-atomic="true"
        className={
          pageState.kind === "ready" && pageState.refreshError
            ? "library-inline-error"
            : "library-visually-hidden"
        }
        role="alert"
      >
        {pageState.kind === "ready" && pageState.refreshError
          ? "the latest committed page could not be refreshed. previous results remain unchanged."
          : ""}
      </p>

      {pageState.kind === "ready" && staleResults && (
        <section
          aria-labelledby="library-stale-title"
          className="library-stale-banner"
          data-library-state="stale-results"
        >
          <FreshnessTicksIcon className="library-stale-banner__icon" />
          <div>
            <h2 id="library-stale-title">showing previous committed results</h2>
            <p>
              the current scan is not authoritative yet. existing locations
              remain visible with their last committed present or missing state;
              no new missing files are being inferred.
            </p>
          </div>
        </section>
      )}

      <p aria-atomic="true" aria-live="polite" role="status">
        {pageState.kind === "loading" &&
        !showEmptyForMissingRoots &&
        resolvedRootId !== null
          ? "loading projects…"
          : ""}
      </p>
      {!pluginsView &&
        pageState.kind === "ready" &&
        filtered &&
        !pageHasRecords &&
        !hasNoRoots && (
          <section
            className="library-state-panel"
            data-library-state="empty"
            aria-labelledby="library-no-matches"
          >
            <SearchFrameIcon className="library-state-panel__icon" />
            <h2
              id="library-no-matches"
              ref={listHeadingReference}
              tabIndex={-1}
            >
              no matching projects
            </h2>
            <p>
              {noteSearch === ""
                ? "try another name, folder or file status."
                : "Try different note terms or clear filters."}
            </p>
            <button
              className="library-button library-button--secondary"
              type="button"
              onClick={clearFilters}
            >
              clear filters
            </button>
          </section>
        )}
      {!pluginsView &&
        (pageState.kind === "ready" || showEmptyForMissingRoots) &&
        (!filtered || hasNoRoots) &&
        !pageHasRecords && (
          <section
            aria-labelledby="library-empty-title"
            className="library-state-panel"
            data-library-state={libraryState}
          >
            {rootUnavailable ? (
              <UnavailableFrameIcon className="library-state-panel__icon" />
            ) : (
              <FolderSearchIcon className="library-state-panel__icon" />
            )}
            <h2
              id="library-empty-title"
              ref={listHeadingReference}
              tabIndex={-1}
            >
              {rootUnavailable
                ? "a scan root is unavailable"
                : archived
                  ? "No archived projects"
                  : hasArchivedProjects
                    ? "No active projects"
                    : "no committed files yet"}
            </h2>
            <p>
              {rootUnavailable
                ? "the last committed results were not changed. restore access or retry the root before expecting new locations."
                : archived
                  ? "Archived projects in this folder appear here."
                  : hasArchivedProjects
                    ? "Your projects in this folder are archived. Restore them from the Archive view."
                    : "add and scan a root to discover FLP-named files. a run must complete authoritatively before anything is published here."}
            </p>
            {rootUnavailable && selectedStatus !== null ? (
              <div className="library-state-panel__actions">
                <button
                  aria-describedby={
                    unavailableRootDisabledReason !== null
                      ? "library-unavailable-root-reason"
                      : undefined
                  }
                  aria-label={`${unavailableRootRetry ? "retry root" : "scan root now"} ${rootControlName(selectedStatus, duplicateDisplayNames)}`}
                  className="library-button library-button--secondary"
                  disabled={unavailableRootDisabled}
                  onClick={() => {
                    if (
                      unavailableRootDisabled ||
                      unavailableRootActionBusy.current
                    ) {
                      return;
                    }
                    unavailableRootActionBusy.current = true;
                    setUnavailableRootPending(true);
                    void runScan(
                      selectedStatus,
                      unavailableRootRetry ? "retry" : "scan-now",
                      () => unavailableRootActionReference.current,
                    ).finally(() => {
                      unavailableRootActionBusy.current = false;
                      if (mounted.current) setUnavailableRootPending(false);
                    });
                  }}
                  ref={unavailableRootActionReference}
                  type="button"
                >
                  <RefreshFrameIcon className="library-button__icon" />
                  {unavailableRootRetry ? "retry root" : "scan root now"}
                </button>
                {unavailableRootDisabledReason !== null && (
                  <p
                    className="library-state-panel__hint"
                    id="library-unavailable-root-reason"
                  >
                    {unavailableRootDisabledReason}
                  </p>
                )}
              </div>
            ) : (
              !rootUnavailable &&
              !hasArchivedProjects && (
                <Link
                  className="inline-action inline-action--primary"
                  to="/preferences"
                >
                  manage scan roots
                </Link>
              )
            )}
          </section>
        )}

      {!pluginsView && pageState.kind === "ready" && pageHasRecords && (
        <section
          aria-labelledby="library-list-title"
          className="library-results"
        >
          <div className="library-results__heading">
            <div>
              <h2
                id="library-list-title"
                ref={listHeadingReference}
                tabIndex={-1}
              >
                {archived ? "Archived project files" : "project files"}
              </h2>
            </div>
            <p>
              {page.records.length}{" "}
              {page.records.length === 1 ? "file" : "files"} on page{" "}
              {cursorHistory.length + 1}
              {selectedRootLabel === null ? (
                ""
              ) : (
                <>
                  {" in "}
                  <bdi>{selectedRootLabel}</bdi>
                </>
              )}
            </p>
          </div>

          <ul
            aria-label="committed library file locations"
            className="library-record-list"
          >
            {page.records.map((record, recordIndex) => (
              <LibraryRecord
                adapter={adapter}
                ordinal={String(
                  cursorHistory.length * LIBRARY_PAGE_LIMIT + recordIndex + 1,
                ).padStart(2, "0")}
                sourceSnapshotId={page.snapshotId}
                sourceEligible={statuses.some(
                  (status) =>
                    status.root.id === record.rootId &&
                    status.root.enabled &&
                    status.root.mode === "localNtfs",
                )}
                duplicateDisplayNames={duplicateDisplayNames}
                key={record.locationId}
                onOpenProject={() =>
                  persistLibraryMemory({
                    kind: "record-open",
                    locationId: record.locationId,
                  })
                }
                record={record}
                archiveAction={
                  boardAdapter !== undefined && record.projectFileId
                    ? {
                        archived,
                        pending: archive.pending,
                        submit: async () => {
                          if (!record.projectFileId) return;
                          const focus = prepareFocus();
                          if (
                            await archive.setArchived(
                              record.projectFileId,
                              !archived,
                            )
                          ) {
                            performPaginationRestart(
                              archived
                                ? "Project restored."
                                : "Project archived.",
                              false,
                            );
                            focus(() => archiveScopeButton.current);
                          }
                        },
                      }
                    : undefined
                }
              />
            ))}
          </ul>

          {(cursorHistory.length > 0 || page.nextCursor !== null) && (
            <nav aria-label="library pages" className="library-pagination">
              <button
                aria-label="previous library page"
                className="library-button library-button--secondary"
                disabled={cursorHistory.length === 0}
                onClick={goToPreviousPage}
                type="button"
              >
                <PreviousTickIcon className="library-button__icon" />
                previous
              </button>
              <span aria-current="page">page {cursorHistory.length + 1}</span>
              <button
                aria-label="next library page"
                className="library-button library-button--secondary"
                disabled={page.nextCursor === null}
                onClick={goToNextPage}
                type="button"
              >
                next
                <NextTickIcon className="library-button__icon" />
              </button>
            </nav>
          )}
        </section>
      )}
      {pluginsView && (
        <div className="library-results">
          <h2>Saved references</h2>
          <p>
            These lists are independent. Fruitboard does not match files to
            saved references.
          </p>
        </div>
      )}
      {selectedStatus !== null && resolvedRootId !== null && (
        <PluginExplorerPanel
          key={`${resolvedRootId}:${selectedStatus.root.enabled}:${selectedStatus.root.mode}`}
          adapter={adapter}
          expanded={
            !pluginsView
              ? undefined
              : (explorerSnapshot?.rootId === resolvedRootId &&
                  explorerSnapshot.snapshotId !== "no-page") ||
                pageState.kind === "error"
          }
          onExpandedChange={
            !pluginsView
              ? undefined
              : (next) => {
                  if (next) return;
                  const origin = shell?.session.originForCurrent() ?? null;
                  const originIsLibraryList =
                    origin !== null &&
                    origin.pathname.toLowerCase().replace(/\/+$/, "") ===
                      "/library" &&
                    new URLSearchParams(origin.search)
                      .get("view")
                      ?.toLowerCase() !== "plugins";
                  if (originIsLibraryList) {
                    void navigate(-1);
                    return;
                  }
                  void navigate("/library", { replace: true });
                }
          }
          rootId={resolvedRootId}
          rootLabel={selectedStatus.root.displayName}
          sourceSnapshotId={
            explorerSnapshot?.rootId === resolvedRootId
              ? explorerSnapshot.snapshotId
              : "no-page"
          }
        />
      )}
      {pluginsView && (selectedStatus === null || resolvedRootId === null) && (
        <section
          aria-labelledby="plugin-explorer-title"
          className="library-results plugin-explorer"
          data-plugin-view="unavailable-root"
        >
          <div className="library-results__heading">
            <div>
              <h2 id="plugin-explorer-title" tabIndex={-1}>
                plugin explorer
              </h2>
            </div>
          </div>
          <p
            aria-atomic="true"
            aria-busy={statusState.kind === "loading" || undefined}
            aria-live="polite"
            role="status"
          >
            {statusState.kind === "loading" ? "loading scan roots…" : ""}
          </p>
          <p aria-atomic="true" role="alert">
            {statusState.kind === "error"
              ? "scan roots could not be read. open preferences to review your folders."
              : ""}
          </p>
          {statusState.kind === "ready" && (
            <>
              <p>
                no scan root is selected. add a folder in preferences, then scan
                it in library to inspect saved plugin references.
              </p>
              <p className="library-state-panel__actions">
                <Link className="inline-action" to="/preferences">
                  open preferences
                </Link>{" "}
                <Link
                  className="library-button library-button--secondary"
                  to="/library"
                >
                  open library
                </Link>
              </p>
            </>
          )}
        </section>
      )}

      {pluginsView && <InstalledPluginsPanel adapter={adapter} />}

      <ScanStatusPanel
        actionState={actionState}
        duplicateDisplayNames={duplicateDisplayNames}
        runtimeAvailable={runtimeAvailable}
        subscriptionState={subscriptionState}
        onRetryStatus={() => {
          if (statusRefresh.current !== null) {
            statusRefresh.current.rerun = true;
          }
          statusRequestSequence.current += 1;
          statusKind.current = "loading";
          setStatusState({ kind: "loading" });
          setStatusAttempt((attempt) => attempt + 1);
        }}
        onRunScan={(status, action) => {
          void runScan(status, action);
        }}
        onCancelScan={(status) => {
          void cancelScan(status);
        }}
        retryButtonReferences={retryButtonReferences}
        scanButtonReferences={scanButtonReferences}
        cancelButtonReferences={cancelButtonReferences}
        selectedRootId={resolvedRootId}
        statusState={statusState}
      />
    </div>
  );
}

function knownScanProgress(
  status: ScanStatus,
): { readonly observed: number; readonly total: number } | null {
  const total = status.counters.totalFiles;
  if (total === null || total <= 0) return null;
  return {
    observed: Math.min(status.counters.filesObserved, total),
    total,
  };
}

/** Eighteen segments only for a meaningfully known total; never elapsed time. */
function ScanProgressSegments({ status }: { readonly status: ScanStatus }) {
  const known = knownScanProgress(status);
  if (known === null) return null;
  const filled = Math.round((known.observed / known.total) * 18);
  return (
    <div
      aria-label={`scan progress ${known.observed} of ${known.total} files`}
      className="library-progress__segments"
      role="img"
    >
      {Array.from({ length: 18 }, (_, index) => (
        <span
          aria-hidden="true"
          className={
            index < filled
              ? "library-progress__segment library-progress__segment--filled"
              : "library-progress__segment"
          }
          key={index}
        />
      ))}
    </div>
  );
}

/**
 * The selected root's scan summary and its one scan action, in a 2px inset
 * bar before search. The trailing panel renders every other root once, so
 * the focus maps still resolve to a single button per root.
 */
function SelectedRootScanBar({
  actionState,
  cancelButtonReferences,
  duplicateDisplayNames,
  onCancel,
  onRun,
  retryButtonReferences,
  runtimeAvailable,
  scanButtonReferences,
  status,
}: {
  readonly actionState: ActionState;
  readonly cancelButtonReferences: React.MutableRefObject<
    Map<string, HTMLButtonElement>
  >;
  readonly duplicateDisplayNames: ReadonlySet<string>;
  readonly onCancel: () => void;
  readonly onRun: (action: "retry" | "scan-now") => void;
  readonly retryButtonReferences: React.MutableRefObject<
    Map<string, HTMLButtonElement>
  >;
  readonly runtimeAvailable: boolean;
  readonly scanButtonReferences: React.MutableRefObject<
    Map<string, HTMLButtonElement>
  >;
  readonly status: ScanStatus;
}) {
  const reasonId = useId();
  const name = rootControlName(status, duplicateDisplayNames);
  const busy =
    actionState.kind === "working" && actionState.rootId === status.root.id;
  const isActive = status.state === "queued" || status.state === "running";
  const showRetry = status.retryAvailable;
  const disabledReason = busy
    ? "a scan action is already in progress for this root."
    : !runtimeAvailable
      ? "restart Fruitboard to resume scanning."
      : !isActive && !status.root.enabled
        ? "enable this root in preferences."
        : null;
  const known = knownScanProgress(status);
  return (
    <div className="library-scan-bar">
      <div className="library-scan-bar__summary">
        <strong className="library-visually-hidden">
          <bdi>{status.root.displayName}</bdi>
        </strong>
        <span
          className={`library-status-chip library-status-chip--${status.root.availability}`}
        >
          {formatAvailability(status.root.availability)}
        </span>
        <dl className="library-scan-bar__facts">
          <div className="library-visually-hidden">
            <dt>root availability</dt>
            <dd>{formatAvailability(status.root.availability)}</dd>
          </div>
          <div>
            <dt>execution</dt>
            <dd>{formatExecution(status)}</dd>
          </div>
          <div>
            <dt>last successful results</dt>
            <dd>{formatDateTime(status.lastSuccessfulScanAt)}</dd>
          </div>
          {status.lastFinishedAttempt && (
            <div data-last-finished-attempt={status.lastFinishedAttempt.state}>
              <dt>last finished attempt</dt>
              <dd>
                {status.lastFinishedAttempt.state}
                {" · "}
                {formatDateTime(status.lastFinishedAttempt.finishedAt)}
              </dd>
            </div>
          )}
        </dl>
        {isScanAvailabilityUnknown(status.root.availability) && (
          <span className="library-scan-item__availability-note">
            reachability has not been checked recently; scan now will verify
            access.
          </span>
        )}
        <ScanProgressSegments status={status} />
        {known === null && (isActive || status.state === "completed") && (
          <>
            <span>files observed {status.counters.filesObserved}</span>
            <span>total work unknown</span>
          </>
        )}
        {known === null && isActive && (
          <span className="library-progress__note">
            progress is shown as counters; no percentage is estimated.
          </span>
        )}
        {terminalStates.has(status.state) && (
          <span className="library-scan-outcome">
            {status.state === "cancelled"
              ? scanErrorMessages.cancelled
              : status.state === "interrupted"
                ? "the previous run was interrupted. previous committed results were kept."
                : scanErrorMessages[status.errorCode ?? "internal"]}
          </span>
        )}
        {isActive && status.lastFinishedAttempt?.state === "interrupted" && (
          <span className="library-scan-outcome">
            the last finished attempt was interrupted. the next scan is{" "}
            {status.state}. previous committed results were kept.
          </span>
        )}
      </div>
      <div className="library-scan-item__actions">
        {isActive ? (
          <button
            aria-describedby={disabledReason ? reasonId : undefined}
            aria-label={`cancel scan ${name}`}
            className="library-button library-button--secondary"
            disabled={busy || !runtimeAvailable}
            onClick={onCancel}
            ref={(button) => {
              if (button === null)
                cancelButtonReferences.current.delete(status.root.id);
              else cancelButtonReferences.current.set(status.root.id, button);
            }}
            type="button"
          >
            <CancelFrameIcon className="library-button__icon" />
            cancel
          </button>
        ) : showRetry ? (
          <button
            aria-describedby={disabledReason ? reasonId : undefined}
            aria-label={`retry scan ${name}`}
            className="library-button library-button--primary"
            disabled={busy || !status.root.enabled || !runtimeAvailable}
            onClick={() => onRun("retry")}
            ref={(button) => {
              if (button === null)
                retryButtonReferences.current.delete(status.root.id);
              else retryButtonReferences.current.set(status.root.id, button);
            }}
            type="button"
          >
            <RefreshFrameIcon className="library-button__icon" />
            retry
          </button>
        ) : (
          <button
            aria-describedby={disabledReason ? reasonId : undefined}
            aria-label={`scan now ${name}`}
            className="library-button library-button--primary"
            disabled={busy || !status.root.enabled || !runtimeAvailable}
            onClick={() => onRun("scan-now")}
            ref={(button) => {
              if (button === null)
                scanButtonReferences.current.delete(status.root.id);
              else scanButtonReferences.current.set(status.root.id, button);
            }}
            type="button"
          >
            <ScanFrameIcon className="library-button__icon" />
            scan now
          </button>
        )}
        {disabledReason && (
          <span className="library-scan-item__hint" id={reasonId}>
            {disabledReason}
          </span>
        )}
      </div>
    </div>
  );
}

function ScanStatusPanel({
  actionState,
  duplicateDisplayNames,
  runtimeAvailable,
  subscriptionState,
  onRetryStatus,
  onRunScan,
  onCancelScan,
  retryButtonReferences,
  scanButtonReferences,
  cancelButtonReferences,
  selectedRootId,
  statusState,
}: {
  readonly actionState: ActionState;
  readonly duplicateDisplayNames: ReadonlySet<string>;
  readonly runtimeAvailable: boolean;
  readonly subscriptionState: "connecting" | "attached" | "unavailable";
  readonly onRetryStatus: () => void;
  readonly onRunScan: (
    status: ScanStatus,
    action: "retry" | "scan-now",
  ) => void;
  readonly onCancelScan: (status: ScanStatus) => void;
  readonly retryButtonReferences: React.MutableRefObject<
    Map<string, HTMLButtonElement>
  >;
  readonly scanButtonReferences: React.MutableRefObject<
    Map<string, HTMLButtonElement>
  >;
  readonly cancelButtonReferences: React.MutableRefObject<
    Map<string, HTMLButtonElement>
  >;
  /** The selected root's summary and action live in the bar above search. */
  readonly selectedRootId: string | null;
  readonly statusState: StatusState;
}) {
  const otherStatuses =
    statusState.kind === "ready"
      ? statusState.statuses.filter(
          (status) => status.root.id !== selectedRootId,
        )
      : [];
  // One persistent alert carries each status failure sentence exactly once;
  // the retry control below stays beside it without repeating the text.
  const statusAlertText = [
    !runtimeAvailable
      ? "scanning has stopped in this session. restart Fruitboard to continue. your saved library results are still available."
      : "",
    statusState.kind === "error"
      ? "scan status is unavailable. committed library results are unchanged."
      : "",
    statusState.kind === "ready" && statusState.refreshError
      ? "scan status could not be refreshed. the last known status is shown."
      : "",
  ]
    .filter((text) => text !== "")
    .join(" ");
  return (
    <section
      aria-busy={statusState.kind === "loading"}
      aria-labelledby="scan-status-title"
      className="library-scan-panel"
    >
      <div className="library-scan-panel__heading">
        <div>
          <h2 tabIndex={-1} id="scan-status-title">
            scan status
          </h2>
        </div>
        <p>scan a folder to update its project list.</p>
      </div>

      <p
        aria-atomic="true"
        className={`library-scan-status-alert ${
          statusAlertText === ""
            ? "library-visually-hidden"
            : "library-inline-error"
        }`}
        role="alert"
      >
        {statusAlertText}
      </p>

      <p
        aria-atomic="true"
        aria-live="polite"
        className="library-inline-notice"
        role="status"
      >
        {runtimeAvailable && subscriptionState === "unavailable"
          ? "live scan updates are not connected. status checks continue every five seconds while work is active, and when you return to this window."
          : ""}
      </p>

      <p
        aria-atomic="true"
        className={
          actionState.kind === "working"
            ? "library-action-message"
            : "library-visually-hidden"
        }
        role="status"
      >
        {actionState.kind === "working" && (
          <>
            <RefreshFrameIcon className="library-action-message__icon" />
            {actionState.message}
          </>
        )}
      </p>
      <p
        aria-atomic="true"
        className={`library-scan-action-alert ${
          actionState.kind === "error"
            ? "library-action-message library-action-message--error"
            : "library-visually-hidden"
        }`}
        role="alert"
      >
        {actionState.kind === "error" && (
          <>
            <AlertFrameIcon className="library-action-message__icon" />
            {actionState.message}
          </>
        )}
      </p>

      <p
        aria-atomic="true"
        className={
          statusState.kind === "loading"
            ? "library-status-loading"
            : "library-visually-hidden"
        }
        role="status"
      >
        {statusState.kind === "loading" ? "loading scan status…" : ""}
      </p>
      {statusState.kind === "error" && (
        <div className="library-status-error">
          <button
            className="library-button library-button--secondary"
            onClick={onRetryStatus}
            type="button"
          >
            retry status
          </button>
        </div>
      )}
      {statusState.kind === "ready" && (
        <>
          {statusState.statuses.length === 0 ? (
            <p className="library-status-empty">
              no scan roots are configured. add one in preferences before
              starting a scan.
            </p>
          ) : otherStatuses.length === 0 ? (
            <p className="library-status-empty">
              the selected root&apos;s scan status is shown above the project
              list.
            </p>
          ) : (
            <ul aria-label="scan root status" className="library-scan-list">
              {otherStatuses.map((status) => (
                <ScanStatusCard
                  actionState={actionState}
                  cancelButtonReferences={cancelButtonReferences}
                  duplicateDisplayNames={duplicateDisplayNames}
                  key={status.root.id}
                  onCancel={() => onCancelScan(status)}
                  onRun={(action) => onRunScan(status, action)}
                  retryButtonReferences={retryButtonReferences}
                  scanButtonReferences={scanButtonReferences}
                  runtimeAvailable={runtimeAvailable}
                  status={status}
                />
              ))}
            </ul>
          )}
        </>
      )}
    </section>
  );
}

function ScanStatusCard({
  actionState,
  cancelButtonReferences,
  duplicateDisplayNames,
  onCancel,
  onRun,
  retryButtonReferences,
  scanButtonReferences,
  runtimeAvailable,
  status,
}: {
  readonly actionState: ActionState;
  readonly cancelButtonReferences: React.MutableRefObject<
    Map<string, HTMLButtonElement>
  >;
  readonly duplicateDisplayNames: ReadonlySet<string>;
  readonly onCancel: () => void;
  readonly onRun: (action: "retry" | "scan-now") => void;
  readonly retryButtonReferences: React.MutableRefObject<
    Map<string, HTMLButtonElement>
  >;
  readonly scanButtonReferences: React.MutableRefObject<
    Map<string, HTMLButtonElement>
  >;
  readonly runtimeAvailable: boolean;
  readonly status: ScanStatus;
}) {
  const reasonId = useId();
  const name = rootControlName(status, duplicateDisplayNames);
  const busy =
    actionState.kind === "working" && actionState.rootId === status.root.id;
  const canScan = status.root.enabled;
  const isActive = status.state === "queued" || status.state === "running";
  const showRetry = status.retryAvailable;
  const disabledReason = busy
    ? "a scan action is already in progress for this root."
    : !runtimeAvailable
      ? "restart Fruitboard to resume scanning."
      : !isActive && !status.root.enabled
        ? "enable this root in preferences."
        : null;

  return (
    <li className="library-scan-item" data-root-id={status.root.id}>
      <div className="library-scan-item__copy">
        <div className="library-scan-item__title">
          <h3>
            <bdi>{status.root.displayName}</bdi>
          </h3>
          <span
            className={`library-status-chip library-status-chip--${status.root.availability}`}
          >
            {formatAvailability(status.root.availability)}
          </span>
        </div>
        <p className="library-scan-item__path">
          <bdi>{status.root.canonicalPath}</bdi>
        </p>
        <p className="library-scan-item__availability-note">
          {isScanAvailabilityUnknown(status.root.availability)
            ? "reachability has not been checked recently; scan now will verify access."
            : "this availability is the last adapter observation, not a live check."}
        </p>
        <dl className="library-scan-facts">
          <div>
            <dt>root availability</dt>
            <dd>{formatAvailability(status.root.availability)}</dd>
          </div>
          <div>
            <dt>execution</dt>
            <dd>{formatExecution(status)}</dd>
          </div>
          <div>
            <dt>last successful results</dt>
            <dd>{formatDateTime(status.lastSuccessfulScanAt)}</dd>
          </div>
          {status.lastFinishedAttempt && (
            <div data-last-finished-attempt={status.lastFinishedAttempt.state}>
              <dt>last finished attempt</dt>
              <dd>
                {status.lastFinishedAttempt.state}
                {" · "}
                {formatDateTime(status.lastFinishedAttempt.finishedAt)}
              </dd>
            </div>
          )}
        </dl>
      </div>

      {(isActive || status.state === "completed") && (
        <div className="library-progress" data-scan-progress={status.state}>
          <div className="library-progress__heading">
            <strong>
              {status.state === "completed" ? "committed" : "progress counters"}
            </strong>
            {status.state !== "completed" &&
              knownScanProgress(status) === null && (
                <span>total work unknown</span>
              )}
          </div>
          <ScanProgressSegments status={status} />
          <dl className="library-progress__facts">
            <div>
              <dt>files observed</dt>
              <dd>{status.counters.filesObserved}</dd>
            </div>
            <div>
              <dt>directories visited</dt>
              <dd>{status.counters.directoriesVisited}</dd>
            </div>
            <div>
              <dt>total files</dt>
              <dd>
                {status.counters.totalFiles === null
                  ? "unknown"
                  : status.counters.totalFiles}
              </dd>
            </div>
          </dl>
          {status.state !== "completed" &&
            knownScanProgress(status) === null && (
              <p className="library-progress__note">
                progress is shown as counters; no percentage is estimated.
              </p>
            )}
        </div>
      )}

      {terminalStates.has(status.state) && (
        <p className="library-scan-outcome">
          {status.state === "cancelled"
            ? scanErrorMessages.cancelled
            : status.state === "interrupted"
              ? "the previous run was interrupted. previous committed results were kept."
              : scanErrorMessages[status.errorCode ?? "internal"]}
        </p>
      )}

      {isActive && status.lastFinishedAttempt?.state === "interrupted" && (
        <p className="library-scan-outcome">
          the last finished attempt was interrupted. the next scan is{" "}
          {status.state}. previous committed results were kept.
        </p>
      )}

      <div className="library-scan-item__actions">
        {isActive ? (
          <button
            aria-describedby={disabledReason ? reasonId : undefined}
            aria-label={`cancel scan ${name}`}
            className="library-button library-button--secondary"
            disabled={busy || !runtimeAvailable}
            onClick={onCancel}
            ref={(button) => {
              if (button === null)
                cancelButtonReferences.current.delete(status.root.id);
              else cancelButtonReferences.current.set(status.root.id, button);
            }}
            type="button"
          >
            <CancelFrameIcon className="library-button__icon" />
            cancel
          </button>
        ) : showRetry ? (
          <button
            aria-describedby={disabledReason ? reasonId : undefined}
            aria-label={`retry scan ${name}`}
            className="library-button library-button--secondary"
            disabled={busy || !status.root.enabled || !runtimeAvailable}
            onClick={() => onRun("retry")}
            ref={(button) => {
              if (button === null)
                retryButtonReferences.current.delete(status.root.id);
              else retryButtonReferences.current.set(status.root.id, button);
            }}
            type="button"
          >
            <RefreshFrameIcon className="library-button__icon" />
            retry
          </button>
        ) : (
          <button
            aria-describedby={disabledReason ? reasonId : undefined}
            aria-label={`scan now ${name}`}
            className="library-button library-button--secondary"
            disabled={busy || !canScan || !runtimeAvailable}
            onClick={() => onRun("scan-now")}
            ref={(button) => {
              if (button === null)
                scanButtonReferences.current.delete(status.root.id);
              else scanButtonReferences.current.set(status.root.id, button);
            }}
            type="button"
          >
            <ScanFrameIcon className="library-button__icon" />
            scan now
          </button>
        )}
        {disabledReason && (
          <span className="library-scan-item__hint" id={reasonId}>
            {disabledReason}
          </span>
        )}
      </div>
    </li>
  );
}

function findRecordLink(locationId: string): HTMLElement | null {
  const links = document.querySelectorAll<HTMLElement>(
    "[data-return-location]",
  );
  for (const link of links) {
    if (link.dataset["returnLocation"] === locationId) return link;
  }
  return null;
}

function LibraryRecord({
  adapter,
  ordinal,
  sourceSnapshotId,
  sourceEligible,
  duplicateDisplayNames,
  onOpenProject,
  record,
  archiveAction,
}: {
  readonly archiveAction?:
    | {
        readonly archived: boolean;
        readonly pending: boolean;
        readonly submit: () => Promise<void>;
      }
    | undefined;
  readonly adapter: LibraryScanAdapter;
  readonly ordinal: string;
  readonly sourceSnapshotId: string;
  readonly sourceEligible: boolean;
  readonly duplicateDisplayNames: ReadonlySet<string>;
  readonly onOpenProject: () => void;
  readonly record: PublishedFileLocation;
}) {
  const rootLabel = duplicateDisplayNames.has(record.rootDisplayName)
    ? `${record.rootDisplayName} (${record.rootCanonicalPath})`
    : record.rootDisplayName;
  const folder = record.relativePath.split(/[\\/]/).slice(0, -1).join(" / ");
  const directory = folder
    ? duplicateDisplayNames.has(record.rootDisplayName)
      ? rootLabel + " / " + folder
      : folder
    : rootLabel;
  return (
    <li className="library-record-item" data-presence={record.presence}>
      <article aria-labelledby={`library-record-${record.locationId}`}>
        <div className="library-file">
          <Cover id={record.projectFileId ?? record.locationId} />
          <div className="library-file__identity">
            <h3 id={`library-record-${record.locationId}`}>
              <bdi>{record.fileName}</bdi>
            </h3>
            <p className="library-file__path" title={record.relativePath}>
              <bdi>{directory}</bdi>
            </p>
          </div>
        </div>
        <ProjectStrip
          ordinal={ordinal}
          qualifier={stripQualifier(record.compactFacts)}
          readings={stripReadings(record.compactFacts)}
          variant="row"
        />
        <span
          className={`library-presence library-presence--${record.presence}`}
        >
          <span
            aria-hidden="true"
            className={
              record.presence === "present"
                ? "presence-led"
                : "presence-led presence-led--missing"
            }
          />
          {record.presence === "present" ? "present" : "missing"}
        </span>
        <dl className="library-record-facts">
          <div className="library-visually-hidden">
            <dt>root</dt>
            <dd>
              <bdi>{rootLabel}</bdi>
            </dd>
          </div>
          <div>
            <dt>size</dt>
            <dd>{formatBytes(record.byteSize)}</dd>
          </div>
          <div>
            <dt>modified</dt>
            <dd>{formatDateTime(record.modifiedAt)}</dd>
          </div>
        </dl>
        {record.projectFileId !== undefined && record.projectFileId !== "" && (
          <Link
            aria-label={`open project ${record.fileName}`}
            className="library-button library-button--secondary"
            data-return-location={record.locationId}
            onClick={onOpenProject}
            to={`/project/${encodeURIComponent(record.projectFileId)}?location=${encodeURIComponent(record.locationId)}`}
          >
            open project
          </Link>
        )}
        {archiveAction !== undefined && (
          <button
            aria-label={`${archiveAction.archived ? "Restore project" : "Archive project"} ${record.fileName}`}
            className="library-button library-button--secondary"
            disabled={archiveAction.pending}
            onClick={() => void archiveAction.submit()}
            type="button"
          >
            {archiveAction.archived ? "Restore project" : "Archive project"}
          </button>
        )}
        <ProjectDetailsPanel
          adapter={adapter}
          record={record}
          sourceEligible={sourceEligible}
          key={JSON.stringify([
            sourceSnapshotId,
            record.rootId,
            record.byteSize,
            record.modifiedAt,
            record.presence,
            record.relativePath,
            sourceEligible,
          ])}
        />
      </article>
    </li>
  );
}
