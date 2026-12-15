import { useCallback, useEffect, useRef, useState } from "react";
import { Link, useParams, useSearchParams } from "react-router";
import { useShellSession } from "../app/shellSession";
import { ProjectTaskChecklist } from "../board/ProjectTaskChecklist";
import {
  boardStageDisplayName,
  formatBoardTime,
  formatBoardTimePrecise,
  formatTaskSummary,
  isBoardStale,
  mergeSharedBoardFields,
  nextStageId,
  progressSegments,
  type BoardAdapter,
  type BoardProject,
  type JournalEntry,
  type ProjectDetailData,
  type ProjectNote,
} from "../board/contracts";
import { describeTimelineEvent } from "../board/timeline";
import { usePagedTimeline } from "../board/usePagedTimeline";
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
import { SamplePresenceControls } from "../library/SamplePresenceControls";
import { useSamplePresence } from "../library/useSamplePresence";
import { ProjectDetailCorner, ProjectDetailGlyph } from "./icons";
import {
  aggregatePlugins,
  aggregateSamples,
  formatVersionSize,
  journalExcerpt,
  locationFingerprint,
  mergeTimelineFeed,
  orderedVersions,
  presenceSummary,
  referenceCountLabel,
  sampleFormLabel,
  stagePosition,
} from "./projectDetail";

