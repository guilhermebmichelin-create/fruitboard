import { Cover } from "./Cover";
import { stripReadings, stripQualifier } from "../library/projectStripModel";
import { useEffect, useLayoutEffect, useRef, useState, type Ref } from "react";
import {
  captureScrollSnapshot,
  restoreScrollSnapshot,
  useShellSession,
} from "./shellSession";
import { Link } from "react-router";
import {
  displayBoardStageLabel,
  type BoardAdapter,
  type BoardData,
  type BoardProject,
} from "../board/contracts";
import {
  FolderIcon,
  LibrarySpinesIcon,
  BoardColumnsIcon,
  PluginsPlugIcon,
} from "../icons";
import { Instrument } from "./Instrument";

function Arrow() {
  return (
    <svg
      aria-hidden="true"
      width="18"
      height="18"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.6"
    >
      <path d="M5 19 19 5M6 5h13v13" />
    </svg>
  );
}

const shortDate = new Intl.DateTimeFormat("en-US", {
  month: "short",
  day: "numeric",
});
function ProjectRow({
  project,
  label,
  showFolder,
  returnRef,
  remember,
}: {
  project: BoardProject;
  label: string | undefined;
  showFolder: boolean;
  returnRef: Ref<HTMLAnchorElement> | undefined;
  remember: (locationId: string) => void;
}) {
  const date = new Date(project.modifiedAt);
  const folder = showFolder
    ? project.relativePath.split(/[\\/]/).slice(0, -1).join("/")
    : "";
  const tempo = stripReadings(project.compactFacts, project.bpm)[0];
  const qualifier = stripQualifier(project.compactFacts);
  return (
    <li>
      <Link
        className="recent-row"
        ref={returnRef}
        onClick={() => remember(project.locationId)}
        to={`/project/${encodeURIComponent(project.projectFileId)}?location=${encodeURIComponent(project.locationId)}`}
      >
        <Cover id={project.projectFileId} />
        <span className="recent-identity">
          <bdi>{project.fileName}</bdi>
          <small>
            <bdi>
              {project.rootDisplayName}
              {folder && " / " + folder}
            </bdi>{" "}
            · <bdi>{label}</bdi>
            {project.presence === "missing" && (
              <strong className="file-warning"> · Missing</strong>
            )}
            {qualifier && <> · {qualifier}</>}
          </small>
        </span>
        <span className="recent-tempo" title={qualifier}>
          {tempo?.value == null || tempo.seal === "unverified"
            ? "—"
            : `${tempo.seal === "inferred" ? "≈" : ""}${tempo.value} bpm`}
        </span>
        <span className="recent-date">
          {Number.isNaN(date.valueOf()) ? "—" : shortDate.format(date)}
        </span>
        <Arrow />
      </Link>
    </li>
  );
}

const pageSize = 5;

