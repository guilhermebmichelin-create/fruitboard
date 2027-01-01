import { ProjectAlbums } from "../app/Albums";
import { ProgressScale } from "../app/ProgressScale";
import { customStageStyle } from "../board/stageColor";
import { Cover } from "../app/Cover";
import { ReadingGuide } from "../app/ReadingGuide";
import { PluginsPlugIcon, SamplesFrameIcon } from "../icons";
import {
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import { Link, useNavigate, useParams, useSearchParams } from "react-router";
import type { PlatformPort } from "../platform/contracts";
import { useShellSession } from "../app/shellSession";
import { ProjectTaskChecklist } from "../board/ProjectTaskChecklist";
import {
  displayBoardStageLabel,
  formatBoardTime,
  formatBoardTimePrecise,
  formatTaskSummary,
  isBoardStale,
  mergeSharedBoardFields,
  nextStageId,
  type BoardAdapter,
  type BoardProject,
  type JournalEntry,
  type ProjectDetailData,
  type ProjectNote,
} from "../board/contracts";
import { ProjectNoteHistoryPanel } from "../board/ProjectNoteHistory";
import { ProjectNoteBodyPreview } from "../board/ProjectNotePreview";
import {
  formatProjectNoteDate,
  isClearedProjectNote,
  isNeverSavedProjectNote,
} from "../board/projectNote";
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
import {
  getFlStudioVersionAdapter,
  type FlStudioVersionList,
} from "../library/flStudioVersions";
import { FlStudioVersionPicker } from "../library/FlStudioVersionPicker";
import { ProjectStrip } from "../library/ProjectStrip";
import { stripQualifier, stripReadings } from "../library/projectStripModel";
import { ProjectAnalysisAction } from "../library/ProjectAnalysisAction";
import {
  FACT_LABELS,
  formatProjectFact,
  type ProjectDetails,
} from "../library/projectDetails";
import { ExportAssociationsPanel } from "../exports/ExportAssociationsPanel";
import {
  DetailGroup,
  TimelineContent,
} from "../library/ProjectDetailsSections";
import { ProjectChannels } from "../library/ProjectChannels";
import { ProjectPatterns } from "../library/SavedPatterns";
import { SavedMixerInserts } from "../library/SavedMixerInserts";
import {
  ChannelsFrameIcon,
  MixerFrameIcon,
  PatternsFrameIcon,
} from "../library/icons";
import type { ExportAssociationsAdapter } from "../exports/contracts";
import { SamplePresenceControls } from "../library/SamplePresenceControls";
import { useSamplePresence } from "../library/useSamplePresence";
import { useFocusAfterCommit } from "../app/useFocusAfterCommit";
import { ProjectDetailGlyph } from "./icons";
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
  "exports",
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
    ...(project.compactFacts !== undefined
      ? { compactFacts: project.compactFacts }
      : {}),
  };
}

export function ProjectDetailPage({
  boardAdapter,
  libraryAdapter,
  mediaAssociationsAdapter,
  playbackAccess,
}: {
  readonly boardAdapter: BoardAdapter | undefined;
  readonly libraryAdapter: LibraryScanAdapter | undefined;
  readonly mediaAssociationsAdapter?: ExportAssociationsAdapter | undefined;
  readonly playbackAccess?:
    Pick<PlatformPort, "getAppHealth" | "listScanRoots"> | undefined;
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
        <p className="eyebrow">project</p>
        <h2 id="project-detail-disabled-title">
          the project detail is not connected
        </h2>
        <p className="state-panel__description">
          project detail needs the desktop adapter. open the library to keep
          browsing committed projects.
        </p>
        <Link className="inline-action" to="/library">
          open library
        </Link>
      </section>
    );
  }
  return (
    <ConnectedProjectDetailPage
      boardAdapter={boardAdapter}
      key={projectId}
      libraryAdapter={libraryAdapter}
      mediaAssociationsAdapter={mediaAssociationsAdapter}
      playbackAccess={playbackAccess}
      projectId={projectId}
    />
  );
}

