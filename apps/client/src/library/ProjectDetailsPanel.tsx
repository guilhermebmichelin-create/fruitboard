import { useEffect, useRef, useState, type ReactNode } from "react";
import {
  Activity,
  ChevronDown,
  CircuitBoard,
  FileClock,
  Piano,
  SlidersVertical,
  Waves,
  type LucideIcon,
} from "lucide-react";
import {
  LibraryAdapterError,
  type LibraryErrorCode,
  type LibraryScanAdapter,
  type ProjectOpenAction,
  type PublishedFileLocation,
} from "./contracts";
import { ProjectChannels } from "./ProjectChannels";
import { ProjectPatterns } from "./SavedPatterns";
import { SavedAutomationCounts } from "./SavedAutomationCounts";
import { SavedMixerInserts } from "./SavedMixerInserts";
import { ProjectSamples } from "./ProjectSamples";
import { ProjectPlugins } from "./ProjectPlugins";
import { ProjectAnalysisStatus } from "./ProjectAnalysisStatus";
import { ProjectAnalysisAction } from "./ProjectAnalysisAction";
import {
  FACT_LABELS,
  FACT_NOTES,
  formatProjectFact,
  type ProjectDetails,
  type ProjectFact,
} from "./projectDetails";

type OpenActionState =
  | { readonly kind: "idle" }
  | { readonly kind: "pending"; readonly action: ProjectOpenAction }
  | { readonly kind: "done"; readonly action: ProjectOpenAction }
  | {
      readonly kind: "error";
      readonly action: ProjectOpenAction;
      readonly code: LibraryErrorCode;
    };

type State =
  | { readonly kind: "loading" }
  | { readonly kind: "error"; readonly sourceKey: string }
  | {
      readonly kind: "ready";
      readonly details: ProjectDetails;
      readonly sourceKey: string;
    };

