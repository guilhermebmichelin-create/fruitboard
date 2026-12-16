import type { PublishedFileLocation } from "./contracts";
import {
  OPEN_DISABLED_COPY,
  openActionErrorMessage,
  type ProjectOpenActionsController,
} from "./openActions";
import { OpenFolderIcon, OpenProjectIcon } from "./icons";

export function ProjectOpenActions({
  actions,
  record,
  disabledUntilReady = false,
  hideDisabledReason = false,
}: {
  readonly actions: ProjectOpenActionsController;
  readonly record: PublishedFileLocation;
  readonly disabledUntilReady?: boolean;
  readonly hideDisabledReason?: boolean;
}) {
  const { openDisabledReason, openActionState, openPending, submitOpenAction } =
    actions;
  const openButtonsDisabled =
    openDisabledReason !== null || openPending || disabledUntilReady;
  return (
    <div className="project-open-actions">
      <button
        className="library-button library-button--secondary"
        type="button"
        aria-label={`open in FL Studio ${record.fileName}`}
        disabled={openButtonsDisabled}
        onClick={() => {
          void submitOpenAction("flStudio");
        }}
      >
        <OpenProjectIcon className="library-button__icon" />
        open in FL Studio
      </button>
      <button
        className="library-button library-button--secondary"
        type="button"
        aria-label={`open folder ${record.fileName}`}
        disabled={openButtonsDisabled}
        onClick={() => {
          void submitOpenAction("containingFolder");
        }}
      >
        <OpenFolderIcon className="library-button__icon" />
        open folder
      </button>
      {!hideDisabledReason && openDisabledReason === "missing" && (
        <p>{OPEN_DISABLED_COPY.missing}</p>
      )}
      {!hideDisabledReason && openDisabledReason === "ineligible" && (
        <p>{OPEN_DISABLED_COPY.ineligible}</p>
      )}
      {!hideDisabledReason && openDisabledReason === "unavailable" && (
        <p>{OPEN_DISABLED_COPY.unavailable}</p>
      )}
      {openActionState.kind === "pending" && <p role="status">opening…</p>}
      {openActionState.kind === "done" && (
        <p role="status">
          {openActionState.action === "flStudio"
            ? "FL Studio is opening the project."
            : "opening the containing folder in Explorer."}
        </p>
      )}
      {openActionState.kind === "error" && (
        <p role="alert">
          {openActionErrorMessage(openActionState.action, openActionState.code)}
        </p>
      )}
    </div>
  );
}
