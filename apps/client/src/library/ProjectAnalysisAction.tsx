import { useEffect, useId, useRef, useState } from "react";
import {
  LibraryAdapterError,
  type LibraryScanAdapter,
  type PublishedFileLocation,
} from "./contracts";
import {
  ANALYSIS_REQUEST_NOTES,
  type ProjectAnalysisRequest,
} from "./projectAnalysisRequest";

export function ProjectAnalysisAction({
  adapter,
  record,
  request,
  hasFacts,
  failed,
  onQueued,
  refreshRevision = 0,
  detailsLoading = false,
  detailsReadFailed = false,
}: {
  readonly adapter: LibraryScanAdapter;
  readonly record: PublishedFileLocation;
  readonly request: ProjectAnalysisRequest | undefined;
  readonly hasFacts: boolean;
  readonly failed: boolean;
  readonly onQueued: () => void;
  readonly refreshRevision?: number;
  readonly detailsLoading?: boolean;
  readonly detailsReadFailed?: boolean;
}) {
  const [message, setMessage] = useState<string | null>(null);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);
  const reasonId = useId();
  const [blocked, setBlocked] = useState(false);
  const [pending, setPending] = useState(false);
  const busy = useRef(false);
  const active = useRef(true);
  const revision = useRef(refreshRevision);
  const [previousRevision, setPreviousRevision] = useState(refreshRevision);
  if (previousRevision !== refreshRevision) {
    setPreviousRevision(refreshRevision);
    setBlocked(false);
    setMessage(null);
    setErrorMessage(null);
  }
  useEffect(() => {
    revision.current = refreshRevision;
  }, [refreshRevision]);
  useEffect(() => {
    active.current = true;
    return () => {
      active.current = false;
    };
  }, []);
  if (request === undefined || adapter.requestProjectAnalysis === undefined)
    return null;
  const label = failed
    ? "retry analysis"
    : hasFacts
      ? "analyze again"
      : "analyze project";
  const submit = async () => {
    if (
      busy.current ||
      detailsLoading ||
      detailsReadFailed ||
      blocked ||
      request.state !== "ready" ||
      adapter.requestProjectAnalysis === undefined
    )
      return;
    busy.current = true;
    const submittedRevision = revision.current;
    setPending(true);
    setErrorMessage(null);
    setMessage("requesting analysis…");
    const requestRecord = {
      rootId: record.rootId,
      locationId: record.locationId,
      byteSize: record.byteSize,
      modifiedAt: record.modifiedAt,
    };
    try {
      const result = await adapter.requestProjectAnalysis(
        requestRecord,
        request.requestKey,
      );
      if (!active.current || submittedRevision !== revision.current) return;
      setBlocked(true);
      if (result.state === "queued") {
        setMessage(
          hasFacts
            ? "analysis requested. saved facts remain visible while another attempt runs."
            : "analysis requested. refresh details to check for a result.",
        );
        onQueued();
      } else {
        setMessage(null);
        setErrorMessage(
          result.state === "blocked"
            ? ANALYSIS_REQUEST_NOTES[result.reason]
            : "analysis is unavailable in this version of Fruitboard.",
        );
      }
    } catch (error) {
      if (!active.current || submittedRevision !== revision.current) return;
      setBlocked(true);
      setMessage(null);
      setErrorMessage(
        error instanceof LibraryAdapterError &&
          ["conflict", "not_found"].includes(error.code)
          ? "the file or analysis state changed. refresh details before trying again."
          : "analysis could not be requested safely. refresh details before trying again.",
      );
    } finally {
      busy.current = false;
      if (active.current) setPending(false);
    }
  };
  return (
    <div className="project-analysis-action">
      <button
        className="library-button library-button--secondary"
        type="button"
        aria-label={`${label} ${record.fileName}`}
        aria-disabled={
          pending ||
          detailsLoading ||
          detailsReadFailed ||
          blocked ||
          request.state !== "ready"
        }
        aria-describedby={
          pending ||
          detailsLoading ||
          detailsReadFailed ||
          blocked ||
          request.state !== "ready"
            ? reasonId
            : undefined
        }
        onClick={() => {
          void submit();
        }}
      >
        {label}
      </button>
      <p>
        a new request keeps the attempt count for this unchanged file.
        Fruitboard reads the project; it does not modify its FLP bytes.
      </p>
      {request.state !== "ready" && !detailsReadFailed && (
        <p id={reasonId}>{ANALYSIS_REQUEST_NOTES[request.state]}</p>
      )}
      {(detailsReadFailed ||
        (request.state === "ready" &&
          (pending || detailsLoading || blocked))) && (
        <p id={reasonId}>
          {detailsReadFailed
            ? "refresh details successfully before requesting analysis."
            : pending
              ? "analysis request in progress."
              : detailsLoading
                ? "wait for project details to finish loading."
                : "refresh details before requesting analysis again."}
        </p>
      )}
      <p role="status" aria-live="polite" aria-atomic="true">
        {message}
      </p>
      <p role="alert" aria-atomic="true">
        {errorMessage}
      </p>
    </div>
  );
}
