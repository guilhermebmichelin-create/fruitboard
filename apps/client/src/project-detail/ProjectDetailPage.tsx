import { useEffect, useRef, useState } from "react";
import { Link, useParams } from "react-router";
import {
  boardStageDisplayName,
  formatBoardTime,
  isBoardStale,
  nextStageId,
  progressSegments,
  type BoardAdapter,
  type BoardProject,
  type ProjectDetailData,
  type ProjectNote,
} from "../board/contracts";
import {
  LibraryAdapterError,
  type LibraryErrorCode,
  type LibraryScanAdapter,
  type ProjectOpenAction,
  type PublishedFileLocation,
} from "../library/contracts";
import { openActionErrorMessage } from "../library/openActions";
import { ProjectAnalysisAction } from "../library/ProjectAnalysisAction";
import {
  FACT_LABELS,
  formatProjectFact,
  type ProjectDetails,
} from "../library/projectDetails";
import { ProjectDetailCorner, ProjectDetailGlyph } from "./icons";
import {
  aggregatePlugins,
  aggregateSamples,
  formatVersionSize,
  orderedVersions,
  presenceSummary,
  referenceCountLabel,
  stagePosition,
} from "./projectDetail";

type DetailState =
  | { readonly kind: "loading" }
  | { readonly kind: "not-found" }
  | { readonly kind: "error" }
  | { readonly kind: "ready"; readonly data: ProjectDetailData };

type SectionState =
  | { readonly kind: "loading" }
  | { readonly kind: "error" }
  | { readonly kind: "ready"; readonly details: ProjectDetails };

type NoteState =
  | { readonly kind: "loading" }
  | { readonly kind: "error" }
  | { readonly kind: "ready"; readonly note: ProjectNote };

type OpenActionState =
  | { readonly kind: "idle" }
  | { readonly kind: "pending"; readonly action: ProjectOpenAction }
  | { readonly kind: "done"; readonly action: ProjectOpenAction }
  | {
      readonly kind: "error";
      readonly action: ProjectOpenAction;
      readonly code: LibraryErrorCode;
    };

const SECTION_IDS = [
  "metadata",
  "versions",
  "dependencies",
  "tasks",
  "timeline",
] as const;
type SectionId = (typeof SECTION_IDS)[number];

