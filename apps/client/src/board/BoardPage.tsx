import { FavoriteField, FilterGroup, FilterTray } from "../app/FilterTray";
import { Cover } from "../app/Cover";
import { DateInput } from "../app/DateInput";
import { useProjectArchive } from "./useProjectArchive";
import {
  useEffect,
  useLayoutEffect,
  useId,
  useMemo,
  useRef,
  useState,
  type DragEvent,
  type FormEvent,
  type RefObject,
} from "react";
import { Link } from "react-router";
import { AppIcon } from "../app/AppIcon";
import { ProjectStrip } from "../library/ProjectStrip";
import { stripQualifier, stripReadings } from "../library/projectStripModel";
import { useFocusAfterCommit } from "../app/useFocusAfterCommit";
import {
  captureScrollSnapshot,
  restoreScrollSnapshot,
  useShellSession,
  type BoardFocusTarget,
  type BoardSessionState,
  type ScrollSnapshot,
} from "../app/shellSession";
import {
  AdvanceShaftIcon,
  FreshnessTicksIcon,
  SearchFrameIcon,
  StarFilledIcon,
  StarIcon,
  SteppedFolderIcon,
} from "./icons";
import {
  availableBoardTags,
  EMPTY_BOARD_FILTERS,
  displayBoardStageLabel,
  displayBoardStageName,
  formatBoardMeta,
  formatBoardTime,
  formatBoardTimePrecise,
  formatFlTime,
  formatTaskSummary,
  groupBoardProjects,
  isBoardStale,
  JOURNAL_BODY_MAX_LENGTH,
  JOURNAL_LIST_LIMIT,
  mergeSharedBoardFields,
  nextStageId,
  normalizeBoardTag,
  progressSegments,
  PROJECT_NOTE_BODY_MAX_LENGTH,
  PROJECT_NOTE_DOCUMENT_VERSION,
  PROJECT_NOTE_TITLE_MAX_LENGTH,
  sortBoardProjects,
  type BoardAdapter,
  type BoardData,
  type BoardDisposition,
  type BoardFieldPatch,
  type BoardFilters,
  type BoardPresence,
  type BoardPriority,
  type BoardProject,
  type BoardSortDirection,
  type BoardSortKey,
  type BoardStage,
  type BoardStageCount,
  type JournalEntry,
  type JournalList,
  type JournalRevision,
  type ProjectNote,
} from "./contracts";
import { ProjectNoteHistoryPanel } from "./ProjectNoteHistory";
import {
  hasNoteSearch,
  NOTE_SEARCH_DEBOUNCE_MS,
  subscribeProjectNoteChanges,
} from "./noteSearch";
import { ProjectNoteBodyPreview } from "./ProjectNotePreview";
import { formatProjectNoteDate, isClearedProjectNote } from "./projectNote";
import {
  prefixNoteLines,
  wrapNoteSelection,
  type NoteTextEdit,
} from "./projectNoteFormat";
import { ProjectTaskChecklist } from "./ProjectTaskChecklist";
import type { TimelineReader } from "./timeline";
import { TimelineSection } from "./TimelineSection";

const SORT_OPTIONS: ReadonlyArray<{ value: BoardSortKey; label: string }> = [
  { value: "name", label: "name" },
  { value: "bpm", label: "tempo" },
  { value: "progress", label: "progress" },
  { value: "stage", label: "stage" },
];

const PRIORITY_OPTIONS: ReadonlyArray<{ value: BoardPriority; label: string }> =
  [
    { value: "none", label: "no priority" },
    { value: "low", label: "low" },
    { value: "medium", label: "medium" },
    { value: "high", label: "high" },
  ];

const DISPOSITION_OPTIONS: ReadonlyArray<{
  value: BoardDisposition;
  label: string;
}> = [
  { value: "normal", label: "normal" },
  { value: "abandoned", label: "abandoned" },
  { value: "deprecated", label: "deprecated" },
];

type BoardState =
  | { readonly kind: "loading" }
  | { readonly kind: "error" }
  | {
      readonly kind: "ready";
      readonly data: BoardData;
      readonly hasArchivedProjects: boolean;
      readonly refreshing: boolean;
      readonly refreshError: boolean;
    };

function BoardDisabled() {
  return (
    <section
      aria-labelledby="board-disabled-title"
      className="state-panel state-panel--empty"
      data-board-state="disabled"
    >
      <div className="state-panel__icon">
        <AppIcon icon={SteppedFolderIcon} size="large" />
      </div>
      <p className="eyebrow">board unavailable</p>
      <h2 id="board-disabled-title">the board is not connected</h2>
      <p className="state-panel__description">
        the production board needs the desktop adapter. open the library to keep
        browsing committed projects.
      </p>
      <Link className="inline-action" to="/library">
        open library
      </Link>
    </section>
  );
}

export function BoardPage({
  adapter,
}: {
  readonly adapter: BoardAdapter | undefined;
}) {
  const shell = useShellSession();
  const [archived, setArchived] = useState(
    shell?.session.board?.filters?.archiveScope === "archived",
  );
  const [noteSearchDraft, setNoteSearchDraft] = useState(
    shell?.session.board?.noteSearchDraft ??
      shell?.session.board?.filters?.noteSearch ??
      "",
  );
  const [noteSearch, setNoteSearch] = useState(
    shell?.session.board?.filters?.noteSearch ?? "",
  );
  useEffect(() => {
    const timer = window.setTimeout(
      () =>
        setNoteSearch(hasNoteSearch(noteSearchDraft) ? noteSearchDraft : ""),
      NOTE_SEARCH_DEBOUNCE_MS,
    );
    return () => window.clearTimeout(timer);
  }, [noteSearchDraft]);
  const archive = useProjectArchive(adapter);
  const scopeButton = useRef<HTMLButtonElement>(null);
  const { prepareFocus } = useFocusAfterCommit();
  const [notice, setNotice] = useState("");
  const [scopeAnnounce, setScopeAnnounce] = useState<
    "archived" | "active" | null
  >(null);
  if (adapter === undefined) return <BoardDisabled />;
  return (
    <>
      <button
        aria-disabled={archive.pending}
        aria-pressed={archived}
        className="library-button library-button--secondary archive-switch"
        ref={scopeButton}
        type="button"
        onClick={() => {
          if (archive.pending) return;
          setNotice("");
          const nextArchived = !archived;
          setScopeAnnounce(nextArchived ? "archived" : "active");
          setArchived(nextArchived);
        }}
      >
        Archive
      </button>
      <p className="library-visually-hidden" role="status">
        {notice}
      </p>
      <p role="alert">{archive.error ?? ""}</p>
      <ConnectedBoardPage
        adapter={adapter}
        archived={archived}
        archivePending={archive.pending}
        key={String(archived)}
        scopeAnnounce={scopeAnnounce}
        noteSearch={noteSearch}
        noteSearchDraft={noteSearchDraft}
        onNoteSearchChange={setNoteSearchDraft}
        onNoteSearchClear={() => {
          setNoteSearchDraft("");
          setNoteSearch("");
        }}
        onArchive={async (project) => {
          const focus = prepareFocus();
          setNotice("");
          if (!(await archive.setArchived(project.projectFileId, !archived))) {
            return false;
          }
          focus(() => scopeButton.current);
          setNotice(archived ? "Project restored." : "Project archived.");
          return true;
        }}
      />
    </>
  );
}

function getAdapterErrorCode(error: unknown): string {
  if (
    typeof error === "object" &&
    error !== null &&
    "code" in error &&
    typeof (error as { readonly code: unknown }).code === "string"
  ) {
    return (error as { readonly code: string }).code;
  }
  return "internal";
}

function moveErrorMessage(code: string): string {
  if (code === "not_found") {
    return "that stage or project was not found. no changes were made.";
  }
  if (code === "unavailable") {
    return "the board service is unavailable. your move was reverted. try again.";
  }
  if (code === "cancelled") {
    return "the move was cancelled. your move was reverted.";
  }
  return "the project could not be moved. your move was reverted. try again.";
}

function progressErrorMessage(code: string): string {
  if (code === "not_found") {
    return "that project was not found. progress was reverted.";
  }
  if (code === "unavailable") {
    return "the board service is unavailable. progress was reverted. try again.";
  }
  if (code === "cancelled") {
    return "the progress change was cancelled. progress was reverted.";
  }
  return "progress could not be saved. your change was reverted. try again.";
}

function fieldErrorMessage(code: string): string {
  if (code === "not_found") {
    return "that project was not found. the quick field was reverted.";
  }
  if (code === "unavailable") {
    return "the board service is unavailable. the quick field was reverted. try again.";
  }
  return "the quick field could not be saved. your change was reverted. try again.";
}

function tagsErrorMessage(code: string): string {
  if (code === "not_found") {
    return "that project was not found. the tags were reverted.";
  }
  if (code === "unavailable") {
    return "the board service is unavailable. the tags were reverted. try again.";
  }
  return "the tags could not be saved. your change was reverted. try again.";
}

function parseTagDraft(draft: string): readonly string[] {
  return draft
    .split(",")
    .map((tag) => tag.trim())
    .filter((tag) => tag.length > 0);
}