/** Parent keys by scan snapshot and row fingerprint; new results clear facts. */
export function ProjectDetailsPanel({
  adapter,
  record,
  sourceEligible = true,
  idPrefix = "project-details",
}: {
  readonly adapter: LibraryScanAdapter;
  readonly record: PublishedFileLocation;
  readonly sourceEligible?: boolean;
  readonly idPrefix?: string;
}) {
  const [open, setOpen] = useState(false);
  const [refresh, setRefresh] = useState(0);
  const [loadedState, setState] = useState<State>({ kind: "loading" });
  const { rootId, locationId, byteSize, modifiedAt, presence } = record;
  const sourceKey = JSON.stringify([
    rootId,
    locationId,
    byteSize,
    modifiedAt,
    presence,
    sourceEligible,
  ]);
  // Hide old content synchronously when authority changes, before the effect's
  // replacement read resolves. Its response still has the disposal fence.
  const state: State =
    loadedState.kind !== "loading" && loadedState.sourceKey !== sourceKey
      ? { kind: "loading" }
      : loadedState;
  // Open-action outcomes are fenced by the same source key as the details
  // read: a changed row never inherits an earlier action's message.
  const [loadedOpenAction, setLoadedOpenAction] = useState<{
    readonly sourceKey: string;
    readonly value: OpenActionState;
  }>({ sourceKey: "", value: { kind: "idle" } });
  const openActionState: OpenActionState =
    loadedOpenAction.sourceKey === sourceKey
      ? loadedOpenAction.value
      : { kind: "idle" };
  const openBusy = useRef(false);
  const openActive = useRef(true);
  useEffect(() => {
    openActive.current = true;
    return () => {
      openActive.current = false;
    };
  }, []);
  const openMethodMissing =
    adapter.openInFlStudio === undefined ||
    adapter.openContainingFolder === undefined;
  const openDisabledReason =
    presence === "missing"
      ? "missing"
      : !sourceEligible
        ? "ineligible"
        : openMethodMissing
          ? "unavailable"
          : null;
  const openButtonsDisabled =
    openDisabledReason !== null || openActionState.kind === "pending";
  const submitOpenAction = async (action: ProjectOpenAction) => {
    if (openBusy.current || openDisabledReason !== null) return;
    openBusy.current = true;
    setLoadedOpenAction({
      sourceKey,
      value: { kind: "pending", action },
    });
    // Only the Library identity/fingerprint crosses the boundary; native
    // code resolves and revalidates the stored path itself.
    const requestRecord = { rootId, locationId, byteSize, modifiedAt };
    try {
      const result =
        action === "flStudio"
          ? await adapter.openInFlStudio?.(requestRecord)
          : await adapter.openContainingFolder?.(requestRecord);
      if (!openActive.current) return;
      setLoadedOpenAction({
        sourceKey,
        value:
          result?.action === action
            ? { kind: "done", action }
            : { kind: "error", action, code: "internal" },
      });
    } catch (error) {
      if (!openActive.current) return;
      setLoadedOpenAction({
        sourceKey,
        value: {
          kind: "error",
          action,
          code: error instanceof LibraryAdapterError ? error.code : "internal",
        },
      });
    } finally {
      openBusy.current = false;
    }
  };
  useEffect(() => {
    if (!open) return;
    let disposed = false;
    // The request carries only row identity/fingerprint; names and paths never
    // become arguments. Older adapters explicitly show metadata unavailable.
    const requestRecord = { rootId, locationId, byteSize, modifiedAt };
    const pending =
      presence === "missing" || !sourceEligible
        ? Promise.resolve<ProjectDetails>({
            rootId,
            locationId,
            state: "no_current",
            analysis: { state: "not_current", attempts: null, reason: null },
          })
        : Promise.resolve().then<ProjectDetails>(
            () =>
              adapter.getProjectDetails?.(requestRecord) ?? {
                rootId,
                locationId,
                state: "disabled",
              },
          );
    void pending.then(
      (details) => {
        if (!disposed) setState({ kind: "ready", details, sourceKey });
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
    open,
    refresh,
    rootId,
    locationId,
    byteSize,
    modifiedAt,
    presence,
    sourceEligible,
    sourceKey,
  ]);

  const id = `${idPrefix}-${locationId}`;
  return (
    <div className="project-details">
      <button
        aria-controls={id}
        aria-expanded={open}
        aria-label={`${open ? "Hide project details" : "Project details"} ${record.fileName}`}
        className="library-button library-button--secondary"
        type="button"
        onClick={() => {
          setState({ kind: "loading" });
          setOpen(!open);
        }}
      >
        Details <ChevronDown aria-hidden="true" />
      </button>
      {open && (
        <section
          id={id}
          aria-label={`Saved project details ${record.fileName}`}
          className="project-details__body"
        >
          <div className="project-details__heading">
            <h4>Saved project details</h4>
            <button
              className="library-button library-button--secondary"
              type="button"
              aria-label={`Refresh details ${record.fileName}`}
              disabled={state.kind === "loading"}
              onClick={() => {
                setState({ kind: "loading" });
                setRefresh(refresh + 1);
              }}
            >
              Refresh details
            </button>
          </div>
          <div className="project-open-actions">
            <button
              className="library-button library-button--secondary"
              type="button"
              aria-label={`Open in FL Studio ${record.fileName}`}
              disabled={openButtonsDisabled}
              onClick={() => {
                void submitOpenAction("flStudio");
              }}
            >
              Open in FL Studio
            </button>
            <button
              className="library-button library-button--secondary"
              type="button"
              aria-label={`Open folder ${record.fileName}`}
              disabled={openButtonsDisabled}
              onClick={() => {
                void submitOpenAction("containingFolder");
              }}
            >
              Open folder
            </button>
            {openDisabledReason === "missing" && (
              <p>
                The project file is missing, so it cannot be opened. The Library
                record is kept until a later scan finds the file again.
              </p>
            )}
            {openDisabledReason === "ineligible" && (
              <p>
                Open actions are available when this project comes from an
                enabled scan root.
              </p>
            )}
            {openDisabledReason === "unavailable" && (
              <p>Open actions are unavailable in this version of Fruitboard.</p>
            )}
            {openActionState.kind === "pending" && (
              <p role="status">Opening…</p>
            )}
            {openActionState.kind === "done" && (
              <p role="status">
                {openActionState.action === "flStudio"
                  ? "FL Studio is opening the project."
                  : "Opening the containing folder in Explorer."}
              </p>
            )}
            {openActionState.kind === "error" && (
              <p role="alert">
                {openActionErrorMessage(
                  openActionState.action,
                  openActionState.code,
                )}
              </p>
            )}
          </div>
          {state.kind === "loading" && (
            <p role="status">Loading saved project details…</p>
          )}
          {state.kind === "error" && (
            <p role="alert">
              Project details could not be read safely. Refresh details to try
              again.
            </p>
          )}
          {state.kind === "ready" &&
            (state.details.state === "disabled" ? (
              <p>
                Project details are unavailable in this version of Fruitboard.
              </p>
            ) : state.details.state === "no_current" ? (
              <p>
                No current saved project details. The file may be missing,
                changed, not yet analyzed, or unsupported.
              </p>
            ) : (
              <>
                <p className="project-details__intro">
                  {state.details.outcome === "partial"
                    ? "Partial coverage"
                    : "Supported fields read"}{" "}
                  · Matched the scanned file.
                </p>
                {state.details.warnings?.includes("unverified_events") && (
                  <p>
                    Some saved events are not understood. Supported fields are
                    still shown.
                  </p>
                )}
                {state.details.warnings?.includes("unverified_build") && (
                  <p>
                    This project was saved by an unverified FL Studio build
                    {state.details.provenance
                      ? ` (era ${state.details.provenance.savedEra})`
                      : ""}
                    . Values below are partial and unverified; do not treat them
                    as trusted facts.
                  </p>
                )}
                <FactList primary facts={state.details.facts.slice(0, 3)} />
                <div
                  className="project-sections"
                  key={state.details.snapshotId}
                >
                  <DetailGroup
                    label="Project timeline"
                    icon={FileClock}
                    value="Dates & estimates"
                  >
                    <FactList facts={state.details.facts.slice(3)} />
                  </DetailGroup>
                  <DetailGroup
                    label="Channels & instruments"
                    icon={CircuitBoard}
                    value={String(state.details.channels.length)}
                  >
                    <ProjectChannels channels={state.details.channels} />
                  </DetailGroup>
                  <DetailGroup
                    label="Patterns & notes"
                    icon={Piano}
                    value={
                      state.details.patterns?.state === "available"
                        ? String(state.details.patterns.count)
                        : "No verified count"
                    }
                  >
                    <ProjectPatterns
                      key={`patterns:${state.details.snapshotId}`}
                      patterns={state.details.patterns}
                      notes={state.details.patternNoteCounts}
                      sequences={state.details.patternNoteSequences}
                      channels={state.details.channels}
                    />
                  </DetailGroup>
                  <DetailGroup
                    label="Automation"
                    tone="automation"
                    icon={Activity}
                    value={
                      state.details.automationCounts?.state === "available"
                        ? `${state.details.automationCounts.objectCount} objects`
                        : "No verified count"
                    }
                  >
                    <SavedAutomationCounts
                      counts={state.details.automationCounts}
                    />
                  </DetailGroup>
                  <DetailGroup
                    label="Mixer inserts"
                    tone="mixer"
                    icon={SlidersVertical}
                    value={
                      state.details.mixerInserts?.state === "available"
                        ? String(state.details.mixerInserts.count)
                        : "No verified count"
                    }
                  >
                    <SavedMixerInserts
                      key={`mixer:${state.details.snapshotId}`}
                      mixer={state.details.mixerInserts}
                    />
                  </DetailGroup>
                  <DetailGroup
                    label="Samples & plugins"
                    icon={Waves}
                    value="References"
                  >
                    <ProjectSamples
                      key={`samples:${state.details.snapshotId}`}
                      samples={state.details.sampleReferences}
                      checkView={{
                        adapter,
                        record,
                        snapshotId: state.details.snapshotId,
                      }}
                    />
                    <ProjectPlugins
                      key={`plugins:${state.details.snapshotId}`}
                      plugins={state.details.pluginReferences}
                    />
                  </DetailGroup>
                </div>
              </>
            ))}
          {state.kind === "ready" && state.details.state !== "disabled" && (
            <ProjectAnalysisAction
              key={`${rootId}:${locationId}:${byteSize}:${modifiedAt}:${sourceEligible}`}
              adapter={adapter}
              record={record}
              request={state.details.analysisRequest}
              hasFacts={state.details.state === "available"}
              failed={
                state.details.analysis?.state === "failed" ||
                state.details.analysis?.state === "cancelled"
              }
              onQueued={() => {
                setRefresh((count) => count + 1);
              }}
            />
          )}
          {state.kind === "ready" && state.details.state !== "disabled" && (
            <ProjectAnalysisStatus
              analysis={state.details.analysis}
              hasFacts={state.details.state === "available"}
            />
          )}
        </section>
      )}
    </div>
  );
}

function openActionErrorMessage(
  action: ProjectOpenAction,
  code: LibraryErrorCode,
): string {
  switch (code) {
    case "not_found":
      return "The project file was not found. Nothing was deleted; the Library record is kept.";
    case "unsupported":
      return action === "flStudio"
        ? "No application is associated with .flp files. Associate .flp files with FL Studio in Windows Settings, then try again."
        : "Opening the containing folder is not supported here.";
    case "access_denied":
      return "Fruitboard could not verify this file inside its scan root, so nothing was opened.";
    case "conflict":
      return "The file changed since it was scanned. Refresh details before trying again.";
    case "unavailable":
      return "Opening is temporarily unavailable. Try again.";
    default:
      return "Fruitboard could not open this safely. Refresh details before trying again.";
  }
}

function DetailGroup({
  label,
  value,
  icon: Icon,
  tone,
  children,
}: {
  readonly label: string;
  readonly value: string;
  readonly icon: LucideIcon;
  readonly tone?: "automation" | "mixer";
  readonly children: ReactNode;
}) {
  return (
    <details className="project-group" data-tone={tone}>
      <summary>
        <Icon aria-hidden="true" />
        <strong>{label}</strong>
        <span>{value}</span>
        <ChevronDown aria-hidden="true" />
      </summary>
      <div className="project-group__content">{children}</div>
    </details>
  );
}

function FactList({
  facts,
  primary = false,
}: {
  readonly facts: readonly ProjectFact[];
  readonly primary?: boolean;
}) {
  return (
    <dl
      className={
        primary
          ? "project-details__facts project-readouts"
          : "project-details__facts"
      }
    >
      {facts.map((fact) => (
        <div key={fact.key} data-fact-status={fact.status}>
          <dt>{FACT_LABELS[fact.key]}</dt>
          <dd>
            <div className="project-details__value">
              <strong>{formatProjectFact(fact)}</strong>
              <span
                className={`project-details__badge project-details__badge--${fact.status}`}
              >
                {fact.status[0]?.toUpperCase()}
                {fact.status.slice(1)}
              </span>
              {fact.provenance && (
                <span
                  className={`project-details__badge project-details__badge--provenance-${fact.provenance}`}
                >
                  {fact.provenance === "partial" ? "Partial" : "Unverified"}
                </span>
              )}
            </div>
            {fact.explanation && <p>{fact.explanation}</p>}
            {FACT_NOTES[fact.key] && <p>{FACT_NOTES[fact.key]}</p>}
          </dd>
        </div>
      ))}
    </dl>
  );
}