type DetailState =
  | { readonly kind: "loading" }
  | { readonly kind: "not-found" }
  | { readonly kind: "error" }
  | {
      readonly kind: "ready";
      readonly data: ProjectDetailData;
      readonly refreshing: boolean;
      readonly refreshFailed: boolean;
    };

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
  | {
      readonly kind: "pending";
      readonly action: ProjectOpenAction;
      readonly targetKey: string;
    }
  | {
      readonly kind: "done";
      readonly action: ProjectOpenAction;
      readonly targetKey: string;
    }
  | {
      readonly kind: "error";
      readonly action: ProjectOpenAction;
      readonly code: LibraryErrorCode;
      readonly targetKey: string;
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
      key={projectId}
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
  const shell = useShellSession();
  const setPageMeta = shell?.setPageMeta ?? null;
  const setSelectedProject = shell?.setSelectedProject ?? null;
  const setShellStatusCallback = shell?.setShellStatus ?? null;
  const [detailState, setDetailState] = useState<DetailState>({
    kind: "loading",
  });
  const [detailAttempt, setDetailAttempt] = useState(0);
  const [announcement, setAnnouncement] = useState("");
  const [searchParams, setSearchParams] = useSearchParams();
  const requestedLocationId = searchParams.get("location");
  const readyFileName =
    detailState.kind === "ready" ? detailState.data.project.fileName : null;

  useEffect(() => {
    if (setPageMeta === null) return;
    if (readyFileName === null) {
      setPageMeta(null);
      return;
    }
    setPageMeta({ title: readyFileName });
    return () => setPageMeta(null);
  }, [readyFileName, setPageMeta]);

  useEffect(() => {
    if (setSelectedProject === null || detailState.kind !== "ready") return;
    const { data } = detailState;
    const selectedLocationId =
      requestedLocationId !== null &&
      data.versions.some((entry) => entry.locationId === requestedLocationId)
        ? requestedLocationId
        : data.project.locationId;
    const entry =
      data.versions.find(
        (candidate) => candidate.locationId === selectedLocationId,
      ) ?? data.project;
    setSelectedProject({
      projectId: data.project.projectFileId,
      locationId: entry.locationId,
    });
  }, [detailState, requestedLocationId, setSelectedProject]);

  useEffect(() => {
    if (setShellStatusCallback === null || detailState.kind !== "ready") {
      return;
    }
    const { data } = detailState;
    const selectedLocationId =
      requestedLocationId !== null &&
      data.versions.some((entry) => entry.locationId === requestedLocationId)
        ? requestedLocationId
        : data.project.locationId;
    const entry =
      data.versions.find(
        (candidate) => candidate.locationId === selectedLocationId,
      ) ?? data.project;
    setShellStatusCallback({
      rootLabel: entry.rootDisplayName,
      rootDetail: entry.relativePath,
      lastScanAt: data.freshness.lastSuccessfulScanAt,
      state: "ready",
    });
  }, [detailState, requestedLocationId, setShellStatusCallback]);

  useEffect(() => {
    let active = true;
    const load = async (): Promise<ProjectDetailData> => {
      let data: ProjectDetailData;
      if (boardAdapter.getProjectDetail !== undefined) {
        data = await boardAdapter.getProjectDetail(projectId);
      } else {
        const board = await boardAdapter.getBoard();
        const project = board.projects.find(
          (entry) => entry.projectFileId === projectId,
        );
        if (project === undefined) throw new LibraryAdapterError("not_found");
        data = {
          project,
          versions: board.projects.filter(
            (entry) => entry.projectFileId === projectId,
          ),
          stages: board.stages,
          freshness: board.freshness,
        };
      }
      if (data.project.projectFileId !== projectId) {
        throw new LibraryAdapterError("internal");
      }
      return data;
    };
    void load().then(
      (data) => {
        if (!active) return;
        setDetailState({
          kind: "ready",
          data,
          refreshing: false,
          refreshFailed: false,
        });
      },
      (error: unknown) => {
        if (!active) return;
        setDetailState((current) => {
          if (current.kind === "ready") {
            // Only the same requested project (this keyed page instance) may
            // retain its previous read on a failed refresh; label it stale.
            return { ...current, refreshing: false, refreshFailed: true };
          }
          return errorCode(error) === "not_found"
            ? { kind: "not-found" }
            : { kind: "error" };
        });
      },
    );
    return () => {
      active = false;
    };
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

  const { data, refreshing, refreshFailed } = detailState;
  const selectedLocationId =
    requestedLocationId !== null &&
    data.versions.some((entry) => entry.locationId === requestedLocationId)
      ? requestedLocationId
      : data.project.locationId;
  const currentEntry =
    data.versions.find((entry) => entry.locationId === selectedLocationId) ??
    data.project;
  const selectedLocationKey = locationFingerprint(
    data.project.projectFileId,
    currentEntry,
  );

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
                    project: mergeSharedBoardFields(
                      current.data.project,
                      updated,
                    ),
                    versions: current.data.versions.map((entry) =>
                      mergeSharedBoardFields(entry, updated),
                    ),
                  },
                }
              : current,
          );
          setAnnouncement(`${updated.fileName} moved.`);
        }}
        onRefresh={() => {
          setDetailState((current) =>
            current.kind === "ready"
              ? { ...current, refreshing: true, refreshFailed: false }
              : current,
          );
          setDetailAttempt((count) => count + 1);
        }}
      />
      <ProjectDetailSections
        boardAdapter={boardAdapter}
        data={data}
        currentEntry={currentEntry}
        key={selectedLocationKey}
        libraryAdapter={libraryAdapter}
        onSelectCurrent={(entry) => {
          setSearchParams(
            (current) => {
              const next = new URLSearchParams(current);
              next.set("location", entry.locationId);
              return next;
            },
            { replace: true },
          );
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
  const shell = useShellSession();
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
  const [eligibility, setEligibility] = useState<{
    readonly key: string;
    readonly eligible: boolean;
  } | null>(null);
  const openRequest = useRef(0);
  const locationKey = locationFingerprint(project.projectFileId, currentEntry);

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
        setEligibility(
          status === undefined
            ? null
            : {
                key: locationKey,
                eligible:
                  status.root.enabled && status.root.mode === "localNtfs",
              },
        );
      })
      .catch(() => {
        if (active) setEligibility(null);
      });
    return () => {
      active = false;
    };
  }, [libraryAdapter, currentEntry.rootId, locationKey]);

  const segments = progressSegments(project.progressPercent);
  const progressLabel =
    project.progressPercent === null
      ? "Progress not set"
      : `Progress ${project.progressPercent} percent`;

  const currentEligibility =
    libraryAdapter !== undefined &&
    eligibility !== null &&
    eligibility.key === locationKey
      ? eligibility.eligible
      : null;
  const currentOpenState: OpenActionState =
    openState.kind === "idle" || openState.targetKey === locationKey
      ? openState
      : { kind: "idle" };
  const openMethodMissing =
    libraryAdapter?.openInFlStudio === undefined ||
    libraryAdapter?.openContainingFolder === undefined;
  const openDisabledReason =
    currentEntry.presence === "missing"
      ? "missing"
      : openMethodMissing
        ? "unavailable"
        : currentEligibility !== true
          ? "ineligible"
          : null;
  const openDisabled =
    openDisabledReason !== null || currentOpenState.kind === "pending";

  const submitOpen = async (action: ProjectOpenAction) => {
    if (openDisabledReason !== null || libraryAdapter === undefined) return;
    const targetKey = locationKey;
    const targetRecord = openRecordFor(currentEntry);
    const requestId = openRequest.current + 1;
    openRequest.current = requestId;
    setOpenState({ kind: "pending", action, targetKey });
    try {
      const result =
        action === "flStudio"
          ? await libraryAdapter.openInFlStudio?.(targetRecord)
          : await libraryAdapter.openContainingFolder?.(targetRecord);
      if (openRequest.current !== requestId) return;
      setOpenState(
        result?.action === action
          ? { kind: "done", action, targetKey }
          : { kind: "error", action, code: "internal", targetKey },
      );
    } catch (error) {
      if (openRequest.current !== requestId) return;
      setOpenState({
        kind: "error",
        action,
        code: error instanceof LibraryAdapterError ? error.code : "internal",
        targetKey,
      });
    }
  };

  const advance = async () => {
    if (nextId === null || stagePending) return;
    const requestedFileId = project.projectFileId;
    setStagePending(true);
    setStageError(null);
    try {
      const updated = await boardAdapter.setStage(requestedFileId, nextId);
      if (updated.projectFileId !== requestedFileId) {
        throw new Error("Board write returned another project file.");
      }
      onAdvance(updated);
    } catch {
      setStageError("The project could not be moved. Try again.");
    } finally {
      setStagePending(false);
    }
  };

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
  const comparison =
    lastScan === null
      ? `Board ${generated}`
      : `Board ${generated} · Scan ${lastScan}`;
  const coverageSuffix = coverage === null ? "" : ` · ${coverage}`;
  const freshnessMessage = refreshing
    ? "Updating project…"
    : refreshFailed
      ? `Refresh failed. Showing stale project from ${generated}. ${comparison}${coverageSuffix}`
      : stale
        ? `Newer scan available. ${comparison}${coverageSuffix}`
        : lastScan === null
          ? `Board ${generated} · no completed scan yet${coverageSuffix}`
          : `${comparison}${coverageSuffix}`;

  return (
    <section
      aria-label={
        shell === null ? undefined : `Project summary for ${project.fileName}`
      }
      aria-labelledby={shell === null ? "project-detail-title" : undefined}
      className="project-detail-header"
      data-stage={stage?.builtInKey ?? undefined}
    >
      <div className="project-detail-header__corner" aria-hidden="true">
        <ProjectDetailCorner tone="stage" />
      </div>
      <p className="eyebrow">
        <ProjectDetailGlyph kind="header" /> Project
      </p>
      {shell === null && (
        <h1 id="project-detail-title">
          <bdi>{project.fileName}</bdi>
        </h1>
      )}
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
        {currentEntry.locationId !== project.locationId && (
          <span> · Selected for this view</span>
        )}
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
          {currentOpenState.kind === "pending" &&
          currentOpenState.action === "flStudio"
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
          {currentOpenState.kind === "pending" &&
          currentOpenState.action === "containingFolder"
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
      {currentOpenState.kind === "pending" && <p role="status">Opening…</p>}
      {currentOpenState.kind === "done" && (
        <p role="status">
          {currentOpenState.action === "flStudio"
            ? "FL Studio is opening the project."
            : "Opening the containing folder in Explorer."}
        </p>
      )}
      {currentOpenState.kind === "error" && (
        <p role="alert">
          {openActionErrorMessage(
            currentOpenState.action,
            currentOpenState.code,
          )}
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
  const [noteAttempt, setNoteAttempt] = useState(0);
  const record = openRecordFor(currentEntry);

  useEffect(() => {
    let active = true;
    const pending =
      currentEntry.presence === "missing" || libraryAdapter === undefined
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
        if (!active) return;
        if (
          details.rootId !== record.rootId ||
          details.locationId !== record.locationId
        ) {
          setSectionState({ kind: "error" });
          return;
        }
        setSectionState({ kind: "ready", details });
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
        if (!active) return;
        if (note.projectFileId !== data.project.projectFileId) {
          setNoteState({ kind: "error" });
          return;
        }
        setNoteState({ kind: "ready", note });
      },
      () => {
        if (active) setNoteState({ kind: "error" });
      },
    );
    return () => {
      active = false;
    };
  }, [boardAdapter, noteAttempt, data.project.projectFileId]);

  const details = sectionState.kind === "ready" ? sectionState.details : null;
  const retrySections = () => {
    setSectionState({ kind: "loading" });
    setSectionAttempt((count) => count + 1);
  };
  const retryNote = () => {
    setNoteState({ kind: "loading" });
    setNoteAttempt((count) => count + 1);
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
        onRetryNote={retryNote}
      />
      <VersionsSection
        currentEntry={currentEntry}
        data={data}
        onSelectCurrent={onSelectCurrent}
      />
      <DependenciesSection
        currentEntry={currentEntry}
        details={details}
        libraryAdapter={libraryAdapter}
        sectionState={sectionState}
        onRetry={retrySections}
      />
      <div className="project-detail-lower">
        <TasksSection boardAdapter={boardAdapter} project={data.project} />
        <ProjectTimelineSection
          boardAdapter={boardAdapter}
          project={data.project}
          stages={data.stages}
        />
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
  onRetryNote,
}: {
  readonly currentEntry: BoardProject;
  readonly data: ProjectDetailData;
  readonly details: ProjectDetails | null;
  readonly libraryAdapter: LibraryScanAdapter | undefined;
  readonly noteState: NoteState;
  readonly sectionState: SectionState;
  readonly onQueued: () => void;
  readonly onRefresh: () => void;
  readonly onRetryNote: () => void;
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
        </>
      )}
      <dl className="project-detail-facts">
        <ManualFact label="Display name" value={data.project.fileName} />
        {details !== null &&
          details.state === "available" &&
          details.facts.map((fact) => (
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
                      {fact.provenance === "partial" ? "Partial" : "Unverified"}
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
            stage === undefined ? "Unknown stage" : boardStageDisplayName(stage)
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
            {noteState.kind === "loading" ? (
              <span role="status">Loading note…</span>
            ) : noteState.kind === "error" ? (
              <>
                Note could not be read.{" "}
                <button
                  className="library-button library-button--secondary"
                  onClick={onRetryNote}
                  type="button"
                >
                  Retry note
                </button>
              </>
            ) : note === null ? (
              "Not set"
            ) : (
              <>
                <bdi>
                  {note.title.trim() === "" ? "Untitled note" : note.title}
                </bdi>{" "}
                <span className="project-details__badge project-details__badge--extracted">
                  Manual
                </span>
                {note.body.trim() !== "" && (
                  <p className="project-detail-note">
                    <bdi>{note.body}</bdi>
                  </p>
                )}
              </>
            )}
          </dd>
        </div>
        <ManualFact label="Current file" value={currentEntry.fileName} />
      </dl>
      {details !== null &&
        details.state === "available" &&
        libraryAdapter !== undefined && (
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
  currentEntry,
  details,
  libraryAdapter,
  sectionState,
  onRetry,
}: {
  readonly currentEntry: BoardProject;
  readonly details: ProjectDetails | null;
  readonly libraryAdapter: LibraryScanAdapter | undefined;
  readonly sectionState: SectionState;
  readonly onRetry: () => void;
}) {
  const available = details !== null && details.state === "available";
  const plugins =
    available && details !== null
      ? aggregatePlugins(details.pluginReferences)
      : [];
  const sampleGroups =
    available && details !== null
      ? aggregateSamples(details.sampleReferences)
      : [];
  const pluginReferences =
    available && details !== null && details.pluginReferences !== undefined
      ? details.pluginReferences.items.length
      : null;
  const sampleReferences =
    available && details !== null && details.sampleReferences !== undefined
      ? details.sampleReferences.filter(
          (sample) => sample.status === "extracted",
        ).length
      : null;
  const countParts: string[] = [];
  if (pluginReferences !== null) {
    countParts.push(
      `${pluginReferences} plugin ${pluginReferences === 1 ? "reference" : "references"}`,
    );
  }
  if (sampleReferences !== null) {
    countParts.push(
      `${sampleReferences} sample ${sampleReferences === 1 ? "reference" : "references"}`,
    );
  }
  const count = countParts.length === 0 ? undefined : countParts.join(", ");
  const verifiedEmpty =
    available && pluginReferences === 0 && sampleReferences === 0;

  const sampleCheckView =
    available &&
    details !== null &&
    details.state === "available" &&
    libraryAdapter !== undefined
      ? {
          adapter: libraryAdapter,
          record: libraryRecordFor(currentEntry),
          snapshotId: details.snapshotId,
        }
      : undefined;
  const samplesForCheck =
    available && details !== null && details.state === "available"
      ? details.sampleReferences
      : undefined;
  const check = useSamplePresence(sampleCheckView, samplesForCheck);

  const checkLabelFor = (positions: readonly number[]): string | null => {
    const currentCheck = check.state;
    if (currentCheck.state !== "complete") return null;
    const outcomes = positions.map(
      (position) => currentCheck.report.channels[position - 1],
    );
    const present = outcomes.filter(
      (outcome) => outcome?.status === "present",
    ).length;
    const notFound = outcomes.filter(
      (outcome) => outcome?.status === "not_found",
    ).length;
    const notChecked = outcomes.filter(
      (outcome) => outcome?.status === "not_checked",
    ).length;
    const parts: string[] = [];
    if (present > 0) parts.push(`${present} found`);
    if (notFound > 0) parts.push(`${notFound} not found`);
    if (notChecked > 0) parts.push(`${notChecked} not checked`);
    if (parts.length === 0) {
      return `Checked in ${currentEntry.rootDisplayName}: no result`;
    }
    if (present > 0 && notFound === 0 && notChecked === 0) {
      return `Checked in ${currentEntry.rootDisplayName}: found`;
    }
    if (notFound > 0 && present === 0 && notChecked === 0) {
      return `Checked in ${currentEntry.rootDisplayName}: not found`;
    }
    return `Checked in ${currentEntry.rootDisplayName}: ${parts.join(", ")}`;
  };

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
      {details !== null && details.state === "disabled" && (
        <p>Saved dependencies are unavailable in this version of Fruitboard.</p>
      )}
      {details !== null && details.state === "no_current" && (
        <p>
          Not analyzed yet. Saved dependencies appear here after analysis; see
          Metadata above.
        </p>
      )}
      {details !== null && details.state === "available" && (
        <>
          {verifiedEmpty ? (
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
                  {plugins.map((group, index) => (
                    <li key={`${group.label}-${index}`}>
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
              ) : sampleGroups.length === 0 ? (
                <p>
                  No saved sample references were reported for this snapshot.
                </p>
              ) : (
                <ul>
                  {sampleGroups.map((group) => {
                    const checkLabel = checkLabelFor(group.positions);
                    return (
                      <li key={`${group.label}-${group.form}`}>
                        <bdi>{group.label}</bdi> ({sampleFormLabel(group.form)},{" "}
                        {referenceCountLabel(group.references)})
                        {group.provenance.map((provenance) => (
                          <span
                            className={`project-details__badge project-details__badge--provenance-${provenance}`}
                            key={provenance}
                          >
                            {provenance === "partial"
                              ? "Partial"
                              : "Unverified"}
                          </span>
                        ))}
                        {checkLabel !== null && (
                          <p role="status">{checkLabel}</p>
                        )}
                      </li>
                    );
                  })}
                </ul>
              )}
              {details.sampleReferences !== undefined &&
                sampleCheckView !== undefined && (
                  <SamplePresenceControls
                    state={check.state}
                    canCheck={check.canCheck}
                    available={check.available}
                    folder={currentEntry.rootDisplayName}
                    onCheck={() => {
                      void check.check();
                    }}
                    onCancel={check.cancel}
                  />
                )}
            </>
          )}
        </>
      )}
    </SectionFrame>
  );
}

function TasksSection({
  boardAdapter,
  project,
}: {
  readonly boardAdapter: BoardAdapter;
  readonly project: BoardProject;
}) {
  const [summary, setSummary] = useState<string | null>(null);
  const handleSummary = useCallback(
    (total: number, completed: number, ready: boolean) => {
      setSummary(ready ? formatTaskSummary(total, completed) : null);
    },
    [],
  );
  return (
    <SectionFrame
      count={summary ?? undefined}
      glyph="tasks"
      id="tasks"
      title="Tasks"
    >
      <ProjectTaskChecklist
        adapter={boardAdapter}
        announceSummary
        idPrefix="project-detail"
        project={project}
        variant="detail"
        onSummaryChange={handleSummary}
      />
    </SectionFrame>
  );
}

type JournalState =
  | { readonly kind: "loading" }
  | { readonly kind: "error" }
  | {
      readonly kind: "ready";
      readonly entries: readonly JournalEntry[];
      readonly totalEntries: number;
      readonly truncated: boolean;
    };

function ProjectTimelineSection({
  boardAdapter,
  project,
  stages,
}: {
  readonly boardAdapter: BoardAdapter;
  readonly project: BoardProject;
  readonly stages: ProjectDetailData["stages"];
}) {
  const timeline = usePagedTimeline(boardAdapter, project.projectFileId, true);
  const [journalState, setJournalState] = useState<JournalState>({
    kind: "loading",
  });
  const [journalAttempt, setJournalAttempt] = useState(0);

  useEffect(() => {
    let active = true;
    void boardAdapter.getJournal(project.projectFileId).then(
      (list) => {
        if (!active) return;
        setJournalState({
          kind: "ready",
          entries: list.entries,
          totalEntries: list.totalEntries,
          truncated: list.truncated,
        });
      },
      () => {
        if (active) setJournalState({ kind: "error" });
      },
    );
    return () => {
      active = false;
    };
  }, [boardAdapter, journalAttempt, project.projectFileId]);

  const stageNameOf = useCallback(
    (stageId: string) => {
      const stage = stages.find((entry) => entry.id === stageId);
      return stage === undefined ? stageId : boardStageDisplayName(stage);
    },
    [stages],
  );

  const loading =
    timeline.state.kind === "loading" ||
    timeline.state.kind === "idle" ||
    journalState.kind === "loading";
  const error =
    timeline.state.kind === "error" || journalState.kind === "error";
  const ready =
    timeline.state.kind === "ready" && journalState.kind === "ready";

  const retry = () => {
    timeline.retry();
    setJournalState({ kind: "loading" });
    setJournalAttempt((count) => count + 1);
  };

  const timelineState = timeline.state;
  const journalReady = journalState.kind === "ready" ? journalState : null;
  const feed =
    timelineState.kind === "ready" && journalReady !== null
      ? mergeTimelineFeed(journalReady.entries, timelineState.events)
      : [];

  return (
    <SectionFrame glyph="timeline" id="timeline" title="Timeline">
      {loading && <p role="status">Loading timeline…</p>}
      {!loading && error && (
        <>
          <p role="alert">Timeline could not be read.</p>
          <button
            className="library-button library-button--secondary"
            onClick={retry}
            type="button"
          >
            Try again
          </button>
        </>
      )}
      {!loading && !error && ready && timelineState.kind === "ready" && (
        <>
          {feed.length === 0 ? (
            <>
              <p>Nothing recorded yet</p>
              <p>
                Journal entries and project history will appear here as they
                happen.
              </p>
            </>
          ) : (
            <ol className="board-timeline__list">
              {feed.map((entry) =>
                entry.kind === "journal" ? (
                  <li
                    className="board-timeline__item"
                    key={`journal-${entry.id}`}
                  >
                    <p className="board-timeline__sentence">
                      <strong>Journal</strong>{" "}
                      <bdi>{journalExcerpt(entry.body)}</bdi>
                    </p>
                    <p className="board-timeline__time">
                      <time dateTime={entry.occurredAt}>
                        {entry.occurredAt.slice(0, 10)}
                      </time>
                      {entry.edited && <> · Edited</>}
                    </p>
                  </li>
                ) : (
                  <li
                    className="board-timeline__item"
                    key={`activity-${entry.id}`}
                  >
                    <p className="board-timeline__sentence">
                      {describeTimelineEvent(entry.event, stageNameOf)}
                    </p>
                    <p className="board-timeline__time">
                      <time dateTime={entry.occurredAt}>
                        {formatBoardTime(entry.occurredAt)}
                      </time>
                    </p>
                  </li>
                ),
              )}
            </ol>
          )}
          {journalReady !== null && journalReady.truncated && (
            <p>
              Showing {journalReady.entries.length} of{" "}
              {journalReady.totalEntries} journal entries.
            </p>
          )}
          {timelineState.refreshError && (
            <p role="alert">Older history could not be loaded.</p>
          )}
          {timelineState.hasMore && (
            <button
              className="library-button library-button--secondary"
              disabled={timelineState.loadingMore}
              onClick={timeline.loadMore}
              type="button"
            >
              {timelineState.loadingMore ? "Loading…" : "Show older entries"}
            </button>
          )}
        </>
      )}
    </SectionFrame>
  );
}
