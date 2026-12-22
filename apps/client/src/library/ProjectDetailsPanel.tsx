import { useEffect, useId, useRef, useState } from "react";
import type { LibraryScanAdapter, PublishedFileLocation } from "./contracts";
import { ProjectDetailsSections } from "./ProjectDetailsSections";
import { ProjectOpenActions } from "./ProjectOpenActions";
import { useProjectOpenActions } from "./openActions";
import { ProjectAnalysisStatus } from "./ProjectAnalysisStatus";
import { ProjectAnalysisAction } from "./ProjectAnalysisAction";
import { type ProjectDetails } from "./projectDetails";
import { DisclosureIcon, RefreshFrameIcon } from "./icons";

type State =
  | { readonly kind: "loading" }
  | { readonly kind: "error"; readonly sourceKey: string }
  | {
      readonly kind: "ready";
      readonly details: ProjectDetails;
      readonly sourceKey: string;
      /** False when this load returned the same available details as before. */
      readonly detailsChanged: boolean;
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
  const instanceId = useId();
  const [lastReady, setLastReady] = useState<Extract<
    State,
    { kind: "ready" }
  > | null>(null);
  // Last available details announced, so an unchanged refresh or reopen
  // does not repeat the "updated." announcement.
  const announcedDetailsRef = useRef<{
    sourceKey: string;
    serialized: string;
  } | null>(null);
  const [open, setOpen] = useState(false);
  const [refresh, setRefresh] = useState(0);
  const [manualRefresh, setManualRefresh] = useState(0);
  const [loadedState, setState] = useState<State>({ kind: "loading" });
  // Keep open-action state above the conditionally rendered details body so
  // closing and reopening Details cannot discard an in-flight native open.
  const openActions = useProjectOpenActions({
    adapter,
    record,
    sourceEligible,
  });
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
  const actionState =
    state.kind === "ready"
      ? state
      : lastReady?.sourceKey === sourceKey
        ? lastReady
        : null;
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
        if (!disposed) {
          const serialized =
            details.state === "available" ? JSON.stringify(details) : null;
          const previous = announcedDetailsRef.current;
          const detailsChanged =
            serialized !== null &&
            (previous === null ||
              previous.sourceKey !== sourceKey ||
              previous.serialized !== serialized);
          if (serialized !== null) {
            announcedDetailsRef.current = { sourceKey, serialized };
          }
          const ready = {
            kind: "ready" as const,
            details,
            sourceKey,
            detailsChanged,
          };
          setLastReady(ready);
          setState(ready);
        }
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

  const statusText = !open
    ? ""
    : state.kind === "loading"
      ? "loading saved project details..."
      : state.kind === "ready" &&
          state.details.state === "available" &&
          state.detailsChanged
        ? "saved project details updated."
        : "";
  const id = `${idPrefix}-${instanceId}`;
  return (
    <div className="project-details" data-details-state={state.kind}>
      <button
        aria-controls={id}
        aria-expanded={open}
        aria-label={`${open ? "hide project details" : "project details"} ${record.fileName}`}
        className="library-button library-button--secondary"
        type="button"
        onClick={() => {
          setState({ kind: "loading" });
          setOpen(!open);
        }}
      >
        details <DisclosureIcon className="library-button__icon" />
      </button>
      <section
        id={id}
        hidden={!open}
        aria-label={`saved project details ${record.fileName}`}
        className={open ? "project-details__body" : undefined}
      >
        {open && (
          <>
            <div className="project-details__toolbar">
              <div className="project-details__heading">
                <h4>saved project details</h4>
                <button
                  className="library-button library-button--secondary"
                  type="button"
                  title="Refresh details"
                  aria-label={`refresh details ${record.fileName}`}
                  aria-disabled={state.kind === "loading"}
                  aria-describedby={
                    state.kind === "loading" ? `${id}-status` : undefined
                  }
                  onClick={() => {
                    if (state.kind === "loading") return;
                    setState({ kind: "loading" });
                    setRefresh((count) => count + 1);
                    setManualRefresh((count) => count + 1);
                  }}
                >
                  <RefreshFrameIcon className="library-button__icon" />
                  <span>Refresh details</span>
                </button>
              </div>
              <ProjectOpenActions
                actions={openActions}
                disabledUntilReady={state.kind === "loading"}
                record={record}
              />
            </div>
            {state.kind === "ready" &&
              (state.details.state === "disabled" ? (
                <p className="project-details__status">
                  project details are unavailable in this version of Fruitboard.
                </p>
              ) : state.details.state === "no_current" ? (
                <p className="project-details__status">
                  no current saved project details. the file may be missing,
                  changed, not yet analyzed, or unsupported.
                </p>
              ) : (
                <ProjectDetailsSections
                  adapter={adapter}
                  details={state.details}
                  record={record}
                />
              ))}
            {actionState && actionState.details.state !== "disabled" && (
              <ProjectAnalysisAction
                key={`${rootId}:${locationId}:${byteSize}:${modifiedAt}:${sourceEligible}`}
                adapter={adapter}
                record={record}
                request={actionState.details.analysisRequest}
                refreshRevision={manualRefresh}
                detailsLoading={state.kind === "loading"}
                detailsReadFailed={state.kind === "error"}
                hasFacts={actionState.details.state === "available"}
                failed={
                  actionState.details.analysis?.state === "failed" ||
                  actionState.details.analysis?.state === "cancelled"
                }
                onQueued={() => {
                  setRefresh((count) => count + 1);
                }}
              />
            )}
            {state.kind === "ready" &&
              state.details.state !== "disabled" &&
              state.details.analysis !== undefined && (
                <ProjectAnalysisStatus
                  analysis={state.details.analysis}
                  hasFacts={state.details.state === "available"}
                />
              )}
          </>
        )}
        <p
          id={`${id}-status`}
          className="project-details__status"
          role="status"
          aria-live="polite"
          aria-atomic="true"
        >
          {statusText}
        </p>
        <p className="project-details__error" role="alert" aria-atomic="true">
          {state.kind === "error"
            ? "project details could not be read safely. refresh details to try again."
            : ""}
        </p>
      </section>
    </div>
  );
}
