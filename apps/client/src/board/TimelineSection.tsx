import { useState } from "react";
import { History } from "lucide-react";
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
  readonly fileName: string;
  readonly stageNameOf: (stageId: string) => string;
}) {
  const [expanded, setExpanded] = useState(false);
  const timeline = usePagedTimeline(reader, projectFileId);
  const { state } = timeline;
  const sectionId = `board-timeline-${projectFileId}`;

  if (!expanded) {
    return (
      <button
        aria-controls={sectionId}
        aria-expanded={false}
        className="board-timeline__toggle"
        type="button"
        onClick={() => {
          setExpanded(true);
          timeline.start();
        }}
      >
        <AppIcon icon={History} size="small" />
        Show history
      </button>
    );
  }

  return (
    <section
      aria-label={`History for ${fileName}`}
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
        <AppIcon icon={History} size="small" />
        Hide history
      </button>
      {state.kind === "loading" && (
        <p className="board-hint" role="status">
          Loading history…
        </p>
      )}
      {state.kind === "error" && (
        <div className="board-timeline__error">
          <p role="alert">History could not be loaded. No changes were made.</p>
          <button
            className="board-clear"
            type="button"
            onClick={timeline.retry}
          >
            Try again
          </button>
        </div>
      )}
      {state.kind === "ready" && (
        <>
          {state.events.length === 0 ? (
            <p className="board-hint">No history yet.</p>
          ) : (
            <ol className="board-timeline__list">
              {state.events.map((event) => (
                <li className="board-timeline__item" key={event.id}>
                  <p className="board-timeline__sentence">
                    {describeTimelineEvent(event, stageNameOf)}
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
              Older history could not be loaded.
            </p>
          )}
          {state.hasMore && (
            <button
              className="board-clear"
              disabled={state.loadingMore}
              type="button"
              onClick={timeline.loadMore}
            >
              {state.loadingMore ? "Loading…" : "Show older history"}
            </button>
          )}
        </>
      )}
    </section>
  );
}
