import { useEffect, useState } from "react";
import { Link } from "react-router";
import { displayBoardStageName } from "../board/contracts";
import type {
  LibraryRenderContext,
  LibraryScanAdapter,
  PublishedFileLocation,
} from "./contracts";
import {
  FACT_LABELS,
  formatProjectFact,
  type ProjectDetails,
  type ProjectFact,
  type ProjectFactKey,
} from "./projectDetails";
import {
  ProjectDetailsSections,
  ProjectFutureSections,
} from "./ProjectDetailsSections";
import { OPEN_DISABLED_COPY, useProjectOpenActions } from "./openActions";
import { ProjectOpenActions } from "./ProjectOpenActions";
import { ProjectAnalysisAction } from "./ProjectAnalysisAction";
import { ProjectAnalysisStatus } from "./ProjectAnalysisStatus";
import {
  AlertFrameIcon,
  FolderSearchIcon,
  MissingFrameIcon,
  PresentFrameIcon,
  ProjectFileIcon,
  RefreshFrameIcon,
  UnavailableFrameIcon,
} from "./icons";

export type ProjectBuiltInStageKey =
  "idea" | "sketch" | "arrangement" | "mix" | "finished";

export interface ProjectStageMembership {
  readonly builtInKey?: string | null;
  readonly name?: string;
  /** Optional already-resolved label for a renamed or custom stage. */
  readonly displayName?: string;
}

const BUILT_IN_STAGE_KEYS = new Set<string>([
  "idea",
  "sketch",
  "arrangement",
  "mix",
  "finished",
]);

function resolveStage(stage: ProjectStageMembership | null | undefined): {
  readonly key: ProjectBuiltInStageKey | null;
  readonly label: string;
} {
  if (stage === null || stage === undefined)
    return { key: null, label: "not set" };
  const rawKey = typeof stage.builtInKey === "string" ? stage.builtInKey : null;
  const key =
    rawKey !== null && BUILT_IN_STAGE_KEYS.has(rawKey)
      ? (rawKey as ProjectBuiltInStageKey)
      : null;
  const name =
    typeof stage.name === "string" && stage.name.length > 0
      ? stage.name
      : typeof stage.displayName === "string" && stage.displayName.length > 0
        ? stage.displayName
        : undefined;
  const label = displayBoardStageName({
    builtInKey: rawKey,
    ...(name === undefined ? {} : { name }),
  });
  return { key, label: label.length === 0 ? "not set" : label };
}

type AvailableDetails = Extract<ProjectDetails, { state: "available" }>;

type State =
  | { readonly kind: "loading" }
  | { readonly kind: "error"; readonly sourceKey: string }
  | {
      readonly kind: "ready";
      readonly details: ProjectDetails;
      readonly sourceKey: string;
    };

function summaryFact(
  facts: readonly ProjectFact[],
  key: ProjectFactKey,
): string {
  const fact = facts.find((candidate) => candidate.key === key);
  if (
    fact === undefined ||
    fact.value === null ||
    fact.status === "unavailable" ||
    fact.status === "unsupported"
  ) {
    return "not set";
  }
  return formatProjectFact(fact);
}

function directoryLabel(record: PublishedFileLocation): string {
  const folder = record.relativePath.split(/[\\/]/).slice(0, -1).join(" / ");
  return folder
    ? `${record.rootDisplayName} / ${folder}`
    : record.rootDisplayName;
}

/**
 * Proposed single-project workspace from the responsive-states design. It is
 * intentionally not routed yet: the Library details expansion remains the
 * shipped project-detail surface until the owner chooses a route.
 */
