import { ArrowRight, FolderOpen, Search } from "lucide-react";
import { useEffect, useMemo, useRef, useState, type DragEvent } from "react";
import { Link } from "react-router";
import { AppIcon } from "../app/AppIcon";
import {
  filterBoardProjects,
  formatBoardMeta,
  formatBoardTime,
  groupBoardProjects,
  isBoardStale,
  JOURNAL_BODY_MAX_LENGTH,
  nextStageId,
  progressSegments,
  PROJECT_NOTE_BODY_MAX_LENGTH,
  PROJECT_NOTE_TITLE_MAX_LENGTH,
  type BoardAdapter,
  type BoardData,
  type BoardPresence,
  type BoardProject,
  type BoardStage,
  type BoardStageCount,
  type JournalEntry,
  type JournalRevision,
} from "./contracts";

const STAGE_COLORS: Readonly<Record<string, string>> = {
  ws_idea: "#f2b705",
  ws_sketch: "#2e62d6",
  ws_arrangement: "#ff4d00",
  ws_mix: "#35d07f",
  ws_finished: "#101014",
};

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
        <AppIcon icon={FolderOpen} size="large" />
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

function ConnectedBoardPage({ adapter }: { readonly adapter: BoardAdapter }) {
  const [boardState, setBoardState] = useState<BoardState>({ kind: "loading" });
  const [searchDraft, setSearchDraft] = useState("");
  const [presence, setPresence] = useState<BoardPresence | null>(null);
  const [attempt, setAttempt] = useState(0);
  const [actionError, setActionError] = useState<string | null>(null);
  const [announcement, setAnnouncement] = useState("");
  const [updating, setUpdating] = useState<ReadonlySet<string>>(new Set());
  const [draggingId, setDraggingId] = useState<string | null>(null);
  const [dropStageId, setDropStageId] = useState<string | null>(null);
  const pendingFocus = useRef<string | null>(null);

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

  useEffect(() => {
    if (pendingFocus.current === null) return;
    const locationId = pendingFocus.current;
    pendingFocus.current = null;
    document.getElementById(`board-card-${locationId}`)?.focus();
  }, [boardState]);

  const filtered = useMemoFiltered(boardState, searchDraft, presence);
  const grouped = useMemoGrouped(boardState, filtered);

  const isFiltered = searchDraft.trim() !== "" || presence !== null;
  const totalProjects =
    boardState.kind === "ready" ? boardState.data.totalProjects : 0;
  const stageCounts = useMemo(() => {
    if (boardState.kind !== "ready") return new Map<string, number>();
    return new Map(
      boardState.data.counts.map((count) => [count.stageId, count.totalCount]),
    );
  }, [boardState]);

  const moveProject = async (project: BoardProject, targetStageId: string) => {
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
    pendingFocus.current = project.locationId;
    setUpdating((current) => new Set(current).add(project.projectFileId));
    setActionError(null);
    setBoardState((current) => {
      if (current.kind !== "ready") return current;
      const counts = adjustStageCounts(
        current.data.counts,
        previousStageId,
        targetStageId,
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
      setBoardState((current) => {
        if (current.kind !== "ready") return current;
        const counts = adjustStageCounts(
          current.data.counts,
          targetStageId,
          updated.stageId,
        );
        return {
          ...current,
          data: {
            ...current.data,
            projects: current.data.projects.map((item) =>
              item.projectFileId === updated.projectFileId ? updated : item,
            ),
            counts,
            truncated: counts.some(
              (count) => count.totalCount > current.data.freshness.cardLimit,
            ),
          },
        };
      });
      setAnnouncement(`${project.fileName} moved to ${targetStage.name}.`);
      // The native Board read is bounded per lane, so the locally visible
      // page cannot reconcile a move on its own: leaving a full lane would
      // leave a gap where the next hidden card belongs, and entering a full
      // lane would render one card over the bound. Re-read the bounded
      // snapshot in the background so visible cards, exact totals, and the
      // truncated flag all converge on the same committed state. A plain
      // attempt bump (not `refreshing`) keeps the scan-specific
      // "Updating the board…" line from flashing for a move.
      setAttempt((count) => count + 1);
    } catch (error) {
      pendingFocus.current = null;
      setBoardState((current) => {
        if (current.kind !== "ready") return current;
        const counts = adjustStageCounts(
          current.data.counts,
          targetStageId,
          previousStageId,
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
    } finally {
      setUpdating((current) => {
        const nextSet = new Set(current);
        nextSet.delete(project.projectFileId);
        return nextSet;
      });
    }
  };

  const saveProgress = async (project: BoardProject, nextPercent: number) => {
    if (boardState.kind !== "ready") return;
    if (project.progressPercent === nextPercent) return;
    const previousPercent = project.progressPercent;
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
      setBoardState((current) => {
        if (current.kind !== "ready") return current;
        return {
          ...current,
          data: {
            ...current.data,
            projects: current.data.projects.map((item) =>
              item.projectFileId === updated.projectFileId ? updated : item,
            ),
          },
        };
      });
      setAnnouncement(
        `${project.fileName} progress set to ${nextPercent} percent.`,
      );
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
      setUpdating((current) => {
        const nextSet = new Set(current);
        nextSet.delete(project.projectFileId);
        return nextSet;
      });
    }
  };

  const advance = async (project: BoardProject, stageId: string) => {
    const stages = boardState.kind === "ready" ? boardState.data.stages : [];
    const next = nextStageId(stages, stageId);
    if (next === null) return;
    await moveProject(project, next);
  };

  const handleDragStart = (project: BoardProject) => (event: DragEvent) => {
    try {
      event.dataTransfer.setData("text/plain", project.projectFileId);
      event.dataTransfer.effectAllowed = "move";
    } catch {
      // jsdom and some assistive-technology paths lack a dataTransfer.
    }
    setDraggingId(project.projectFileId);
    setActionError(null);
  };

  const handleDragEnd = () => {
    setDraggingId(null);
    setDropStageId(null);
  };

  const handleColumnDragOver = (stageId: string) => (event: DragEvent) => {
    if (draggingId === null) return;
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
      updating.has(project.projectFileId)
    ) {
      return;
    }
    void moveProject(project, stageId);
  };

  const clearFilters = () => {
    setSearchDraft("");
    setPresence(null);
  };

  const refreshBoard = () => {
    setBoardState((current) =>
      current.kind === "ready"
        ? { ...current, refreshing: true, refreshError: false }
        : current,
    );
    setAttempt((count) => count + 1);
  };

  if (boardState.kind === "loading") {
    return (
      <section
        aria-busy="true"
        aria-labelledby="board-loading-title"
        className="board-page board-page--loading"
        data-board-state="loading"
      >
        <p className="eyebrow">Production board</p>
        <h2 id="board-loading-title">Loading your board</h2>
        <p role="status">Reading stages and projects…</p>
      </section>
    );
  }

  if (boardState.kind === "error") {
    return (
      <section
        aria-labelledby="board-error-title"
        className="board-page board-page--error"
        data-board-state="error"
      >
        <p className="eyebrow">Production board</p>
        <h2 id="board-error-title">Board unavailable</h2>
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
    return (
      <section
        aria-labelledby="board-empty-title"
        className="board-page board-page--empty"
        data-board-state="empty"
      >
        <p className="eyebrow">Production board</p>
        <h2 id="board-empty-title">No projects on the board yet</h2>
        <p>
          Add and scan a folder to discover projects. New projects start in idea
          and stay visible even when their file is missing.
        </p>
        <BoardFreshnessLine
          data={boardState.data}
          refreshing={boardState.refreshing}
          refreshError={boardState.refreshError}
          onRefresh={refreshBoard}
        />
        <p className="board-empty-links">
          <Link className="inline-action" to="/library">
            Open Library
          </Link>{" "}
          <Link className="inline-action" to="/preferences">
            Manage folders
          </Link>
        </p>
      </section>
    );
  }

  const stages = [...boardState.data.stages].sort(
    (a, b) => a.rankKey - b.rankKey,
  );

  return (
    <div className="board-page" data-board-state="populated">
      <p aria-live="polite" className="library-visually-hidden" role="status">
        {announcement}
      </p>
      <section className="library-toolbar" aria-labelledby="board-title">
        <header className="library-index-heading">
          <h2 id="board-title">Production board</h2>
        </header>
        <div className="library-controls">
          <label className="index-field" htmlFor="board-search">
            <span>
              <Search aria-hidden="true" />
              Find a project
            </span>
            <input
              id="board-search"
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
        </div>
      </section>

      <BoardFreshnessLine
        data={boardState.data}
        refreshing={boardState.refreshing}
        refreshError={boardState.refreshError}
        onRefresh={refreshBoard}
      />

      {actionError !== null && (
        <p className="library-inline-error" role="alert">
          {actionError}
        </p>
      )}

      {filtered !== null && filtered.length === 0 && (
        <section
          aria-labelledby="board-no-matches"
          className="library-state-panel"
        >
          <Search aria-hidden="true" className="library-state-panel__icon" />
          <h2 id="board-no-matches">No matching projects</h2>
          <p>
            {boardState.data.truncated
              ? `Search covers only the listed cards (first ${boardState.data.freshness.cardLimit} per lane). The project may be beyond the visible set — try another name or clear the filters.`
              : "Try another name or file status."}
          </p>
          <button
            className="library-button library-button--secondary"
            type="button"
            onClick={clearFilters}
          >
            Clear filters
          </button>
        </section>
      )}

      <div className="board-columns">
        {stages.map((stage) => {
          const cards = grouped?.get(stage.id) ?? [];
          const color = STAGE_COLORS[stage.id] ?? "#777e93";
          const columnTotal = isFiltered
            ? cards.length
            : (stageCounts.get(stage.id) ?? cards.length);
          const bounded = !isFiltered && columnTotal > cards.length;
          const countLabel = bounded
            ? `${columnTotal} projects in ${stage.name}; showing ${cards.length} in this view`
            : `${columnTotal} projects in ${stage.name}`;
          const isDropTarget = dropStageId === stage.id;
          return (
            <section
              key={stage.id}
              aria-labelledby={`board-column-${stage.id}`}
              className={
                isDropTarget
                  ? "board-column board-column--drop-target"
                  : "board-column"
              }
              style={{ ["--stage-color" as string]: color }}
              data-stage={stage.builtInKey ?? undefined}
              data-drop-target={isDropTarget ? "true" : undefined}
              onDragOver={handleColumnDragOver(stage.id)}
              onDragLeave={handleColumnDragLeave}
              onDrop={handleColumnDrop(stage.id)}
            >
              <header className="board-column__header">
                <span aria-hidden="true" className="board-column__led" />
                <h3 id={`board-column-${stage.id}`}>{stage.name}</h3>
                <span
                  className="board-column__count"
                  aria-label={countLabel}
                  title={countLabel}
                >
                  {bounded ? `${cards.length}/${columnTotal}` : columnTotal}
                </span>
              </header>
              {isDropTarget && (
                <p className="board-column__drop-hint" role="status">
                  Release to move here
                </p>
              )}
              {cards.length === 0 ? (
                <p className="board-column__empty">
                  No projects in {stage.name}.
                </p>
              ) : (
                <ul className="board-cards">
                  {cards.map((project) => (
                    <BoardCard
                      key={project.locationId}
                      project={project}
                      stages={stages}
                      stageName={stage.name}
                      isTerminal={stage.isTerminal}
                      nextStageName={
                        stages.find(
                          (candidate) =>
                            candidate.id === nextStageId(stages, stage.id),
                        )?.name ?? null
                      }
                      updating={updating.has(project.projectFileId)}
                      dragging={draggingId === project.projectFileId}
                      adapter={adapter}
                      onAdvance={() => void advance(project, stage.id)}
                      onDragStart={handleDragStart(project)}
                      onDragEnd={handleDragEnd}
                      onMove={(targetStageId) =>
                        void moveProject(project, targetStageId)
                      }
                      onSaveProgress={(nextPercent) =>
                        void saveProgress(project, nextPercent)
                      }
                    />
                  ))}
                </ul>
              )}
              {bounded && (
                <p className="board-column__limit">
                  Showing first {cards.length} of {columnTotal}.
                </p>
              )}
            </section>
          );
        })}
      </div>

      <p className="board-hint">
        {isFiltered
          ? `${filtered?.length ?? 0} matching ${filtered?.length === 1 ? "project" : "projects"}`
          : `${totalProjects} ${totalProjects === 1 ? "project" : "projects"} on the board`}
        {boardState.data.truncated &&
          (isFiltered
            ? ` · filters search listed cards`
            : ` · first ${boardState.data.freshness.cardLimit} per lane`)}
        {isFiltered && filtered !== null && filtered.length > 0 && (
          <>
            {" · "}
            <button
              className="board-clear"
              type="button"
              onClick={clearFilters}
            >
              Clear filters
            </button>
          </>
        )}
      </p>
    </div>
  );
}

function adjustStageCounts(
  counts: readonly BoardStageCount[],
  fromStageId: string,
  toStageId: string,
): readonly BoardStageCount[] {
  if (fromStageId === toStageId) return counts;
  return counts.map((count) => {
    if (count.stageId === fromStageId) {
      return { ...count, totalCount: Math.max(0, count.totalCount - 1) };
    }
    if (count.stageId === toStageId) {
      return { ...count, totalCount: count.totalCount + 1 };
    }
    return count;
  });
}

function BoardFreshnessLine({
  data,
  refreshing,
  refreshError,
  onRefresh,
}: {
  readonly data: BoardData;
  readonly refreshing: boolean;
  readonly refreshError: boolean;
  readonly onRefresh: () => void;
}) {
  const { freshness } = data;
  const stale = isBoardStale(freshness);
  const generated = formatBoardTime(freshness.generatedAt);
  const lastScan =
    freshness.lastSuccessfulScanAt === null
      ? null
      : formatBoardTime(freshness.lastSuccessfulScanAt);
  const roots =
    freshness.totalRoots > 0 && freshness.scannedRoots < freshness.totalRoots
      ? ` · ${freshness.scannedRoots} of ${freshness.totalRoots} folders scanned`
      : "";
  let message: string;
  if (refreshing) {
    message = "A scan finished. Updating the board…";
  } else if (refreshError) {
    message = `The board could not refresh after a newer scan. Showing data from ${generated}.`;
  } else if (stale) {
    message = `Board data from ${generated} is older than the last completed scan (${lastScan}).`;
  } else if (lastScan === null) {
    message = `Board data ${generated} · no completed scan yet${roots}`;
  } else {
    message = `Board data ${generated} · last scan ${lastScan}${roots}`;
  }
  const state = refreshing
    ? "refreshing"
    : stale || refreshError
      ? "stale"
      : "current";
  return (
    <div className="board-freshness" data-board-freshness={state}>
      <p
        className="board-hint"
        role={state === "current" ? undefined : "status"}
      >
        {message}
      </p>
      {(stale || refreshError) && !refreshing && (
        <button className="board-clear" type="button" onClick={onRefresh}>
          Refresh board
        </button>
      )}
    </div>
  );
}

function useMemoFiltered(
  boardState: BoardState,
  searchDraft: string,
  presence: BoardPresence | null,
) {
  return useMemo(() => {
    if (boardState.kind !== "ready") return null;
    return filterBoardProjects(boardState.data.projects, searchDraft, presence);
  }, [boardState, searchDraft, presence]);
}

function useMemoGrouped(
  boardState: BoardState,
  filtered: ReturnType<typeof filterBoardProjects> | null,
) {
  return useMemo(() => {
    if (boardState.kind !== "ready" || filtered === null) return null;
    return groupBoardProjects(boardState.data.stages, filtered);
  }, [boardState, filtered]);
}

function BoardCard({
  project,
  stages,
  stageName,
  isTerminal,
  nextStageName,
  updating,
  dragging,
  adapter,
  onAdvance,
  onDragStart,
  onDragEnd,
  onMove,
  onSaveProgress,
}: {
  readonly project: BoardProject;
  readonly stages: readonly BoardStage[];
  readonly stageName: string;
  readonly isTerminal: boolean;
  readonly nextStageName: string | null;
  readonly updating: boolean;
  readonly dragging: boolean;
  readonly adapter: BoardAdapter;
  readonly onAdvance: () => void;
  readonly onDragStart: (event: DragEvent) => void;
  readonly onDragEnd: () => void;
  readonly onMove: (targetStageId: string) => void;
  readonly onSaveProgress: (nextPercent: number) => void;
}) {
  const [noteOpen, setNoteOpen] = useState(false);
  const notePanelId = `board-note-${project.locationId}`;
  const [journalOpen, setJournalOpen] = useState(false);
  const journalPanelId = `board-journal-${project.locationId}`;
  const segments = progressSegments(project.progressPercent);
  const progressLabel =
    project.progressPercent === null
      ? "Progress not set"
      : `Progress ${project.progressPercent} percent`;
  const moveSelectId = `board-move-${project.locationId}`;

  return (
    <li
      className={dragging ? "board-card board-card--dragging" : "board-card"}
      data-presence={project.presence}
      data-dragging={dragging ? "true" : undefined}
      draggable={!updating}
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
        <p className="board-card__meta" title={project.relativePath}>
          {formatBoardMeta(project)}
        </p>
        <p className="board-card__presence">
          <span
            className={`library-presence library-presence--${project.presence}`}
          >
            {project.presence === "present" ? "Present" : "Missing"}
          </span>
          <span className="board-card__stage">in {stageName}</span>
        </p>
        <div className="board-progress" role="img" aria-label={progressLabel}>
          {segments.map((filled, index) => (
            <span
              key={index}
              aria-hidden="true"
              className={
                filled
                  ? "board-progress__segment board-progress__segment--filled"
                  : "board-progress__segment"
              }
            />
          ))}
        </div>
        <label className="board-card__field" htmlFor={moveSelectId}>
          <span>Move {project.fileName} to stage</span>
          <select
            id={moveSelectId}
            value={project.stageId}
            disabled={updating}
            onChange={(event) => {
              if (event.target.value !== project.stageId) {
                onMove(event.target.value);
              }
            }}
          >
            {stages.map((stage) => (
              <option key={stage.id} value={stage.id}>
                {stage.name}
              </option>
            ))}
          </select>
        </label>
        <ProgressEditor
          key={`${project.projectFileId}-${project.progressPercent ?? "unset"}`}
          project={project}
          updating={updating}
          onSaveProgress={onSaveProgress}
        />
        {isTerminal ? (
          <Link
            className="library-button library-button--secondary board-card__action"
            to={`/project/${encodeURIComponent(project.projectFileId)}`}
            aria-describedby={`board-card-${project.locationId}`}
          >
            Open project
            <AppIcon icon={ArrowRight} size="small" />
          </Link>
        ) : (
          <button
            className="library-button library-button--secondary board-card__action"
            disabled={updating || nextStageName === null}
            type="button"
            onClick={onAdvance}
            aria-describedby={`board-card-${project.locationId}`}
          >
            {updating ? "Moving…" : `Advance to ${nextStageName ?? stageName}`}
            <AppIcon icon={ArrowRight} size="small" />
          </button>
        )}
        {!isTerminal && (
          <Link
            className="library-button library-button--secondary board-card__action"
            to={`/project/${encodeURIComponent(project.projectFileId)}`}
            aria-describedby={`board-card-${project.locationId}`}
          >
            Open project
          </Link>
        )}
        {!isTerminal && (
          <Link
            className="library-button library-button--secondary board-card__action"
            to={`/project/${encodeURIComponent(project.projectFileId)}`}
            aria-describedby={`board-card-${project.locationId}`}
          >
            Open project
            <AppIcon icon={ArrowRight} size="small" />
          </Link>
        )}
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
  updating,
  onSaveProgress,
}: {
  readonly project: BoardProject;
  readonly updating: boolean;
  readonly onSaveProgress: (nextPercent: number) => void;
}) {
  const progressInputId = `board-progress-${project.locationId}`;
  const progressErrorId = `board-progress-error-${project.locationId}`;
  const [draft, setDraft] = useState(
    project.progressPercent === null ? "" : String(project.progressPercent),
  );
  const [progressError, setProgressError] = useState<string | null>(null);

  const submitProgress = (event: React.FormEvent<HTMLFormElement>) => {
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
    onSaveProgress(next);
  };

  return (
    <form
      className="board-card__field board-card__progress"
      noValidate
      onSubmit={submitProgress}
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
          disabled={updating}
          aria-invalid={progressError !== null}
          aria-describedby={
            progressError !== null ? progressErrorId : undefined
          }
          onChange={(event) => setDraft(event.target.value)}
        />
        <button
          className="library-button library-button--secondary board-card__progress-save"
          disabled={updating}
          type="submit"
        >
          {updating ? "Saving…" : "Save"}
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