function ConnectedBoardPage({
  adapter,
  archived,
  archivePending,
  noteSearch,
  noteSearchDraft,
  onArchive,
  onNoteSearchChange,
  onNoteSearchClear,
  scopeAnnounce,
}: {
  readonly adapter: BoardAdapter;
  readonly archived: boolean;
  readonly archivePending: boolean;
  readonly noteSearch: string;
  readonly noteSearchDraft: string;
  readonly onArchive: (project: BoardProject) => Promise<boolean>;
  readonly onNoteSearchChange: (value: string) => void;
  readonly onNoteSearchClear: () => void;
  readonly scopeAnnounce: "archived" | "active" | null;
}) {
  const shell = useShellSession();
  const shellSession = shell?.session ?? null;
  const navigation = shell?.navigation ?? null;
  const setShellStatusCallback = shell?.setShellStatus ?? null;
  const savedBoard = shellSession?.board ?? null;
  const restoringOnMount =
    shell !== null && shell.navigation.navigationType === "POP";
  const [boardState, setBoardState] = useState<BoardState>({ kind: "loading" });
  const [searchDraft, setSearchDraft] = useState(savedBoard?.searchDraft ?? "");
  const filterRefreshSequence = useRef(0);
  const [presence, setPresence] = useState<BoardPresence | null>(
    savedBoard?.presence ?? null,
  );
  const [stageFilter, setStageFilter] = useState<string | null>(
    savedBoard?.stageFilter ?? null,
  );
  const [favoritesOnly, setFavoritesOnly] = useState(
    savedBoard?.favoritesOnly ?? false,
  );
  const [tagDraft, setTagDraft] = useState(savedBoard?.tagDraft ?? "");
  const [extraFilters, setExtraFilters] = useState<BoardFilters>(
    savedBoard?.filters ?? EMPTY_BOARD_FILTERS,
  );
  const [sortKey, setSortKey] = useState<BoardSortKey>(
    savedBoard?.sortKey ?? "name",
  );
  const [sortDirection, setSortDirection] = useState<BoardSortDirection>(
    savedBoard?.sortDirection ?? "asc",
  );
  const focusTargetRef = useRef<BoardFocusTarget | null>(
    savedBoard?.focus ?? null,
  );
  const activeStageRef = useRef<string | null>(
    savedBoard?.activeStageId ?? null,
  );
  const latestScrollRef = useRef<ScrollSnapshot>(
    savedBoard?.scroll ?? { mainScrollTop: 0, windowY: 0 },
  );
  const returnFocusPending = useRef<BoardFocusTarget | null>(
    restoringOnMount ? (savedBoard?.focus ?? null) : null,
  );
  const returnScrollRef = useRef<ScrollSnapshot | null>(
    restoringOnMount ? (savedBoard?.scroll ?? null) : null,
  );
  const restoredScrollApplied = useRef(false);
  // A POP return is announced through restored focus alone. Consume this
  // one-shot on the first settled load so the restored note-search
  // carve-out in the announcement effect cannot repeat the match count.
  const restoredSettlePending = useRef(restoringOnMount);
  const latestBoardState = useRef<BoardSessionState | null>(null);
  const [attempt, setAttempt] = useState(0);
  const [filterError, setFilterError] = useState(false);
  const [filterPending, setFilterPending] = useState(false);
  const lastAppliedFilters = useRef<string | null>(null);
  const [filtersChanged, setFiltersChanged] = useState(false);
  const [filterAnnouncement, setFilterAnnouncement] = useState("");
  const [scopeSettledPending, setScopeSettledPending] = useState(
    scopeAnnounce !== null,
  );
  const [actionError, setActionError] = useState<string | null>(null);
  const [announcement, setAnnouncement] = useState("");
  const [movePending, setMovePending] = useState<ReadonlySet<string>>(
    new Set(),
  );
  const [progressPending, setProgressPending] = useState<ReadonlySet<string>>(
    new Set(),
  );
  const [updating, setUpdating] = useState<ReadonlySet<string>>(new Set());
  const [draggingId, setDraggingId] = useState<string | null>(null);
  const [dropStageId, setDropStageId] = useState<string | null>(null);
  const searchInputReference = useRef<HTMLInputElement | null>(null);
  const freshnessGroupReference = useRef<HTMLDivElement | null>(null);
  const pendingFreshnessFocus = useRef<
    ((target: () => HTMLElement | null) => void) | null
  >(null);
  const { prepareFocus } = useFocusAfterCommit();

  const filters: BoardFilters = useMemo(
    () => ({
      ...extraFilters,
      archiveScope: archived ? "archived" : undefined,
      search: searchDraft,
      noteSearch: noteSearch || undefined,
      presence,
      stageId: stageFilter,
      favoritesOnly,
      tags: parseTagDraft(tagDraft),
    }),
    [
      extraFilters,
      archived,
      searchDraft,
      noteSearch,
      presence,
      stageFilter,
      favoritesOnly,
      tagDraft,
    ],
  );

  useEffect(() => {
    if (noteSearch === "") return;
    return subscribeProjectNoteChanges(() => {
      filterRefreshSequence.current += 1;
      setBoardState((current) =>
        current.kind === "ready"
          ? { ...current, refreshing: true, refreshError: false }
          : current,
      );
      setAttempt((count) => count + 1);
    });
  }, [noteSearch]);

  useEffect(() => {
    let active = true;
    const refreshSequence = filterRefreshSequence.current;
    const isCurrent = () =>
      active && refreshSequence === filterRefreshSequence.current;
    queueMicrotask(() => {
      if (isCurrent()) {
        const changingFilters =
          lastAppliedFilters.current !== JSON.stringify(filters);
        if (changingFilters) {
          setFilterAnnouncement("");
        }
        setFilterPending(changingFilters);
        setFilterError(false);
      }
    });
    void adapter.getBoard(filters).then(
      async (data) => {
        if (!isCurrent()) return;
        const hasArchivedProjects =
          !archived &&
          data.totalProjects === 0 &&
          (await adapter
            .getBoard({ ...EMPTY_BOARD_FILTERS, archiveScope: "archived" })
            .then(
              (archiveData) => archiveData.totalProjects > 0,
              () => false,
            ));
        if (isCurrent()) {
          const applied = JSON.stringify(filters);
          if (
            lastAppliedFilters.current !== null &&
            lastAppliedFilters.current !== applied
          ) {
            setFiltersChanged(true);
          }
          lastAppliedFilters.current = applied;
          setFilterPending(false);
          setBoardState({
            kind: "ready",
            data,
            hasArchivedProjects,
            refreshing: false,
            refreshError: false,
          });
        }
      },
      () => {
        if (isCurrent()) {
          setFilterPending(false);
          setFilterError(
            lastAppliedFilters.current !== JSON.stringify(filters),
          );
          setBoardState((current) =>
            current.kind === "ready"
              ? { ...current, refreshing: false, refreshError: true }
              : { kind: "error" },
          );
        }
      },
    );
    return () => {
      active = false;
    };
  }, [adapter, archived, attempt, filters]);

  useEffect(() => {
    return adapter.subscribe?.(() => {
      setBoardState((current) =>
        current.kind === "ready"
          ? { ...current, refreshing: true, refreshError: false }
          : current,
      );
      setAttempt((count) => count + 1);
    });
  }, [adapter]);

  // A focused manual retry disappears once the board settles current again.
  // Move focus to the freshness group then; automatic refreshes and any
  // intervening input leave focus alone.
  useEffect(() => {
    if (boardState.kind !== "ready" || boardState.refreshing) return;
    const restore = pendingFreshnessFocus.current;
    if (restore === null) return;
    pendingFreshnessFocus.current = null;
    const { data, refreshError } = boardState;
    const stale = isBoardStale(data.freshness);
    if (!stale && !refreshError) {
      restore(() => freshnessGroupReference.current);
    }
  }, [boardState]);

  const unfilteredGrouped = useMemo(() => {
    if (boardState.kind !== "ready") return null;
    return groupBoardProjects(boardState.data.stages, boardState.data.projects);
  }, [boardState]);

  const tagOptions = useMemo(() => {
    if (boardState.kind !== "ready") return [];
    return availableBoardTags(boardState.data.projects);
  }, [boardState]);

  const filtered = useMemo(() => {
    if (boardState.kind !== "ready") return null;
    return sortBoardProjects(
      boardState.data.projects,
      boardState.data.stages,
      sortKey,
      sortDirection,
    );
  }, [boardState, sortKey, sortDirection]);

  const grouped = useMemo(() => {
    if (boardState.kind !== "ready" || filtered === null) return null;
    return groupBoardProjects(boardState.data.stages, filtered, {
      key: sortKey,
      direction: sortDirection,
    });
  }, [boardState, filtered, sortKey, sortDirection]);

  const isFiltered =
    searchDraft.trim() !== "" ||
    noteSearch !== "" ||
    presence !== null ||
    stageFilter !== null ||
    favoritesOnly ||
    parseTagDraft(tagDraft).length > 0 ||
    (extraFilters.query?.trim() ?? "") !== "" ||
    extraFilters.rating != null ||
    extraFilters.priority != null ||
    extraFilters.disposition != null ||
    (extraFilters.albums?.length ?? 0) > 0 ||
    (extraFilters.genres?.length ?? 0) > 0;
  const totalProjects =
    boardState.kind === "ready" ? boardState.data.totalProjects : 0;
  useEffect(() => {
    if (
      filterPending ||
      filterError ||
      boardState.kind !== "ready" ||
      lastAppliedFilters.current !== JSON.stringify(filters)
    )
      return;
    if (restoredSettlePending.current && !scopeSettledPending) {
      restoredSettlePending.current = false;
      return;
    }
    if (!filtersChanged && !scopeSettledPending && noteSearch === "") return;
    const { matchedProjects, truncated, projects } = boardState.data;
    const scopeMessage = isFiltered
      ? `${matchedProjects} ${matchedProjects === 1 ? "match" : "matches"}.`
      : archived
        ? `showing ${totalProjects} archived ${totalProjects === 1 ? "project" : "projects"}.`
        : `showing ${totalProjects} ${totalProjects === 1 ? "project" : "projects"}.`;
    const message = `${
      scopeSettledPending
        ? scopeMessage
        : isFiltered
          ? `${matchedProjects} ${matchedProjects === 1 ? "match" : "matches"}.`
          : `filters cleared. showing ${totalProjects} ${totalProjects === 1 ? "project" : "projects"}.`
    }${truncated ? ` showing ${projects.length} listed ${projects.length === 1 ? "card" : "cards"}.` : ""}`;
    const timer = window.setTimeout(() => {
      setFilterAnnouncement(message);
      restoredSettlePending.current = false;
      if (scopeSettledPending) setScopeSettledPending(false);
    }, 300);
    return () => window.clearTimeout(timer);
  }, [
    archived,
    boardState,
    filterError,
    filterPending,
    filters,
    filtersChanged,
    isFiltered,
    noteSearch,
    scopeSettledPending,
    totalProjects,
  ]);
  const stageCounts = useMemo(() => {
    if (boardState.kind !== "ready") return new Map<string, number>();
    return new Map(
      boardState.data.counts.map((count) => [count.stageId, count.totalCount]),
    );
  }, [boardState]);
  const duplicateNames = useMemo(() => {
    const counts = new Map<string, number>();
    if (boardState.kind === "ready") {
      for (const project of boardState.data.projects) {
        counts.set(project.fileName, (counts.get(project.fileName) ?? 0) + 1);
      }
    }
    return counts;
  }, [boardState]);

  const moveProject = async (
    project: BoardProject,
    targetStageId: string,
    initiator: HTMLElement | null,
  ) => {
    if (project.stageId === targetStageId) return;
    if (boardState.kind !== "ready") return;
    const targetStage = boardState.data.stages.find(
      (stage) => stage.id === targetStageId,
    );
    if (targetStage === undefined) {
      setActionError("that stage was not found. no changes were made.");
      return;
    }
    const previousStageId = project.stageId;
    const restoreFocus = prepareFocus();
    setMovePending((current) => new Set(current).add(project.projectFileId));
    setActionError(null);
    setBoardState((current) => {
      if (current.kind !== "ready") return current;
      const matchingCount = Math.max(
        1,
        current.data.projects.filter(
          (item) => item.projectFileId === project.projectFileId,
        ).length,
      );
      const counts = adjustStageCounts(
        current.data.counts,
        previousStageId,
        targetStageId,
        matchingCount,
      );
      return {
        ...current,
        data: {
          ...current.data,
          projects: current.data.projects.map((item) =>
            item.projectFileId === project.projectFileId
              ? { ...item, stageId: targetStageId }
              : item,
          ),
          counts,
          truncated: counts.some(
            (count) => count.totalCount > current.data.freshness.cardLimit,
          ),
        },
      };
    });
    try {
      const updated = await adapter.setStage(
        project.projectFileId,
        targetStageId,
      );
      if (updated.projectFileId !== project.projectFileId) {
        throw new Error("board write returned another project file.");
      }
      setBoardState((current) => {
        if (current.kind !== "ready") return current;
        const matchingCount = Math.max(
          1,
          current.data.projects.filter(
            (item) => item.projectFileId === project.projectFileId,
          ).length,
        );
        const counts = adjustStageCounts(
          current.data.counts,
          targetStageId,
          updated.stageId,
          matchingCount,
        );
        return {
          ...current,
          data: {
            ...current.data,
            projects: current.data.projects.map((item) =>
              item.projectFileId === updated.projectFileId
                ? mergeSharedBoardFields(item, updated)
                : item,
            ),
            counts,
            truncated: counts.some(
              (count) => count.totalCount > current.data.freshness.cardLimit,
            ),
          },
        };
      });
      setAnnouncement(
        `${project.fileName} moved to ${displayBoardStageLabel(targetStage, boardState.data.stages)}.`,
      );
      // Resolve the enabled destination action by location id after
      // reconciliation, falling back to the destination heading when the
      // bounded page excludes the card. Pointer moves and automatic refresh
      // leave focus alone through the focus helper.
      restoreFocus(() => {
        const action = document.querySelector(
          `[data-board-action="${project.locationId}"]`,
        );
        if (
          action instanceof HTMLElement &&
          !action.matches(":disabled") &&
          action.isConnected
        ) {
          return action;
        }
        return document.getElementById(`board-column-${targetStageId}`);
      });
      // The native Board read is bounded per lane, so the locally visible
      // page cannot reconcile a move on its own: leaving a full lane would
      // leave a gap where the next hidden card belongs, and entering a full
      // lane would render one card over the bound. Re-read the bounded
      // snapshot in the background so visible cards, exact totals, and the
      // truncated flag all converge on the same committed state. A plain
      // attempt bump (not `refreshing`) keeps the scan-specific
      // "Updating board…" line from flashing for a move.
      setAttempt((count) => count + 1);
    } catch (error) {
      setBoardState((current) => {
        if (current.kind !== "ready") return current;
        const matchingCount = Math.max(
          1,
          current.data.projects.filter(
            (item) => item.projectFileId === project.projectFileId,
          ).length,
        );
        const counts = adjustStageCounts(
          current.data.counts,
          targetStageId,
          previousStageId,
          matchingCount,
        );
        return {
          ...current,
          data: {
            ...current.data,
            projects: current.data.projects.map((item) =>
              item.projectFileId === project.projectFileId
                ? { ...item, stageId: previousStageId }
                : item,
            ),
            counts,
            truncated: counts.some(
              (count) => count.totalCount > current.data.freshness.cardLimit,
            ),
          },
        };
      });
      setActionError(moveErrorMessage(getAdapterErrorCode(error)));
      // The optimistic card already moved lanes, so the initiating node
      // is remounted on rollback. Resolve its current incarnation: the
      // primary action for button moves, the stage select for menu moves,
      // then the still-connected initiator, then the original heading.
      restoreFocus(() => {
        const action = document.querySelector(
          `[data-board-action="${project.locationId}"]`,
        );
        if (
          action instanceof HTMLElement &&
          !action.matches(":disabled") &&
          action.isConnected
        ) {
          return action;
        }
        const select = document.getElementById(
          `board-move-${project.locationId}`,
        );
        if (
          select instanceof HTMLElement &&
          !select.matches(":disabled") &&
          select.isConnected
        ) {
          return select;
        }
        if (initiator !== null && initiator.isConnected) return initiator;
        return document.getElementById(`board-column-${previousStageId}`);
      });
    } finally {
      setMovePending((current) => {
        const nextSet = new Set(current);
        nextSet.delete(project.projectFileId);
        return nextSet;
      });
    }
  };

  const saveProgress = async (
    project: BoardProject,
    nextPercent: number,
    initiator: HTMLElement | null,
  ) => {
    if (boardState.kind !== "ready") return;
    if (project.progressPercent === nextPercent) return;
    const previousPercent = project.progressPercent;
    const restoreFocus = prepareFocus();
    setProgressPending((current) =>
      new Set(current).add(project.projectFileId),
    );
    setActionError(null);
    setBoardState((current) => {
      if (current.kind !== "ready") return current;
      return {
        ...current,
        data: {
          ...current.data,
          projects: current.data.projects.map((item) =>
            item.projectFileId === project.projectFileId
              ? { ...item, progressPercent: nextPercent }
              : item,
          ),
        },
      };
    });
    try {
      const updated = await adapter.setProgress(
        project.projectFileId,
        nextPercent,
      );
      if (updated.projectFileId !== project.projectFileId) {
        throw new Error("board write returned another project file.");
      }
      setBoardState((current) => {
        if (current.kind !== "ready") return current;
        return {
          ...current,
          data: {
            ...current.data,
            projects: current.data.projects.map((item) =>
              item.projectFileId === updated.projectFileId
                ? mergeSharedBoardFields(item, updated)
                : item,
            ),
          },
        };
      });
      setAnnouncement(
        `${project.fileName} progress set to ${nextPercent} percent.`,
      );
      // A write updates every location of the file. Re-read the bounded page
      // so hidden aliases and exact totals converge on the committed state.
      setAttempt((count) => count + 1);
    } catch (error) {
      setBoardState((current) => {
        if (current.kind !== "ready") return current;
        return {
          ...current,
          data: {
            ...current.data,
            projects: current.data.projects.map((item) =>
              item.projectFileId === project.projectFileId
                ? { ...item, progressPercent: previousPercent }
                : item,
            ),
          },
        };
      });
      setActionError(progressErrorMessage(getAdapterErrorCode(error)));
    } finally {
      restoreFocus(() =>
        initiator !== null && initiator.isConnected
          ? initiator
          : document.getElementById("board-title"),
      );
      setProgressPending((current) => {
        const nextSet = new Set(current);
        nextSet.delete(project.projectFileId);
        return nextSet;
      });
    }
  };

  const advance = (
    project: BoardProject,
    stageId: string,
    initiator: HTMLElement | null,
  ) => {
    const stages = boardState.kind === "ready" ? boardState.data.stages : [];
    const next = nextStageId(stages, stageId);
    if (next === null) return;
    void moveProject(project, next, initiator);
  };

  const updateFields = async (
    project: BoardProject,
    patch: BoardFieldPatch,
  ) => {
    if (boardState.kind !== "ready") return;
    const previous = project;
    // The fields editors disable while the write is pending, which drops
    // focus from the initiating control to the document. Capture the
    // intent before that commit so the finally block can restore it.
    const restoreFocus = prepareFocus();
    const initiator =
      document.activeElement instanceof HTMLElement &&
      document.activeElement !== document.body
        ? document.activeElement
        : null;
    setUpdating((current) => new Set(current).add(project.projectFileId));
    setActionError(null);
    setBoardState((current) => {
      if (current.kind !== "ready") return current;
      return {
        ...current,
        data: {
          ...current.data,
          projects: current.data.projects.map((item) =>
            item.projectFileId === project.projectFileId
              ? { ...item, ...patch }
              : item,
          ),
        },
      };
    });
    try {
      const updated = await adapter.setFields(project.projectFileId, patch);
      if (updated.projectFileId !== project.projectFileId) {
        throw new Error("board write returned another project file.");
      }
      setBoardState((current) => {
        if (current.kind !== "ready") return current;
        return {
          ...current,
          data: {
            ...current.data,
            projects: current.data.projects.map((item) =>
              item.projectFileId === updated.projectFileId
                ? mergeSharedBoardFields(item, updated)
                : item,
            ),
          },
        };
      });
      setAnnouncement(`${project.fileName} details saved.`);
      setAttempt((count) => count + 1);
    } catch (error) {
      setBoardState((current) => {
        if (current.kind !== "ready") return current;
        return {
          ...current,
          data: {
            ...current.data,
            projects: current.data.projects.map((item) =>
              item.projectFileId === project.projectFileId
                ? mergeSharedBoardFields(item, previous)
                : item,
            ),
          },
        };
      });
      setActionError(fieldErrorMessage(getAdapterErrorCode(error)));
    } finally {
      if (initiator !== null) {
        restoreFocus(() =>
          initiator.isConnected
            ? initiator
            : document.getElementById(`board-card-${project.locationId}`),
        );
      }
      setUpdating((current) => {
        const nextSet = new Set(current);
        nextSet.delete(project.projectFileId);
        return nextSet;
      });
    }
  };

  const updateTags = async (project: BoardProject, tags: string[]) => {
    if (boardState.kind !== "ready") return;
    const previousTags = project.tags;
    const restoreFocus = prepareFocus();
    const initiator =
      document.activeElement instanceof HTMLElement &&
      document.activeElement !== document.body
        ? document.activeElement
        : null;
    setUpdating((current) => new Set(current).add(project.projectFileId));
    setActionError(null);
    setBoardState((current) => {
      if (current.kind !== "ready") return current;
      return {
        ...current,
        data: {
          ...current.data,
          projects: current.data.projects.map((item) =>
            item.projectFileId === project.projectFileId
              ? { ...item, tags }
              : item,
          ),
        },
      };
    });
    try {
      const updated = await adapter.setTags(project.projectFileId, tags);
      if (updated.projectFileId !== project.projectFileId) {
        throw new Error("board write returned another project file.");
      }
      setBoardState((current) => {
        if (current.kind !== "ready") return current;
        return {
          ...current,
          data: {
            ...current.data,
            projects: current.data.projects.map((item) =>
              item.projectFileId === updated.projectFileId
                ? mergeSharedBoardFields(item, updated)
                : item,
            ),
          },
        };
      });
      setAnnouncement(`${project.fileName} tags saved.`);
      setAttempt((count) => count + 1);
    } catch (error) {
      setBoardState((current) => {
        if (current.kind !== "ready") return current;
        return {
          ...current,
          data: {
            ...current.data,
            projects: current.data.projects.map((item) =>
              item.projectFileId === project.projectFileId
                ? { ...item, tags: [...previousTags] }
                : item,
            ),
          },
        };
      });
      setActionError(tagsErrorMessage(getAdapterErrorCode(error)));
    } finally {
      if (initiator !== null) {
        restoreFocus(() =>
          initiator.isConnected
            ? initiator
            : document.getElementById(`board-card-${project.locationId}`),
        );
      }
      setUpdating((current) => {
        const nextSet = new Set(current);
        nextSet.delete(project.projectFileId);
        return nextSet;
      });
    }
  };

  const handleDragStart = (project: BoardProject) => (event: DragEvent) => {
    try {
      event.dataTransfer.setData("text/plain", project.projectFileId);
      event.dataTransfer.effectAllowed = "move";
    } catch {
      // jsdom and some assistive-technology paths lack a dataTransfer.
    }
    setDraggingId(project.projectFileId);
    setDropStageId(null);
    setActionError(null);
  };

  const handleDragEnd = () => {
    setDraggingId(null);
    setDropStageId(null);
  };

  const isValidDropTarget = (stageId: string): boolean => {
    if (draggingId === null || boardState.kind !== "ready") return false;
    const project = boardState.data.projects.find(
      (item) => item.projectFileId === draggingId,
    );
    if (project === undefined || project.stageId === stageId) return false;
    return (
      !movePending.has(project.projectFileId) &&
      !progressPending.has(project.projectFileId)
    );
  };

  const handleColumnDragOver = (stageId: string) => (event: DragEvent) => {
    if (!isValidDropTarget(stageId)) return;
    event.preventDefault();
    try {
      event.dataTransfer.dropEffect = "move";
    } catch {
      // Ignore missing dataTransfer in test environments.
    }
    setDropStageId(stageId);
  };

  const handleColumnDragLeave = (event: DragEvent) => {
    if (
      event.relatedTarget instanceof Node &&
      event.currentTarget.contains(event.relatedTarget)
    ) {
      return;
    }
    setDropStageId(null);
  };

  const handleColumnDrop = (stageId: string) => (event: DragEvent) => {
    event.preventDefault();
    let draggedFileId: string | null = draggingId;
    try {
      const data = event.dataTransfer?.getData("text/plain");
      if (data !== undefined && data !== "") draggedFileId = data;
    } catch {
      // Fall back to the drag-start state when dataTransfer is unavailable.
    }
    setDraggingId(null);
    setDropStageId(null);
    if (draggedFileId === null || boardState.kind !== "ready") return;
    const project = boardState.data.projects.find(
      (item) => item.projectFileId === draggedFileId,
    );
    if (
      project === undefined ||
      project.stageId === stageId ||
      movePending.has(project.projectFileId) ||
      progressPending.has(project.projectFileId)
    ) {
      return;
    }
    void moveProject(project, stageId, null);
  };

  const clearFilters = () => {
    setSearchDraft("");
    onNoteSearchClear();
    setPresence(null);
    setStageFilter(null);
    setFavoritesOnly(false);
    setTagDraft("");
    setExtraFilters(EMPTY_BOARD_FILTERS);
  };

  const clearFiltersAndFocusSearch = () => {
    clearFilters();
    searchInputReference.current?.focus();
  };

  const refreshBoard = (event?: { readonly currentTarget: HTMLElement }) => {
    // When a focused manual retry disappears after the board settles,
    // resolve focus to the freshness group instead of <body>.
    if (event !== undefined && document.activeElement === event.currentTarget) {
      pendingFreshnessFocus.current = prepareFocus();
    }
    setBoardState((current) =>
      current.kind === "ready"
        ? { ...current, refreshing: true, refreshError: false }
        : current,
    );
    setAttempt((count) => count + 1);
  };

  const jumpToStage = (stageId: string) => {
    const heading = document.getElementById(`board-column-${stageId}`);
    if (heading === null) return;
    if (typeof heading.scrollIntoView === "function") {
      heading.scrollIntoView({ block: "nearest" });
    }
    heading.focus({ preventScroll: true });
  };

  useEffect(() => {
    latestBoardState.current = {
      searchDraft,
      noteSearchDraft,
      presence,
      stageFilter,
      favoritesOnly,
      tagDraft,
      filters,
      sortKey,
      sortDirection,
      scroll: latestScrollRef.current,
      focus: focusTargetRef.current,
      activeStageId: activeStageRef.current,
    };
    if (shellSession === null || latestBoardState.current === null) return;
    shellSession.setBoard({
      ...latestBoardState.current,
      scroll: latestScrollRef.current,
      focus: focusTargetRef.current,
      activeStageId: activeStageRef.current,
    });
  }, [
    favoritesOnly,
    filters,
    noteSearchDraft,
    presence,
    searchDraft,
    shellSession,
    sortDirection,
    sortKey,
    stageFilter,
    tagDraft,
  ]);

  useEffect(() => {
    const main = document.querySelector<HTMLElement>(".main-content");
    const onScroll = () => {
      latestScrollRef.current = captureScrollSnapshot();
      if (shellSession !== null && latestBoardState.current !== null) {
        shellSession.setBoard({
          ...latestBoardState.current,
          scroll: latestScrollRef.current,
          focus: focusTargetRef.current,
          activeStageId: activeStageRef.current,
        });
      }
    };
    window.addEventListener("scroll", onScroll, { passive: true });
    main?.addEventListener("scroll", onScroll, { passive: true });
    return () => {
      window.removeEventListener("scroll", onScroll);
      main?.removeEventListener("scroll", onScroll);
      if (shellSession !== null && latestBoardState.current !== null) {
        latestScrollRef.current = captureScrollSnapshot();
        shellSession.setBoard({
          ...latestBoardState.current,
          scroll: latestScrollRef.current,
          focus: focusTargetRef.current,
          activeStageId: activeStageRef.current,
        });
      }
    };
  }, [shellSession]);

  useEffect(() => {
    if (shell === null) return;
    const snapshot = returnScrollRef.current;
    if (
      !restoredScrollApplied.current &&
      snapshot !== null &&
      navigation?.navigationType === "POP" &&
      boardState.kind === "ready"
    ) {
      restoreScrollSnapshot(snapshot);
      restoredScrollApplied.current = true;
    }
    const target = returnFocusPending.current;
    if (target === null || boardState.kind === "loading") return;

    let element: HTMLElement | null = null;
    if (target.kind === "open-project") {
      const links = document.querySelectorAll<HTMLElement>(
        "[data-board-open-location]",
      );
      for (const link of links) {
        if (link.dataset["boardOpenLocation"] === target.locationId) {
          element = link;
          break;
        }
      }
      if (element === null) {
        const stageId = activeStageRef.current;
        element =
          document.getElementById(`board-card-${target.locationId}`) ??
          (stageId === null
            ? null
            : document.getElementById(`board-column-${stageId}`));
      }
    } else if (target.kind === "board-action") {
      const actions = document.querySelectorAll<HTMLElement>(
        "[data-board-action]",
      );
      for (const action of actions) {
        if (action.dataset["boardAction"] === target.locationId) {
          element = action;
          break;
        }
      }
    } else if (target.kind === "card") {
      element = document.getElementById(`board-card-${target.locationId}`);
    } else {
      element = document.getElementById(`board-column-${target.stageId}`);
    }

    if (element === null) {
      element =
        document.getElementById("board-title") ??
        document.getElementById("board-empty-title") ??
        document.getElementById("board-error-title");
    }
    if (element === null) return;
    if (snapshot !== null) restoreScrollSnapshot(snapshot);
    element.focus({ preventScroll: true });
    if (snapshot !== null) restoreScrollSnapshot(snapshot);
    returnFocusPending.current = null;
  }, [boardState, navigation, shell]);

  useEffect(() => {
    if (setShellStatusCallback === null || boardState.kind !== "ready") {
      return;
    }
    const existing = shellSession?.shellStatus ?? null;
    setShellStatusCallback({
      rootLabel: existing?.rootLabel ?? "board snapshot",
      rootDetail: existing?.rootDetail ?? "committed board data",
      lastScanAt: boardState.data.freshness.lastSuccessfulScanAt,
      state: "ready",
    });
  }, [boardState, setShellStatusCallback, shellSession]);

  const persistBoardMemory = (focus?: BoardFocusTarget) => {
    if (focus !== undefined) focusTargetRef.current = focus;
    latestScrollRef.current = captureScrollSnapshot();
    if (shellSession !== null && latestBoardState.current !== null) {
      shellSession.setBoard({
        ...latestBoardState.current,
        scroll: latestScrollRef.current,
        focus: focusTargetRef.current,
        activeStageId: activeStageRef.current,
      });
    }
  };

  if (boardState.kind === "loading") {
    return (
      <section
        aria-busy="true"
        aria-labelledby="board-loading-title"
        className="board-page board-page--loading board-state-panel"
        data-board-state="loading"
      >
        <div aria-hidden="true" className="board-state-panel__frame" />
        <h2 className="library-visually-hidden">production board</h2>
        <h2 id="board-loading-title">
          {archived ? "Loading Archive" : "loading your board"}
        </h2>
        <p role="status">reading stages and projects…</p>
      </section>
    );
  }

  if (boardState.kind === "error") {
    return (
      <section
        aria-labelledby="board-error-title"
        className="board-page board-page--error board-state-panel"
        data-board-state="error"
      >
        <h2 className="library-visually-hidden">production board</h2>
        <h2 id="board-error-title" tabIndex={-1}>
          board unavailable
        </h2>
        <p role="alert">
          the board could not be read. check the query or clear filters and try
          again. no projects were moved.
        </p>
        <button type="button" onClick={clearFilters}>
          clear filters
        </button>
        <button
          className="library-button library-button--primary"
          onClick={() => {
            setBoardState({ kind: "loading" });
            setAttempt((count) => count + 1);
          }}
          type="button"
        >
          try again
        </button>
      </section>
    );
  }

  if (totalProjects === 0) {
    const { hasArchivedProjects } = boardState;
    const ideaStage = boardState.data.stages.find(
      (stage) => stage.builtInKey === "idea",
    );
    const staleEmpty =
      boardState.refreshError || isBoardStale(boardState.data.freshness);
    return (
      <section
        aria-labelledby="board-empty-title"
        className="board-page board-page--empty board-state-panel"
        data-board-state="empty"
      >
        <h2 className="library-visually-hidden">production board</h2>
        <h2 id="board-empty-title" tabIndex={-1}>
          {archived
            ? "No archived projects"
            : hasArchivedProjects
              ? "No active projects"
              : "no projects on the board yet"}
        </h2>
        {hasArchivedProjects && (
          <p>Your projects are archived. Restore them from the Archive view.</p>
        )}
        {!archived && !hasArchivedProjects && (
          <p>
            add and scan a folder.
            {ideaStage !== undefined && (
              <>
                {" "}
                new projects start in{" "}
                <bdi>{displayBoardStageName(ideaStage)}</bdi>.
              </>
            )}
          </p>
        )}
        <BoardFreshnessLine
          data={boardState.data}
          refreshing={boardState.refreshing}
          refreshError={boardState.refreshError}
          onRefresh={refreshBoard}
          groupReference={freshnessGroupReference}
        />
        <p className="board-empty-links">
          {!hasArchivedProjects && (
            <>
              <Link
                className="inline-action inline-action--primary"
                to="/preferences"
              >
                manage folders
              </Link>{" "}
            </>
          )}
          <Link className="inline-action" to="/library">
            open library
          </Link>
        </p>
        {!staleEmpty && (
          <p>
            <button
              className="library-button library-button--secondary"
              onClick={() => refreshBoard()}
              type="button"
            >
              refresh board
            </button>
          </p>
        )}
      </section>
    );
  }

  const stages = [...boardState.data.stages].sort(
    (a, b) => a.rankKey - b.rankKey,
  );
  const stageNameOf = (stageId: string): string => {
    const stage = stages.find((candidate) => candidate.id === stageId);
    if (stage === undefined) return stageId;
    return displayBoardStageLabel(stage, stages);
  };
  const cardLimit = boardState.data.freshness.cardLimit;
  const matchCount = boardState.data.matchedProjects;
  const missed = isFiltered && matchCount === 0;

  return (
    <div className="board-page" data-board-state="populated">
      <p aria-live="polite" className="library-visually-hidden" role="status">
        {announcement}
      </p>
      <p aria-atomic="true" className="library-inline-error" role="alert">
        {actionError ?? ""}
      </p>
      <p
        aria-atomic="true"
        aria-label="board filter results"
        aria-live="polite"
        className="library-visually-hidden"
        role="status"
      >
        {filterAnnouncement}
      </p>
      <section
        className="library-toolbar board-toolbar"
        aria-labelledby="board-title"
      >
        <header
          className={
            archived ? "library-index-heading" : "library-visually-hidden"
          }
        >
          <h2 id="board-title" tabIndex={-1}>
            {archived ? "Archived projects" : "production board"}
          </h2>
        </header>
        <div className="library-controls board-controls">
          <label className="index-field" htmlFor="board-search">
            <span>
              <AppIcon icon={SearchFrameIcon} size="small" />
              find a project
            </span>
            <input
              id="board-search"
              ref={searchInputReference}
              type="search"
              placeholder="name or folder…"
              maxLength={160}
              value={searchDraft}
              onChange={(event) => setSearchDraft(event.target.value)}
            />
          </label>
          <label className="index-field" htmlFor="board-note-search">
            <span>Search notes</span>
            <input
              id="board-note-search"
              placeholder="words or phrases…"
              type="search"
              value={noteSearchDraft}
              onChange={(event) => onNoteSearchChange(event.target.value)}
            />
          </label>
          <label className="index-field" htmlFor="board-stage-filter">
            <span>stage</span>
            <select
              id="board-stage-filter"
              value={stageFilter ?? ""}
              onChange={(event) => setStageFilter(event.target.value || null)}
            >
              <option value="">all stages</option>
              {stages.map((stage) => (
                <option key={stage.id} value={stage.id}>
                  {displayBoardStageLabel(stage, stages)}
                </option>
              ))}
            </select>
          </label>
          <label className="index-field" htmlFor="board-sort">
            <span>sort by</span>
            <select
              id="board-sort"
              value={sortKey}
              onChange={(event) =>
                setSortKey(event.target.value as BoardSortKey)
              }
            >
              {SORT_OPTIONS.map((option) => (
                <option key={option.value} value={option.value}>
                  {option.label}
                </option>
              ))}
            </select>
          </label>

          <FilterTray
            activeCount={
              [
                favoritesOnly,
                presence,
                sortDirection !== "asc",
                parseTagDraft(tagDraft).length,
                extraFilters.query?.trim(),
                extraFilters.rating,
                extraFilters.priority,
                extraFilters.disposition,
              ].filter(Boolean).length
            }
            onReset={() => {
              setSortDirection("asc");
              clearFiltersAndFocusSearch();
            }}
            unavailable={
              <>
                <label className="index-field" htmlFor="board-album-filter">
                  <span>album</span>
                  <select id="board-album-filter" disabled>
                    <option>all albums</option>
                  </select>
                </label>
                <label className="index-field" htmlFor="board-genre-filter">
                  <span>genre</span>
                  <select id="board-genre-filter" disabled>
                    <option>all genres</option>
                  </select>
                </label>
              </>
            }
          >
            <FilterGroup title="Projects">
              <FavoriteField
                id="board-favorites-only"
                checked={favoritesOnly}
                onChange={setFavoritesOnly}
              />
              <label className="index-field" htmlFor="board-rating-filter">
                <span>rating</span>
                <select
                  id="board-rating-filter"
                  value={extraFilters.rating ?? ""}
                  onChange={(event) =>
                    setExtraFilters({
                      ...extraFilters,
                      rating:
                        event.target.value === ""
                          ? null
                          : Number(event.target.value),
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
              <label className="index-field" htmlFor="board-priority-filter">
                <span>priority</span>
                <select
                  id="board-priority-filter"
                  value={extraFilters.priority ?? ""}
                  onChange={(event) =>
                    setExtraFilters({
                      ...extraFilters,
                      priority:
                        (event.target.value as BoardPriority | "") || null,
                    })
                  }
                >
                  <option value="">all priorities</option>
                  {PRIORITY_OPTIONS.map((option) => (
                    <option key={option.value} value={option.value}>
                      {option.label}
                    </option>
                  ))}
                </select>
              </label>
              <label className="index-field" htmlFor="board-disposition-filter">
                <span>disposition</span>
                <select
                  id="board-disposition-filter"
                  value={extraFilters.disposition ?? ""}
                  onChange={(event) =>
                    setExtraFilters({
                      ...extraFilters,
                      disposition:
                        (event.target.value as BoardDisposition | "") || null,
                    })
                  }
                >
                  <option value="">all dispositions</option>
                  {DISPOSITION_OPTIONS.map((option) => (
                    <option key={option.value} value={option.value}>
                      {option.label}
                    </option>
                  ))}
                </select>
              </label>
            </FilterGroup>
            <FilterGroup title="Files & tags">
              <label className="index-field" htmlFor="board-presence">
                <span>file status</span>
                <select
                  id="board-presence"
                  value={presence ?? ""}
                  onChange={(event) =>
                    setPresence(
                      (event.target.value as BoardPresence | "") || null,
                    )
                  }
                >
                  <option value="">all files</option>
                  <option value="present">present files</option>
                  <option value="missing">missing files</option>
                </select>
              </label>
              <label className="index-field" htmlFor="board-direction">
                <span>direction</span>
                <select
                  id="board-direction"
                  value={sortDirection}
                  onChange={(event) =>
                    setSortDirection(event.target.value as BoardSortDirection)
                  }
                >
                  <option value="asc">ascending</option>
                  <option value="desc">descending</option>
                </select>
              </label>
              <label className="index-field" htmlFor="board-tag-filter">
                <span>filter tags</span>
                <input
                  id="board-tag-filter"
                  type="text"
                  placeholder="demo, live"
                  maxLength={160}
                  value={tagDraft}
                  onChange={(event) => setTagDraft(event.target.value)}
                  list="board-tag-options"
                />
                <datalist id="board-tag-options">
                  {tagOptions.map((tag) => (
                    <option key={tag} value={tag} />
                  ))}
                </datalist>
              </label>
              <label className="index-field" htmlFor="board-tag-mode">
                <span>match tags</span>
                <select
                  id="board-tag-mode"
                  value={extraFilters.tagMode ?? "and"}
                  onChange={(event) =>
                    setExtraFilters({
                      ...extraFilters,
                      tagMode: event.target.value as "and" | "or",
                    })
                  }
                >
                  <option value="and">all tags</option>
                  <option value="or">any tag</option>
                </select>
              </label>
            </FilterGroup>
            <FilterGroup title="Advanced">
              <label className="index-field" htmlFor="board-query-filter">
                <span>query</span>
                <input
                  id="board-query-filter"
                  placeholder="name:word tag:word"
                  value={extraFilters.query ?? ""}
                  onChange={(event) =>
                    setExtraFilters({
                      ...extraFilters,
                      query: event.target.value,
                    })
                  }
                  aria-describedby="board-query-help"
                />
                <small id="board-query-help">
                  Terms match together. Use quotes for phrases or fields such as
                  tag:demo, priority:high, or name:"my song".
                </small>
              </label>
            </FilterGroup>
          </FilterTray>
        </div>
        <div className="board-information">
          <div className="board-summary">
            <p className="board-hint">
              {filterPending ? (
                "updating results..."
              ) : filterError ? (
                "filters could not be applied; check your query and try again."
              ) : isFiltered ? (
                <>
                  {matchCount} {matchCount === 1 ? "match" : "matches"}
                  {" · "}
                  {totalProjects} {totalProjects === 1 ? "project" : "projects"}{" "}
                  {archived ? "in Archive" : "on the board"}
                </>
              ) : (
                <>
                  {totalProjects} {totalProjects === 1 ? "project" : "projects"}{" "}
                  {archived ? "in Archive" : "on the board"}
                  {boardState.data.truncated
                    ? ` · ${cardLimit} per stage on load`
                    : ""}
                </>
              )}
            </p>
            {isFiltered && (!missed || filterError) && (
              <button
                className="board-clear"
                type="button"
                onClick={clearFiltersAndFocusSearch}
              >
                clear filters
              </button>
            )}
          </div>
          <BoardFreshnessLine
            data={boardState.data}
            refreshing={boardState.refreshing}
            refreshError={boardState.refreshError}
            onRefresh={refreshBoard}
            groupReference={freshnessGroupReference}
          />
          {!filterPending && !filterError && !missed && stages.length > 1 && (
            <details
              className="stage-picker"
              onKeyDown={(event) => {
                if (event.key === "Escape") {
                  event.currentTarget.open = false;
                  event.currentTarget.querySelector("summary")?.focus();
                }
              }}
              onBlur={(event) => {
                if (!event.currentTarget.contains(event.relatedTarget))
                  event.currentTarget.open = false;
              }}
            >
              <summary className="shallow-key">
                Jump to{" "}
                <svg
                  aria-hidden="true"
                  viewBox="0 0 16 16"
                  width="16"
                  height="16"
                  fill="none"
                  stroke="currentColor"
                  strokeWidth="1.5"
                >
                  <path d="M3 6l5 5 5-5" />
                </svg>
              </summary>
              <nav aria-label="stage shortcuts" className="board-shortcuts">
                <ul className="board-shortcuts__list">
                  {stages.map((stage) => (
                    <li key={stage.id}>
                      <button
                        type="button"
                        onClick={(event) => {
                          const picker = event.currentTarget.closest("details");
                          if (picker) picker.open = false;
                          jumpToStage(stage.id);
                        }}
                      >
                        <bdi>{displayBoardStageLabel(stage, stages)}</bdi>
                      </button>
                    </li>
                  ))}
                </ul>
              </nav>
            </details>
          )}
        </div>
      </section>

      {filterPending || filterError ? null : missed ? (
        <section
          aria-labelledby="board-no-matches"
          className="board-miss board-state-panel"
        >
          <div className="board-miss__icon" aria-hidden="true">
            <AppIcon icon={SearchFrameIcon} size="large" />
          </div>
          <h2 id="board-no-matches">no matching projects</h2>
          <p>
            {searchDraft.trim() !== ""
              ? `no matches for “${searchDraft.trim()}”. `
              : ""}
            try another filter. {totalProjects}{" "}
            {totalProjects === 1 ? "project" : "projects"}{" "}
            {archived ? "in Archive." : "on the board."}
          </p>
          <button
            className="library-button library-button--secondary"
            type="button"
            onClick={clearFiltersAndFocusSearch}
          >
            clear filters
          </button>
        </section>
      ) : (
        <>
          <div className="board-columns">
            {stages.map((stage, index) => {
              const cards = grouped?.get(stage.id) ?? [];
              const stageLabel = displayBoardStageLabel(stage, stages);
              const total = stageCounts.get(stage.id) ?? cards.length;
              const listed =
                unfilteredGrouped?.get(stage.id)?.length ?? cards.length;
              const bounded = listed < total;
              const countLabel = isFiltered
                ? `${total} ${total === 1 ? "match" : "matches"} in ${stageLabel}`
                : bounded
                  ? `${total} projects in ${stageLabel}; showing ${listed} in this view`
                  : `${total} projects in ${stageLabel}`;
              const isDropTarget =
                dropStageId === stage.id && isValidDropTarget(stage.id);
              const position = String(index + 1).padStart(2, "0");
              return (
                <section
                  key={stage.id}
                  aria-labelledby={`board-column-${stage.id}`}
                  className={
                    isDropTarget
                      ? "board-column board-column--drop-target"
                      : "board-column"
                  }
                  data-stage={stage.builtInKey ?? undefined}
                  data-drop-target={isDropTarget ? "true" : undefined}
                  onDragOver={handleColumnDragOver(stage.id)}
                  onDragLeave={handleColumnDragLeave}
                  onDrop={handleColumnDrop(stage.id)}
                >
                  <header className="board-column__header">
                    <span aria-hidden="true" className="board-column__position">
                      {position}
                    </span>
                    <h3 id={`board-column-${stage.id}`} tabIndex={-1}>
                      <bdi>{stageLabel}</bdi>
                    </h3>
                    <span
                      className="board-column__count"
                      aria-label={countLabel}
                      title={countLabel}
                    >
                      {isFiltered
                        ? `${total} ${total === 1 ? "match" : "matches"}`
                        : bounded
                          ? `${listed}/${total}`
                          : total}
                    </span>
                  </header>
                  {draggingId !== null && (
                    <p
                      className="board-column__drop-slot"
                      role={isDropTarget ? "status" : undefined}
                      aria-hidden={isDropTarget ? undefined : "true"}
                    >
                      {isDropTarget ? "release to move here" : "\u00a0"}
                    </p>
                  )}
                  {cards.length === 0 ? (
                    <p className="board-column__empty">
                      {isFiltered
                        ? "No matches here"
                        : total > 0
                          ? "no cards listed here"
                          : "no projects here"}
                    </p>
                  ) : (
                    <ul className="board-cards">
                      {cards.map((project) => (
                        <BoardCard
                          key={project.locationId}
                          project={project}
                          stages={stages}
                          stageNameOf={stageNameOf}
                          timelineReader={adapter}
                          isTerminal={stage.isTerminal}
                          nextStage={
                            stages.find(
                              (candidate) =>
                                candidate.id === nextStageId(stages, stage.id),
                            ) ?? null
                          }
                          moving={movePending.has(project.projectFileId)}
                          saving={progressPending.has(project.projectFileId)}
                          updatingFields={updating.has(project.projectFileId)}
                          dragging={draggingId === project.projectFileId}
                          showLocation={
                            (duplicateNames.get(project.fileName) ?? 0) > 1
                          }
                          onAdvance={(initiator) =>
                            advance(project, stage.id, initiator)
                          }
                          onOpenProject={() => {
                            activeStageRef.current = stage.id;
                            persistBoardMemory({
                              kind: "open-project",
                              locationId: project.locationId,
                            });
                          }}
                          onDragStart={handleDragStart(project)}
                          onDragEnd={handleDragEnd}
                          onMove={(targetStageId, initiator) =>
                            void moveProject(project, targetStageId, initiator)
                          }
                          onSaveProgress={(nextPercent, initiator) =>
                            void saveProgress(project, nextPercent, initiator)
                          }
                          onFields={(patch) =>
                            void updateFields(project, patch)
                          }
                          onTags={(tags) => void updateTags(project, tags)}
                          archived={archived}
                          archivePending={archivePending}
                          onArchive={() => {
                            void onArchive(project).then((changed) => {
                              if (changed) {
                                filterRefreshSequence.current += 1;
                                setBoardState({ kind: "loading" });
                                setAttempt((count) => count + 1);
                              }
                            });
                          }}
                          adapter={adapter}
                        />
                      ))}
                    </ul>
                  )}
                </section>
              );
            })}
          </div>
        </>
      )}
    </div>
  );
}

function adjustStageCounts(
  counts: readonly BoardStageCount[],
  fromStageId: string,
  toStageId: string,
  amount = 1,
): readonly BoardStageCount[] {
  if (fromStageId === toStageId || amount === 0) return counts;
  return counts.map((count) => {
    if (count.stageId === fromStageId) {
      return {
        ...count,
        totalCount: Math.max(0, count.totalCount - amount),
      };
    }
    if (count.stageId === toStageId) {
      return { ...count, totalCount: count.totalCount + amount };
    }
    return count;
  });
}

function BoardFreshnessLine({
  data,
  refreshing,
  refreshError,
  onRefresh,
  groupReference,
}: {
  readonly data: BoardData;
  readonly refreshing: boolean;
  readonly refreshError: boolean;
  readonly onRefresh: (event: { readonly currentTarget: HTMLElement }) => void;
  readonly groupReference: RefObject<HTMLDivElement | null>;
}) {
  const { freshness } = data;
  const stale = isBoardStale(freshness);
  const showPrecise =
    stale &&
    freshness.lastSuccessfulScanAt !== null &&
    freshness.generatedAt !== freshness.lastSuccessfulScanAt &&
    formatBoardTime(freshness.generatedAt) ===
      formatBoardTime(freshness.lastSuccessfulScanAt);
  const generated = showPrecise
    ? formatBoardTimePrecise(freshness.generatedAt)
    : formatBoardTime(freshness.generatedAt);
  const lastScan =
    freshness.lastSuccessfulScanAt === null
      ? null
      : showPrecise
        ? formatBoardTimePrecise(freshness.lastSuccessfulScanAt)
        : formatBoardTime(freshness.lastSuccessfulScanAt);
  const coverage =
    freshness.totalRoots > 0 && freshness.scannedRoots < freshness.totalRoots
      ? `${freshness.scannedRoots} of ${freshness.totalRoots} folders scanned`
      : null;
  const attention = refreshing || refreshError || stale;
  const state = refreshing
    ? "refreshing"
    : refreshError || stale
      ? "stale"
      : "current";

  let lead: string;
  if (refreshing) {
    lead = "updating board…";
  } else if (refreshError) {
    lead = `refresh failed. showing board from ${generated}.`;
  } else if (stale) {
    lead = "newer scan";
  } else if (lastScan === null) {
    lead = "no completed scan yet";
  } else {
    lead = "board and scan times";
  }

  return (
    <div
      ref={groupReference}
      tabIndex={-1}
      className="board-freshness"
      data-board-freshness={state}
      aria-label="board freshness"
    >
      {attention && (
        <span aria-hidden="true" className="board-freshness__mark">
          <AppIcon icon={FreshnessTicksIcon} size="small" />
        </span>
      )}
      <div className="board-freshness__copy">
        <p
          className="board-freshness__lead"
          role={attention ? "status" : undefined}
        >
          {lead}
        </p>
        {!refreshing && (stale || refreshError || lastScan !== null) && (
          <dl className="board-freshness__times">
            <div className="board-freshness__time">
              <dt>board</dt>
              <dd>{generated}</dd>
            </div>
            {lastScan !== null && (
              <div className="board-freshness__time">
                <dt>scan</dt>
                <dd>{lastScan}</dd>
              </div>
            )}
          </dl>
        )}
        {!refreshing && lastScan === null && !refreshError && (
          <p className="board-freshness__times">board {generated}</p>
        )}
        {!refreshing && coverage !== null && (
          <p className="board-freshness__coverage">{coverage}</p>
        )}
      </div>
      {(stale || refreshError) && !refreshing && (
        <button
          className="board-clear"
          type="button"
          onClick={(event) => onRefresh(event)}
        >
          refresh board
        </button>
      )}
    </div>
  );
}

function duplicateLocationLine(project: BoardProject): string {
  const segments = project.relativePath.split(/[\\/]/).slice(0, -1);
  const folder = segments.join("/").trim();
  return folder === "" ? project.rootDisplayName : folder;
}

function BoardCard({
  project,
  stages,
  stageNameOf,
  timelineReader,
  isTerminal,
  nextStage,
  moving,
  saving,
  updatingFields,
  dragging,
  showLocation,
  adapter,
  onAdvance,
  onOpenProject,
  onDragStart,
  onDragEnd,
  onMove,
  onSaveProgress,
  onFields,
  onTags,
  archived,
  archivePending,
  onArchive,
}: {
  readonly archived: boolean;
  readonly archivePending: boolean;
  readonly onArchive: () => void;
  readonly project: BoardProject;
  readonly stages: readonly BoardStage[];
  readonly stageNameOf: (stageId: string) => string;
  readonly timelineReader: TimelineReader;
  readonly isTerminal: boolean;
  readonly nextStage: BoardStage | null;
  readonly moving: boolean;
  readonly saving: boolean;
  readonly updatingFields: boolean;
  readonly dragging: boolean;
  readonly showLocation: boolean;
  readonly adapter: BoardAdapter;
  readonly onAdvance: (initiator: HTMLElement | null) => void;
  readonly onOpenProject: () => void;
  readonly onDragStart: (event: DragEvent) => void;
  readonly onDragEnd: () => void;
  readonly onMove: (
    targetStageId: string,
    initiator: HTMLElement | null,
  ) => void;
  readonly onSaveProgress: (
    nextPercent: number,
    initiator: HTMLElement | null,
  ) => void;
  readonly onFields: (patch: BoardFieldPatch) => void;
  readonly onTags: (tags: string[]) => void;
}) {
  const [noteOpen, setNoteOpen] = useState(false);
  const cardInstanceId = useId();
  const notePanelId = `board-note-${cardInstanceId}`;
  const [journalOpen, setJournalOpen] = useState(false);
  const journalPanelId = `board-journal-${cardInstanceId}`;
  const pending = moving || saving || updatingFields;
  const progressLabel =
    project.progressPercent === null
      ? "progress not set"
      : `progress ${project.progressPercent} percent`;
  const ratingLabel =
    project.rating === null ? "no rating" : `rated ${project.rating} of 5`;
  const moveSelectId = `board-move-${project.locationId}`;
  const committedTags = project.tags.join(", ");
  const [tagBaseline, setTagBaseline] = useState(committedTags);
  const [tagDraft, setTagDraft] = useState(committedTags);
  if (tagBaseline !== committedTags) {
    // Derived-state reset when the committed tags change (for example after
    // a successful save). This is the documented alternative to syncing in
    // an effect and keeps unrelated keystrokes intact.
    setTagBaseline(committedTags);
    setTagDraft(committedTags);
  }
  const [tagError, setTagError] = useState<string | null>(null);

  const saveTags = () => {
    const tags = tagDraft
      .split(",")
      .map((tag) => tag.trim())
      .filter((tag) => tag.length > 0);
    const seen = new Set<string>();
    for (const tag of tags) {
      const normalized = normalizeBoardTag(tag);
      if (normalized === null || seen.has(normalized)) {
        setTagError("tags use 1 to 40 characters and must not repeat.");
        return;
      }
      seen.add(normalized);
    }
    if (tags.length > 24) {
      setTagError("keep at most 24 tags.");
      return;
    }
    setTagError(null);
    onTags(tags);
  };
  const readings = stripReadings(project.compactFacts, project.bpm);
  const tempo = readings[0];
  const flText =
    project.flTimeMs === null ? "—" : formatFlTime(project.flTimeMs);

  return (
    <li
      className={dragging ? "board-card board-card--dragging" : "board-card"}
      data-presence={project.presence}
      data-dragging={dragging ? "true" : undefined}
      draggable={!pending}
      onDragStart={onDragStart}
      onDragEnd={onDragEnd}
    >
      <article aria-labelledby={`board-card-${project.locationId}`}>
        <h4
          id={`board-card-${project.locationId}`}
          className="board-card__name"
          tabIndex={-1}
        >
          <Cover id={project.projectFileId} />
          <bdi>{project.fileName}</bdi>
        </h4>
        {showLocation && (
          <p className="board-card__location">
            <bdi>{duplicateLocationLine(project)}</bdi>
          </p>
        )}
        <details className="card-readings">
          <summary>
            Saved details{" "}
            {tempo?.value != null && tempo.seal !== "unverified" && (
              <span>
                {tempo.seal === "inferred" ? "≈" : ""}
                {tempo.value} bpm
              </span>
            )}
          </summary>
          <ProjectStrip
            qualifier={stripQualifier(project.compactFacts)}
            readings={readings}
            secondary={
              <span className="project-strip__reading">
                <span className="project-strip__label">time in FL Studio</span>{" "}
                <span className="project-strip__value">
                  <span className="library-visually-hidden">
                    time spent in FL Studio:{" "}
                  </span>
                  FL {flText}
                </span>
              </span>
            }
            title={formatBoardMeta(project)}
            variant="folded"
          />
        </details>
        <p className="board-card__presence">
          <span
            className={
              project.presence === "present"
                ? "board-presence board-presence--present"
                : "board-presence board-presence--missing"
            }
          >
            <span
              aria-hidden="true"
              className={
                project.presence === "present"
                  ? "presence-led"
                  : "presence-led presence-led--missing"
              }
            />
            {project.presence === "present" ? "present" : "missing"}
          </span>
          {project.isFavorite ? (
            <span className="board-card__favorite">
              <AppIcon icon={StarFilledIcon} size="small" />
              <span>favorite</span>
            </span>
          ) : null}
        </p>
        <p
          className="board-card__meta"
          hidden={
            project.rating === null &&
            project.priority === "none" &&
            project.disposition === "normal" &&
            !project.tags.length
          }
        >
          {ratingLabel} · {project.priority} · {project.disposition}
          {project.tags.length > 0 && (
            <>
              {" · "}
              <bdi>{project.tags.join(", ")}</bdi>
            </>
          )}
        </p>
        {project.progressPercent === null ? (
          <div
            className="board-progress board-progress--unset"
            role="img"
            aria-label={progressLabel}
          >
            <span aria-hidden="true" className="board-progress__rule" />
            <span className="board-progress__value">not set</span>
          </div>
        ) : (
          <div className="board-progress" role="img" aria-label={progressLabel}>
            <span aria-hidden="true" className="board-progress__cells">
              {progressSegments(project.progressPercent).map(
                (filled, index) => (
                  <span
                    key={index}
                    className={
                      filled
                        ? "board-progress__segment board-progress__segment--filled"
                        : "board-progress__segment"
                    }
                  />
                ),
              )}
            </span>
            <span className="board-progress__value">
              {project.progressPercent}%
            </span>
          </div>
        )}
        <div className="card-actions">
          {!isTerminal && nextStage !== null && (
            <button
              className="library-button library-button--secondary board-card__action board-card__advance"
              disabled={pending}
              type="button"
              onClick={(event) => onAdvance(event.currentTarget)}
              data-board-action={project.locationId}
              aria-describedby={`board-card-${project.locationId}`}
            >
              {moving ? (
                "moving…"
              ) : (
                <span>
                  <span className="advance-prefix">advance to</span>{" "}
                  <bdi>{displayBoardStageLabel(nextStage, stages)}</bdi>
                </span>
              )}
              <AppIcon icon={AdvanceShaftIcon} size="small" />
            </button>
          )}
          <Link
            className="library-button library-button--secondary board-card__action board-card__open-project"
            data-board-action={
              isTerminal || nextStage === null ? project.locationId : undefined
            }
            data-board-open-location={project.locationId}
            onClick={onOpenProject}
            to={`/project/${encodeURIComponent(project.projectFileId)}?location=${encodeURIComponent(project.locationId)}`}
            aria-describedby={`board-card-${project.locationId}`}
          >
            open project
          </Link>
          <details className="card-drawer">
            <summary title="Project tools">
              <span className="library-visually-hidden">Project tools</span>
              <svg
                width="18"
                height="18"
                viewBox="0 0 18 18"
                fill="currentColor"
                aria-hidden="true"
              >
                <circle cx="3" cy="9" r="1.5" />
                <circle cx="9" cy="9" r="1.5" />
                <circle cx="15" cy="9" r="1.5" />
              </svg>
            </summary>
            <div className="card-tools">
              <div className="board-card__fields">
                <div
                  className="board-field"
                  role="group"
                  aria-label={`rating for ${project.fileName}`}
                >
                  {[1, 2, 3, 4, 5].map((value) => (
                    <button
                      key={value}
                      type="button"
                      className={
                        project.rating !== null && value <= project.rating
                          ? "board-star board-star--active"
                          : "board-star"
                      }
                      aria-pressed={project.rating === value}
                      aria-label={`rate ${value} of 5`}
                      disabled={updatingFields}
                      onClick={() => onFields({ rating: value })}
                    >
                      <AppIcon
                        icon={
                          project.rating !== null && value <= project.rating
                            ? StarFilledIcon
                            : StarIcon
                        }
                        size="small"
                      />
                    </button>
                  ))}
                  {project.rating !== null && (
                    <button
                      type="button"
                      className="board-clear"
                      disabled={updatingFields}
                      onClick={() => onFields({ rating: null })}
                      aria-label={`clear rating for ${project.fileName}`}
                    >
                      clear
                    </button>
                  )}
                </div>

                <label className="board-field">
                  <span>priority</span>
                  <select
                    value={project.priority}
                    disabled={updatingFields}
                    onChange={(event) =>
                      onFields({
                        priority: event.target.value as BoardPriority,
                      })
                    }
                    aria-label={`priority for ${project.fileName}`}
                  >
                    {PRIORITY_OPTIONS.map((option) => (
                      <option key={option.value} value={option.value}>
                        {option.label}
                      </option>
                    ))}
                  </select>
                </label>

                <label className="board-field">
                  <span>disposition</span>
                  <select
                    value={project.disposition}
                    disabled={updatingFields}
                    onChange={(event) =>
                      onFields({
                        disposition: event.target.value as BoardDisposition,
                      })
                    }
                    aria-label={`disposition for ${project.fileName}`}
                  >
                    {DISPOSITION_OPTIONS.map((option) => (
                      <option key={option.value} value={option.value}>
                        {option.label}
                      </option>
                    ))}
                  </select>
                </label>

                <button
                  type="button"
                  className="library-button library-button--secondary board-card__favorite-toggle"
                  aria-pressed={project.isFavorite}
                  disabled={updatingFields}
                  onClick={() => onFields({ isFavorite: !project.isFavorite })}
                  aria-label={
                    project.isFavorite
                      ? `remove ${project.fileName} from favorites`
                      : `mark ${project.fileName} as favorite`
                  }
                >
                  <AppIcon
                    icon={project.isFavorite ? StarFilledIcon : StarIcon}
                    size="small"
                  />
                  {project.isFavorite ? "favorited" : "favorite"}
                </button>

                <div className="board-field">
                  <label htmlFor={`board-tags-${project.locationId}`}>
                    <span>tags (comma-separated)</span>
                  </label>
                  <input
                    id={`board-tags-${project.locationId}`}
                    type="text"
                    value={tagDraft}
                    maxLength={240}
                    disabled={updatingFields}
                    onChange={(event) => setTagDraft(event.target.value)}
                    placeholder="demo, live"
                  />
                  <button
                    type="button"
                    className="library-button library-button--secondary"
                    disabled={updatingFields}
                    onClick={saveTags}
                  >
                    save tags
                  </button>
                  <p className="library-inline-error" role="alert">
                    {tagError ?? ""}
                  </p>
                </div>
              </div>
              <div className="board-card__editor">
                <label className="board-card__field" htmlFor={moveSelectId}>
                  <span>
                    move{" "}
                    <span className="library-visually-hidden">
                      <bdi>{project.fileName}</bdi>{" "}
                    </span>
                    to stage
                  </span>
                  <select
                    id={moveSelectId}
                    value={project.stageId}
                    disabled={pending}
                    onChange={(event) => {
                      if (event.target.value !== project.stageId) {
                        onMove(event.target.value, event.target);
                      }
                    }}
                  >
                    {stages.map((stage) => (
                      <option key={stage.id} value={stage.id}>
                        {displayBoardStageLabel(stage, stages)}
                      </option>
                    ))}
                  </select>
                </label>
                <ProgressEditor
                  project={project}
                  saving={saving}
                  disabled={pending}
                  onSaveProgress={onSaveProgress}
                />
              </div>
              <ProjectTaskList adapter={adapter} project={project} />
              <TimelineSection
                reader={timelineReader}
                projectFileId={project.projectFileId}
                locationId={project.locationId}
                fileName={project.fileName}
                stageNameOf={stageNameOf}
              />
              <button
                aria-label={`${archived ? "Restore project" : "Archive project"} ${project.fileName}`}
                className="library-button library-button--secondary board-card__action"
                disabled={pending || archivePending}
                onClick={onArchive}
                type="button"
              >
                {archived ? "Restore project" : "Archive project"}
              </button>
              <button
                aria-controls={noteOpen ? notePanelId : undefined}
                aria-expanded={noteOpen}
                className="library-button library-button--secondary board-card__action board-card__note-toggle"
                type="button"
                onClick={() => setNoteOpen((open) => !open)}
              >
                project note
              </button>
              {noteOpen && (
                <ProjectNoteEditor
                  adapter={adapter}
                  panelId={notePanelId}
                  project={project}
                />
              )}
              <button
                aria-controls={journalOpen ? journalPanelId : undefined}
                aria-expanded={journalOpen}
                className="library-button library-button--secondary board-card__action board-card__journal-toggle"
                type="button"
                onClick={() => setJournalOpen((open) => !open)}
              >
                journal
              </button>
              {journalOpen && (
                <JournalPanel
                  adapter={adapter}
                  panelId={journalPanelId}
                  project={project}
                />
              )}
            </div>
          </details>
        </div>
      </article>
    </li>
  );
}

function ProgressEditor({
  project,
  saving,
  disabled,
  onSaveProgress,
}: {
  readonly project: BoardProject;
  readonly saving: boolean;
  readonly disabled: boolean;
  readonly onSaveProgress: (
    nextPercent: number,
    initiator: HTMLElement | null,
  ) => void;
}) {
  const progressInputId = `board-progress-${project.locationId}`;
  const progressErrorId = `board-progress-error-${project.locationId}`;
  const committed =
    project.progressPercent === null ? "" : String(project.progressPercent);
  const [baseline, setBaseline] = useState(committed);
  const [draft, setDraft] = useState(committed);
  if (baseline !== committed) {
    setBaseline(committed);
    setDraft(committed);
  }
  const [progressError, setProgressError] = useState<string | null>(null);

  const submitProgress = (
    event: FormEvent<HTMLFormElement>,
    submitter: HTMLElement | null,
  ) => {
    event.preventDefault();
    const trimmed = draft.trim();
    if (!/^(0|[1-9]\d?|100)$/.test(trimmed)) {
      setProgressError("enter a whole number from 0 to 100.");
      return;
    }
    const next = Number(trimmed);
    if (!Number.isInteger(next) || next < 0 || next > 100) {
      setProgressError("enter a whole number from 0 to 100.");
      return;
    }
    setProgressError(null);
    if (project.progressPercent === next) return;
    onSaveProgress(next, submitter);
  };

  return (
    <form
      className="board-card__field board-card__progress"
      noValidate
      onSubmit={(event) =>
        submitProgress(
          event,
          event.nativeEvent.submitter instanceof HTMLElement
            ? event.nativeEvent.submitter
            : null,
        )
      }
    >
      <label htmlFor={progressInputId}>
        <span>
          progress
          <span className="library-visually-hidden">
            {" "}
            for <bdi>{project.fileName}</bdi>
          </span>
          , 0 to 100
        </span>
      </label>
      <div className="board-card__progress-row">
        <input
          id={progressInputId}
          type="number"
          min={0}
          max={100}
          step={1}
          inputMode="numeric"
          placeholder="0–100"
          value={draft}
          disabled={disabled}
          aria-invalid={progressError !== null}
          aria-describedby={
            progressError !== null ? progressErrorId : undefined
          }
          onChange={(event) => setDraft(event.target.value)}
        />
        <button
          className="library-button library-button--secondary board-card__progress-save"
          disabled={disabled}
          type="submit"
        >
          {saving ? "saving…" : "save"}
        </button>
      </div>
      <p id={progressErrorId} className="board-card__error" role="alert">
        {progressError ?? ""}
      </p>
    </form>
  );
}

type NoteLoadState = "loading" | "error" | "ready";

type NoteSaveConflict =
  | { readonly kind: "ready"; readonly latest: ProjectNote }
  | { readonly kind: "error" };

function NoteLatestPreview({
  note,
  label,
}: {
  readonly note: ProjectNote;
  readonly label: string;
}) {
  const cleared = isClearedProjectNote(note);
  const date = formatProjectNoteDate(note.updatedAtMs);
  return (
    <div className="note-history__state" aria-label={label}>
      <p className="board-card__journal-meta">
        latest saved revision {note.revisionNumber}
        {date === null ? "" : ` · saved ${date}`}
        {cleared ? " · cleared" : ""}
      </p>
      {cleared ? (
        <p className="board-hint">the latest saved version is cleared.</p>
      ) : (
        <>
          <p className="note-history__title">
            <bdi>{note.title.trim() === "" ? "untitled note" : note.title}</bdi>
          </p>
          {note.body.trim() !== "" && (
            <div className="note-history__body">
              <ProjectNoteBodyPreview
                body={note.body}
                documentVersion={note.documentVersion}
              />
            </div>
          )}
        </>
      )}
    </div>
  );
}

function ProjectNoteEditor({
  adapter,
  panelId,
  project,
}: {
  readonly adapter: BoardAdapter;
  readonly panelId: string;
  readonly project: BoardProject;
}) {
  const [loadState, setLoadState] = useState<NoteLoadState>("loading");
  const [attempt, setAttempt] = useState(0);
  const [savedNote, setSavedNote] = useState<ProjectNote | null>(null);
  const [title, setTitle] = useState("");
  const [body, setBody] = useState("");
  const [saving, setSaving] = useState(false);
  const [saveError, setSaveError] = useState(false);
  const [saveConflict, setSaveConflict] = useState<NoteSaveConflict | null>(
    null,
  );
  const [conflictLoading, setConflictLoading] = useState(false);
  const [savedMessage, setSavedMessage] = useState<string | null>(null);
  const [historyOpen, setHistoryOpen] = useState(false);
  const [restoredDraftNotice, setRestoredDraftNotice] = useState(false);
  const latestDraft = useRef({ savedNote, title, body });
  useLayoutEffect(() => {
    latestDraft.current = { savedNote, title, body };
  });
  const bodyRef = useRef<HTMLTextAreaElement | null>(null);
  const pendingSelection = useRef<{
    readonly start: number;
    readonly end: number;
  } | null>(null);
  const [formatStatus, setFormatStatus] = useState({
    message: "",
    sequence: 0,
  });
  const [previewOpen, setPreviewOpen] = useState(false);
  useLayoutEffect(() => {
    const pending = pendingSelection.current;
    if (pending !== null && bodyRef.current !== null) {
      bodyRef.current.focus();
      bodyRef.current.setSelectionRange(pending.start, pending.end);
      pendingSelection.current = null;
    }
  });

  const applyBodyEdit = (edit: NoteTextEdit, message: string) => {
    setBody(edit.text);
    pendingSelection.current = {
      start: edit.selectionStart,
      end: edit.selectionEnd,
    };
    // A fresh object re-renders even when the action text repeats, so the
    // pending focus/selection is always applied back to the textarea.
    setFormatStatus((current) => ({
      message,
      sequence: current.sequence + 1,
    }));
  };

  const currentSelection = (): {
    readonly start: number;
    readonly end: number;
  } => {
    const textarea = bodyRef.current;
    return {
      start: textarea?.selectionStart ?? body.length,
      end: textarea?.selectionEnd ?? body.length,
    };
  };

  const applyWrap = (marker: "**" | "*", placeholder: string) => {
    const { start, end } = currentSelection();
    applyBodyEdit(
      wrapNoteSelection(body, start, end, marker, placeholder),
      marker === "**" ? "bold applied." : "italic applied.",
    );
  };

  const applyPrefix = (
    kind: "heading" | "bullet" | "numbered",
    message: string,
  ) => {
    const { start, end } = currentSelection();
    applyBodyEdit(prefixNoteLines(body, start, end, kind), message);
  };

  const onBodyKeyDown = (event: {
    readonly key: string;
    readonly ctrlKey: boolean;
    readonly metaKey: boolean;
    preventDefault(): void;
  }) => {
    if (!event.ctrlKey && !event.metaKey) return;
    const key = event.key.toLowerCase();
    if (key === "b") {
      event.preventDefault();
      applyWrap("**", "bold text");
    } else if (key === "i") {
      event.preventDefault();
      applyWrap("*", "italic text");
    }
  };

  const applyLoadedNote = (note: ProjectNote) => {
    setSavedNote(note);
    setTitle(note.title);
    setBody(note.body);
    setRestoredDraftNotice(false);
  };

  useEffect(() => {
    let active = true;
    void adapter.getProjectNote(project.projectFileId).then(
      (note) => {
        if (!active) return;
        applyLoadedNote(note);
        setLoadState("ready");
      },
      () => {
        if (active) setLoadState("error");
      },
    );
    return () => {
      active = false;
    };
  }, [adapter, attempt, project.projectFileId]);

  const loadLatestForConflict = async () => {
    setConflictLoading(true);
    try {
      const latest = await adapter.getProjectNote(project.projectFileId);
      setSaveConflict({ kind: "ready", latest });
    } catch {
      setSaveConflict({ kind: "error" });
    } finally {
      setConflictLoading(false);
    }
  };

  const save = async (event: { preventDefault(): void }) => {
    event.preventDefault();
    if (saving) return;
    setSaving(true);
    setSaveError(false);
    setSavedMessage(null);
    setSaveConflict(null);
    try {
      const saved = await adapter.setProjectNote(
        project.projectFileId,
        title,
        body,
        savedNote?.revisionNumber ?? 0,
      );
      applyLoadedNote(saved);
      setSavedMessage(
        isClearedProjectNote(saved) ? "note cleared." : "note saved.",
      );
    } catch (error) {
      if (getAdapterErrorCode(error) === "conflict") {
        await loadLatestForConflict();
      } else {
        setSaveError(true);
      }
    } finally {
      setSaving(false);
    }
  };

  const savedDate =
    savedNote === null ? null : formatProjectNoteDate(savedNote.updatedAtMs);
  const titleId = `board-note-title-${project.locationId}`;
  const bodyId = `board-note-body-${project.locationId}`;
  const formatHelpId = `board-note-format-help-${project.locationId}`;
  const previewId = `${panelId}-preview`;
  const historyId = `${panelId}-history`;
  const cleared = savedNote !== null && isClearedProjectNote(savedNote);

  return (
    <section
      aria-label={`project note for ${project.fileName}`}
      className="board-card__note"
      id={panelId}
    >
      <p aria-atomic="true" aria-live="polite" role="status">
        {restoredDraftNotice && savedNote !== null
          ? `your unsaved draft is still here. the restored note is saved as revision ${savedNote.revisionNumber}.`
          : (savedMessage ?? (loadState === "loading" ? "loading note…" : ""))}
      </p>
      <p aria-atomic="true" className="library-inline-error" role="alert">
        {saveConflict !== null
          ? "this note changed since you loaded it. nothing was saved and your draft is still here."
          : loadState === "error"
            ? "the note could not be loaded."
            : saveError
              ? "the note could not be saved. try again."
              : ""}
      </p>
      {loadState === "error" && (
        <>
          <button
            className="library-button library-button--secondary"
            type="button"
            onClick={() => {
              setLoadState("loading");
              setAttempt((count) => count + 1);
            }}
          >
            try again
          </button>
        </>
      )}
      {loadState === "ready" && savedNote !== null && (
        <>
          <form onSubmit={(event) => void save(event)}>
            <label className="index-field" htmlFor={titleId}>
              <span>note heading</span>
              <input
                id={titleId}
                maxLength={PROJECT_NOTE_TITLE_MAX_LENGTH}
                placeholder="give this project a heading"
                type="text"
                value={title}
                onChange={(event) => setTitle(event.target.value)}
              />
            </label>
            <label className="index-field" htmlFor={bodyId}>
              <span>note body</span>
              <textarea
                aria-describedby={formatHelpId}
                id={bodyId}
                maxLength={PROJECT_NOTE_BODY_MAX_LENGTH}
                placeholder="bassline ideas, references, next steps"
                ref={bodyRef}
                rows={5}
                value={body}
                onChange={(event) => setBody(event.target.value)}
                onKeyDown={onBodyKeyDown}
              />
            </label>
            <div
              aria-label="note formatting"
              className="board-note-toolbar"
              role="toolbar"
            >
              <button
                className="board-clear"
                type="button"
                onClick={() => applyPrefix("heading", "heading applied.")}
              >
                heading
              </button>
              <button
                aria-keyshortcuts="Control+B Meta+B"
                className="board-clear"
                type="button"
                onClick={() => applyWrap("**", "bold text")}
              >
                bold
              </button>
              <button
                aria-keyshortcuts="Control+I Meta+I"
                className="board-clear"
                type="button"
                onClick={() => applyWrap("*", "italic text")}
              >
                italic
              </button>
              <button
                className="board-clear"
                type="button"
                onClick={() => applyPrefix("bullet", "bullet list applied.")}
              >
                bullet list
              </button>
              <button
                className="board-clear"
                type="button"
                onClick={() =>
                  applyPrefix("numbered", "numbered list applied.")
                }
              >
                numbered list
              </button>
            </div>
            <p className="board-hint" id={formatHelpId}>
              formatting: ## heading, **bold**, *italic*, - bullet list, 1.
              numbered list. other symbols show as typed.
            </p>
            <p aria-atomic="true" className="board-hint" role="status">
              {formatStatus.message}
            </p>
            <button
              aria-controls={previewOpen ? previewId : undefined}
              aria-pressed={previewOpen}
              className="library-button library-button--secondary"
              type="button"
              onClick={() => setPreviewOpen((open) => !open)}
            >
              preview
            </button>
            {previewOpen && (
              <div aria-label="formatted preview" id={previewId} role="group">
                {body.trim() === "" ? (
                  <p className="board-hint">nothing to preview.</p>
                ) : (
                  <ProjectNoteBodyPreview
                    body={body}
                    documentVersion={PROJECT_NOTE_DOCUMENT_VERSION}
                  />
                )}
              </div>
            )}
            {cleared && (
              <p className="board-hint">
                this note is cleared. earlier versions stay in history.
              </p>
            )}
            {savedDate !== null && (
              <p className="board-card__note-saved">last saved {savedDate}</p>
            )}
            <button
              className="library-button library-button--primary board-card__note-save"
              aria-disabled={saving || undefined}
              type="submit"
            >
              {saving ? "saving…" : "save note"}
            </button>
          </form>
          {saveConflict !== null && (
            <div className="note-history__conflict">
              {saveConflict.kind === "ready" ? (
                <>
                  <NoteLatestPreview
                    label="latest saved version"
                    note={saveConflict.latest}
                  />
                  <div className="note-history__actions">
                    <button
                      className="library-button library-button--secondary"
                      disabled={saving}
                      type="button"
                      onClick={() => {
                        applyLoadedNote(saveConflict.latest);
                        setSaveConflict(null);
                        setSavedMessage("latest saved version loaded.");
                      }}
                    >
                      reload latest saved version
                    </button>
                    <button
                      className="library-button library-button--primary"
                      disabled={saving}
                      type="button"
                      onClick={() => {
                        setSavedNote(saveConflict.latest);
                        setSaveConflict(null);
                        setRestoredDraftNotice(false);
                        setSavedMessage(
                          "your draft is ready to save again on the latest version.",
                        );
                      }}
                    >
                      reapply my draft to latest
                    </button>
                  </div>
                </>
              ) : (
                <>
                  <p className="library-inline-error">
                    the latest saved version could not be loaded. your draft is
                    still here.
                  </p>
                  <button
                    className="library-button library-button--secondary"
                    disabled={conflictLoading}
                    type="button"
                    onClick={() => void loadLatestForConflict()}
                  >
                    {conflictLoading
                      ? "loading latest saved version…"
                      : "load latest saved version"}
                  </button>
                </>
              )}
            </div>
          )}
          {restoredDraftNotice && (
            <div className="note-history__notice">
              <div className="note-history__actions">
                <button
                  className="library-button library-button--primary"
                  type="button"
                  onClick={() => setRestoredDraftNotice(false)}
                >
                  keep my draft
                </button>
                <button
                  className="library-button library-button--secondary"
                  type="button"
                  onClick={() => {
                    applyLoadedNote(savedNote);
                    setSavedMessage("restored revision loaded.");
                  }}
                >
                  discard draft and load restored revision
                </button>
              </div>
            </div>
          )}
          <button
            aria-controls={historyOpen ? historyId : undefined}
            aria-expanded={historyOpen}
            className="library-button library-button--secondary board-card__note-history-toggle"
            type="button"
            onClick={() => setHistoryOpen((open) => !open)}
          >
            note history
          </button>
          {historyOpen && (
            <ProjectNoteHistoryPanel
              adapter={adapter}
              currentNote={savedNote}
              historyId={historyId}
              projectFileId={project.projectFileId}
              onLatestLoaded={(note) => {
                applyLoadedNote(note);
                setSaveConflict(null);
                setSavedMessage("latest saved version loaded.");
              }}
              onRestored={(note) => {
                const draft = latestDraft.current;
                setSaveConflict(null);
                setSaveError(false);
                setSavedMessage(null);
                if (draft.savedNote === null) {
                  applyLoadedNote(note);
                  return;
                }
                if (note.revisionNumber === draft.savedNote.revisionNumber) {
                  return;
                }
                if (
                  draft.title !== draft.savedNote.title ||
                  draft.body !== draft.savedNote.body
                ) {
                  setSavedNote(note);
                  setRestoredDraftNotice(true);
                  return;
                }
                applyLoadedNote(note);
              }}
            />
          )}
        </>
      )}
    </section>
  );
}

/** UTC calendar day (`YYYY-MM-DD`) for a journal timestamp. */
function formatJournalDate(occurredAtMs: number): string {
  const date = new Date(occurredAtMs);
  return Number.isNaN(date.getTime())
    ? "unknown date"
    : date.toISOString().slice(0, 10);
}

function todayJournalDate(): string {
  return new Date().toISOString().slice(0, 10);
}

/** Parses a `YYYY-MM-DD` date input as UTC midnight, or null when invalid. */
function parseJournalDateInput(value: string): number | null {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(value)) return null;
  const parsed = Date.parse(`${value}T00:00:00Z`);
  return Number.isSafeInteger(parsed) && parsed >= 0 ? parsed : null;
}

type JournalLoadState = "loading" | "error" | "ready";

const JOURNAL_DELETE_PROMPT =
  "move this entry to history? you can restore it later.";
const JOURNAL_PURGE_PROMPT =
  "remove this entry and all its revisions from this database? this cannot be undone here. restoring an earlier backup may bring them back.";

function journalRevisionRemovePrompt(revisionNumber: number): string {
  return `remove revision ${revisionNumber} from this database? this cannot be undone here. restoring an earlier backup may bring them back.`;
}

function sortActiveJournal(
  entries: readonly JournalEntry[],
): readonly JournalEntry[] {
  return [...entries].sort(
    (a, b) => a.occurredAtMs - b.occurredAtMs || (a.id < b.id ? -1 : 1),
  );
}

function sortDeletedJournal(
  entries: readonly JournalEntry[],
): readonly JournalEntry[] {
  return [...entries].sort(
    (a, b) =>
      (b.deletedAtMs ?? 0) - (a.deletedAtMs ?? 0) || (a.id < b.id ? 1 : -1),
  );
}

const EMPTY_JOURNAL_LIST: JournalList = {
  entries: [],
  totalEntries: 0,
  truncated: false,
  deletedEntries: [],
  deletedTotalEntries: 0,
  deletedTruncated: false,
};

function journalListAfterDelete(
  state: JournalList,
  deleted: JournalEntry,
): JournalList {
  if (state.deletedEntries.some((entry) => entry.id === deleted.id))
    return state;
  const entries = sortActiveJournal(
    state.entries.filter((entry) => entry.id !== deleted.id),
  ).slice(0, JOURNAL_LIST_LIMIT);
  const totalEntries = Math.max(0, state.totalEntries - 1);
  const deletedEntries = sortDeletedJournal([
    ...state.deletedEntries.filter((entry) => entry.id !== deleted.id),
    deleted,
  ]).slice(0, JOURNAL_LIST_LIMIT);
  const deletedTotalEntries = state.deletedTotalEntries + 1;
  return {
    entries,
    totalEntries,
    truncated: totalEntries > entries.length,
    deletedEntries,
    deletedTotalEntries,
    deletedTruncated: deletedTotalEntries > deletedEntries.length,
  };
}

function journalListAfterRestore(
  state: JournalList,
  restored: JournalEntry,
): JournalList {
  if (!state.deletedEntries.some((entry) => entry.id === restored.id)) {
    return state;
  }
  const entries = sortActiveJournal([
    ...state.entries.filter((entry) => entry.id !== restored.id),
    restored,
  ]).slice(0, JOURNAL_LIST_LIMIT);
  const totalEntries = state.totalEntries + 1;
  const deletedEntries = sortDeletedJournal(
    state.deletedEntries.filter((entry) => entry.id !== restored.id),
  ).slice(0, JOURNAL_LIST_LIMIT);
  const deletedTotalEntries = Math.max(0, state.deletedTotalEntries - 1);
  return {
    entries,
    totalEntries,
    truncated: totalEntries > entries.length,
    deletedEntries,
    deletedTotalEntries,
    deletedTruncated: deletedTotalEntries > deletedEntries.length,
  };
}

function journalListAfterPurge(
  state: JournalList,
  entryId: string,
): JournalList {
  if (!state.deletedEntries.some((entry) => entry.id === entryId)) {
    return state;
  }
  const deletedEntries = sortDeletedJournal(
    state.deletedEntries.filter((entry) => entry.id !== entryId),
  ).slice(0, JOURNAL_LIST_LIMIT);
  const deletedTotalEntries = Math.max(0, state.deletedTotalEntries - 1);
  return {
    ...state,
    deletedEntries,
    deletedTotalEntries,
    deletedTruncated: deletedTotalEntries > deletedEntries.length,
  };
}

function journalEntryDomId(entryId: string, deleted: boolean): string {
  return deleted
    ? `board-journal-deleted-entry-${entryId}`
    : `board-journal-entry-${entryId}`;
}

const journalDeleteTriggerId = (entryId: string) =>
  `board-journal-delete-${entryId}`;
const journalDeleteConfirmId = (entryId: string) =>
  `board-journal-delete-confirm-${entryId}`;
const journalRestoreTriggerId = (entryId: string) =>
  `board-journal-restore-${entryId}`;
const journalPurgeTriggerId = (entryId: string) =>
  `board-journal-remove-${entryId}`;
const journalPurgeConfirmId = (entryId: string) =>
  `board-journal-remove-confirm-${entryId}`;
const journalRevisionTriggerId = (revisionId: string) =>
  `board-journal-revision-remove-${revisionId}`;
const journalRevisionConfirmId = (revisionId: string) =>
  `board-journal-revision-confirm-${revisionId}`;

type JournalAnnounce = (message: string, isError?: boolean) => void;

function InlineJournalConfirm({
  promptId,
  prompt,
  confirmId,
  confirmLabel,
  busy,
  onConfirm,
  onCancel,
}: {
  readonly promptId: string;
  readonly prompt: string;
  readonly confirmId: string;
  readonly confirmLabel: string;
  readonly busy: boolean;
  readonly onConfirm: () => void;
  readonly onCancel: () => void;
}) {
  const cancelRef = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    cancelRef.current?.focus();
  }, []);
  return (
    <div
      aria-labelledby={promptId}
      className="board-card__journal-confirm"
      role="group"
    >
      <p className="board-card__journal-meta" id={promptId}>
        {prompt}
      </p>
      <div className="board-card__journal-actions">
        <button
          className="library-button library-button--secondary"
          disabled={busy}
          id={confirmId}
          type="button"
          onClick={onConfirm}
        >
          {confirmLabel}
        </button>
        <button
          className="library-button library-button--secondary"
          disabled={busy}
          ref={cancelRef}
          type="button"
          onClick={onCancel}
        >
          cancel
        </button>
      </div>
    </div>
  );
}

