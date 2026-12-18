import { UNCHECKED_COPY, type SampleCheckResult } from "./samplePresence";
import { useId, useLayoutEffect, useRef } from "react";
import { useFocusAfterCommit } from "../app/useFocusAfterCommit";
export function SamplePresenceControls({
  state,
  canCheck,
  available,
  folder,
  onCheck,
  onCancel,
}: {
  readonly state:
    { readonly state: "idle" | "checking" | "error" } | SampleCheckResult;
  readonly canCheck: boolean;
  readonly available: boolean;
  readonly folder: string;
  readonly onCheck: () => void;
  readonly onCancel: () => void;
}) {
  const checkButton = useRef<HTMLButtonElement>(null);
  const cancelButton = useRef<HTMLButtonElement>(null);
  const reasonId = useId();
  const { prepareFocus } = useFocusAfterCommit();
  const restoreCancelFocus = useRef<ReturnType<typeof prepareFocus> | null>(
    null,
  );
  const checking = state.state === "checking";
  const activationPending = useRef(checking);
  const cancellationPending = useRef(false);
  const wasChecking = useRef(checking);
  useLayoutEffect(() => {
    if (checking) activationPending.current = true;
    else if (state.state !== "idle") activationPending.current = false;
    if (checking && !wasChecking.current) cancellationPending.current = false;
    if (wasChecking.current && !checking) {
      activationPending.current = false;
      restoreCancelFocus.current?.(() => checkButton.current);
      restoreCancelFocus.current = null;
    }
    wasChecking.current = checking;
  });
  const reason = !available
    ? "sample checks are unavailable in this version of Fruitboard."
    : state.state === "disabled"
      ? "sample checks are unavailable in this version of Fruitboard."
      : !canCheck
        ? "checking requires a present project and at least one saved sample reference."
        : null;
  const copy = () => {
    switch (state.state) {
      case "idle":
        return "only an explicit check inspects saved paths.";
      case "checking":
        return "checking saved samples…";
      case "error":
      case "failed":
        return "samples could not be checked safely. try again.";
      case "disabled":
        return "sample checks are unavailable in this version of Fruitboard.";
      case "busy":
        return "another sample check is still finishing. try again shortly.";
      case "stale":
        return "the project, folder, or saved details changed. refresh details before checking again.";
      case "cancelled":
        return "sample check cancelled. no result is shown.";
      case "deadline":
        return "the sample check reached its time limit. try again shortly.";
      case "no_references":
        return "there are no saved sample references to check.";
      case "references_unavailable":
        return "analyze the project to obtain saved sample references.";
      case "unavailable":
        return `samples were not checked. ${UNCHECKED_COPY[state.reason]}`;
      case "complete":
        return `checked ${state.report.channels.length} channel references at ${new Date(state.report.checkedAt).toLocaleString()}. results describe when this check ran.`;
    }
  };
  return (
    <div className="sample-presence">
      <p>
        absolute paths are checked as saved when they are inside the selected
        folder. relative references start in the folder containing this project
        file, which may differ from the selected folder. checks stay inside the
        selected folder: <bdi>{folder}</bdi>.
      </p>
      <p>
        Fruitboard reads <code>.</code> as “stay here” and <code>..</code> as
        “go up one folder” in the saved text. a folder step cancelled by{" "}
        <code>..</code> is not checked on disk. for example,{" "}
        <code>
          Missing\
          <wbr />
          ..\
          <wbr />
          Kick.wav
        </code>{" "}
        checks <code>Kick.wav</code> beside this project file without checking
        whether <code>Missing</code> exists. placeholder references, linked or
        offline locations, and candidates outside the selected folder stay
        unchecked. the check reads file details only; it does not read or play
        audio.
      </p>
      <div className="sample-presence__actions">
        <button
          ref={checkButton}
          type="button"
          className="library-button library-button--secondary"
          aria-disabled={!canCheck || checking}
          aria-describedby={reason === null ? undefined : reasonId}
          onClick={() => {
            if (!canCheck || checking || activationPending.current) return;
            activationPending.current = true;
            onCheck();
          }}
        >
          {state.state === "complete"
            ? "check saved samples again"
            : "check saved samples"}
        </button>
        {state.state === "checking" && (
          <button
            ref={cancelButton}
            type="button"
            className="library-button library-button--secondary"
            onFocus={() => {
              restoreCancelFocus.current = prepareFocus();
            }}
            onClick={() => {
              if (cancellationPending.current) return;
              cancellationPending.current = true;
              if (document.activeElement === cancelButton.current) {
                restoreCancelFocus.current = prepareFocus();
              }
              onCancel();
            }}
          >
            cancel sample check
          </button>
        )}
      </div>
      {reason !== null && state.state !== "disabled" && (
        <p id={reasonId}>{reason}</p>
      )}
      {state.state === "idle" && <p>{copy()}</p>}
      <p
        id={state.state === "disabled" ? reasonId : undefined}
        role="status"
        aria-live="polite"
        aria-atomic="true"
      >
        {state.state !== "idle" &&
        state.state !== "error" &&
        state.state !== "failed"
          ? copy()
          : ""}
      </p>
      <p role="alert" aria-atomic="true">
        {state.state === "error" || state.state === "failed" ? copy() : ""}
      </p>
    </div>
  );
}