function ProjectDesk({ data }: { data: BoardData }) {
  const shell = useShellSession();
  const [saved] = useState(() => {
    if (!shell || shell.navigation.navigationType !== "POP") return null;
    const entry = shell.session.home;
    return entry?.entryKey === shell.navigation.key ? entry : null;
  });
  const [stageId, setStageId] = useState(
    data.stages.find((stage) => stage.id === saved?.stageId)?.id ?? null,
  );
  const [favorites, setFavorites] = useState(saved?.favorites ?? false);
  const [limit, setLimit] = useState(saved?.limit ?? pageSize);
  const returnRef = useRef<HTMLAnchorElement>(null);
  useLayoutEffect(() => {
    if (!saved || !returnRef.current) return;
    if (
      document.activeElement !== document.body &&
      document.activeElement?.id !== "page-title"
    )
      return;
    restoreScrollSnapshot(saved.scroll);
    returnRef.current.focus({ preventScroll: true });
  }, [saved]);
  function remember(locationId: string) {
    if (!shell) return;
    shell.session.setHome({
      entryKey: shell.navigation.key,
      stageId,
      favorites,
      limit,
      locationId,
      scroll: captureScrollSnapshot(),
    });
  }
  function selectFavorites(next: boolean) {
    setLimit(pageSize);
    setFavorites(next);
  }
  const stages = data.stages.map((stage) => ({
    ...stage,
    label: displayBoardStageLabel(stage, data.stages),
    count: data.counts.find((c) => c.stageId === stage.id)?.totalCount ?? 0,
  }));
  const labels = new Map(stages.map((stage) => [stage.id, stage.label]));
  const names = new Map<string, number>();
  for (const project of data.projects) {
    names.set(project.fileName, (names.get(project.fileName) ?? 0) + 1);
  }
  const projects = data.projects
    .filter(
      (p) =>
        (stageId === null || p.stageId === stageId) &&
        (!favorites || p.isFavorite),
    )
    .sort((a, b) => Date.parse(b.modifiedAt) - Date.parse(a.modifiedAt));
  return (
    <div className="workspace-grid">
      <section className="desk-files" aria-labelledby="recent-title">
        <div className="desk-title">
          <h2 id="recent-title">
            {stageId === null ? (
              "Recent projects"
            ) : (
              <bdi>{labels.get(stageId)}</bdi>
            )}
          </h2>
          <div
            className="desk-switch"
            role="group"
            aria-label="project selection"
          >
            <button
              type="button"
              aria-pressed={!favorites}
              onClick={() => selectFavorites(false)}
            >
              All
            </button>
            <button
              type="button"
              aria-pressed={favorites}
              onClick={() => selectFavorites(true)}
            >
              Favorites
            </button>
          </div>
        </div>
        {data.truncated && (
          <p className="desk-note">
            Sorted by last edit within the first {data.freshness.cardLimit}{" "}
            entries per stage.
          </p>
        )}
        {projects.length > 0 ? (
          <ul>
            {projects.slice(0, limit).map((p) => (
              <ProjectRow
                key={p.locationId}
                project={p}
                label={labels.get(p.stageId)}
                showFolder={(names.get(p.fileName) ?? 0) > 1}
                returnRef={
                  p.locationId === saved?.locationId ? returnRef : undefined
                }
                remember={remember}
              />
            ))}
          </ul>
        ) : (
          <div className="desk-empty" role="status">
            <FolderIcon />
            <p>
              {favorites
                ? "No favorites in this selection."
                : "No projects in this stage."}
            </p>
            <button
              type="button"
              onClick={() => {
                setStageId(null);
                selectFavorites(false);
              }}
            >
              Show all stages
            </button>
          </div>
        )}
        {projects.length > pageSize && (
          <div className="desk-more">
            <span role="status">
              {Math.min(projects.length, limit)} of {projects.length}
            </span>
            <button
              type="button"
              className="shallow-key"
              onClick={() =>
                setLimit(limit < projects.length ? limit + pageSize : pageSize)
              }
            >
              {limit < projects.length ? "Show more" : "Show fewer"}
            </button>
          </div>
        )}
      </section>
      <section className="desk-stages" aria-labelledby="stages-title">
        <div className="desk-title">
          <h2 id="stages-title">Production stages</h2>
          <Link to="/board">
            Open board <Arrow />
          </Link>
        </div>
        <div className="folder-stack">
          {stages.map((stage, i) => (
            <button
              type="button"
              className="stage-folder"
              key={stage.id}
              data-stage={stage.builtInKey}
              aria-pressed={stage.id === stageId}
              onClick={() => {
                setLimit(pageSize);
                setStageId(stage.id === stageId ? null : stage.id);
              }}
            >
              <span className="folder-index">
                {String(i + 1).padStart(2, "0")}
              </span>
              <bdi>{stage.label}</bdi>
              <span className="folder-count">{stage.count}</span>
            </button>
          ))}
        </div>
      </section>
    </div>
  );
}