function JournalPanel({
  adapter,
  panelId,
  project,
}: {
  readonly adapter: BoardAdapter;
  readonly panelId: string;
  readonly project: BoardProject;
}) {
  const [loadState, setLoadState] = useState<JournalLoadState>("loading");
  const [attempt, setAttempt] = useState(0);
  const [journalList, setJournalList] =
    useState<JournalList>(EMPTY_JOURNAL_LIST);
  const journalListRef = useRef(journalList);
  const journalRequestId = useRef(0);
  const {
    entries,
    totalEntries,
    truncated,
    deletedEntries,
    deletedTotalEntries,
    deletedTruncated,
  } = journalList;
  const [statusMessage, setStatusMessage] = useState<string | null>(null);
  const [statusIsError, setStatusIsError] = useState(false);
  const pendingFocusIds = useRef<readonly string[] | null>(null);
  const [focusTick, setFocusTick] = useState(0);
  const activeHeadingId = `board-journal-entries-heading-${project.locationId}`;
  const deletedHeadingId = `board-journal-history-heading-${project.locationId}`;

  // Committed journal actions unmount the item that started them, so focus
  // restoration lives in this panel (which stays mounted) and runs after the
  // updated active/history lists commit.
  useLayoutEffect(() => {
    void focusTick;
    const targetIds = pendingFocusIds.current;
    if (targetIds === null) return;
    const target = targetIds
      .map((id) => document.getElementById(id))
      .find((element) => element !== null && element.isConnected);
    if (target === undefined || target === null) return;
    pendingFocusIds.current = null;
    target.focus();
  });

  const requestFocus = (targetId: string, fallbackId?: string) => {
    pendingFocusIds.current =
      fallbackId === undefined ? [targetId] : [targetId, fallbackId];
    setFocusTick((tick) => tick + 1);
  };

  useEffect(() => {
    journalRequestId.current += 1;
    const requestId = journalRequestId.current;
    void adapter.getJournal(project.projectFileId).then(
      (list) => {
        if (requestId !== journalRequestId.current) return;
        journalListRef.current = list;
        setJournalList(list);
        setLoadState("ready");
      },
      () => {
        if (requestId === journalRequestId.current) setLoadState("error");
      },
    );
    return () => {
      journalRequestId.current += 1;
    };
  }, [adapter, attempt, project.projectFileId]);

  const reload = () => {
    setLoadState("loading");
    setAttempt((count) => count + 1);
  };

  const announce: JournalAnnounce = (message, isError = false) => {
    setStatusMessage(message);
    setStatusIsError(isError);
  };

  const commitJournalList = (next: JournalList) => {
    journalListRef.current = next;
    setJournalList(next);
  };

  const refreshJournal = () => {
    journalRequestId.current += 1;
    const requestId = journalRequestId.current;
    void adapter.getJournal(project.projectFileId).then(
      (list) => {
        if (requestId !== journalRequestId.current) return;
        journalListRef.current = list;
        setJournalList(list);
        setLoadState("ready");
      },
      () => {
        // Keep the latest applied list when a silent refresh cannot complete.
      },
    );
  };

  const onDeleted = (deleted: JournalEntry) => {
    const current = journalListRef.current;
    const next = journalListAfterDelete(current, deleted);
    if (next === current) return;
    const index = current.entries.findIndex((entry) => entry.id === deleted.id);
    const remaining = sortActiveJournal(
      current.entries.filter((entry) => entry.id !== deleted.id),
    );
    const nextFocusEntryId =
      index === -1
        ? null
        : (remaining[Math.min(index, remaining.length - 1)]?.id ?? null);
    commitJournalList(next);
    requestFocus(
      nextFocusEntryId !== null
        ? journalEntryDomId(nextFocusEntryId, false)
        : activeHeadingId,
    );
    refreshJournal();
  };

  const onRestored = (restored: JournalEntry) => {
    const current = journalListRef.current;
    const next = journalListAfterRestore(current, restored);
    if (next === current) return;
    commitJournalList(next);
    requestFocus(journalEntryDomId(restored.id, false), activeHeadingId);
    refreshJournal();
  };

  const onPurged = (entryId: string) => {
    const current = journalListRef.current;
    const next = journalListAfterPurge(current, entryId);
    if (next === current) return;
    const index = current.deletedEntries.findIndex(
      (entry) => entry.id === entryId,
    );
    const remaining = sortDeletedJournal(
      current.deletedEntries.filter((entry) => entry.id !== entryId),
    );
    const nextFocusEntryId =
      index === -1
        ? null
        : (remaining[Math.min(index, remaining.length - 1)]?.id ?? null);
    commitJournalList(next);
    requestFocus(
      nextFocusEntryId !== null
        ? journalEntryDomId(nextFocusEntryId, true)
        : activeHeadingId,
      activeHeadingId,
    );
    refreshJournal();
  };

  return (
    <section
      aria-label={`journal for ${project.fileName}`}
      className="board-card__journal"
      id={panelId}
    >
      <p
        aria-atomic="true"
        aria-live="polite"
        className="board-card__journal-status"
        role="status"
      >
        {loadState === "loading"
          ? "loading journal…"
          : !statusIsError
            ? (statusMessage ?? "")
            : ""}
      </p>
      <p
        aria-atomic="true"
        className="board-card__journal-status library-inline-error"
        role="alert"
      >
        {loadState === "error"
          ? "the journal could not be loaded."
          : statusIsError
            ? (statusMessage ?? "")
            : ""}
      </p>
      {loadState === "error" && (
        <>
          <button
            className="library-button library-button--secondary"
            type="button"
            onClick={reload}
          >
            try again
          </button>
        </>
      )}
      {loadState === "ready" && (
        <>
          <h5
            className="board-card__journal-heading"
            id={activeHeadingId}
            tabIndex={-1}
          >
            journal entries
          </h5>
          {entries.length === 0 ? (
            <p className="board-hint">no journal entries yet.</p>
          ) : (
            <ul
              aria-labelledby={activeHeadingId}
              className="board-card__journal-entries"
            >
              {entries.map((entry) => (
                <JournalEntryItem
                  key={entry.id}
                  adapter={adapter}
                  entry={entry}
                  onAnnounce={announce}
                  onChanged={reload}
                  onDeleted={onDeleted}
                  onRequestFocus={requestFocus}
                />
              ))}
            </ul>
          )}
          {truncated && (
            <p className="board-hint">
              showing {entries.length} of {totalEntries} entries.
            </p>
          )}
          {deletedEntries.length > 0 && (
            <section
              aria-labelledby={deletedHeadingId}
              className="board-card__journal-history-section"
            >
              <h5
                className="board-card__journal-heading"
                id={deletedHeadingId}
                tabIndex={-1}
              >
                journal history
              </h5>
              <p className="board-hint">
                deleted entries stay here until you restore or remove them.
              </p>
              <ul
                aria-labelledby={deletedHeadingId}
                className="board-card__journal-entries"
              >
                {deletedEntries.map((entry) => (
                  <DeletedJournalEntryItem
                    key={entry.id}
                    adapter={adapter}
                    entry={entry}
                    onAnnounce={announce}
                    onPurged={onPurged}
                    onRequestFocus={requestFocus}
                    onRestored={onRestored}
                  />
                ))}
              </ul>
              {deletedTruncated && (
                <p className="board-hint">
                  showing {deletedEntries.length} of {deletedTotalEntries}{" "}
                  deleted entries.
                </p>
              )}
            </section>
          )}
          <JournalAddForm
            adapter={adapter}
            projectFileId={project.projectFileId}
            onStarting={() => announce("")}
            onAdded={() => {
              announce("entry added.");
              reload();
            }}
          />
        </>
      )}
    </section>
  );
}

