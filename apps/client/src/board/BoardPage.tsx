import { Star } from "lucide-react";
import {
  useEffect,
  useMemo,
  useRef,
  useState,
  type DragEvent,
  type FormEvent,
  type RefObject,
} from "react";
import { Link } from "react-router";
import { AppIcon } from "../app/AppIcon";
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
  MissingTickIcon,
  SearchFrameIcon,
  SteppedFolderIcon,
} from "./icons";
import {
  applyBoardFilters,
  availableBoardTags,
  displayBoardStageName,
  formatBoardMeta,
  formatBoardTime,
  formatBoardTimePrecise,
  formatFlTime,
  formatTaskSummary,
  groupBoardProjects,
  isBoardStale,
  JOURNAL_BODY_MAX_LENGTH,
  mergeSharedBoardFields,
  nextStageId,
  normalizeBoardTag,
  progressSegments,
  PROJECT_NOTE_BODY_MAX_LENGTH,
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
  type JournalRevision,
} from "./contracts";
import { ProjectTaskChecklist } from "./ProjectTaskChecklist";
import type { TimelineReader } from "./timeline";
import { TimelineSection } from "./TimelineSection";

const SORT_OPTIONS: ReadonlyArray<{ value: BoardSortKey; label: string }> = [
  { value: "name", label: "Name" },
  { value: "bpm", label: "Tempo" },
  { value: "progress", label: "Progress" },
  { value: "stage", label: "Stage" },
];

const PRIORITY_OPTIONS: ReadonlyArray<{ value: BoardPriority; label: string }> =
  [
    { value: "none", label: "No priority" },
    { value: "low", label: "Low" },
    { value: "medium", label: "Medium" },
    { value: "high", label: "High" },
  ];

const DISPOSITION_OPTIONS: ReadonlyArray<{
  value: BoardDisposition;
  label: string;
}> = [
  { value: "normal", label: "Normal" },
  { value: "abandoned", label: "Abandoned" },
  { value: "deprecated", label: "Deprecated" },
];

type BoardState =
  | { readonly kind: "loading" }
  | { readonly kind: "error" }
  | {
      readonly kind: "ready";
      readonly data: BoardData;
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
      <p className="eyebrow">Board unavailable</p>
      <h2 id="board-disabled-title">The board is not connected</h2>
      <p className="state-panel__description">
        The production board needs the desktop adapter. Open the Library to keep
        browsing committed projects.
      </p>
      <Link className="inline-action" to="/library">
        Open Library
      </Link>
    </section>
  );
}

export function BoardPage({
  adapter,
}: {
  readonly adapter: BoardAdapter | undefined;
}) {
  if (adapter === undefined) return <BoardDisabled />;
  return <ConnectedBoardPage adapter={adapter} />;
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
    return "That stage or project was not found. No changes were made.";
  }
  if (code === "unavailable") {
    return "The board service is unavailable. Your move was reverted. Try again.";
  }
  if (code === "cancelled") {
    return "The move was cancelled. Your move was reverted.";
  }
  return "The project could not be moved. Your move was reverted. Try again.";
}

function progressErrorMessage(code: string): string {
  if (code === "not_found") {
    return "That project was not found. Progress was reverted.";
  }
  if (code === "unavailable") {
    return "The board service is unavailable. Progress was reverted. Try again.";
  }
  if (code === "cancelled") {
    return "The progress change was cancelled. Progress was reverted.";
  }
  return "Progress could not be saved. Your change was reverted. Try again.";
}

function fieldErrorMessage(code: string): string {
  if (code === "not_found") {
    return "That project was not found. The quick field was reverted.";
  }
  if (code === "unavailable") {
    return "The board service is unavailable. The quick field was reverted. Try again.";
  }
  return "The quick field could not be saved. Your change was reverted. Try again.";
}

function tagsErrorMessage(code: string): string {
  if (code === "not_found") {
    return "That project was not found. The tags were reverted.";
  }
  if (code === "unavailable") {
    return "The board service is unavailable. The tags were reverted. Try again.";
  }
  return "The tags could not be saved. Your change was reverted. Try again.";
}

function parseTagDraft(draft: string): readonly string[] {
  return draft
    .split(",")
    .map((tag) => tag.trim())
    .filter((tag) => tag.length > 0);
}