const shortcuts = [
  {
    title: "Production board",
    path: "/board",
    icon: BoardColumnsIcon,
    copy: "Track progress from idea to final mix.",
  },
  {
    title: "Plugin explorer",
    path: "/library?view=plugins",
    icon: PluginsPlugIcon,
    copy: "Find projects that use a plugin.",
  },
  {
    title: "Project folders",
    path: "/preferences",
    icon: FolderIcon,
    copy: "Choose which folders to scan.",
  },
];

export function HomePage({ adapter }: { adapter: BoardAdapter | undefined }) {
  const [snapshot, setSnapshot] = useState<BoardData | null | "error">(null);
  const [attempt, setAttempt] = useState(0);
  useEffect(() => {
    if (!adapter) return;
    let live = true;
    void adapter.getBoard().then(
      (data) => {
        if (live) setSnapshot(data);
      },
      () => {
        if (live) setSnapshot("error");
      },
    );
    return () => {
      live = false;
    };
  }, [adapter, attempt]);
  const data = snapshot === "error" ? null : snapshot;
  const hasProjects = data !== null && data.totalProjects > 0;
  const setup = data?.freshness.totalRoots === 0;
  return (
    <div className="workspace-home" data-shell-state="initial">
      <section className="studio" aria-labelledby="home-state-title">
        <div className="studio-content">
          <p className="technical-label">
            <span className="signal-dots" aria-hidden="true" />
            Local workspace
          </p>
          <h2 id="home-state-title">Studio overview</h2>
          {hasProjects ? (
            <dl className="studio-stats">
              <div>
                <dt>{data.totalProjects === 1 ? "Project" : "Projects"}</dt>
                <dd>{data.totalProjects}</dd>
              </div>
              <div>
                <dt>{data.stages.length === 1 ? "Stage" : "Stages"}</dt>
                <dd>{data.stages.length}</dd>
              </div>
              <div>
                <dt>
                  {data.freshness.totalRoots === 1 ? "Folder" : "Folders"}
                </dt>
                <dd>{data.freshness.totalRoots}</dd>
              </div>
            </dl>
          ) : (
            <p className="studio-copy">
              {setup
                ? "Choose a folder with FL Studio projects. Scan it in the library to start organizing your tracks."
                : data
                  ? "Scan a project folder in the library to see your tracks here."
                  : "Browse your FL Studio projects, check their details and track each stage of production."}
            </p>
          )}
          <div className="studio-actions">
            <Link
              className={
                setup ? "studio-link" : "studio-link studio-link--primary"
              }
              to="/library"
            >
              <LibrarySpinesIcon />
              open library
            </Link>
            <Link
              className={
                setup ? "studio-link studio-link--primary" : "studio-link"
              }
              to="/preferences"
            >
              <FolderIcon />
              manage folders
            </Link>
          </div>
        </div>
        <Instrument />
      </section>
      {snapshot === "error" && (
        <p className="desk-note" role="alert">
          Project summary unavailable.{" "}
          <button
            type="button"
            onClick={() => {
              setSnapshot(null);
              setAttempt((x) => x + 1);
            }}
          >
            Reload summary
          </button>
        </p>
      )}
      {hasProjects ? (
        <ProjectDesk data={data} />
      ) : (
        <section aria-labelledby="shortcuts-title">
          <div className="desk-title">
            <h2 id="shortcuts-title">Quick access</h2>
          </div>
          <div className="workspace-shortcuts">
            {shortcuts.map(({ title, path, icon: Icon, copy }, i) => (
              <Link key={path} to={path}>
                <span className="shortcut-icon">
                  <Icon />
                </span>
                <span className="shortcut-number">0{i + 1}</span>
                <Arrow />
                <h3>{title}</h3>
                <p>{copy}</p>
              </Link>
            ))}
          </div>
        </section>
      )}
    </div>
  );
}