export function ProjectsView({
  adapter,
  record,
  stage = null,
  sourceEligible = true,
  renderContext = "native",
}: {
  readonly adapter: LibraryScanAdapter;
  readonly record: PublishedFileLocation;
  readonly stage?: ProjectStageMembership | null;
  readonly sourceEligible?: boolean;
  readonly renderContext?: LibraryRenderContext;
}) {
  const [refresh, setRefresh] = useState(0);
  const [loadedState, setState] = useState<State>({ kind: "loading" });
  const [lastAvailable, setLastAvailable] = useState<{
    readonly identityKey: string;
    readonly details: AvailableDetails;
  } | null>(null);
  const { rootId, locationId, byteSize, modifiedAt, presence } = record;
  const identityKey = JSON.stringify([
    rootId,
    locationId,
    byteSize,
    modifiedAt,
  ]);
  const sourceKey = JSON.stringify([
    rootId,
    locationId,
    byteSize,
    modifiedAt,
    presence,
    sourceEligible,
  ]);
  // Keep open-action state above all conditionally rendered state panels so a
  // close/reopen or state transition cannot launch a second native open.
  const openActions = useProjectOpenActions({
    adapter,
    record,
    sourceEligible,
  });
  const state: State =
    loadedState.kind !== "loading" && loadedState.sourceKey !== sourceKey
      ? { kind: "loading" }
      : loadedState;
  useEffect(() => {
    let disposed = false;
    const requestRecord = { rootId, locationId, byteSize, modifiedAt };
    const pending = Promise.resolve().then<ProjectDetails>(
      () =>
        adapter.getProjectDetails?.(requestRecord) ?? {
          rootId,
          locationId,
          state: "disabled",
        },
    );
    void pending.then(
      (details) => {
        if (disposed) return;
        if (details.state === "available") {
          setLastAvailable({ identityKey, details });
        }
        setState({ kind: "ready", details, sourceKey });
      },
      () => {
        if (!disposed) setState({ kind: "error", sourceKey });
      },
    );
    return () => {
      disposed = true;
    };
  }, [
    adapter,
    refresh,
    rootId,
    locationId,
    byteSize,
    modifiedAt,
    presence,
    sourceEligible,
    sourceKey,
    identityKey,
  ]);
  const refreshDetails = () => {
    setState({ kind: "loading" });
    setRefresh((count) => count + 1);
  };
  const details = state.kind === "ready" ? state.details : null;
  const retainedAvailable =
    lastAvailable?.identityKey === identityKey ? lastAvailable.details : null;
  const currentAvailable =
    details !== null && details.state === "available" ? details : null;
  const availableDetails =
    currentAvailable ??
    (state.kind === "error" || state.kind === "ready"
      ? retainedAvailable
      : null);
  const identityChangedSinceLoad =
    lastAvailable !== null && lastAvailable.identityKey !== identityKey;
  const changedFile =
    (details !== null &&
      details.state !== "disabled" &&
      details.analysis?.state === "stale") ||
    (identityChangedSinceLoad &&
      (state.kind === "error" ||
        (state.kind === "ready" && details?.state !== "available")));
  const offline =
    state.kind === "ready" &&
    (presence === "missing" ||
      !sourceEligible ||
      details?.state === "disabled" ||
      openActions.openDisabledReason === "unavailable" ||
      changedFile);
  const projectsState =
    state.kind === "loading"
      ? "loading"
      : state.kind === "error"
        ? "error"
        : offline
          ? "offline"
          : availableDetails !== null
            ? "populated"
            : "empty";
  const resolvedStage = resolveStage(stage);
  const summary = availableDetails
    ? [
        {
          label: FACT_LABELS.baseTempoBpm,
          value: summaryFact(availableDetails.facts, "baseTempoBpm"),
        },
        {
          label: FACT_LABELS.savedVersion,
          value: summaryFact(availableDetails.facts, "savedVersion"),
        },
        {
          label: FACT_LABELS.channelCount,
          value: summaryFact(availableDetails.facts, "channelCount"),
        },
      ]
    : null;
  const detailsDisabled = details?.state === "disabled";
  const actionsUnavailable = openActions.openDisabledReason === "unavailable";
  const offlineHeading =
    presence === "missing"
      ? "missing file"
      : changedFile
        ? "file changed"
        : openActions.openDisabledReason === "ineligible"
          ? "open actions are unavailable"
          : detailsDisabled && actionsUnavailable
            ? "project details and open actions are unavailable"
            : detailsDisabled
              ? "project details are unavailable"
              : "open actions are unavailable";
  const offlineMessage =
    presence === "missing"
      ? OPEN_DISABLED_COPY.missing
      : changedFile
        ? "the file changed since it was scanned. refresh details before trying again."
        : openActions.openDisabledReason === "ineligible"
          ? OPEN_DISABLED_COPY.ineligible
          : detailsDisabled && actionsUnavailable
            ? "project details are unavailable in this version of Fruitboard. open actions are unavailable in this version of Fruitboard."
            : detailsDisabled
              ? "project details are unavailable in this version of Fruitboard."
              : OPEN_DISABLED_COPY.unavailable;
  const analysisContext = details ?? retainedAvailable;

  return (
    <div
      className="projects-view"
      data-projects-state={projectsState}
      data-review-adapter={
        renderContext === "review-harness" ? "fake-or-proposed" : "native"
      }
    >
      {renderContext === "review-harness" && (
        <span className="library-review-badge">
          review harness · fake adapter
        </span>
      )}
      <header className="projects-header">
        <div className="projects-header__leading">
          <div className="projects-identity">
            <ProjectFileIcon className="projects-identity__icon" />
            <div className="projects-identity__copy">
              <p className="eyebrow">projects</p>
              <h2 className="projects-header__name">
                <bdi>{record.fileName}</bdi>
              </h2>
              <p className="projects-header__path">
                <bdi>{directoryLabel(record)}</bdi>
              </p>
            </div>
          </div>
          <div className="projects-header__meta">
            <span
              className={`library-presence library-presence--${record.presence}`}
            >
              {record.presence === "present" ? (
                <PresentFrameIcon className="app-icon app-icon--small" />
              ) : (
                <MissingFrameIcon className="app-icon app-icon--small" />
              )}
              {record.presence === "present" ? "present" : "missing"}
            </span>
            <p
              className="projects-stage"
              data-stage={resolvedStage.key ?? undefined}
            >
              <span className="projects-stage__label">
                stage: <bdi>{resolvedStage.label}</bdi>
              </span>
            </p>
          </div>
        </div>
        {summary !== null && (
          <dl aria-label="saved facts summary" className="projects-summary">
            {summary.map((item) => (
              <div key={item.label}>
                <dt>{item.label}</dt>
                <dd>{item.value}</dd>
              </div>
            ))}
          </dl>
        )}
      </header>

      <div className="projects-action-bar">
        <ProjectOpenActions
          actions={openActions}
          disabledUntilReady={state.kind === "loading"}
          hideDisabledReason={offline}
          record={record}
        />
        <button
          className="library-button library-button--secondary"
          type="button"
          aria-label={`refresh details ${record.fileName}`}
          disabled={state.kind === "loading"}
          onClick={refreshDetails}
        >
          <RefreshFrameIcon className="library-button__icon" />
          refresh details
        </button>
      </div>

      {state.kind === "loading" && (
        <section
          aria-busy="true"
          aria-labelledby="projects-loading-title"
          className="projects-state-panel projects-state-panel--loading"
        >
          <p className="eyebrow">saved project details</p>
          <div aria-hidden="true" className="projects-state-panel__frame" />
          <h2 id="projects-loading-title">loading project details</h2>
          <p role="status">reading saved project details…</p>
        </section>
      )}

      <section
        aria-atomic="true"
        aria-labelledby={
          state.kind === "error" ? "projects-error-title" : undefined
        }
        className={
          state.kind === "error"
            ? "projects-state-panel projects-state-panel--error"
            : undefined
        }
        key="projects-load-error-alert"
        role="alert"
        style={
          state.kind === "error"
            ? undefined
            : { position: "absolute", margin: 0 }
        }
      >
        {state.kind === "error" && (
          <>
            <AlertFrameIcon className="projects-state-panel__icon" />
            <div>
              <h2 id="projects-error-title">
                project details could not be read safely
              </h2>
              <p>refresh details to try again.</p>
            </div>
          </>
        )}
      </section>

      {state.kind === "ready" && projectsState === "offline" && (
        <section
          aria-labelledby="projects-offline-title"
          className="projects-state-panel projects-state-panel--offline"
        >
          {presence === "missing" ? (
            <MissingFrameIcon className="projects-state-panel__icon" />
          ) : changedFile ? (
            <AlertFrameIcon className="projects-state-panel__icon" />
          ) : (
            <UnavailableFrameIcon className="projects-state-panel__icon" />
          )}
          <div>
            <h2 id="projects-offline-title">{offlineHeading}</h2>
            <p>{offlineMessage}</p>
          </div>
        </section>
      )}

      {state.kind === "ready" && projectsState === "empty" && (
        <section
          aria-labelledby="projects-empty-title"
          className="projects-state-panel"
        >
          <FolderSearchIcon className="projects-state-panel__icon" />
          <div>
            <h2 id="projects-empty-title">no current saved project details</h2>
            <p>
              the file may be missing, changed, not yet analyzed, or
              unsupported.
            </p>
          </div>
          <Link className="inline-action" to="/library">
            open library record
          </Link>
        </section>
      )}

      {state.kind !== "loading" && availableDetails !== null && (
        <section
          aria-labelledby="projects-sections-title"
          className="projects-section-stack"
        >
          <div className="projects-section-stack__heading">
            <h3 id="projects-sections-title">saved project details</h3>
          </div>
          <ProjectDetailsSections
            adapter={adapter}
            details={availableDetails}
            record={record}
            showFutureSections
          />
        </section>
      )}

      {state.kind === "ready" &&
        (projectsState === "empty" || projectsState === "offline") &&
        availableDetails === null && (
          <section
            aria-label="planned project sections"
            className="projects-section-stack"
          >
            <ProjectFutureSections />
          </section>
        )}

      {state.kind !== "loading" &&
        analysisContext !== null &&
        analysisContext.state !== "disabled" && (
          <>
            <ProjectAnalysisAction
              key={`${rootId}:${locationId}:${byteSize}:${modifiedAt}:${sourceEligible}`}
              adapter={adapter}
              record={record}
              request={analysisContext.analysisRequest}
              hasFacts={analysisContext.state === "available"}
              failed={
                analysisContext.analysis?.state === "failed" ||
                analysisContext.analysis?.state === "cancelled"
              }
              onQueued={() => {
                setRefresh((count) => count + 1);
              }}
            />
            <ProjectAnalysisStatus
              analysis={analysisContext.analysis}
              hasFacts={analysisContext.state === "available"}
            />
          </>
        )}
    </div>
  );
}
