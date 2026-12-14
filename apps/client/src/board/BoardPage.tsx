import { ArrowRight, FolderOpen, Search } from "lucide-react";
import { useEffect, useMemo, useState, type DragEvent } from "react";
import { Link } from "react-router";
import { AppIcon } from "../app/AppIcon";
import {
  filterBoardProjects,
  formatBoardMeta,
  formatBoardTime,
  groupBoardProjects,
  isBoardStale,
  nextStageId,
  progressSegments,
  type BoardAdapter,
  type BoardData,
  type BoardPresence,
  type BoardProject,
  type BoardStageCount,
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

function ConnectedBoardPage({ adapter }: { readonly adapter: BoardAdapter }) {
  const [boardState, setBoardState] = useState<BoardState>({ kind: "loading" });
  const [searchDraft, setSearchDraft] = useState("");
  const [presence, setPresence] = useState<BoardPresence | null>(null);
  const [attempt, setAttempt] = useState(0);
  const [actionError, setActionError] = useState<string | null>(null);
  const [updating, setUpdating] = useState<ReadonlySet<string>>(new Set());
  const [draggingId, setDraggingId] = useState<string | null>(null);
  const [dropStageId, setDropStageId] = useState<string | null>(null);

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

  const filtered = useMemo(() => {
    if (boardState.kind !== "ready") return null;
    return filterBoardProjects(boardState.data.projects, searchDraft, presence);
  }, [boardState, searchDraft, presence]);

  const grouped = useMemo(() => {
    if (boardState.kind !== "ready" || filtered === null) return null;
    return groupBoardProjects(boardState.data.stages, filtered);
  }, [boardState, filtered]);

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
    if (!boardState.data.stages.some((stage) => stage.id === targetStageId)) {
      return;
    }
    setUpdating((current) => new Set(current).add(project.projectFileId));
    setActionError(null);
    try {
      const updated = await adapter.setStage(
        project.projectFileId,
        targetStageId,
      );
      // The mutation reply is the single-card lookup result, so the bounded
      // snapshot refreshes even when the moved card sits beyond the visible
      // per-lane page.
      setBoardState((current) => {
        if (current.kind !== "ready") return current;
        const counts = adjustStageCounts(
          current.data.counts,
          project.stageId,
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
    } catch {
      setActionError("The project could not be moved. Try again.");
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
          Add and scan a folder to discover projects. New projects start in
          ideia and stay visible even when their file is missing.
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
          <p>Try another name or file status.</p>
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
              data-stage={stage.builtInKey}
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
                      onAdvance={() => void advance(project, stage.id)}
                      onDragStart={handleDragStart(project)}
                      onDragEnd={handleDragEnd}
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

function BoardCard({
  project,
  stageName,
  isTerminal,
  nextStageName,
  updating,
  dragging,
  onAdvance,
  onDragStart,
  onDragEnd,
}: {
  readonly project: BoardProject;
  readonly stageName: string;
  readonly isTerminal: boolean;
  readonly nextStageName: string | null;
  readonly updating: boolean;
  readonly dragging: boolean;
  readonly onAdvance: () => void;
  readonly onDragStart: (event: DragEvent) => void;
  readonly onDragEnd: () => void;
}) {
  const segments = progressSegments(project.progressPercent);
  const progressLabel =
    project.progressPercent === null
      ? "Progress not set"
      : `Progress ${project.progressPercent} percent`;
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
        {isTerminal ? (
          <Link
            className="library-button library-button--secondary board-card__action"
            to="/library"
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
      </article>
    </li>
  );
}
