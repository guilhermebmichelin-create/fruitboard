import { useEffect, useState } from "react";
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
      {open && (
        <section
          id={id}
          aria-label={`saved project details ${record.fileName}`}
          className="project-details__body"
        >
          <div className="project-details__heading">
            <h4>saved project details</h4>
            <button
              className="library-button library-button--secondary"
              type="button"
              aria-label={`refresh details ${record.fileName}`}
              disabled={state.kind === "loading"}
              onClick={() => {
                setState({ kind: "loading" });
                setRefresh(refresh + 1);
              }}
            >
              <RefreshFrameIcon className="library-button__icon" />
              refresh details
            </button>
          </div>
          <ProjectOpenActions
            actions={openActions}
            disabledUntilReady={state.kind === "loading"}
            record={record}
          />
          {state.kind === "loading" && (
            <p className="project-details__status" role="status">
              loading saved project details…
            </p>
          )}
          {state.kind === "error" && (
            <p className="project-details__error" role="alert">
              project details could not be read safely. refresh details to try
              again.
            </p>
          )}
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