function JournalAddForm({
  adapter,
  projectFileId,
  onAdded,
  onStarting,
}: {
  readonly adapter: BoardAdapter;
  readonly projectFileId: string;
  readonly onAdded: () => void;
  readonly onStarting: () => void;
}) {
  const [date, setDate] = useState(todayJournalDate);
  const [body, setBody] = useState("");
  const [adding, setAdding] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const dateId = `board-journal-add-date-${projectFileId}`;
  const bodyId = `board-journal-add-body-${projectFileId}`;

  const add = async (event: { preventDefault(): void }) => {
    event.preventDefault();
    const occurredAtMs = parseJournalDateInput(date);
    if (occurredAtMs === null) {
      setError("enter a valid journal date.");
      return;
    }
    if (body.trim() === "") {
      setError("write the entry before adding it.");
      return;
    }
    onStarting();
    setAdding(true);
    setError(null);
    try {
      await adapter.createJournalEntry(projectFileId, occurredAtMs, body);
      setBody("");
      setDate(todayJournalDate());
      onAdded();
    } catch {
      setError("the entry could not be added. try again.");
    } finally {
      setAdding(false);
    }
  };

  return (
    <form
      aria-label="add a journal entry"
      className="board-card__journal-add"
      onSubmit={(event) => void add(event)}
    >
      <label className="index-field" htmlFor={dateId}>
        <span>entry date</span>
        <DateInput
          id={dateId}
          value={date}
          onChange={(event) => setDate(event.target.value)}
        />
      </label>
      <label className="index-field" htmlFor={bodyId}>
        <span>entry</span>
        <textarea
          id={bodyId}
          maxLength={JOURNAL_BODY_MAX_LENGTH}
          placeholder="what happened in this session?"
          rows={4}
          value={body}
          onChange={(event) => setBody(event.target.value)}
        />
      </label>
      <p aria-atomic="true" className="library-inline-error" role="alert">
        {error ?? ""}
      </p>
      <button
        className="library-button library-button--primary"
        disabled={adding}
        type="submit"
      >
        {adding ? "adding…" : "add entry"}
      </button>
    </form>
  );
}

