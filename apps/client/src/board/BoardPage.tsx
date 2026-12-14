import { ArrowRight, FolderOpen, Search } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { Link } from "react-router";
import { AppIcon } from "../app/AppIcon";
import {
  filterBoardProjects,
  formatBoardMeta,
  groupBoardProjects,
  nextStageId,
  progressSegments,
  type BoardAdapter,
  type BoardData,
  type BoardPresence,
  type BoardProject,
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
  | { readonly kind: "ready"; readonly data: BoardData };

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

  useEffect(() => {
    let active = true;
    void adapter.getBoard().then(
      (data) => {
        if (active) setBoardState({ kind: "ready", data });
      },
      () => {
        if (active) setBoardState({ kind: "error" });
      },
    );
    return () => {
      active = false;
    };
  }, [adapter, attempt]);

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
    boardState.kind === "ready" ? boardState.data.projects.length : 0;

  const advance = async (project: BoardProject, stageId: string) => {
    const stages = boardState.kind === "ready" ? boardState.data.stages : [];
    const next = nextStageId(stages, stageId);
    if (next === null) return;
    setUpdating((current) => new Set(current).add(project.projectFileId));
    setActionError(null);
    try {
      const updated = await adapter.setStage(project.projectFileId, next);
      setBoardState((current) =>
        current.kind === "ready"
          ? {
              kind: "ready",
              data: {
                ...current.data,
                projects: current.data.projects.map((item) =>
                  item.projectFileId === updated.projectFileId ? updated : item,
                ),
              },
            }
          : current,
      );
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

  const clearFilters = () => {
    setSearchDraft("");
    setPresence(null);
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
          return (
            <section
              key={stage.id}
              aria-labelledby={`board-column-${stage.id}`}
              className="board-column"
              style={{ ["--stage-color" as string]: color }}
              data-stage={stage.builtInKey}
            >
              <header className="board-column__header">
                <span aria-hidden="true" className="board-column__led" />
                <h3 id={`board-column-${stage.id}`}>{stage.name}</h3>
                <span
                  className="board-column__count"
                  aria-label={`${cards.length} projects in ${stage.name}`}
                >
                  {cards.length}
                </span>
              </header>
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
                      onAdvance={() => void advance(project, stage.id)}
                    />
                  ))}
                </ul>
              )}
            </section>
          );
        })}
      </div>

      <p className="board-hint">
        {isFiltered
          ? `${filtered?.length ?? 0} matching ${filtered?.length === 1 ? "project" : "projects"}`
          : `${totalProjects} ${totalProjects === 1 ? "project" : "projects"} on the board`}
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

function BoardCard({
  project,
  stageName,
  isTerminal,
  nextStageName,
  updating,
  onAdvance,
}: {
  readonly project: BoardProject;
  readonly stageName: string;
  readonly isTerminal: boolean;
  readonly nextStageName: string | null;
  readonly updating: boolean;
  readonly onAdvance: () => void;
}) {
  const segments = progressSegments(project.progressPercent);
  const progressLabel =
    project.progressPercent === null
      ? "Progress not set"
      : `Progress ${project.progressPercent} percent`;
  return (
    <li className="board-card" data-presence={project.presence}>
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
