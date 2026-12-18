import { useId, useState } from "react";
import { HistoryClockIcon } from "../icons";
import { AppIcon } from "../app/AppIcon";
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
  fileName,
  stageNameOf,
}: {
  readonly reader: TimelineReader;
  readonly projectFileId: string;
  /** Identifies the card location; aliases can share the file id. */
  readonly locationId?: string;
  readonly fileName: string;
  readonly stageNameOf: (stageId: string) => string;
}) {
  const [expanded, setExpanded] = useState(false);
  const timeline = usePagedTimeline(reader, projectFileId);
  const { state } = timeline;
  const instanceId = useId();
  const sectionId = `board-timeline-${instanceId}`;

  return (
    <>
      <button
        aria-controls={expanded ? sectionId : undefined}
        aria-expanded={expanded}
        className="board-timeline__toggle"
        type="button"
        onClick={() => {
          if (expanded) {
            setExpanded(false);
            timeline.reset();
          } else {
            setExpanded(true);
            timeline.start();
          }
        }}
      >
        <AppIcon icon={HistoryClockIcon} size="small" />
        {expanded ? "hide history" : "show history"}
      </button>
      <p aria-atomic="true" className="board-hint" role="status">
        {expanded && state.kind === "loading" ? "loading history..." : ""}
        {expanded && state.kind === "ready" && state.loadingMore
          ? "loading older history..."
          : ""}
      </p>
      <p
        aria-atomic="true"
        className="board-timeline__error-line"
        role="alert"
        style={{ margin: 0 }}
      >
        {expanded && state.kind === "error"
          ? "history could not be loaded. no changes were made."
          : expanded && state.kind === "ready" && state.refreshError
            ? "older history could not be loaded."
            : ""}
      </p>
      {expanded && (
        <section
          aria-label={`history for ${fileName}`}
          className="board-timeline"
          id={sectionId}
        >
          {state.kind === "error" && (
            <div className="board-timeline__error">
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
      )}
    </>
  );
}