function JournalEntryItem({
  adapter,
  entry,
  onChanged,
  onDeleted,
  onAnnounce,
  onRequestFocus,
}: {
  readonly adapter: BoardAdapter;
  readonly entry: JournalEntry;
  readonly onChanged: () => void;
  readonly onDeleted: (deleted: JournalEntry) => void;
  readonly onAnnounce: JournalAnnounce;
  readonly onRequestFocus: (targetId: string, fallbackId?: string) => void;
}) {
  const [editing, setEditing] = useState(false);
  const [editDate, setEditDate] = useState(() =>
    formatJournalDate(entry.occurredAtMs),
  );
  const [editBody, setEditBody] = useState(entry.body);
  const [saving, setSaving] = useState(false);
  const [historyOpen, setHistoryOpen] = useState(false);
  const [confirmingDelete, setConfirmingDelete] = useState(false);
  const [deleting, setDeleting] = useState(false);
  const historyId = `board-journal-history-${useId()}`;
  const editDateId = `board-journal-edit-date-${entry.id}`;
  const editBodyId = `board-journal-edit-body-${entry.id}`;
  const deletePromptId = `board-journal-delete-prompt-${entry.id}`;
  const { prepareFocus } = useFocusAfterCommit();

  const save = async (event: { preventDefault(): void }) => {
    event.preventDefault();
    onAnnounce("");
    const occurredAtMs = parseJournalDateInput(editDate);
    if (occurredAtMs === null) {
      onAnnounce("enter a valid journal date.", true);
      return;
    }
    if (editBody.trim() === "") {
      onAnnounce("write the entry before saving it.", true);
      return;
    }
    setSaving(true);
    try {
      await adapter.updateJournalEntry(entry.id, occurredAtMs, editBody);
      setEditing(false);
      onAnnounce("entry saved.");
      onChanged();
    } catch {
      onAnnounce("the entry could not be saved. try again.", true);
    } finally {
      setSaving(false);
    }
  };

  const startEditing = () => {
    onAnnounce("");
    setEditDate(formatJournalDate(entry.occurredAtMs));
    setEditBody(entry.body);
    setEditing(true);
  };

  const cancelDelete = () => {
    const restoreFocus = prepareFocus();
    setConfirmingDelete(false);
    restoreFocus(() =>
      document.getElementById(journalDeleteTriggerId(entry.id)),
    );
  };

  const deleteEntry = async () => {
    onAnnounce("");
    setDeleting(true);
    try {
      const deleted = await adapter.deleteJournalEntry(entry.id);
      onDeleted(deleted);
      onAnnounce("entry moved to history.");
    } catch {
      onAnnounce("the entry could not be deleted. try again.", true);
      onRequestFocus(journalDeleteConfirmId(entry.id));
    } finally {
      setDeleting(false);
    }
  };

  return (
    <li
      className="board-card__journal-entry"
      id={journalEntryDomId(entry.id, false)}
      tabIndex={-1}
    >
      <p className="board-card__journal-meta">
        {formatJournalDate(entry.occurredAtMs)}
        {entry.updatedAtMs !== entry.createdAtMs && " · edited"}
      </p>
      {!editing && (
        <p className="board-card__journal-body">
          <bdi>{entry.body}</bdi>
        </p>
      )}
      {editing ? (
        <form
          aria-label="edit journal entry"
          onSubmit={(event) => void save(event)}
        >
          <label className="index-field" htmlFor={editDateId}>
            <span>entry date</span>
            <DateInput
              id={editDateId}
              value={editDate}
              onChange={(event) => setEditDate(event.target.value)}
            />
          </label>
          <label className="index-field" htmlFor={editBodyId}>
            <span>entry</span>
            <textarea
              id={editBodyId}
              maxLength={JOURNAL_BODY_MAX_LENGTH}
              rows={4}
              value={editBody}
              onChange={(event) => setEditBody(event.target.value)}
            />
          </label>
          <div className="board-card__journal-actions">
            <button
              className="library-button library-button--primary"
              disabled={saving}
              type="submit"
            >
              {saving ? "saving…" : "save entry"}
            </button>
            <button
              className="library-button library-button--secondary"
              disabled={saving}
              type="button"
              onClick={() => {
                onAnnounce("");
                setEditing(false);
              }}
            >
              cancel
            </button>
          </div>
        </form>
      ) : confirmingDelete ? (
        <InlineJournalConfirm
          busy={deleting}
          confirmId={journalDeleteConfirmId(entry.id)}
          confirmLabel="confirm delete"
          prompt={JOURNAL_DELETE_PROMPT}
          promptId={deletePromptId}
          onCancel={cancelDelete}
          onConfirm={() => void deleteEntry()}
        />
      ) : (
        <div className="board-card__journal-actions">
          <button
            aria-label={`edit journal entry ${formatJournalDate(entry.occurredAtMs)}`}
            className="board-clear"
            type="button"
            onClick={startEditing}
          >
            edit
          </button>
          <button
            aria-controls={historyOpen ? historyId : undefined}
            aria-expanded={historyOpen}
            aria-label={`history for journal entry ${formatJournalDate(entry.occurredAtMs)}`}
            className="board-clear"
            type="button"
            onClick={() => setHistoryOpen((open) => !open)}
          >
            history
          </button>
          <button
            aria-label={`delete journal entry ${formatJournalDate(entry.occurredAtMs)}`}
            className="board-clear"
            id={journalDeleteTriggerId(entry.id)}
            type="button"
            onClick={() => {
              setHistoryOpen(false);
              setConfirmingDelete(true);
            }}
          >
            delete
          </button>
        </div>
      )}
      {historyOpen && (
        <JournalHistoryView
          adapter={adapter}
          entryDomId={journalEntryDomId(entry.id, false)}
          entryId={entry.id}
          historyId={historyId}
          onStatus={onAnnounce}
        />
      )}
    </li>
  );
}

