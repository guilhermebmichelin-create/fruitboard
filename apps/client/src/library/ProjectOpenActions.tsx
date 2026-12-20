import { useId } from "react";
import { FlStudioVersionPicker } from "./FlStudioVersionPicker";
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
  const {
    flStudioVersionPicker,
    chooseFlStudioVersion,
    cancelFlStudioVersionPicker,
  } = actions;
  const reasonId = useId();
  const reason =
    openDisabledReason !== null
      ? OPEN_DISABLED_COPY[openDisabledReason]
      : disabledUntilReady
        ? "open actions are available after project details finish loading."
        : openPending
          ? "an open action is in progress."
          : null;
  const openButtonsDisabled =
    openDisabledReason !== null || openPending || disabledUntilReady;
  return (
    <div className="project-open-actions">
      <button
        className="library-button library-button--secondary"
        type="button"
        aria-label={`open in FL Studio ${record.fileName}`}
        disabled={openDisabledReason !== null || disabledUntilReady}
        aria-disabled={openButtonsDisabled}
        aria-describedby={reason !== null ? reasonId : undefined}
        onClick={() => {
          if (!openButtonsDisabled) void submitOpenAction("flStudio");
        }}
      >
        <OpenProjectIcon className="library-button__icon" />
        open in FL Studio
      </button>
      <button
        className="library-button library-button--secondary"
        type="button"
        aria-label={`open folder ${record.fileName}`}
        disabled={openDisabledReason !== null || disabledUntilReady}
        aria-disabled={openButtonsDisabled}
        aria-describedby={reason !== null ? reasonId : undefined}
        onClick={() => {
          if (!openButtonsDisabled) void submitOpenAction("containingFolder");
        }}
      >
        <OpenFolderIcon className="library-button__icon" />
        open folder
      </button>
      {reason !== null && (
        <p
          id={reasonId}
          className={hideDisabledReason ? "library-visually-hidden" : undefined}
        >
          {reason}
        </p>
      )}
      <p role="status" aria-live="polite" aria-atomic="true">
        {openActionState.kind === "pending"
          ? "opening..."
          : openActionState.kind === "done"
            ? openActionState.action === "flStudio"
              ? "FL Studio is opening the project."
              : "opening the containing folder in Explorer."
            : null}
      </p>
      <p role="alert" aria-atomic="true">
        {openActionState.kind === "error"
          ? openActionErrorMessage(openActionState.action, openActionState.code)
          : null}
      </p>
      <FlStudioVersionPicker
        open={flStudioVersionPicker !== null}
        versions={flStudioVersionPicker?.versions ?? []}
        lastSelectedVersionId={
          flStudioVersionPicker?.lastSelectedVersionId ?? null
        }
        onOpen={(versionId) => void chooseFlStudioVersion(versionId)}
        onCancel={cancelFlStudioVersionPicker}
      />
    </div>
  );
}