function errorCode(error: unknown): string {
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

function openRecordFor(
  project: BoardProject,
): Pick<
  PublishedFileLocation,
  "rootId" | "locationId" | "byteSize" | "modifiedAt"
> {
  return {
    rootId: project.rootId,
    locationId: project.locationId,
    byteSize: project.byteSize,
    modifiedAt: project.modifiedAt,
  };
}

function libraryRecordFor(project: BoardProject): PublishedFileLocation {
  return {
    projectFileId: project.projectFileId,
    locationId: project.locationId,
    rootId: project.rootId,
    rootDisplayName: project.rootDisplayName,
    rootCanonicalPath: "",
    fileName: project.fileName,
    relativePath: project.relativePath,
    byteSize: project.byteSize,
    modifiedAt: project.modifiedAt,
    presence: project.presence,
  };
}

export function ProjectDetailPage({
  boardAdapter,
  libraryAdapter,
}: {
  readonly boardAdapter: BoardAdapter | undefined;
  readonly libraryAdapter: LibraryScanAdapter | undefined;
}) {
  const params = useParams<{ readonly projectId: string }>();
  const projectId = params.projectId ?? "";

  if (boardAdapter === undefined) {
    return (
      <section
        aria-labelledby="project-detail-disabled-title"
        className="state-panel state-panel--empty project-detail-state"
        data-project-detail-state="disabled"
      >
        <p className="eyebrow">Project</p>
        <h2 id="project-detail-disabled-title">
          The project detail is not connected
        </h2>
        <p className="state-panel__description">
          Project Detail needs the desktop adapter. Open the Library to keep
          browsing committed projects.
        </p>
        <Link className="inline-action" to="/library">
          Open Library
        </Link>
      </section>
    );
  }
  return (
    <ConnectedProjectDetailPage
      boardAdapter={boardAdapter}
      libraryAdapter={libraryAdapter}
      projectId={projectId}
    />
  );
}

function ConnectedProjectDetailPage({
  boardAdapter,
  libraryAdapter,
  projectId,
}: {
  readonly boardAdapter: BoardAdapter;
  readonly libraryAdapter: LibraryScanAdapter | undefined;
  readonly projectId: string;
}) {
  const [detailState, setDetailState] = useState<DetailState>({
    kind: "loading",
  });
  const [detailAttempt, setDetailAttempt] = useState(0);
  const [refreshing, setRefreshing] = useState(false);
  const [refreshFailed, setRefreshFailed] = useState(false);
  const [currentLocationId, setCurrentLocationId] = useState<string | null>(
    null,
  );
  const [announcement, setAnnouncement] = useState("");

  useEffect(() => {
    let active = true;
    const load = async (): Promise<ProjectDetailData> => {
      if (boardAdapter.getProjectDetail !== undefined) {
        return boardAdapter.getProjectDetail(projectId);
      }
      const board = await boardAdapter.getBoard();
      const project = board.projects.find(
        (entry) => entry.projectFileId === projectId,
      );
      if (project === undefined) throw new LibraryAdapterError("not_found");
      return {
        project,
        versions: board.projects.filter(
          (entry) => entry.projectFileId === projectId,
        ),
        stages: board.stages,
        freshness: board.freshness,
      };
    };
    void load().then(
      (data) => {
        if (!active) return;
        setCurrentLocationId(data.project.locationId);
        setRefreshing(false);
        setRefreshFailed(false);
        setDetailState({ kind: "ready", data });
      },
      (error: unknown) => {
        if (!active) return;
        setRefreshing(false);
        setDetailState((current) => {
          if (current.kind === "ready")
            return { ...current, data: current.data };
          return errorCode(error) === "not_found"
            ? { kind: "not-found" }
            : { kind: "error" };
        });
        setRefreshFailed((failed) => failed || detailState.kind !== "ready");
      },
    );
    return () => {
      active = false;
    };
    // detailState is read only for the refresh-failure fallback; attempts
    // and identity intentionally drive the read.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [boardAdapter, detailAttempt, projectId]);

  if (projectId === "") {
    return <ProjectDetailNotFound />;
  }

  if (detailState.kind === "loading") {
    return (
      <section
        aria-busy="true"
        aria-labelledby="project-detail-loading-title"
        className="project-detail-page project-detail-page--loading"
        data-project-detail-state="loading"
      >
        <p className="eyebrow">Project</p>
        <h2 id="project-detail-loading-title">Loading project</h2>
        <p role="status">Reading project and sections…</p>
      </section>
    );
  }

  if (detailState.kind === "not-found") {
    return <ProjectDetailNotFound />;
  }

  if (detailState.kind === "error") {
    return (
      <section
        aria-labelledby="project-detail-error-title"
        className="project-detail-page project-detail-page--error"
        data-project-detail-state="error"
      >
        <p className="eyebrow">Project</p>
        <h2 id="project-detail-error-title">Project unavailable</h2>
        <p role="alert">The project could not be read safely.</p>
        <button
          className="library-button library-button--primary"
          onClick={() => {
            setDetailState({ kind: "loading" });
            setDetailAttempt((count) => count + 1);
          }}
          type="button"
        >
          Try again
        </button>
      </section>
    );
  }

  const { data } = detailState;
  const selectedLocationId = currentLocationId ?? data.project.locationId;
  const currentEntry =
    data.versions.find((entry) => entry.locationId === selectedLocationId) ??
    data.project;

  const rootStage = data.stages.find(
    (entry) => entry.id === data.project.stageId,
  );

  return (
    <div
      className="project-detail-page"
      data-project-detail-state="populated"
      data-stage={rootStage?.builtInKey ?? undefined}
    >
      <p aria-live="polite" className="library-visually-hidden" role="status">
        {announcement}
      </p>
      <ProjectDetailHeader
        boardAdapter={boardAdapter}
        data={data}
        currentEntry={currentEntry}
        libraryAdapter={libraryAdapter}
        refreshing={refreshing}
        refreshFailed={refreshFailed}
        onAdvance={(updated) => {
          setDetailState((current) =>
            current.kind === "ready"
              ? {
                  ...current,
                  data: {
                    ...current.data,
                    project: updated,
                    versions: current.data.versions.map((entry) =>
                      entry.locationId === updated.locationId ? updated : entry,
                    ),
                  },
                }
              : current,
          );
          setAnnouncement(`${updated.fileName} moved.`);
        }}
        onRefresh={() => {
          setRefreshing(true);
          setRefreshFailed(false);
          setDetailAttempt((count) => count + 1);
        }}
      />
      <ProjectDetailSections
        key={data.project.projectFileId}
        boardAdapter={boardAdapter}
        data={data}
        currentEntry={currentEntry}
        libraryAdapter={libraryAdapter}
        onSelectCurrent={(entry) => {
          setCurrentLocationId(entry.locationId);
          setAnnouncement(`${entry.fileName} is now the current file.`);
        }}
      />
    </div>
  );
}

function ProjectDetailNotFound() {
  return (
    <section
      aria-labelledby="project-detail-not-found-title"
      className="project-detail-page project-detail-page--error"
      data-project-detail-state="not-found"
    >
      <p className="eyebrow">Project</p>
      <h2 id="project-detail-not-found-title">Project not found</h2>
      <p>
        That project is not available. It may have been removed by a later scan.
      </p>
      <Link className="inline-action" to="/board">
        Open Board
      </Link>{" "}
      <Link className="inline-action" to="/library">
        Open Library
      </Link>
    </section>
  );
}

function SectionFrame({
  id,
  title,
  glyph,
  count,
  tone,
  children,
}: {
  readonly id: SectionId;
  readonly title: string;
  readonly glyph:
    "metadata" | "versions" | "dependencies" | "tasks" | "timeline";
  readonly count?: string | undefined;
  readonly tone?: "danger" | "warning" | undefined;
  readonly children: React.ReactNode;
}) {
  return (
    <section
      aria-labelledby={`project-detail-${id}-title`}
      className="project-detail-section"
    >
      <header className="project-detail-section__header">
        <h2 id={`project-detail-${id}-title`} tabIndex={-1}>
          <ProjectDetailGlyph kind={glyph} />
          {title}
          {count !== undefined && (
            <span className="project-detail-section__count">{count}</span>
          )}
        </h2>
        <ProjectDetailCorner tone={tone} />
      </header>
      {children}
    </section>
  );
}

function focusSection(id: SectionId) {
  const heading = document.getElementById(`project-detail-${id}-title`);
  if (heading === null) return;
  heading.scrollIntoView?.({ block: "start" });
  heading.focus({ preventScroll: true });
}

function ProjectDetailHeader({
  boardAdapter,
  data,
  currentEntry,
  libraryAdapter,
  refreshing,
  refreshFailed,
  onAdvance,
  onRefresh,
}: {
  readonly boardAdapter: BoardAdapter;
  readonly data: ProjectDetailData;
  readonly currentEntry: BoardProject;
  readonly libraryAdapter: LibraryScanAdapter | undefined;
  readonly refreshing: boolean;
  readonly refreshFailed: boolean;
  readonly onAdvance: (project: BoardProject) => void;
  readonly onRefresh: () => void;
}) {
  const { project, stages, freshness } = data;
  const stage = stages.find((entry) => entry.id === project.stageId);
  const stageName =
    stage === undefined ? "Unknown stage" : boardStageDisplayName(stage);
  const position = stagePosition(stages, project.stageId);
  const nextId = stage === undefined ? null : nextStageId(stages, stage.id);
  const nextStage = stages.find((entry) => entry.id === nextId);
  const [openState, setOpenState] = useState<OpenActionState>({ kind: "idle" });
  const [stagePending, setStagePending] = useState(false);
  const [stageError, setStageError] = useState<string | null>(null);
  const [sourceEligible, setSourceEligible] = useState<boolean | null>(null);
  const openBusy = useRef(false);

  useEffect(() => {
    let active = true;
    if (libraryAdapter === undefined) {
      return;
    }
    void libraryAdapter
      .listScanStatuses()
      .then((statuses) => {
        if (!active) return;
        const status = statuses.find(
          (entry) => entry.root.id === currentEntry.rootId,
        );
        setSourceEligible(
          status === undefined
            ? null
            : status.root.enabled && status.root.mode === "localNtfs",
        );
      })
      .catch(() => {
        if (active) setSourceEligible(null);
      });
    return () => {
      active = false;
    };
  }, [libraryAdapter, currentEntry.rootId]);

  const segments = progressSegments(project.progressPercent);
  const progressLabel =
    project.progressPercent === null
      ? "Progress not set"
      : `Progress ${project.progressPercent} percent`;

  const openMethodMissing =
    libraryAdapter?.openInFlStudio === undefined ||
    libraryAdapter?.openContainingFolder === undefined;
  const openDisabledReason =
    currentEntry.presence === "missing"
      ? "missing"
      : sourceEligible === false
        ? "ineligible"
        : openMethodMissing
          ? "unavailable"
          : null;
  const openDisabled =
    openDisabledReason !== null || openState.kind === "pending";

  const submitOpen = async (action: ProjectOpenAction) => {
    if (
      openBusy.current ||
      openDisabledReason !== null ||
      libraryAdapter === undefined
    )
      return;
    openBusy.current = true;
    setOpenState({ kind: "pending", action });
    try {
      const result =
        action === "flStudio"
          ? await libraryAdapter.openInFlStudio?.(openRecordFor(currentEntry))
          : await libraryAdapter.openContainingFolder?.(
              openRecordFor(currentEntry),
            );
      setOpenState(
        result?.action === action
          ? { kind: "done", action }
          : { kind: "error", action, code: "internal" },
      );
    } catch (error) {
      setOpenState({
        kind: "error",
        action,
        code: error instanceof LibraryAdapterError ? error.code : "internal",
      });
    } finally {
      openBusy.current = false;
    }
  };

  const advance = async () => {
    if (nextId === null || stagePending) return;
    setStagePending(true);
    setStageError(null);
    try {
      const updated = await boardAdapter.setStage(
        project.projectFileId,
        nextId,
      );
      onAdvance(updated);
    } catch {
      setStageError("The project could not be moved. Try again.");
    } finally {
      setStagePending(false);
    }
  };

  const stale = isBoardStale(freshness);
  const generated = formatBoardTime(freshness.generatedAt);
  const lastScan =
    freshness.lastSuccessfulScanAt === null
      ? null
      : formatBoardTime(freshness.lastSuccessfulScanAt);
  const partial =
    freshness.totalRoots > 0 && freshness.scannedRoots < freshness.totalRoots
      ? ` · ${freshness.scannedRoots} of ${freshness.totalRoots} folders scanned`
      : "";
  const freshnessMessage = refreshing
    ? "Updating project…"
    : refreshFailed
      ? `Refresh failed. Showing project from ${generated}.`
      : stale
        ? "Newer scan available."
        : lastScan === null
          ? `Board ${generated} · no completed scan yet${partial}`
          : `Board ${generated} · Scan ${lastScan}${partial}`;

  return (
    <section
      aria-labelledby="project-detail-title"
      className="project-detail-header"
      data-stage={stage?.builtInKey ?? undefined}
    >
      <div className="project-detail-header__corner" aria-hidden="true">
        <ProjectDetailCorner tone="stage" />
      </div>
      <p className="eyebrow">
        <ProjectDetailGlyph kind="header" /> Project
      </p>
      <h1 id="project-detail-title">
        <bdi>{project.fileName}</bdi>
      </h1>
      <p className="project-detail-header__stage">
        {position !== null && (
          <span className="project-detail-header__position">{position}</span>
        )}{" "}
        <span>{stageName}</span>
        <span aria-hidden="true"> · </span>
        <span>{presenceSummary(data.versions)}</span>
      </p>
      <p className="project-detail-header__current">
        Current file: <bdi>{currentEntry.fileName}</bdi>{" "}
        <span
          className={`library-presence library-presence--${currentEntry.presence}`}
        >
          {currentEntry.presence === "present" ? "Present" : "Missing"}
        </span>
      </p>
      <div
        className="project-detail-progress"
        role="img"
        aria-label={progressLabel}
      >
        {project.progressPercent === null ? (
          <span className="project-detail-progress__rule" aria-hidden="true" />
        ) : (
          segments.map((filled, index) => (
            <span
              aria-hidden="true"
              className={
                filled
                  ? "project-detail-progress__cell project-detail-progress__cell--filled"
                  : "project-detail-progress__cell"
              }
              key={index}
            />
          ))
        )}
        <span className="project-detail-progress__value">
          {project.progressPercent === null
            ? "Not set"
            : `${project.progressPercent}%`}
        </span>
      </div>
      <div className="project-detail-header__actions">
        <button
          aria-label={`Open in FL Studio ${currentEntry.fileName}`}
          className="library-button library-button--primary"
          disabled={openDisabled}
          onClick={() => void submitOpen("flStudio")}
          type="button"
        >
          {openState.kind === "pending" && openState.action === "flStudio"
            ? "Opening…"
            : "Open in FL Studio"}
        </button>
        <button
          aria-label={`Open folder ${currentEntry.fileName}`}
          className="library-button library-button--secondary"
          disabled={openDisabled}
          onClick={() => void submitOpen("containingFolder")}
          type="button"
        >
          {openState.kind === "pending" &&
          openState.action === "containingFolder"
            ? "Opening…"
            : "Open folder"}
        </button>
        {stage?.isTerminal === true || nextStage === undefined ? (
          <Link
            className="library-button library-button--secondary"
            to="/library"
          >
            Open Library
          </Link>
        ) : (
          <button
            className="library-button library-button--secondary"
            disabled={stagePending}
            onClick={() => void advance()}
            type="button"
          >
            {stagePending
              ? "Moving…"
              : `Advance to ${boardStageDisplayName(nextStage)}`}
          </button>
        )}
      </div>
      {openDisabledReason === "missing" && (
        <p>
          The project file is missing, so it cannot be opened. The Library
          record is kept until a later scan finds the file again.
        </p>
      )}
      {openDisabledReason === "ineligible" && (
        <p>
          Open actions are available when this project comes from an enabled
          scan root.
        </p>
      )}
      {openDisabledReason === "unavailable" && (
        <p>Open actions are unavailable in this version of Fruitboard.</p>
      )}
      {openState.kind === "pending" && <p role="status">Opening…</p>}
      {openState.kind === "done" && (
        <p role="status">
          {openState.action === "flStudio"
            ? "FL Studio is opening the project."
            : "Opening the containing folder in Explorer."}
        </p>
      )}
      {openState.kind === "error" && (
        <p role="alert">
          {openActionErrorMessage(openState.action, openState.code)}
        </p>
      )}
      {stageError !== null && (
        <p className="library-inline-error" role="alert">
          {stageError}
        </p>
      )}
      <div
        className="project-detail-freshness"
        data-freshness={stale || refreshFailed ? "stale" : "current"}
      >
        <p>{freshnessMessage}</p>
        {(stale || refreshFailed) && !refreshing && (
          <button
            className="library-button library-button--secondary"
            onClick={onRefresh}
            type="button"
          >
            Refresh project
          </button>
        )}
      </div>
      <nav aria-label="Project sections" className="project-detail-shortcuts">
        {SECTION_IDS.map((id) => (
          <button
            className="library-button library-button--secondary"
            key={id}
            onClick={() => focusSection(id)}
            type="button"
          >
            {id === "metadata"
              ? "Metadata"
              : id === "versions"
                ? "Versions"
                : id === "dependencies"
                  ? "Dependencies"
                  : id === "tasks"
                    ? "Tasks"
                    : "Timeline"}
          </button>
        ))}
      </nav>
    </section>
  );
}

function ProjectDetailSections({
  boardAdapter,
  data,
  currentEntry,
  libraryAdapter,
  onSelectCurrent,
}: {
  readonly boardAdapter: BoardAdapter;
  readonly data: ProjectDetailData;
  readonly currentEntry: BoardProject;
  readonly libraryAdapter: LibraryScanAdapter | undefined;
  readonly onSelectCurrent: (entry: BoardProject) => void;
}) {
  const [sectionState, setSectionState] = useState<SectionState>({
    kind: "loading",
  });
  const [sectionAttempt, setSectionAttempt] = useState(0);
  const [noteState, setNoteState] = useState<NoteState>({ kind: "loading" });
  const record = openRecordFor(currentEntry);

  useEffect(() => {
    let active = true;
    const pending =
      currentEntry.presence === "missing" ||
      libraryAdapter === null ||
      libraryAdapter === undefined
        ? Promise.resolve<ProjectDetails>(
            currentEntry.presence === "missing"
              ? {
                  rootId: record.rootId,
                  locationId: record.locationId,
                  state: "no_current",
                  analysis: {
                    state: "not_current",
                    attempts: null,
                    reason: null,
                  },
                }
              : {
                  rootId: record.rootId,
                  locationId: record.locationId,
                  state: "disabled",
                },
          )
        : Promise.resolve().then<ProjectDetails>(
            () =>
              libraryAdapter.getProjectDetails?.(record) ?? {
                rootId: record.rootId,
                locationId: record.locationId,
                state: "disabled",
              },
          );
    void pending.then(
      (details) => {
        if (active) setSectionState({ kind: "ready", details });
      },
      () => {
        if (active) setSectionState({ kind: "error" });
      },
    );
    return () => {
      active = false;
    };
    // The fingerprint record drives the read; presence and adapter identity
    // are part of that authority.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [
    libraryAdapter,
    sectionAttempt,
    record.rootId,
    record.locationId,
    record.byteSize,
    record.modifiedAt,
    currentEntry.presence,
  ]);

  useEffect(() => {
    let active = true;
    void boardAdapter.getProjectNote(data.project.projectFileId).then(
      (note) => {
        if (active) setNoteState({ kind: "ready", note });
      },
      () => {
        if (active) setNoteState({ kind: "error" });
      },
    );
    return () => {
      active = false;
    };
  }, [boardAdapter, data.project.projectFileId]);

  const details = sectionState.kind === "ready" ? sectionState.details : null;
  const retrySections = () => {
    setSectionState({ kind: "loading" });
    setSectionAttempt((count) => count + 1);
  };

  return (
    <>
      <MetadataSection
        currentEntry={currentEntry}
        data={data}
        details={details}
        libraryAdapter={libraryAdapter}
        noteState={noteState}
        sectionState={sectionState}
        onQueued={retrySections}
        onRefresh={retrySections}
      />
      <VersionsSection
        currentEntry={currentEntry}
        data={data}
        onSelectCurrent={onSelectCurrent}
      />
      <DependenciesSection
        details={details}
        sectionState={sectionState}
        onRetry={retrySections}
      />
      <div className="project-detail-lower">
        <TasksSection />
        <TimelineSection />
      </div>
    </>
  );
}

function MetadataSection({
  currentEntry,
  data,
  details,
  libraryAdapter,
  noteState,
  sectionState,
  onQueued,
  onRefresh,
}: {
  readonly currentEntry: BoardProject;
  readonly data: ProjectDetailData;
  readonly details: ProjectDetails | null;
  readonly libraryAdapter: LibraryScanAdapter | undefined;
  readonly noteState: NoteState;
  readonly sectionState: SectionState;
  readonly onQueued: () => void;
  readonly onRefresh: () => void;
}) {
  const note =
    noteState.kind === "ready" && noteState.note.updatedAtMs !== null
      ? noteState.note
      : null;
  const stage = data.stages.find((entry) => entry.id === data.project.stageId);

  return (
    <SectionFrame glyph="metadata" id="metadata" title="Metadata">
      {sectionState.kind === "loading" && (
        <p role="status">Loading saved metadata…</p>
      )}
      {sectionState.kind === "error" && (
        <>
          <p role="alert">Metadata could not be read safely.</p>
          <button
            className="library-button library-button--secondary"
            onClick={onRefresh}
            type="button"
          >
            Refresh details
          </button>
        </>
      )}
      {details !== null && details.state === "disabled" && (
        <p>Project details are unavailable in this version of Fruitboard.</p>
      )}
      {details !== null && details.state === "no_current" && (
        <>
          <p>No saved metadata yet</p>
          <p>
            The file may be missing, changed, not yet analyzed, or unsupported.
          </p>
          {libraryAdapter !== undefined && (
            <ProjectAnalysisAction
              adapter={libraryAdapter}
              failed={
                details.analysis?.state === "failed" ||
                details.analysis?.state === "cancelled"
              }
              hasFacts={false}
              onQueued={onQueued}
              record={libraryRecordFor(currentEntry)}
              request={details.analysisRequest}
            />
          )}
          <button
            className="library-button library-button--secondary"
            onClick={onRefresh}
            type="button"
          >
            Refresh details
          </button>
        </>
      )}
      {details !== null && details.state === "available" && (
        <>
          <p className="project-detail-meta-line">
            {details.outcome === "partial"
              ? "Partial coverage"
              : "Supported fields read"}
            {" · Matched the scanned file."}
          </p>
          {details.warnings?.includes("unverified_events") && (
            <p>
              Some saved events are not understood. Supported fields are still
              shown.
            </p>
          )}
          {details.warnings?.includes("unverified_build") && (
            <p>
              This project was saved by an unverified FL Studio build
              {details.provenance
                ? ` (era ${details.provenance.savedEra})`
                : ""}
              . Values below are partial and unverified; do not treat them as
              trusted facts.
            </p>
          )}
          <dl className="project-detail-facts">
            <ManualFact label="Display name" value={data.project.fileName} />
            {details.facts.map((fact) => (
              <div key={fact.key}>
                <dt>{FACT_LABELS[fact.key]}</dt>
                <dd>
                  <span className="project-detail-fact-value">
                    <strong>{formatProjectFact(fact)}</strong>
                    <span
                      className={`project-details__badge project-details__badge--${fact.status}`}
                    >
                      {fact.status[0]?.toUpperCase()}
                      {fact.status.slice(1)}
                    </span>
                    {fact.provenance !== undefined && (
                      <span
                        className={`project-details__badge project-details__badge--provenance-${fact.provenance}`}
                      >
                        {fact.provenance === "partial"
                          ? "Partial"
                          : "Unverified"}
                      </span>
                    )}
                  </span>
                  {fact.explanation !== null &&
                    fact.explanation !== undefined && <p>{fact.explanation}</p>}
                </dd>
              </div>
            ))}
            <ManualFact
              label="Stage"
              value={
                stage === undefined
                  ? "Unknown stage"
                  : boardStageDisplayName(stage)
              }
            />
            <ManualFact
              label="Progress"
              value={
                data.project.progressPercent === null
                  ? "Not set"
                  : `${data.project.progressPercent}%`
              }
            />
            <div>
              <dt>Project note</dt>
              <dd>
                {noteState.kind === "ready" ? (
                  note === null ? (
                    "Not set"
                  ) : (
                    <>
                      <bdi>{note.title}</bdi>{" "}
                      <span className="project-details__badge project-details__badge--extracted">
                        Manual
                      </span>
                    </>
                  )
                ) : noteState.kind === "loading" ? (
                  "Loading note…"
                ) : (
                  "Note could not be read"
                )}
              </dd>
            </div>
            <ManualFact label="Current file" value={currentEntry.fileName} />
          </dl>
          {libraryAdapter !== undefined && (
            <ProjectAnalysisAction
              adapter={libraryAdapter}
              failed={
                details.analysis?.state === "failed" ||
                details.analysis?.state === "cancelled"
              }
              hasFacts
              onQueued={onQueued}
              record={libraryRecordFor(currentEntry)}
              request={details.analysisRequest}
            />
          )}
        </>
      )}
    </SectionFrame>
  );
}

function ManualFact({
  label,
  value,
}: {
  readonly label: string;
  readonly value: string;
}) {
  return (
    <div>
      <dt>{label}</dt>
      <dd>
        <bdi>{value}</bdi>
      </dd>
    </div>
  );
}

function VersionsSection({
  currentEntry,
  data,
  onSelectCurrent,
}: {
  readonly currentEntry: BoardProject;
  readonly data: ProjectDetailData;
  readonly onSelectCurrent: (entry: BoardProject) => void;
}) {
  const versions = orderedVersions(data.versions, currentEntry.locationId);
  return (
    <SectionFrame
      count={`${versions.length} ${versions.length === 1 ? "file" : "locations"}`}
      glyph="versions"
      id="versions"
      title="Versions"
    >
      <ul className="project-detail-versions">
        {versions.map((entry) => {
          const isCurrent = entry.locationId === currentEntry.locationId;
          return (
            <li
              aria-current={isCurrent ? "true" : undefined}
              className={
                isCurrent
                  ? "project-detail-version project-detail-version--current"
                  : "project-detail-version"
              }
              key={entry.locationId}
            >
              <span className="project-detail-version__name">
                <bdi>{entry.fileName}</bdi>
              </span>
              <span>{isCurrent ? "Current" : "Alternate location"}</span>
              <span
                className={`library-presence library-presence--${entry.presence}`}
              >
                {entry.presence === "present" ? "Present" : "Missing"}
              </span>
              <span className="project-detail-mono">
                {formatVersionSize(entry.byteSize)}
              </span>
              <span className="project-detail-mono">
                {formatBoardTime(entry.modifiedAt)}
              </span>
              {!isCurrent && (
                <button
                  aria-label={`Make ${entry.fileName} the current file`}
                  className="library-button library-button--secondary"
                  onClick={() => onSelectCurrent(entry)}
                  type="button"
                >
                  Make current
                </button>
              )}
            </li>
          );
        })}
      </ul>
      <p className="project-detail-suggestions">No pending suggestions.</p>
    </SectionFrame>
  );
}

function DependenciesSection({
  details,
  sectionState,
  onRetry,
}: {
  readonly details: ProjectDetails | null;
  readonly sectionState: SectionState;
  readonly onRetry: () => void;
}) {
  const plugins =
    details !== null && details.state === "available"
      ? aggregatePlugins(details.pluginReferences)
      : [];
  const samples =
    details !== null && details.state === "available"
      ? aggregateSamples(details.sampleReferences)
      : [];
  const pluginReferences =
    details !== null && details.state === "available"
      ? (details.pluginReferences?.items.length ?? 0)
      : 0;
  const sampleReferences =
    details !== null && details.state === "available"
      ? (details.sampleReferences?.filter(
          (sample) => sample.status === "extracted",
        ).length ?? 0)
      : 0;
  const count =
    details !== null && details.state === "available"
      ? `${pluginReferences} plugin ${pluginReferences === 1 ? "reference" : "references"}, ${sampleReferences} sample ${sampleReferences === 1 ? "reference" : "references"}`
      : undefined;

  return (
    <SectionFrame
      count={count}
      glyph="dependencies"
      id="dependencies"
      title="Dependencies"
    >
      {sectionState.kind === "loading" && (
        <p role="status">Loading saved dependencies…</p>
      )}
      {sectionState.kind === "error" && (
        <>
          <p role="alert">Dependencies could not be read.</p>
          <button
            className="library-button library-button--secondary"
            onClick={onRetry}
            type="button"
          >
            Try again
          </button>
        </>
      )}
      {details !== null && details.state !== "available" && (
        <p>
          Not analyzed yet. Saved dependencies appear here after analysis; see
          Metadata above.
        </p>
      )}
      {details !== null && details.state === "available" && (
        <>
          {plugins.length === 0 && samples.length === 0 ? (
            <p>No saved dependencies</p>
          ) : (
            <>
              <h3>Plugins</h3>
              <p>
                Fruitboard has not checked plugin installation or availability.
              </p>
              {details.pluginReferences === undefined ? (
                <p>
                  This version of the app did not report plugin references for
                  this result.
                </p>
              ) : plugins.length === 0 ? (
                <p>
                  No saved plugin references were reported for this snapshot.
                </p>
              ) : (
                <ul>
                  {plugins.map((group) => (
                    <li key={`${group.label}`}>
                      <bdi>{group.label}</bdi> (
                      {referenceCountLabel(group.references)})
                    </li>
                  ))}
                </ul>
              )}
              <h3>Samples</h3>
              <p>
                A saved reference does not prove a file is present or missing.
              </p>
              {details.sampleReferences === undefined ? (
                <p>
                  This version of the app did not report sample references for
                  this result.
                </p>
              ) : samples.length === 0 ? (
                <p>
                  No saved sample references were reported for this snapshot.
                </p>
              ) : (
                <ul>
                  {samples.map((group) => (
                    <li key={group.label}>
                      <bdi>{group.label}</bdi> (
                      {referenceCountLabel(group.references)})
                    </li>
                  ))}
                </ul>
              )}
            </>
          )}
        </>
      )}
    </SectionFrame>
  );
}

function TasksSection() {
  return (
    <SectionFrame count="0 of 0 done" glyph="tasks" id="tasks" title="Tasks">
      <p>No tasks yet</p>
      <p>Tasks for this project will appear here as they are added.</p>
    </SectionFrame>
  );
}

function TimelineSection() {
  return (
    <SectionFrame glyph="timeline" id="timeline" title="Timeline">
      <p>Nothing recorded yet</p>
      <p>
        Journal entries, tracked sessions, and observed versions will appear
        here as they happen.
      </p>
    </SectionFrame>
  );
}
