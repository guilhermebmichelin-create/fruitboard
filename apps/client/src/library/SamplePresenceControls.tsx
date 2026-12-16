import { UNCHECKED_COPY, type SampleCheckResult } from "./samplePresence";
import { useEffect, useRef } from "react";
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
  const restoreFocus = useRef(false);
  useEffect(() => {
    if (restoreFocus.current && state.state !== "checking") {
      restoreFocus.current = false;
      checkButton.current?.focus();
    }
  }, [state.state]);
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
          disabled={!canCheck || state.state === "checking"}
          onClick={onCheck}
        >
          {state.state === "complete"
            ? "check saved samples again"
            : "check saved samples"}
        </button>
        {state.state === "checking" && (
          <button
            type="button"
            className="library-button library-button--secondary"
            onClick={() => {
              restoreFocus.current = true;
              onCancel();
            }}
          >
            cancel sample check
          </button>
        )}
      </div>
      {!available && (
        <p>sample checks are unavailable in this version of Fruitboard.</p>
      )}
      <p
        role={
          state.state === "error" || state.state === "failed"
            ? "alert"
            : "status"
        }
      >
        {copy()}
      </p>
    </div>
  );
}