function DeletedJournalEntryItem({
  adapter,
  entry,
  onRestored,
  onPurged,
  onAnnounce,
  onRequestFocus,
}: {
  readonly adapter: BoardAdapter;
  readonly entry: JournalEntry;
  readonly onRestored: (restored: JournalEntry) => void;
  readonly onPurged: (entryId: string) => void;
  readonly onAnnounce: JournalAnnounce;
  readonly onRequestFocus: (targetId: string, fallbackId?: string) => void;
}) {
  const [historyOpen, setHistoryOpen] = useState(false);
  const [confirmingPurge, setConfirmingPurge] = useState(false);
  const [purging, setPurging] = useState(false);
  const [restoring, setRestoring] = useState(false);
  const pendingAction = useRef<"restore" | "purge" | null>(null);
  const rowBusy = restoring || purging;
  const historyId = `board-journal-history-${useId()}`;
  const purgePromptId = `board-journal-remove-prompt-${entry.id}`;
  const { prepareFocus } = useFocusAfterCommit();

  const restoreEntry = async () => {
    if (pendingAction.current !== null) return;
    pendingAction.current = "restore";
    onAnnounce("");
    setRestoring(true);
    try {
      const restored = await adapter.restoreJournalEntry(entry.id);
      onRestored(restored);
      onAnnounce("entry restored.");
    } catch {
      onAnnounce("the entry could not be restored. try again.", true);
      onRequestFocus(journalRestoreTriggerId(entry.id));
    } finally {
      pendingAction.current = null;
      setRestoring(false);
    }
  };

  const cancelPurge = () => {
    const restoreFocus = prepareFocus();
    setConfirmingPurge(false);
    restoreFocus(() =>
      document.getElementById(journalPurgeTriggerId(entry.id)),
    );
  };

  const purgeEntry = async () => {
    if (pendingAction.current !== null) return;
    pendingAction.current = "purge";
    onAnnounce("");
    setPurging(true);
    try {
      await adapter.purgeJournalEntry(entry.id);
      onPurged(entry.id);
      onAnnounce("entry removed from this database.");
    } catch {
      onAnnounce("the entry could not be removed. try again.", true);
      onRequestFocus(journalPurgeConfirmId(entry.id));
    } finally {
      pendingAction.current = null;
      setPurging(false);
    }
  };

  return (
    <li
      className="board-card__journal-entry"
      id={journalEntryDomId(entry.id, true)}
      tabIndex={-1}
    >
      <p className="board-card__journal-meta">
        {formatJournalDate(entry.occurredAtMs)} · deleted{" "}
        {formatJournalDate(entry.deletedAtMs ?? entry.occurredAtMs)}
      </p>
      <p className="board-card__journal-body">
        <bdi>{entry.body}</bdi>
      </p>
      {confirmingPurge ? (
        <InlineJournalConfirm
          busy={rowBusy}
          confirmId={journalPurgeConfirmId(entry.id)}
          confirmLabel="confirm removal"
          prompt={JOURNAL_PURGE_PROMPT}
          promptId={purgePromptId}
          onCancel={cancelPurge}
          onConfirm={() => void purgeEntry()}
        />
      ) : (
        <div className="board-card__journal-actions">
          <button
            aria-label={`restore journal entry ${formatJournalDate(entry.occurredAtMs)}`}
            className="board-clear"
            disabled={rowBusy}
            id={journalRestoreTriggerId(entry.id)}
            type="button"
            onClick={() => void restoreEntry()}
          >
            {restoring ? "restoring…" : "restore"}
          </button>
          <button
            aria-controls={historyOpen ? historyId : undefined}
            aria-expanded={historyOpen}
            aria-label={`history for journal entry ${formatJournalDate(entry.occurredAtMs)}`}
            className="board-clear"
            type="button"
            onClick={() => setHistoryOpen((open) => !open)}
          >
            history
          </button>
          <button
            aria-label={`remove from database: journal entry ${formatJournalDate(entry.occurredAtMs)}`}
            className="board-clear"
            disabled={rowBusy}
            id={journalPurgeTriggerId(entry.id)}
            type="button"
            onClick={() => {
              if (pendingAction.current !== null) return;
              setHistoryOpen(false);
              setConfirmingPurge(true);
            }}
          >
            remove from database
          </button>
        </div>
      )}
      {historyOpen && (
        <JournalHistoryView
          adapter={adapter}
          entryDomId={journalEntryDomId(entry.id, true)}
          entryId={entry.id}
          historyId={historyId}
          onStatus={onAnnounce}
        />
      )}
    </li>
  );
}

