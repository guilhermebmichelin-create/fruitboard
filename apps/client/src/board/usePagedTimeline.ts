import { useCallback, useEffect, useState } from "react";
import {
  timelineCursorFor,
  type TimelineCursor,
  type TimelineEvent,
  type TimelineReader,
} from "./timeline";

export type PagedTimelineState =
  | { readonly kind: "idle" }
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
 * Shared newest-first paged history reader for the Board card and Project
 * Detail. The first page is requested only when the caller starts the read
 * (or immediately when requested); older pages follow the stable keyset
 * cursor of the last loaded activity event.
 */
export function usePagedTimeline(
  reader: TimelineReader,
  projectFileId: string,
  startImmediately = false,
) {
  const [state, setState] = useState<PagedTimelineState>(() =>
    startImmediately ? { kind: "loading" } : { kind: "idle" },
  );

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
        if (active) setState({ kind: "error" });
      },
    );
    return () => {
      active = false;
    };
  }, [reader, projectFileId, state]);

  const start = useCallback(() => {
    setState({ kind: "loading" });
  }, []);

  const reset = useCallback(() => {
    setState({ kind: "idle" });
  }, []);

  const loadMore = useCallback(() => {
    setState((current) => {
      if (current.kind !== "ready" || !current.hasMore || current.loadingMore)
        return current;
      const last = current.events[current.events.length - 1];
      if (last === undefined) return current;
      const cursor: TimelineCursor = timelineCursorFor(last);
      void reader.getTimeline(projectFileId, cursor).then(
        (page) => {
          setState((latest) => {
            if (latest.kind !== "ready") return latest;
            return {
              ...latest,
              events: [...latest.events, ...page.events],
              totalCount: page.totalCount,
              hasMore: page.hasMore,
              loadingMore: false,
              refreshError: false,
            };
          });
        },
        () => {
          setState((latest) =>
            latest.kind === "ready"
              ? { ...latest, loadingMore: false, refreshError: true }
              : latest,
          );
        },
      );
      return { ...current, loadingMore: true, refreshError: false };
    });
  }, [reader, projectFileId]);

  return { state, start, retry: start, reset, loadMore };
}