function ConnectedBoardPage({ adapter }: { readonly adapter: BoardAdapter }) {
  const shell = useShellSession();
  const shellSession = shell?.session ?? null;
  const navigation = shell?.navigation ?? null;
  const setShellStatusCallback = shell?.setShellStatus ?? null;
  const savedBoard = shellSession?.board ?? null;
  const restoringOnMount =
    shell !== null && shell.navigation.navigationType === "POP";
  const [boardState, setBoardState] = useState<BoardState>({ kind: "loading" });
  const [searchDraft, setSearchDraft] = useState(savedBoard?.searchDraft ?? "");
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
  const latestBoardState = useRef<BoardSessionState | null>(null);
  const [attempt, setAttempt] = useState(0);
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

  useEffect(() => {
    let active = true;
    void adapter.getBoard().then(
      (data) => {
        if (active) {
          setBoardState({
            kind: "ready",
            data,
            refreshing: false,
            refreshError: false,
          });
        }
      },
      () => {
        if (active) {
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
  }, [adapter, attempt]);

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

  const filters: BoardFilters = useMemo(
    () => ({
      search: searchDraft,
      presence,
      stageId: stageFilter,
      favoritesOnly,
      tags: parseTagDraft(tagDraft),
    }),
    [searchDraft, presence, stageFilter, favoritesOnly, tagDraft],
  );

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
    const matching = applyBoardFilters(boardState.data.projects, filters);
    return sortBoardProjects(
      matching,
      boardState.data.stages,
      sortKey,
      sortDirection,
    );
  }, [boardState, filters, sortKey, sortDirection]);

  const grouped = useMemo(() => {
    if (boardState.kind !== "ready" || filtered === null) return null;
    return groupBoardProjects(boardState.data.stages, filtered, {
      key: sortKey,
      direction: sortDirection,
    });
  }, [boardState, filtered, sortKey, sortDirection]);

  const isFiltered =
    searchDraft.trim() !== "" ||
    presence !== null ||
    stageFilter !== null ||
    favoritesOnly ||
    parseTagDraft(tagDraft).length > 0;
  const totalProjects =
    boardState.kind === "ready" ? boardState.data.totalProjects : 0;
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
      setActionError("That stage was not found. No changes were made.");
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
        throw new Error("Board write returned another project file.");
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
        `${project.fileName} moved to ${displayBoardStageName(targetStage)}.`,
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
        throw new Error("Board write returned another project file.");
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
      restoreFocus(() =>
        initiator !== null && initiator.isConnected ? initiator : null,
      );
    } finally {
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
        throw new Error("Board write returned another project file.");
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
        throw new Error("Board write returned another project file.");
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
    setPresence(null);
    setStageFilter(null);
    setFavoritesOnly(false);
    setTagDraft("");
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
      presence,
      stageFilter,
      favoritesOnly,
      tagDraft,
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
      rootLabel: existing?.rootLabel ?? "Board snapshot",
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
        <h2 className="library-visually-hidden">Production board</h2>
        <h2 id="board-loading-title">Loading your board</h2>
        <p role="status">Reading stages and projects…</p>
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
        <h2 className="library-visually-hidden">Production board</h2>
        <h2 id="board-error-title" tabIndex={-1}>
          Board unavailable
        </h2>
        <p role="alert">The board could not be read. No projects were moved.</p>
        <button
          className="library-button library-button--primary"
          onClick={() => {
            setBoardState({ kind: "loading" });
            setAttempt((count) => count + 1);
          }}
          type="button"
        >
          Try again
        </button>
      </section>
    );
  }

  if (totalProjects === 0) {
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
        <h2 className="library-visually-hidden">Production board</h2>
        <h2 id="board-empty-title" tabIndex={-1}>
          No projects on the board yet
        </h2>
        <p>
          Add and scan a folder.
          {ideaStage !== undefined
            ? ` New projects start in ${displayBoardStageName(ideaStage)}.`
            : ""}
        </p>
        <BoardFreshnessLine
          data={boardState.data}
          refreshing={boardState.refreshing}
          refreshError={boardState.refreshError}
          onRefresh={refreshBoard}
          groupReference={freshnessGroupReference}
        />
        <p className="board-empty-links">
          <Link className="inline-action" to="/preferences">
            Manage folders
          </Link>{" "}
          <Link className="inline-action" to="/library">
            Open Library
          </Link>
        </p>
        {!staleEmpty && (
          <p>
            <button
              className="library-button library-button--secondary"
              onClick={() => refreshBoard()}
              type="button"
            >
              Refresh board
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
    return displayBoardStageName(stage);
  };
  const cardLimit = boardState.data.freshness.cardLimit;
  const matchCount = filtered?.length ?? 0;
  const missed = filtered !== null && filtered.length === 0;
  const partialData = stages.some(
    (stage) =>
      (unfilteredGrouped?.get(stage.id)?.length ?? 0) <
      (stageCounts.get(stage.id) ?? 0),
  );

  return (
    <div className="board-page" data-board-state="populated">
      <p aria-live="polite" className="library-visually-hidden" role="status">
        {announcement}
      </p>
      <section
        className="library-toolbar board-toolbar"
        aria-labelledby="board-title"
      >
        <header className="library-index-heading">
          <h2
            id="board-title"
            className="library-visually-hidden"
            tabIndex={-1}
          >
            Production board
          </h2>
        </header>
        <div className="library-controls board-controls">
          <label className="index-field" htmlFor="board-search">
            <span>
              <AppIcon icon={SearchFrameIcon} size="small" />
              Find a project
            </span>
            <input
              id="board-search"
              ref={searchInputReference}
              type="search"
              placeholder="Name or folder…"
              maxLength={160}
              value={searchDraft}
              onChange={(event) => setSearchDraft(event.target.value)}
            />
          </label>
          <label className="index-field" htmlFor="board-presence">
            <span>File status</span>
            <select
              id="board-presence"
              value={presence ?? ""}
              onChange={(event) =>
                setPresence((event.target.value as BoardPresence | "") || null)
              }
            >
              <option value="">All files</option>
              <option value="present">Present files</option>
              <option value="missing">Missing files</option>
            </select>
          </label>
          <label className="index-field" htmlFor="board-stage-filter">
            <span>Stage</span>
            <select
              id="board-stage-filter"
              value={stageFilter ?? ""}
              onChange={(event) => setStageFilter(event.target.value || null)}
            >
              <option value="">All stages</option>
              {stages.map((stage) => (
                <option key={stage.id} value={stage.id}>
                  {displayBoardStageName(stage)}
                </option>
              ))}
            </select>
          </label>
          <label className="index-field" htmlFor="board-tag-filter">
            <span>Filter tags</span>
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
          <label className="index-field" htmlFor="board-sort">
            <span>Sort by</span>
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
          <label className="index-field" htmlFor="board-direction">
            <span>Direction</span>
            <select
              id="board-direction"
              value={sortDirection}
              onChange={(event) =>
                setSortDirection(event.target.value as BoardSortDirection)
              }
            >
              <option value="asc">Ascending</option>
              <option value="desc">Descending</option>
            </select>
          </label>
          <label className="index-checkbox" htmlFor="board-favorites-only">
            <input
              id="board-favorites-only"
              type="checkbox"
              checked={favoritesOnly}
              onChange={(event) => setFavoritesOnly(event.target.checked)}
            />
            <span>Favorites only</span>
          </label>
        </div>
        <div className="board-summary">
          <p className="board-hint">
            {isFiltered ? (
              <>
                {matchCount} {matchCount === 1 ? "match" : "matches"}
                {" · "}
                {totalProjects} {totalProjects === 1 ? "project" : "projects"}{" "}
                on the board
                {partialData ? " · Filters search listed cards only" : ""}
              </>
            ) : (
              <>
                {totalProjects} {totalProjects === 1 ? "project" : "projects"}{" "}
                on the board
                {boardState.data.truncated
                  ? ` · ${cardLimit} per stage on load`
                  : ""}
              </>
            )}
          </p>
          {isFiltered && !missed && (
            <button
              className="board-clear"
              type="button"
              onClick={clearFiltersAndFocusSearch}
            >
              Clear filters
            </button>
          )}
        </div>
      </section>

      <BoardFreshnessLine
        data={boardState.data}
        refreshing={boardState.refreshing}
        refreshError={boardState.refreshError}
        onRefresh={refreshBoard}
        groupReference={freshnessGroupReference}
      />

      {actionError !== null && (
        <p className="library-inline-error" role="alert">
          {actionError}
        </p>
      )}

      {missed ? (
        <section
          aria-labelledby="board-no-matches"
          className="board-miss board-state-panel"
        >
          <div className="board-miss__icon" aria-hidden="true">
            <AppIcon icon={SearchFrameIcon} size="large" />
          </div>
          <h2 id="board-no-matches">
            {partialData
              ? "No matches in listed cards"
              : "No matching projects"}
          </h2>
          <p>
            {searchDraft.trim() !== ""
              ? `No matches for “${searchDraft.trim()}”. `
              : ""}
            {partialData
              ? "Search covers only the listed cards. "
              : "Try another name, stage, favorite, or tag filter. "}
            {totalProjects} {totalProjects === 1 ? "project" : "projects"} on
            the board.
          </p>
          <button
            className="library-button library-button--secondary"
            type="button"
            onClick={clearFiltersAndFocusSearch}
          >
            Clear filters
          </button>
        </section>
      ) : (
        <>
          {stages.length > 1 && (
            <nav aria-label="Stage shortcuts" className="board-shortcuts">
              <ul className="board-shortcuts__list">
                {stages.map((stage) => (
                  <li key={stage.id}>
                    <button type="button" onClick={() => jumpToStage(stage.id)}>
                      {displayBoardStageName(stage)}
                    </button>
                  </li>
                ))}
              </ul>
            </nav>
          )}

          <div className="board-columns">
            {stages.map((stage, index) => {
              const cards = grouped?.get(stage.id) ?? [];
              const display = displayBoardStageName(stage);
              const total = stageCounts.get(stage.id) ?? cards.length;
              const listed = isFiltered
                ? cards.length
                : (unfilteredGrouped?.get(stage.id)?.length ?? cards.length);
              const bounded = listed < total;
              const countLabel = isFiltered
                ? `${cards.length} ${cards.length === 1 ? "match" : "matches"} in ${display}`
                : bounded
                  ? `${total} projects in ${display}; showing ${listed} in this view`
                  : `${total} projects in ${display}`;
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
                      {display}
                    </h3>
                    <span
                      className="board-column__count"
                      aria-label={countLabel}
                      title={countLabel}
                    >
                      {isFiltered
                        ? `${cards.length} ${cards.length === 1 ? "match" : "matches"}`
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
                      {isDropTarget ? "Release to move here" : " "}
                    </p>
                  )}
                  {cards.length === 0 ? (
                    <p className="board-column__empty">
                      {isFiltered
                        ? "No matches here"
                        : total > 0
                          ? "No cards listed here"
                          : "No projects here"}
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
                          onOpenLibrary={() => {
                            activeStageRef.current = stage.id;
                            persistBoardMemory({
                              kind: "board-action",
                              locationId: project.locationId,
                            });
                          }}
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
    lead = "Updating board…";
  } else if (refreshError) {
    lead = `Refresh failed. Showing board from ${generated}.`;
  } else if (stale) {
    lead = "Newer scan";
  } else if (lastScan === null) {
    lead = "No completed scan yet";
  } else {
    lead = "Board and scan times";
  }

  return (
    <div
      ref={groupReference}
      tabIndex={-1}
      className="board-freshness"
      data-board-freshness={state}
      aria-label="Board freshness"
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
              <dt>Board</dt>
              <dd>{generated}</dd>
            </div>
            {lastScan !== null && (
              <div className="board-freshness__time">
                <dt>Scan</dt>
                <dd>{lastScan}</dd>
              </div>
            )}
          </dl>
        )}
        {!refreshing && lastScan === null && !refreshError && (
          <p className="board-freshness__times">Board {generated}</p>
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
          Refresh board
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
  onOpenLibrary,
  onOpenProject,
  onDragStart,
  onDragEnd,
  onMove,
  onSaveProgress,
  onFields,
  onTags,
}: {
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
  readonly onOpenLibrary: () => void;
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
  const notePanelId = `board-note-${project.locationId}`;
  const [journalOpen, setJournalOpen] = useState(false);
  const journalPanelId = `board-journal-${project.locationId}`;
  const pending = moving || saving || updatingFields;
  const progressLabel =
    project.progressPercent === null
      ? "Progress not set"
      : `Progress ${project.progressPercent} percent`;
  const ratingLabel =
    project.rating === null ? "No rating" : `Rated ${project.rating} of 5`;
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
        setTagError("Tags use 1 to 40 characters and must not repeat.");
        return;
      }
      seen.add(normalized);
    }
    if (tags.length > 24) {
      setTagError("Keep at most 24 tags.");
      return;
    }
    setTagError(null);
    onTags(tags);
  };
  const bpmText = project.bpm === null ? "—" : `${project.bpm}`;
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
          <bdi>{project.fileName}</bdi>
        </h4>
        {showLocation && (
          <p className="board-card__location">
            {duplicateLocationLine(project)}
          </p>
        )}
        <p className="board-card__meta" title={formatBoardMeta(project)}>
          <span className="board-card__meta-field">{bpmText} BPM</span>
          <span aria-hidden="true" className="board-card__meta-field">
            ·
          </span>
          <span className="board-card__meta-field">
            <span className="library-visually-hidden">
              Time spent in FL Studio:{" "}
            </span>
            FL {flText}
          </span>
        </p>
        <p className="board-card__presence">
          <span
            className={
              project.presence === "present"
                ? "board-presence board-presence--present"
                : "board-presence board-presence--missing"
            }
          >
            {project.presence === "missing" && (
              <AppIcon icon={MissingTickIcon} size="small" />
            )}
            {project.presence === "present" ? "Present" : "Missing"}
          </span>
          {project.isFavorite ? (
            <span className="board-card__favorite" aria-label="Favorite">
              <AppIcon icon={Star} size="small" />
              <span aria-hidden="true">Favorite</span>
            </span>
          ) : null}
        </p>
        <p className="board-card__meta">
          {ratingLabel} · {project.priority} · {project.disposition}
          {project.tags.length > 0 ? ` · ${project.tags.join(", ")}` : ""}
        </p>
        {project.progressPercent === null ? (
          <div
            className="board-progress board-progress--unset"
            role="img"
            aria-label={progressLabel}
          >
            <span aria-hidden="true" className="board-progress__rule" />
            <span className="board-progress__value">Not set</span>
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
        <div className="board-card__fields">
          <div
            className="board-field"
            role="group"
            aria-label={`Rating for ${project.fileName}`}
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
                aria-label={`Rate ${value} of 5`}
                disabled={updatingFields}
                onClick={() => onFields({ rating: value })}
              >
                <AppIcon icon={Star} size="small" />
              </button>
            ))}
            {project.rating !== null && (
              <button
                type="button"
                className="board-clear"
                disabled={updatingFields}
                onClick={() => onFields({ rating: null })}
                aria-label={`Clear rating for ${project.fileName}`}
              >
                Clear
              </button>
            )}
          </div>

          <label className="board-field">
            <span>Priority</span>
            <select
              value={project.priority}
              disabled={updatingFields}
              onChange={(event) =>
                onFields({ priority: event.target.value as BoardPriority })
              }
              aria-label={`Priority for ${project.fileName}`}
            >
              {PRIORITY_OPTIONS.map((option) => (
                <option key={option.value} value={option.value}>
                  {option.label}
                </option>
              ))}
            </select>
          </label>

          <label className="board-field">
            <span>Disposition</span>
            <select
              value={project.disposition}
              disabled={updatingFields}
              onChange={(event) =>
                onFields({
                  disposition: event.target.value as BoardDisposition,
                })
              }
              aria-label={`Disposition for ${project.fileName}`}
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
                ? `Remove ${project.fileName} from favorites`
                : `Mark ${project.fileName} as favorite`
            }
          >
            <AppIcon icon={Star} size="small" />
            {project.isFavorite ? "Favorited" : "Favorite"}
          </button>

          <div className="board-field">
            <label htmlFor={`board-tags-${project.locationId}`}>
              <span>Tags (comma-separated)</span>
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
              Save tags
            </button>
            {tagError !== null && (
              <p className="library-inline-error" role="alert">
                {tagError}
              </p>
            )}
          </div>
        </div>
        <details className="board-card__editor">
          <summary>Edit project</summary>
          <label className="board-card__field" htmlFor={moveSelectId}>
            <span>Move {project.fileName} to stage</span>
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
                  {displayBoardStageName(stage)}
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
        </details>
        <ProjectTaskList adapter={adapter} project={project} />
        <TimelineSection
          reader={timelineReader}
          projectFileId={project.projectFileId}
          fileName={project.fileName}
          stageNameOf={stageNameOf}
        />
        {isTerminal || nextStage === null ? (
          <Link
            className="library-button library-button--secondary board-card__action"
            to="/library"
            data-board-action={project.locationId}
            onClick={onOpenLibrary}
            aria-describedby={`board-card-${project.locationId}`}
          >
            Open Library
            <AppIcon icon={AdvanceShaftIcon} size="small" />
          </Link>
        ) : (
          <button
            className="library-button library-button--secondary board-card__action"
            disabled={pending}
            type="button"
            onClick={(event) => onAdvance(event.currentTarget)}
            data-board-action={project.locationId}
            aria-describedby={`board-card-${project.locationId}`}
          >
            {moving
              ? "Moving…"
              : `Advance to ${displayBoardStageName(nextStage)}`}
            <AppIcon icon={AdvanceShaftIcon} size="small" />
          </button>
        )}
        <Link
          className="library-button library-button--secondary board-card__action"
          data-board-open-location={project.locationId}
          onClick={onOpenProject}
          to={`/project/${encodeURIComponent(project.projectFileId)}?location=${encodeURIComponent(project.locationId)}`}
          aria-describedby={`board-card-${project.locationId}`}
        >
          Open project
        </Link>
        <button
          aria-controls={notePanelId}
          aria-expanded={noteOpen}
          className="library-button library-button--secondary board-card__action board-card__note-toggle"
          type="button"
          onClick={() => setNoteOpen((open) => !open)}
        >
          Project note
        </button>
        {noteOpen && (
          <ProjectNoteEditor
            adapter={adapter}
            panelId={notePanelId}
            project={project}
          />
        )}
        <button
          aria-controls={journalPanelId}
          aria-expanded={journalOpen}
          className="library-button library-button--secondary board-card__action board-card__journal-toggle"
          type="button"
          onClick={() => setJournalOpen((open) => !open)}
        >
          Journal
        </button>
        {journalOpen && (
          <JournalPanel
            adapter={adapter}
            panelId={journalPanelId}
            project={project}
          />
        )}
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
      setProgressError("Enter a whole number from 0 to 100.");
      return;
    }
    const next = Number(trimmed);
    if (!Number.isInteger(next) || next < 0 || next > 100) {
      setProgressError("Enter a whole number from 0 to 100.");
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
        <span>Progress for {project.fileName}, 0 to 100</span>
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
          {saving ? "Saving…" : "Save"}
        </button>
      </div>
      {progressError !== null && (
        <p id={progressErrorId} className="board-card__error" role="alert">
          {progressError}
        </p>
      )}
    </form>
  );
}

type NoteLoadState = "loading" | "error" | "ready";

function formatNoteSavedDate(updatedAtMs: number | null): string | null {
  if (updatedAtMs === null) return null;
  const date = new Date(updatedAtMs);
  return Number.isNaN(date.getTime()) ? null : date.toISOString().slice(0, 10);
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
  const [title, setTitle] = useState("");
  const [body, setBody] = useState("");
  const [updatedAtMs, setUpdatedAtMs] = useState<number | null>(null);
  const [saving, setSaving] = useState(false);
  const [saveError, setSaveError] = useState(false);
  const [savedMessage, setSavedMessage] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    void adapter.getProjectNote(project.projectFileId).then(
      (note) => {
        if (!active) return;
        setTitle(note.title);
        setBody(note.body);
        setUpdatedAtMs(note.updatedAtMs);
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

  const save = async (event: { preventDefault(): void }) => {
    event.preventDefault();
    setSaving(true);
    setSaveError(false);
    setSavedMessage(null);
    try {
      const saved = await adapter.setProjectNote(
        project.projectFileId,
        title,
        body,
      );
      setTitle(saved.title);
      setBody(saved.body);
      setUpdatedAtMs(saved.updatedAtMs);
      setSavedMessage(
        saved.updatedAtMs === null ? "Note cleared." : "Note saved.",
      );
    } catch {
      setSaveError(true);
    } finally {
      setSaving(false);
    }
  };

  const savedDate = formatNoteSavedDate(updatedAtMs);
  const titleId = `board-note-title-${project.locationId}`;
  const bodyId = `board-note-body-${project.locationId}`;

  return (
    <section
      aria-label={`Project note for ${project.fileName}`}
      className="board-card__note"
      id={panelId}
    >
      {loadState === "loading" && <p role="status">Loading note…</p>}
      {loadState === "error" && (
        <>
          <p className="library-inline-error" role="alert">
            The note could not be loaded.
          </p>
          <button
            className="library-button library-button--secondary"
            type="button"
            onClick={() => {
              setLoadState("loading");
              setAttempt((count) => count + 1);
            }}
          >
            Try again
          </button>
        </>
      )}
      {loadState === "ready" && (
        <form onSubmit={(event) => void save(event)}>
          <label className="index-field" htmlFor={titleId}>
            <span>Note heading</span>
            <input
              id={titleId}
              maxLength={PROJECT_NOTE_TITLE_MAX_LENGTH}
              placeholder="Give this project a heading"
              type="text"
              value={title}
              onChange={(event) => setTitle(event.target.value)}
            />
          </label>
          <label className="index-field" htmlFor={bodyId}>
            <span>Note body</span>
            <textarea
              id={bodyId}
              maxLength={PROJECT_NOTE_BODY_MAX_LENGTH}
              placeholder="Bassline ideas, references, next steps"
              rows={5}
              value={body}
              onChange={(event) => setBody(event.target.value)}
            />
          </label>
          {savedDate !== null && (
            <p className="board-card__note-saved">Last saved {savedDate}</p>
          )}
          {savedMessage !== null && <p role="status">{savedMessage}</p>}
          {saveError && (
            <p className="library-inline-error" role="alert">
              The note could not be saved. Try again.
            </p>
          )}
          <button
            className="library-button library-button--primary board-card__note-save"
            disabled={saving}
            type="submit"
          >
            {saving ? "Saving…" : "Save note"}
          </button>
        </form>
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
  const [entries, setEntries] = useState<readonly JournalEntry[]>([]);
  const [totalEntries, setTotalEntries] = useState(0);
  const [truncated, setTruncated] = useState(false);

  useEffect(() => {
    let active = true;
    void adapter.getJournal(project.projectFileId).then(
      (list) => {
        if (!active) return;
        setEntries(list.entries);
        setTotalEntries(list.totalEntries);
        setTruncated(list.truncated);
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

  const reload = () => {
    setLoadState("loading");
    setAttempt((count) => count + 1);
  };

  return (
    <section
      aria-label={`Journal for ${project.fileName}`}
      className="board-card__journal"
      id={panelId}
    >
      {loadState === "loading" && <p role="status">Loading journal…</p>}
      {loadState === "error" && (
        <>
          <p className="library-inline-error" role="alert">
            The journal could not be loaded.
          </p>
          <button
            className="library-button library-button--secondary"
            type="button"
            onClick={reload}
          >
            Try again
          </button>
        </>
      )}
      {loadState === "ready" && (
        <>
          {entries.length === 0 ? (
            <p className="board-hint">No journal entries yet.</p>
          ) : (
            <ul className="board-card__journal-entries">
              {entries.map((entry) => (
                <JournalEntryItem
                  key={entry.id}
                  adapter={adapter}
                  entry={entry}
                  onChanged={reload}
                />
              ))}
            </ul>
          )}
          {truncated && (
            <p className="board-hint">
              Showing {entries.length} of {totalEntries} entries.
            </p>
          )}
          <JournalAddForm
            adapter={adapter}
            projectFileId={project.projectFileId}
            onAdded={reload}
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
}: {
  readonly adapter: BoardAdapter;
  readonly projectFileId: string;
  readonly onAdded: () => void;
}) {
  const [date, setDate] = useState(todayJournalDate);
  const [body, setBody] = useState("");
  const [adding, setAdding] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [addedMessage, setAddedMessage] = useState(false);
  const dateId = `board-journal-add-date-${projectFileId}`;
  const bodyId = `board-journal-add-body-${projectFileId}`;

  const add = async (event: { preventDefault(): void }) => {
    event.preventDefault();
    const occurredAtMs = parseJournalDateInput(date);
    if (occurredAtMs === null) {
      setError("Enter a valid journal date.");
      return;
    }
    if (body.trim() === "") {
      setError("Write the entry before adding it.");
      return;
    }
    setAdding(true);
    setError(null);
    setAddedMessage(false);
    try {
      await adapter.createJournalEntry(projectFileId, occurredAtMs, body);
      setBody("");
      setDate(todayJournalDate());
      setAddedMessage(true);
      onAdded();
    } catch {
      setError("The entry could not be added. Try again.");
    } finally {
      setAdding(false);
    }
  };

  return (
    <form
      aria-label="Add a journal entry"
      className="board-card__journal-add"
      onSubmit={(event) => void add(event)}
    >
      <label className="index-field" htmlFor={dateId}>
        <span>Entry date</span>
        <input
          id={dateId}
          type="date"
          value={date}
          onChange={(event) => setDate(event.target.value)}
        />
      </label>
      <label className="index-field" htmlFor={bodyId}>
        <span>Entry</span>
        <textarea
          id={bodyId}
          maxLength={JOURNAL_BODY_MAX_LENGTH}
          placeholder="What happened in this session?"
          rows={4}
          value={body}
          onChange={(event) => setBody(event.target.value)}
        />
      </label>
      {addedMessage && <p role="status">Entry added.</p>}
      {error !== null && (
        <p className="library-inline-error" role="alert">
          {error}
        </p>
      )}
      <button
        className="library-button library-button--primary"
        disabled={adding}
        type="submit"
      >
        {adding ? "Adding…" : "Add entry"}
      </button>
    </form>
  );
}

function JournalEntryItem({
  adapter,
  entry,
  onChanged,
}: {
  readonly adapter: BoardAdapter;
  readonly entry: JournalEntry;
  readonly onChanged: () => void;
}) {
  const [editing, setEditing] = useState(false);
  const [editDate, setEditDate] = useState(() =>
    formatJournalDate(entry.occurredAtMs),
  );
  const [editBody, setEditBody] = useState(entry.body);
  const [saving, setSaving] = useState(false);
  const [saveError, setSaveError] = useState<string | null>(null);
  const [historyOpen, setHistoryOpen] = useState(false);
  const historyId = `board-journal-history-${entry.id}`;
  const editDateId = `board-journal-edit-date-${entry.id}`;
  const editBodyId = `board-journal-edit-body-${entry.id}`;

  const save = async (event: { preventDefault(): void }) => {
    event.preventDefault();
    const occurredAtMs = parseJournalDateInput(editDate);
    if (occurredAtMs === null) {
      setSaveError("Enter a valid journal date.");
      return;
    }
    if (editBody.trim() === "") {
      setSaveError("Write the entry before saving it.");
      return;
    }
    setSaving(true);
    setSaveError(null);
    try {
      await adapter.updateJournalEntry(entry.id, occurredAtMs, editBody);
      setEditing(false);
      onChanged();
    } catch {
      setSaveError("The entry could not be saved. Try again.");
    } finally {
      setSaving(false);
    }
  };

  const startEditing = () => {
    setEditDate(formatJournalDate(entry.occurredAtMs));
    setEditBody(entry.body);
    setSaveError(null);
    setEditing(true);
  };

  return (
    <li className="board-card__journal-entry">
      <p className="board-card__journal-meta">
        {formatJournalDate(entry.occurredAtMs)}
        {entry.updatedAtMs !== entry.createdAtMs && " · edited"}
      </p>
      {!editing && <p className="board-card__journal-body">{entry.body}</p>}
      {editing ? (
        <form
          aria-label="Edit journal entry"
          onSubmit={(event) => void save(event)}
        >
          <label className="index-field" htmlFor={editDateId}>
            <span>Entry date</span>
            <input
              id={editDateId}
              type="date"
              value={editDate}
              onChange={(event) => setEditDate(event.target.value)}
            />
          </label>
          <label className="index-field" htmlFor={editBodyId}>
            <span>Entry</span>
            <textarea
              id={editBodyId}
              maxLength={JOURNAL_BODY_MAX_LENGTH}
              rows={4}
              value={editBody}
              onChange={(event) => setEditBody(event.target.value)}
            />
          </label>
          {saveError !== null && (
            <p className="library-inline-error" role="alert">
              {saveError}
            </p>
          )}
          <div className="board-card__journal-actions">
            <button
              className="library-button library-button--primary"
              disabled={saving}
              type="submit"
            >
              {saving ? "Saving…" : "Save entry"}
            </button>
            <button
              className="library-button library-button--secondary"
              disabled={saving}
              type="button"
              onClick={() => setEditing(false)}
            >
              Cancel
            </button>
          </div>
        </form>
      ) : (
        <div className="board-card__journal-actions">
          <button className="board-clear" type="button" onClick={startEditing}>
            Edit
          </button>
          <button
            aria-controls={historyId}
            aria-expanded={historyOpen}
            className="board-clear"
            type="button"
            onClick={() => setHistoryOpen((open) => !open)}
          >
            History
          </button>
        </div>
      )}
      {historyOpen && (
        <JournalHistoryView
          adapter={adapter}
          entryId={entry.id}
          historyId={historyId}
        />
      )}
    </li>
  );
}

function JournalHistoryView({
  adapter,
  entryId,
  historyId,
}: {
  readonly adapter: BoardAdapter;
  readonly entryId: string;
  readonly historyId: string;
}) {
  const [state, setState] = useState<JournalLoadState>("loading");
  const [attempt, setAttempt] = useState(0);
  const [revisions, setRevisions] = useState<readonly JournalRevision[]>([]);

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

  return (
    <section aria-label="Entry revision history" id={historyId}>
      {state === "loading" && <p role="status">Loading history…</p>}
      {state === "error" && (
        <>
          <p className="library-inline-error" role="alert">
            The history could not be loaded.
          </p>
          <button
            className="library-button library-button--secondary"
            type="button"
            onClick={() => {
              setState("loading");
              setAttempt((count) => count + 1);
            }}
          >
            Try again
          </button>
        </>
      )}
      {state === "ready" && (
        <ol className="board-card__journal-history">
          {revisions.map((revision) => (
            <li key={revision.id}>
              <p className="board-card__journal-meta">
                Revision {revision.revisionNumber} · entry date{" "}
                {formatJournalDate(revision.occurredAtMs)} · saved{" "}
                {formatJournalDate(revision.createdAtMs)}
              </p>
              <p className="board-card__journal-body">{revision.body}</p>
            </li>
          ))}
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
  const panelId = `board-tasks-${project.locationId}`;
  const toggleId = `board-tasks-toggle-${project.locationId}`;

  return (
    <>
      <button
        id={toggleId}
        aria-controls={panelId}
        aria-expanded={open}
        className="library-button library-button--secondary board-card__action"
        type="button"
        onClick={() => {
          if (!open) setSummary(null);
          setOpen(!open);
        }}
      >
        {open
          ? "Hide tasks"
          : `Tasks${summary === null ? "" : ` ? ${summary}`}`}
      </button>
      {open && (
        <section
          aria-label={`Tasks for ${project.fileName}`}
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