function JournalHistoryView({
  adapter,
  entryId,
  historyId,
  entryDomId,
  onStatus,
}: {
  readonly adapter: BoardAdapter;
  readonly entryId: string;
  readonly historyId: string;
  readonly entryDomId: string;
  readonly onStatus: JournalAnnounce;
}) {
  const [state, setState] = useState<JournalLoadState>("loading");
  const [attempt, setAttempt] = useState(0);
  const [revisions, setRevisions] = useState<readonly JournalRevision[]>([]);
  const [confirmingRevisionId, setConfirmingRevisionId] = useState<
    string | null
  >(null);
  const [removingRevisionId, setRemovingRevisionId] = useState<string | null>(
    null,
  );
  const { prepareFocus } = useFocusAfterCommit();

  useEffect(() => {
    let active = true;
    void adapter.getJournalHistory(entryId).then(
      (history) => {
        if (!active) return;
        setRevisions(history.revisions);
        setState("ready");
      },
      () => {
        if (active) setState("error");
      },
    );
    return () => {
      active = false;
    };
  }, [adapter, attempt, entryId]);

  const latestRevisionNumber = revisions.reduce(
    (max, revision) => Math.max(max, revision.revisionNumber),
    0,
  );

  const cancelRemove = (revision: JournalRevision) => {
    const restoreFocus = prepareFocus();
    setConfirmingRevisionId(null);
    restoreFocus(() =>
      document.getElementById(journalRevisionTriggerId(revision.id)),
    );
  };

  const removeRevision = async (revision: JournalRevision) => {
    onStatus("");
    const restoreFocus = prepareFocus();
    setRemovingRevisionId(revision.id);
    try {
      await adapter.removeJournalRevision(entryId, revision.id);
      setRevisions((current) =>
        current.filter((item) => item.id !== revision.id),
      );
      setConfirmingRevisionId(null);
      onStatus("revision removed from this database.");
      restoreFocus(
        () =>
          document.getElementById(entryDomId) ??
          document.getElementById(historyId),
      );
    } catch {
      onStatus("the revision could not be removed. try again.", true);
      restoreFocus(() =>
        document.getElementById(journalRevisionConfirmId(revision.id)),
      );
    } finally {
      setRemovingRevisionId(null);
    }
  };

  return (
    <section id={historyId}>
      <p aria-atomic="true" aria-live="polite" role="status">
        {state === "loading" ? "loading history…" : ""}
      </p>
      <p aria-atomic="true" className="library-inline-error" role="alert">
        {state === "error" ? "the history could not be loaded." : ""}
      </p>
      {state === "error" && (
        <>
          <button
            className="library-button library-button--secondary"
            type="button"
            onClick={() => {
              setState("loading");
              setAttempt((count) => count + 1);
            }}
          >
            try again
          </button>
        </>
      )}
      {state === "ready" && (
        <ol className="board-card__journal-history">
          {revisions.map((revision) => {
            const promptId = `board-journal-revision-prompt-${revision.id}`;
            const removable = revision.revisionNumber < latestRevisionNumber;
            return (
              <li key={revision.id}>
                <p className="board-card__journal-meta">
                  revision {revision.revisionNumber} · entry date{" "}
                  {formatJournalDate(revision.occurredAtMs)} · saved{" "}
                  {formatJournalDate(revision.createdAtMs)}
                </p>
                <p className="board-card__journal-body">
                  <bdi>{revision.body}</bdi>
                </p>
                {removable &&
                  (confirmingRevisionId === revision.id ? (
                    <InlineJournalConfirm
                      busy={removingRevisionId === revision.id}
                      confirmId={journalRevisionConfirmId(revision.id)}
                      confirmLabel="confirm removal"
                      prompt={journalRevisionRemovePrompt(
                        revision.revisionNumber,
                      )}
                      promptId={promptId}
                      onCancel={() => cancelRemove(revision)}
                      onConfirm={() => void removeRevision(revision)}
                    />
                  ) : (
                    <div className="board-card__journal-actions">
                      <button
                        aria-label={`remove revision ${revision.revisionNumber}`}
                        className="board-clear"
                        id={journalRevisionTriggerId(revision.id)}
                        type="button"
                        onClick={() => setConfirmingRevisionId(revision.id)}
                      >
                        remove revision
                      </button>
                    </div>
                  ))}
              </li>
            );
          })}
        </ol>
      )}
    </section>
  );
}

function ProjectTaskList({
  adapter,
  project,
}: {
  readonly adapter: BoardAdapter;
  readonly project: BoardProject;
}) {
  const [open, setOpen] = useState(false);
  const [summary, setSummary] = useState<string | null>(null);
  const panelId = `board-tasks-${useId()}`;
  const toggleId = `board-tasks-toggle-${project.locationId}`;

  return (
    <>
      <button
        id={toggleId}
        aria-controls={open ? panelId : undefined}
        aria-expanded={open}
        className="library-button library-button--secondary board-card__action"
        type="button"
        onClick={() => {
          if (!open) setSummary(null);
          setOpen(!open);
        }}
      >
        {open
          ? "hide tasks"
          : `tasks${summary === null ? "" : ` · ${summary}`}`}
      </button>
      {open && (
        <section
          aria-label={`tasks for ${project.fileName}`}
          className="board-card__tasks"
          id={panelId}
        >
          <ProjectTaskChecklist
            adapter={adapter}
            idPrefix="board"
            project={project}
            variant="board"
            onSummaryChange={(total, completed, ready) =>
              setSummary(ready ? formatTaskSummary(total, completed) : null)
            }
          />
        </section>
      )}
    </>
  );
}
