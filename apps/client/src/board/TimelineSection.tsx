import { useId, useState } from "react";
import { AppIcon } from "../app/AppIcon";
import { HistoryClockIcon } from "../icons";
import { describeTimelineEvent, type TimelineReader } from "./timeline";
import { formatBoardTime } from "./contracts";
import { usePagedTimeline } from "./usePagedTimeline";

/**
 * Per-project semantic history on a Board card. Scan-derived entries come
 * from completed publications only; the section stays collapsed until the
 * reader opens it, then pages newest-first through the stable keyset cursor.
 */
export function TimelineSection({
  reader,
  projectFileId,
  locationId,
  fileName,
  stageNameOf,
}: {
  readonly reader: TimelineReader;
  readonly projectFileId: string;
  /** Scopes the section id per card instance; aliases share the file id. */
  readonly locationId?: string;
  readonly fileName: string;
  readonly stageNameOf: (stageId: string) => string;
}) {
  const [expanded, setExpanded] = useState(false);
  const timeline = usePagedTimeline(reader, projectFileId);
  const { state } = timeline;
  const instanceId = useId().replace(/[^a-zA-Z0-9_-]/g, "");
  const sectionId = `board-timeline-${locationId ?? `${projectFileId}-${instanceId}`}`;

  if (!expanded) {
    return (
      <button
        aria-expanded={false}
        className="board-timeline__toggle"
        type="button"
        onClick={() => {
          setExpanded(true);
          timeline.start();
        }}
      >
        <AppIcon icon={HistoryClockIcon} size="small" />
        show history
      </button>
    );
  }

  return (
    <section
      aria-label={`history for ${fileName}`}
      className="board-timeline"
      id={sectionId}
    >
      <button
        aria-controls={sectionId}
        aria-expanded={true}
        className="board-timeline__toggle"
        type="button"
        onClick={() => {
          setExpanded(false);
          timeline.reset();
        }}
      >
        <AppIcon icon={HistoryClockIcon} size="small" />
        hide history
      </button>
      {state.kind === "loading" && (
        <p className="board-hint" role="status">
          loading history…
        </p>
      )}
      {state.kind === "error" && (
        <div className="board-timeline__error">
          <p role="alert">history could not be loaded. no changes were made.</p>
          <button
            className="board-clear"
            type="button"
            onClick={timeline.retry}
          >
            try again
          </button>
        </div>
      )}
      {state.kind === "ready" && (
        <>
          {state.events.length === 0 ? (
            <p className="board-hint">no history yet.</p>
          ) : (
            <ol className="board-timeline__list">
              {state.events.map((event) => (
                <li className="board-timeline__item" key={event.id}>
                  <p className="board-timeline__sentence">
                    <bdi>{describeTimelineEvent(event, stageNameOf)}</bdi>
                  </p>
                  <p className="board-timeline__time">
                    <time dateTime={event.occurredAt}>
                      {formatBoardTime(event.occurredAt)}
                    </time>
                  </p>
                </li>
              ))}
            </ol>
          )}
          {state.refreshError && (
            <p className="board-timeline__error-line" role="alert">
              older history could not be loaded.
            </p>
          )}
          {state.hasMore && (
            <button
              className="board-clear"
              disabled={state.loadingMore}
              type="button"
              onClick={timeline.loadMore}
            >
              {state.loadingMore ? "loading…" : "show older history"}
            </button>
          )}
        </>
      )}
    </section>
  );
}