function ConnectedProjectDetailPage({
  boardAdapter,
  libraryAdapter,
  mediaAssociationsAdapter,
  playbackAccess,
  projectId,
}: {
  readonly boardAdapter: BoardAdapter;
  readonly libraryAdapter: LibraryScanAdapter | undefined;
  readonly mediaAssociationsAdapter?: ExportAssociationsAdapter | undefined;
  readonly playbackAccess?:
    Pick<PlatformPort, "getAppHealth" | "listScanRoots"> | undefined;
  readonly projectId: string;
}) {
  const navigate = useNavigate();
  const openPlaybackPreferences = useCallback(() => {
    void navigate("/preferences");
  }, [navigate]);
  const shell = useShellSession();
  const setPageMeta = shell?.setPageMeta ?? null;
  const setShellStatusCallback = shell?.setShellStatus ?? null;
  const [detailState, setDetailState] = useState<DetailState>({
    kind: "loading",
  });
  const [detailAttempt, setDetailAttempt] = useState(0);
  const [announcement, setAnnouncement] = useState("");
  const [stagePending, setStagePending] = useState(false);
  const [stageError, setStageError] = useState<string | null>(null);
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
    // Once loaded the filename is the heading, so suppress the generic
    // route description ("inspect one project…") in the screen head.
    setPageMeta({ title: readyFileName, description: "" });
    return () => setPageMeta(null);
  }, [readyFileName, setPageMeta]);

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
        <p className="eyebrow">project</p>
        <h2 id="project-detail-loading-title">loading project</h2>
        <p role="status">reading project and sections…</p>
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
        <p className="eyebrow">project</p>
        <h2 id="project-detail-error-title">project unavailable</h2>
        <p role="alert">the project could not be read safely.</p>
        <button
          className="library-button library-button--primary"
          onClick={() => {
            setDetailState({ kind: "loading" });
            setDetailAttempt((count) => count + 1);
          }}
          type="button"
        >
          try again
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
      style={rootStage && customStageStyle(rootStage, data.stages)}
    >
      <p aria-live="polite" className="library-visually-hidden" role="status">
        {announcement}
      </p>
      <ProjectDetailHeader
        key={`header-${selectedLocationKey}`}
        boardAdapter={boardAdapter}
        data={data}
        currentEntry={currentEntry}
        libraryAdapter={libraryAdapter}
        refreshing={refreshing}
        refreshFailed={refreshFailed}
        stagePending={stagePending}
        stageError={stageError}
        setStagePending={setStagePending}
        setStageError={setStageError}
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
        mediaAssociationsAdapter={mediaAssociationsAdapter}
        playbackAccess={playbackAccess}
        onOpenPlaybackPreferences={
          playbackAccess ? openPlaybackPreferences : undefined
        }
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
      <p className="eyebrow">project</p>
      <h2 id="project-detail-not-found-title">project not found</h2>
      <p>
        that project is not available. it may have been removed by a later scan.
      </p>
      <Link className="inline-action" to="/board">
        open board
      </Link>{" "}
      <Link className="inline-action" to="/library">
        open library
      </Link>
    </section>
  );
}

