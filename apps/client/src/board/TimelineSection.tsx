import { useEffect, useState } from "react";
import { History } from "lucide-react";
import { AppIcon } from "../app/AppIcon";
import {
  describeTimelineEvent,
  timelineCursorFor,
  type TimelineEvent,
  type TimelineReader,
} from "./timeline";
import { formatBoardTime } from "./contracts";

type TimelineState =
  | { readonly kind: "collapsed" }
  | { readonly kind: "loading" }
  | { readonly kind: "error" }
  | {
      readonly kind: "ready";
      readonly events: readonly TimelineEvent[];
      readonly totalCount: number;
      readonly hasMore: boolean;
      readonly loadingMore: boolean;
      readonly refreshError: boolean;
    };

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
  const [state, setState] = useState<TimelineState>({ kind: "collapsed" });
  const sectionId = `board-timeline-${projectFileId}`;
  const expanded = state.kind !== "collapsed";

  // The loading state is entered by the toggle/retry handlers below, never
  // by this effect, so opening history is an explicit user action and the
  // effect only serves the fetch it requested.
  useEffect(() => {
    if (state.kind !== "loading") return;
    let active = true;
    void reader.getTimeline(projectFileId).then(
      (page) => {
        if (!active) return;
        setState({
          kind: "ready",
          events: page.events,
          totalCount: page.totalCount,
          hasMore: page.hasMore,
          loadingMore: false,
          refreshError: false,
        });
      },
      () => {
        if (!active) return;
        setState({ kind: "error" });
      },
    );
    return () => {
      active = false;
    };
  }, [reader, projectFileId, state]);

  if (!expanded) {
    return (
      <button
        aria-controls={sectionId}
        aria-expanded={false}
        className="board-timeline__toggle"
        type="button"
        onClick={() => setState({ kind: "loading" })}
      >
        <AppIcon icon={History} size="small" />
        Show history
      </button>
    );
  }

  const loadOlder = () => {
    if (state.kind !== "ready" || !state.hasMore || state.loadingMore) return;
    const last = state.events[state.events.length - 1];
    if (last === undefined) return;
    const cursor = timelineCursorFor(last);
    setState({ ...state, loadingMore: true, refreshError: false });
    void reader.getTimeline(projectFileId, cursor).then(
      (page) => {
        setState((current) => {
          if (current.kind !== "ready") return current;
          return {
            kind: "ready",
            events: [...current.events, ...page.events],
            totalCount: page.totalCount,
            hasMore: page.hasMore,
            loadingMore: false,
            refreshError: false,
          };
        });
      },
      () => {
        setState((current) =>
          current.kind === "ready"
            ? { ...current, loadingMore: false, refreshError: true }
            : current,
        );
      },
    );
  };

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
        onClick={() => setState({ kind: "collapsed" })}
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
            onClick={() => setState({ kind: "loading" })}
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
              onClick={loadOlder}
            >
              {state.loadingMore ? "Loading…" : "Show older history"}
            </button>
          )}
        </>
      )}
    </section>
  );
}