function SectionFrame({
  id,
  title,
  glyph,
  count,
  children,
}: {
  readonly id: SectionId;
  readonly title: string;
  readonly glyph:
    "metadata" | "versions" | "dependencies" | "exports" | "tasks" | "timeline";
  readonly count?: string | undefined;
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
  stagePending,
  stageError,
  setStagePending,
  setStageError,
  onAdvance,
  onRefresh,
}: {
  readonly boardAdapter: BoardAdapter;
  readonly data: ProjectDetailData;
  readonly currentEntry: BoardProject;
  readonly libraryAdapter: LibraryScanAdapter | undefined;
  readonly refreshing: boolean;
  readonly refreshFailed: boolean;
  readonly stagePending: boolean;
  readonly stageError: string | null;
  readonly setStagePending: (pending: boolean) => void;
  readonly setStageError: (error: string | null) => void;
  readonly onAdvance: (project: BoardProject) => void;
  readonly onRefresh: () => void;
}) {
  const shell = useShellSession();
  const { project, stages, freshness } = data;
  const stage = stages.find((entry) => entry.id === project.stageId);
  const stageName =
    stage === undefined
      ? "unknown stage"
      : displayBoardStageLabel(stage, stages);
  const position = stagePosition(stages, project.stageId);
  const nextId = stage === undefined ? null : nextStageId(stages, stage.id);
  const nextStage = stages.find((entry) => entry.id === nextId);
  const [openState, setOpenState] = useState<OpenActionState>({ kind: "idle" });
  const [flStudioPickerState, setFlStudioPickerState] = useState<{
    readonly targetKey: string;
    readonly record: ReturnType<typeof openRecordFor>;
    readonly versions: FlStudioVersionList;
  } | null>(null);
  const [eligibility, setEligibility] = useState<{
    readonly key: string;
    readonly eligible: boolean;
  } | null>(null);
  const openRequest = useRef(0);
  const locationKey = locationFingerprint(project.projectFileId, currentEntry);
  const headerRef = useRef<HTMLElement>(null);
  const advanceRef = useRef<HTMLButtonElement>(null);

  useEffect(
    () => () => {
      openRequest.current += 1;
    },
    [],
  );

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

  const progressLabel =
    project.progressPercent === null
      ? "progress not set"
      : `progress ${project.progressPercent} percent`;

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
  const flStudioPicker =
    flStudioPickerState?.targetKey === locationKey ? flStudioPickerState : null;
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
  // Only reserve native disabled for unavailable actions: disabling the focused
  // button while an open request is pending or the version picker is open would
  // drop keyboard focus. aria-disabled and the submitOpen guard block repeats.
  const openDisabled =
    openDisabledReason !== null ||
    currentOpenState.kind === "pending" ||
    flStudioPicker !== null;
  // The filename already heads the screen, so only repeat it here when it
  // distinguishes the current file (another name, another location, or more
  // than one location). Presence and the alternate-selection note always stay.
  const showCurrentFileName =
    data.versions.length > 1 ||
    currentEntry.locationId !== project.locationId ||
    currentEntry.fileName !== project.fileName;
  // A bare filename repeats the heading or the current-file line; only a
  // relative path with folders adds distinguishing information.
  const showLocationPath = currentEntry.relativePath !== currentEntry.fileName;

  const submitOpen = async (action: ProjectOpenAction) => {
    if (openDisabled || libraryAdapter === undefined) return;
    const targetKey = locationKey;
    const targetRecord = openRecordFor(currentEntry);
    const requestId = openRequest.current + 1;
    openRequest.current = requestId;
    setOpenState({ kind: "pending", action, targetKey });
    try {
      const versionAdapter =
        action === "flStudio"
          ? getFlStudioVersionAdapter(libraryAdapter)
          : undefined;
      let versionList: FlStudioVersionList | undefined;
      if (versionAdapter !== undefined) {
        try {
          versionList = await versionAdapter.getFlStudioVersions();
        } catch {
          // Preserve the existing .flp association if detection is unavailable.
        }
      }
      if (openRequest.current !== requestId) return;
      if (versionList !== undefined && versionList.versions.length > 1) {
        setOpenState({ kind: "idle" });
        setFlStudioPickerState({
          targetKey,
          record: targetRecord,
          versions: versionList,
        });
        return;
      }
      const onlyVersion =
        versionList?.versions.length === 1
          ? versionList.versions[0]
          : undefined;
      const result =
        action === "flStudio" &&
        versionAdapter !== undefined &&
        onlyVersion !== undefined
          ? await versionAdapter.openInFlStudioVersion(
              targetRecord,
              onlyVersion.id,
            )
          : action === "flStudio"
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

  const chooseFlStudioVersion = async (versionId: string) => {
    const picker = flStudioPicker;
    const versionAdapter = getFlStudioVersionAdapter(libraryAdapter);
    if (
      picker === null ||
      !picker.versions.versions.some((version) => version.id === versionId)
    ) {
      return;
    }
    const requestId = openRequest.current + 1;
    openRequest.current = requestId;
    setFlStudioPickerState(null);
    setOpenState({
      kind: "pending",
      action: "flStudio",
      targetKey: picker.targetKey,
    });
    try {
      const result =
        versionAdapter === undefined
          ? await libraryAdapter?.openInFlStudio?.(picker.record)
          : await versionAdapter.openInFlStudioVersion(
              picker.record,
              versionId,
            );
      if (openRequest.current !== requestId) return;
      setOpenState(
        result?.action === "flStudio"
          ? { kind: "done", action: "flStudio", targetKey: picker.targetKey }
          : {
              kind: "error",
              action: "flStudio",
              code: "internal",
              targetKey: picker.targetKey,
            },
      );
    } catch (error) {
      if (openRequest.current !== requestId) return;
      setOpenState({
        kind: "error",
        action: "flStudio",
        code: error instanceof LibraryAdapterError ? error.code : "internal",
        targetKey: picker.targetKey,
      });
    }
  };

  const cancelFlStudioVersionPicker = () => {
    if (flStudioPicker === null) return;
    setFlStudioPickerState(null);
    setOpenState({ kind: "idle" });
  };

  const advance = async () => {
    if (nextId === null || stagePending) return;
    const requestedFileId = project.projectFileId;
    setStagePending(true);
    setStageError(null);
    try {
      const updated = await boardAdapter.setStage(requestedFileId, nextId);
      if (updated.projectFileId !== requestedFileId) {
        throw new Error("board write returned another project file.");
      }
      if (
        nextStage?.isTerminal &&
        document.activeElement === advanceRef.current
      ) {
        headerRef.current?.focus();
      }
      onAdvance(updated);
    } catch {
      setStageError("the project could not be moved. try again.");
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
      ? `board ${generated}`
      : `board ${generated} · scan ${lastScan}`;
  const coverageSuffix = coverage === null ? "" : ` · ${coverage}`;
  const freshnessMessage = refreshing
    ? "updating project…"
    : refreshFailed
      ? `refresh failed. showing stale project from ${generated}. ${comparison}${coverageSuffix}`
      : stale
        ? `newer scan available. ${comparison}${coverageSuffix}`
        : lastScan === null
          ? `board ${generated} · no completed scan yet${coverageSuffix}`
          : `${comparison}${coverageSuffix}`;

  return (
    <section
      aria-label={
        shell === null ? undefined : `project summary for ${project.fileName}`
      }
      aria-labelledby={shell === null ? "project-detail-title" : undefined}
      className="project-detail-header"
      ref={headerRef}
      tabIndex={-1}
      data-stage={stage?.builtInKey ?? undefined}
    >
      <Cover id={currentEntry.projectFileId} />
      <p className="eyebrow">
        <ProjectDetailGlyph kind="header" /> project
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
        <span
          className="project-details__badge project-detail-header__marker"
          style={{ borderColor: "var(--stage-color)" }}
        >
          <bdi>{stageName}</bdi>
        </span>
        <span aria-hidden="true"> · </span>
        <span>{presenceSummary(data.versions)}</span>
      </p>
      <p className="project-detail-header__current">
        current file:{" "}
        {showCurrentFileName && (
          <>
            <bdi>{currentEntry.fileName}</bdi>{" "}
          </>
        )}
        <span
          className={`library-presence library-presence--${currentEntry.presence}`}
        >
          {currentEntry.presence === "present" ? "present" : "missing"}
        </span>
        {currentEntry.locationId !== project.locationId && (
          <span> · selected for this view</span>
        )}
      </p>
      {showLocationPath && (
        <p className="project-detail-header__location">
          <bdi>{currentEntry.relativePath}</bdi>
        </p>
      )}
      <ProjectStrip
        qualifier={stripQualifier(currentEntry.compactFacts)}
        readings={stripReadings(currentEntry.compactFacts, currentEntry.bpm)}
        variant="expanded"
      />
      <div
        className="project-detail-progress"
        role="img"
        aria-label={progressLabel}
      >
        <ProgressScale percent={project.progressPercent} />
        <span className="project-detail-progress__value">
          {project.progressPercent === null
            ? "not set"
            : `${project.progressPercent}%`}
        </span>
      </div>
      <div className="project-detail-header__actions">
        <button
          aria-label={`open in FL Studio ${currentEntry.fileName}`}
          aria-describedby={
            openDisabledReason !== null ? "project-detail-open-hint" : undefined
          }
          className="library-button library-button--primary"
          disabled={openDisabledReason !== null}
          aria-disabled={openDisabled || undefined}
          onClick={() => void submitOpen("flStudio")}
          type="button"
        >
          open in FL Studio
        </button>
        <button
          aria-label={`open folder ${currentEntry.fileName}`}
          aria-describedby={
            openDisabledReason !== null ? "project-detail-open-hint" : undefined
          }
          className="library-button library-button--secondary"
          disabled={openDisabledReason !== null}
          aria-disabled={openDisabled || undefined}
          onClick={() => void submitOpen("containingFolder")}
          type="button"
        >
          open folder
        </button>
        {openDisabledReason !== null && (
          <p
            className="project-detail-header__open-hint"
            id="project-detail-open-hint"
          >
            {openDisabledReason === "missing"
              ? "the project file is missing, so it cannot be opened. the library record is kept until a later scan finds the file again."
              : openDisabledReason === "ineligible"
                ? "open actions are available when this project comes from an enabled scan root."
                : "open actions are unavailable in this version of Fruitboard."}
          </p>
        )}
        {stage?.isTerminal === true || nextStage === undefined ? (
          <Link
            className="library-button library-button--secondary"
            to="/library"
          >
            open library
          </Link>
        ) : (
          <button
            className="library-button library-button--secondary"
            aria-disabled={stagePending || undefined}
            ref={advanceRef}
            onClick={() => void advance()}
            type="button"
          >
            {stagePending ? (
              "moving…"
            ) : (
              <span>
                advance to{" "}
                <bdi>{displayBoardStageLabel(nextStage, stages)}</bdi>
              </span>
            )}
          </button>
        )}
        <FlStudioVersionPicker
          open={flStudioPicker !== null}
          versions={flStudioPicker?.versions.versions ?? []}
          lastSelectedVersionId={
            flStudioPicker?.versions.lastSelectedVersionId ?? null
          }
          onOpen={(versionId) => void chooseFlStudioVersion(versionId)}
          onCancel={cancelFlStudioVersionPicker}
        />
      </div>
      <p role="status">
        {currentOpenState.kind === "pending"
          ? "opening..."
          : currentOpenState.kind === "done"
            ? currentOpenState.action === "flStudio"
              ? "FL Studio is opening the project."
              : "opening the containing folder in Explorer."
            : ""}
      </p>
      <p role="status">{stagePending ? "moving..." : ""}</p>
      <p className="library-inline-error" role="alert">
        {currentOpenState.kind === "error"
          ? openActionErrorMessage(
              currentOpenState.action,
              currentOpenState.code,
            )
          : ""}
      </p>
      <p className="library-inline-error" role="alert">
        {stageError ?? ""}
      </p>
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
            refresh project
          </button>
        )}
      </div>
      <ProjectAlbums id={project.projectFileId} />
      <nav aria-label="project sections" className="project-detail-shortcuts">
        {SECTION_IDS.map((id) => (
          <button
            className="shallow-key"
            key={id}
            onClick={() => focusSection(id)}
            type="button"
          >
            {id === "metadata"
              ? "metadata"
              : id === "versions"
                ? "versions"
                : id === "dependencies"
                  ? "dependencies"
                  : id === "exports"
                    ? "exports"
                    : id === "tasks"
                      ? "tasks"
                      : "timeline"}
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
  mediaAssociationsAdapter,
  playbackAccess,
  onOpenPlaybackPreferences,
  onSelectCurrent,
}: {
  readonly boardAdapter: BoardAdapter;
  readonly data: ProjectDetailData;
  readonly currentEntry: BoardProject;
  readonly libraryAdapter: LibraryScanAdapter | undefined;
  readonly mediaAssociationsAdapter?: ExportAssociationsAdapter | undefined;
  readonly playbackAccess?:
    Pick<PlatformPort, "getAppHealth" | "listScanRoots"> | undefined;
  readonly onOpenPlaybackPreferences?: (() => void) | undefined;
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
        boardAdapter={boardAdapter}
        currentEntry={currentEntry}
        data={data}
        details={details}
        libraryAdapter={libraryAdapter}
        noteState={noteState}
        sectionState={sectionState}
        onNoteChanged={(note) => setNoteState({ kind: "ready", note })}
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
      <SectionFrame glyph="exports" id="exports" title="exports">
        <ExportAssociationsPanel
          adapter={mediaAssociationsAdapter}
          playbackAccess={playbackAccess}
          onOpenPlaybackPreferences={onOpenPlaybackPreferences}
          headingId="project-detail-exports-title"
          projectDisplayFilename={data.project.fileName}
          projectFileId={data.project.projectFileId}
          rootId={currentEntry.rootId}
        />
      </SectionFrame>
      <div className="project-detail-lower">
        <TasksSection boardAdapter={boardAdapter} project={data.project} />
        <ProjectTimelineSection
          boardAdapter={boardAdapter}
          details={details}
          project={data.project}
          stages={data.stages}
        />
      </div>
    </>
  );
}

/** Opens a figure group in place, scrolls to it and focuses its summary. */
function jumpToGroup(id: string): void {
  const group = document.getElementById(id);
  if (group instanceof HTMLDetailsElement) {
    group.open = true;
  }
  if (typeof group?.scrollIntoView === "function") {
    group.scrollIntoView({ block: "start" });
  }
  group?.querySelector<HTMLElement>("summary")?.focus();
}

function CountJump({
  id,
  label,
  count,
}: {
  readonly id: string;
  readonly label: string;
  readonly count: number | undefined;
}) {
  const description = count ?? "no verified count";
  return (
    <button
      className="shallow-key"
      type="button"
      aria-controls={id}
      title={`${label} · ${description}`}
      onClick={() => jumpToGroup(id)}
    >
      <span>{label}</span>{" "}
      {count === undefined ? (
        <>
          <strong aria-hidden="true">—</strong>
          <span className="library-visually-hidden">no verified count</span>
        </>
      ) : (
        <strong>{count}</strong>
      )}
    </button>
  );
}

function MetadataSection({
  boardAdapter,
  currentEntry,
  data,
  details,
  libraryAdapter,
  noteState,
  sectionState,
  onNoteChanged,
  onQueued,
  onRefresh,
  onRetryNote,
}: {
  readonly boardAdapter: BoardAdapter;
  readonly currentEntry: BoardProject;
  readonly data: ProjectDetailData;
  readonly details: ProjectDetails | null;
  readonly libraryAdapter: LibraryScanAdapter | undefined;
  readonly noteState: NoteState;
  readonly sectionState: SectionState;
  readonly onNoteChanged: (note: ProjectNote) => void;
  readonly onQueued: () => void;
  readonly onRefresh: () => void;
  readonly onRetryNote: () => void;
}) {
  const [noteHistoryOpen, setNoteHistoryOpen] = useState(false);
  const note = noteState.kind === "ready" ? noteState.note : null;
  const noteCleared = note !== null && isClearedProjectNote(note);
  const noteNeverSaved = note !== null && isNeverSavedProjectNote(note);
  const noteHistoryId = `project-detail-note-history-${data.project.projectFileId}`;
  const stage = data.stages.find((entry) => entry.id === data.project.stageId);
  const availableDetails =
    details !== null && details.state === "available" ? details : null;
  const tempoFact = availableDetails?.facts.find(
    (fact) => fact.key === "baseTempoBpm",
  );

  const tempo = Number(tempoFact?.value);
  const beatMs =
    tempoFact?.status === "extracted" &&
    !availableDetails?.warnings?.includes("unverified_build") &&
    Number.isFinite(tempo) &&
    tempo > 0 &&
    Number.isFinite(60000 / tempo)
      ? 60000 / tempo
      : null;
  return (
    <SectionFrame glyph="metadata" id="metadata" title="metadata">
      <p aria-atomic="true" aria-live="polite" role="status">
        {sectionState.kind === "loading"
          ? "loading saved metadata…"
          : noteState.kind === "loading"
            ? "loading note…"
            : ""}
      </p>
      <p aria-atomic="true" role="alert">
        {sectionState.kind === "error"
          ? "metadata could not be read safely."
          : noteState.kind === "error"
            ? "note could not be read."
            : ""}
      </p>
      {sectionState.kind === "error" && (
        <>
          <button
            className="library-button library-button--secondary"
            onClick={onRefresh}
            type="button"
          >
            refresh details
          </button>
        </>
      )}
      {details !== null && details.state === "disabled" && (
        <p>project details are unavailable in this version of Fruitboard.</p>
      )}
      {details !== null && details.state === "no_current" && (
        <>
          <p>no saved metadata yet</p>
          <p>
            the file may be missing, changed, not yet analyzed, or unsupported.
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
            refresh details
          </button>
        </>
      )}
      {details !== null && details.state === "available" && (
        <>
          <p className="project-detail-meta-line">
            {details.outcome === "partial"
              ? "partial coverage"
              : "supported fields read"}
            {" · matched the scanned file."}
          </p>
          {details.warnings?.includes("unverified_events") && (
            <p>
              some saved events are not understood. supported fields are still
              shown.
            </p>
          )}
          {details.warnings?.includes("unverified_build") && (
            <p>
              this project was saved by an unverified FL Studio build
              {details.provenance
                ? ` (era ${details.provenance.savedEra})`
                : ""}
              . values below are partial and unverified; do not treat them as
              trusted facts.
            </p>
          )}
          <figure className="project-detail-tempo-figure">
            <figcaption>02a · base tempo</figcaption>
            {tempoFact !== undefined &&
            tempoFact.value !== null &&
            tempoFact.value !== undefined ? (
              <p className="project-detail-tempo-figure__value">
                <span className="project-detail-tempo-figure__digits">
                  {tempoFact.value}
                </span>{" "}
                <span className="project-detail-tempo-figure__unit">
                  BPM
                  <span className="library-visually-hidden">
                    {" "}
                    beats per minute
                  </span>
                </span>{" "}
                <span
                  className={`project-details__badge project-details__badge--${tempoFact.status}`}
                >
                  {tempoFact.status}
                </span>
              </p>
            ) : (
              <p className="project-detail-tempo-figure__value">
                <span aria-hidden="true">—</span>
                <span className="library-visually-hidden">
                  no verified tempo
                </span>{" "}
                <span className="project-details__badge project-details__badge--unavailable">
                  unverified
                </span>
              </p>
            )}
            {beatMs !== null && (
              <dl
                className="beat-times"
                aria-label="Calculated durations at base tempo"
              >
                {[1, 2, 4].map((division) => (
                  <div key={division}>
                    <dt>
                      {division === 1
                        ? "1 beat"
                        : division === 2
                          ? "½ beat"
                          : "¼ beat"}
                    </dt>
                    <dd>{Number((beatMs / division).toFixed(1))} ms</dd>
                    <svg
                      aria-hidden="true"
                      viewBox="0 0 120 16"
                      fill="none"
                      stroke="currentColor"
                    >
                      <path d="M1 15H119" stroke="var(--guide)" />
                      {Array.from({ length: 17 }, (_, i) => (
                        <path
                          key={i}
                          d={`M${2 + i * 7.25} 15V${i % (16 / division) === 0 ? 1 : 11}`}
                        />
                      ))}
                    </svg>
                  </div>
                ))}
              </dl>
            )}
          </figure>
        </>
      )}
      {availableDetails !== null && (
        <div
          className="project-detail-count-jumps"
          role="group"
          aria-label="Jump to project details"
        >
          <CountJump
            id="project-detail-channels"
            label="channels"
            count={availableDetails.channels.length}
          />
          <CountJump
            id="project-detail-patterns"
            label="patterns"
            count={
              availableDetails.patterns?.state === "available"
                ? availableDetails.patterns.count
                : undefined
            }
          />
          <CountJump
            id="project-detail-mixer-inserts"
            label="mixer inserts"
            count={
              availableDetails.mixerInserts?.state === "available"
                ? availableDetails.mixerInserts.count
                : undefined
            }
          />
        </div>
      )}
      <dl className="project-detail-facts">
        <ManualFact label="display name" value={data.project.fileName} />
        {details !== null &&
          details.state === "available" &&
          details.facts.slice(0, 3).map((fact) => (
            <div key={fact.key}>
              <dt>{FACT_LABELS[fact.key]}</dt>
              <dd>
                <span className="project-detail-fact-value">
                  <strong>{formatProjectFact(fact)}</strong>
                  <span
                    className={`project-details__badge project-details__badge--${fact.status}`}
                  >
                    {fact.status}
                  </span>
                  {fact.provenance !== undefined && (
                    <span
                      className={`project-details__badge project-details__badge--provenance-${fact.provenance}`}
                    >
                      {fact.provenance === "partial" ? "partial" : "unverified"}
                    </span>
                  )}
                </span>
                {fact.explanation !== null &&
                  fact.explanation !== undefined && <p>{fact.explanation}</p>}
              </dd>
            </div>
          ))}
        <ManualFact
          label="stage"
          value={
            stage === undefined
              ? "unknown stage"
              : displayBoardStageLabel(stage, data.stages)
          }
        />
        <ManualFact
          label="progress"
          value={
            data.project.progressPercent === null
              ? "not set"
              : `${data.project.progressPercent}%`
          }
        />
        <div>
          <dt>project note</dt>
          <dd>
            {noteState.kind === "loading" ? (
              <span>loading note…</span>
            ) : noteState.kind === "error" ? (
              <>
                note could not be read.{" "}
                <button
                  className="library-button library-button--secondary"
                  onClick={onRetryNote}
                  type="button"
                >
                  retry note
                </button>
              </>
            ) : note === null || noteNeverSaved ? (
              "not set"
            ) : noteCleared ? (
              <>
                <bdi>cleared note</bdi>{" "}
                <span className="project-details__badge project-details__badge--manual">
                  manual
                </span>
                {formatProjectNoteDate(note.updatedAtMs) !== null && (
                  <p className="project-detail-note">
                    last saved {formatProjectNoteDate(note.updatedAtMs)}
                  </p>
                )}
              </>
            ) : (
              <>
                <bdi>
                  {note.title.trim() === "" ? "untitled note" : note.title}
                </bdi>{" "}
                <span className="project-details__badge project-details__badge--manual">
                  manual
                </span>
                {note.body.trim() !== "" && (
                  <div className="project-detail-note">
                    <ProjectNoteBodyPreview
                      body={note.body}
                      documentVersion={note.documentVersion}
                    />
                  </div>
                )}
              </>
            )}
            {note !== null && !noteNeverSaved && (
              <div className="project-detail-note-history">
                <button
                  aria-controls={noteHistoryOpen ? noteHistoryId : undefined}
                  aria-expanded={noteHistoryOpen}
                  className="library-button library-button--secondary"
                  type="button"
                  onClick={() => setNoteHistoryOpen((open) => !open)}
                >
                  note history
                </button>
                {noteHistoryOpen && (
                  <ProjectNoteHistoryPanel
                    adapter={boardAdapter}
                    currentNote={note}
                    historyId={noteHistoryId}
                    projectFileId={data.project.projectFileId}
                    onLatestLoaded={onNoteChanged}
                    onRestored={onNoteChanged}
                  />
                )}
              </div>
            )}
          </dd>
        </div>
        <ManualFact label="current file" value={currentEntry.fileName} />
      </dl>
      {availableDetails !== null && (
        <div className="project-sections">
          <DetailGroup
            icon={ChannelsFrameIcon}
            id="project-detail-channels"
            label="Channels and instruments"
            value={String(availableDetails.channels.length)}
          >
            <ProjectChannels
              key={availableDetails.snapshotId}
              channels={availableDetails.channels}
            />
          </DetailGroup>
          <DetailGroup
            icon={PatternsFrameIcon}
            id="project-detail-patterns"
            label="Patterns and notes"
            value={
              availableDetails.patterns?.state === "available"
                ? String(availableDetails.patterns.count)
                : "no verified count"
            }
          >
            <ProjectPatterns
              key={`patterns:${availableDetails.snapshotId}`}
              patterns={availableDetails.patterns}
              notes={availableDetails.patternNoteCounts}
              sequences={availableDetails.patternNoteSequences}
              channels={availableDetails.channels}
            />
          </DetailGroup>
        </div>
      )}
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
      title="versions"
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
              <span>{isCurrent ? "current" : "alternate location"}</span>
              <span
                className={`library-presence library-presence--${entry.presence}`}
              >
                {entry.presence === "present" ? "present" : "missing"}
              </span>
              <span className="project-detail-mono">
                {formatVersionSize(entry.byteSize)}
              </span>
              <span className="project-detail-mono">
                {formatBoardTime(entry.modifiedAt)}
              </span>
              {!isCurrent && (
                <button
                  aria-label={`make ${entry.fileName} the current file`}
                  className="library-button library-button--secondary"
                  onClick={() => onSelectCurrent(entry)}
                  type="button"
                >
                  make current
                </button>
              )}
            </li>
          );
        })}
      </ul>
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
      return `checked in ${currentEntry.rootDisplayName}: no result`;
    }
    if (present > 0 && notFound === 0 && notChecked === 0) {
      return `checked in ${currentEntry.rootDisplayName}: found`;
    }
    if (notFound > 0 && present === 0 && notChecked === 0) {
      return `checked in ${currentEntry.rootDisplayName}: not found`;
    }
    return `checked in ${currentEntry.rootDisplayName}: ${parts.join(", ")}`;
  };

  return (
    <SectionFrame
      count={count}
      glyph="dependencies"
      id="dependencies"
      title="dependencies"
    >
      <p aria-atomic="true" aria-live="polite" role="status">
        {sectionState.kind === "loading" ? "loading saved dependencies…" : ""}
      </p>
      <p aria-atomic="true" role="alert">
        {sectionState.kind === "error" ? "dependencies could not be read." : ""}
      </p>
      {sectionState.kind === "error" && (
        <>
          <button
            className="library-button library-button--secondary"
            onClick={onRetry}
            type="button"
          >
            try again
          </button>
        </>
      )}
      {details !== null && details.state === "disabled" && (
        <p>saved dependencies are unavailable in this version of Fruitboard.</p>
      )}
      {details !== null && details.state === "no_current" && (
        <p>
          not analyzed yet. saved dependencies appear here after analysis; see
          metadata above.
        </p>
      )}
      {details !== null && details.state === "available" && (
        <>
          {verifiedEmpty ? (
            <p>no saved dependencies</p>
          ) : (
            <>
              <div className="dependency-groups">
                <section>
                  <h3>
                    <PluginsPlugIcon />
                    plugins
                  </h3>
                  <ReadingGuide title="Installation unchecked">
                    <p>
                      Fruitboard has not checked plugin installation or
                      availability.
                    </p>
                  </ReadingGuide>
                  {details.pluginReferences === undefined ? (
                    <p>
                      this version of the app did not report plugin references
                      for this result.
                    </p>
                  ) : plugins.length === 0 ? (
                    <p>
                      no saved plugin references were reported for this
                      snapshot.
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
                </section>
                <section>
                  <h3>
                    <SamplesFrameIcon />
                    samples
                  </h3>
                  <ReadingGuide title="Saved file references">
                    <p>
                      a saved reference does not prove a file is present or
                      missing.
                    </p>
                  </ReadingGuide>
                  {details.sampleReferences === undefined ? (
                    <p>
                      this version of the app did not report sample references
                      for this result.
                    </p>
                  ) : sampleGroups.length === 0 ? (
                    <p>
                      no saved sample references were reported for this
                      snapshot.
                    </p>
                  ) : (
                    <ul>
                      {sampleGroups.map((group) => {
                        const checkLabel = checkLabelFor(group.positions);
                        return (
                          <li key={`${group.label}-${group.form}`}>
                            <bdi>{group.label}</bdi> (
                            {sampleFormLabel(group.form)},{" "}
                            {referenceCountLabel(group.references)})
                            {group.provenance.map((provenance) => (
                              <span
                                className={`project-details__badge project-details__badge--provenance-${provenance}`}
                                key={provenance}
                              >
                                {provenance === "partial"
                                  ? "partial"
                                  : "unverified"}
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
                </section>
              </div>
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
          <div className="project-sections">
            <DetailGroup
              icon={MixerFrameIcon}
              id="project-detail-mixer-inserts"
              label="Mixer inserts"
              tone="mixer"
              value={
                details.mixerInserts?.state === "available"
                  ? String(details.mixerInserts.count)
                  : "no verified count"
              }
            >
              <SavedMixerInserts
                key={`mixer:${details.snapshotId}`}
                mixer={details.mixerInserts}
              />
            </DetailGroup>
          </div>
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
      title="tasks"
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
  details,
  project,
  stages,
}: {
  readonly boardAdapter: BoardAdapter;
  readonly details: ProjectDetails | null;
  readonly project: BoardProject;
  readonly stages: ProjectDetailData["stages"];
}) {
  const timeline = usePagedTimeline(boardAdapter, project.projectFileId, true);
  const { prepareFocus } = useFocusAfterCommit();
  const loadMoreButtonReference = useRef<HTMLButtonElement>(null);
  const loadMoreRestoreFocus = useRef<ReturnType<typeof prepareFocus> | null>(
    null,
  );
  const wasLoadingMore = useRef(false);
  useLayoutEffect(() => {
    const loadingMore =
      timeline.state.kind === "ready" && timeline.state.loadingMore;
    if (!loadingMore && wasLoadingMore.current) {
      const restoreFocus = loadMoreRestoreFocus.current;
      loadMoreRestoreFocus.current = null;
      // A failed older page already announces through the alert below;
      // restoring focus would announce a second time.
      if (!(timeline.state.kind === "ready" && timeline.state.refreshError)) {
        restoreFocus?.(
          () =>
            loadMoreButtonReference.current ??
            document.getElementById("project-detail-timeline-title"),
        );
      }
    }
    wasLoadingMore.current = loadingMore;
  });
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
      return stage === undefined
        ? stageId
        : displayBoardStageLabel(stage, stages);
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

  const saved =
    details?.state === "available" && details.facts.length > 3 ? details : null;
  return (
    <SectionFrame glyph="timeline" id="timeline" title="timeline">
      {saved && (
        <div className="project-timeline" key={saved.snapshotId}>
          <TimelineContent facts={saved.facts.slice(3)} />
        </div>
      )}
      <p aria-atomic="true" aria-live="polite" role="status">
        {loading
          ? "loading timeline…"
          : timelineState.kind === "ready" && timelineState.loadingMore
            ? "loading older entries…"
            : ""}
      </p>
      <p aria-atomic="true" role="alert">
        {!loading && error
          ? "timeline could not be read."
          : timelineState.kind === "ready" && timelineState.refreshError
            ? "older history could not be loaded."
            : ""}
      </p>
      {!loading && error && (
        <>
          <button
            className="library-button library-button--secondary"
            onClick={retry}
            type="button"
          >
            try again
          </button>
        </>
      )}
      {!loading && !error && ready && timelineState.kind === "ready" && (
        <>
          {feed.length === 0 ? (
            <p className="timeline-empty">
              <strong>Activity</strong>
              <span>nothing recorded yet</span>
            </p>
          ) : (
            <ol className="board-timeline__list">
              {feed.map((entry) =>
                entry.kind === "journal" ? (
                  <li
                    className="board-timeline__item board-timeline__item--journal"
                    key={`journal-${entry.id}`}
                  >
                    <p className="board-timeline__sentence">
                      <strong>journal</strong>{" "}
                      <bdi>{journalExcerpt(entry.body)}</bdi>
                    </p>
                    <p className="board-timeline__time">
                      <time dateTime={entry.occurredAt}>
                        {entry.occurredAt.slice(0, 10)}
                      </time>
                      {entry.edited && <> · edited</>}
                    </p>
                  </li>
                ) : (
                  <li
                    className="board-timeline__item"
                    key={`activity-${entry.id}`}
                  >
                    <p className="board-timeline__sentence">
                      <bdi>
                        {describeTimelineEvent(entry.event, stageNameOf)}
                      </bdi>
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
              showing {journalReady.entries.length} of{" "}
              {journalReady.totalEntries} journal entries.
            </p>
          )}
          {timelineState.hasMore && (
            <button
              aria-disabled={timelineState.loadingMore || undefined}
              className="library-button library-button--secondary"
              onClick={() => {
                if (timelineState.loadingMore) return;
                loadMoreRestoreFocus.current = prepareFocus();
                timeline.loadMore();
              }}
              ref={loadMoreButtonReference}
              type="button"
            >
              {timelineState.loadingMore ? "loading…" : "show older entries"}
            </button>
          )}
        </>
      )}
    </SectionFrame>
  );
}
