import {
  useEffect,
  useEffectEvent,
  useLayoutEffect,
  useRef,
  useState,
  type CSSProperties,
  type ReactNode,
} from "react";
import { createPortal } from "react-dom";
import { Cover } from "../app/Cover";
import { StageRange } from "../app/StageRange";
import type { BoardProject } from "./contracts";

interface BoardColumnsProps {
  readonly count: number;
  readonly resultsKey: string;
  readonly onRange: (range: { start: number; size: number }) => void;
  readonly children: ReactNode;
  readonly moving: BoardProject | undefined;
  readonly onStart: (locationId: string) => void;
  readonly onTarget: (stageId: string | null) => void;
  readonly onFinish: (stageId: string | null, locationId: string) => void;
}

// Pointer capture routes events back to the source even over another card.
// Resolve the actual column under the pointer, including its empty space.
function destination(board: HTMLElement, x: number, y: number) {
  const lane = document
    .elementFromPoint(x, y)
    ?.closest<HTMLElement>("[data-drop-stage]");
  return lane && board.contains(lane)
    ? (lane.dataset["dropStage"] ?? null)
    : null;
}

export function BoardColumns({
  count,
  resultsKey,
  onRange,
  children,
  moving,
  onStart,
  onTarget,
  onFinish,
}: BoardColumnsProps) {
  const columns = useRef<HTMLDivElement>(null);
  const preview = useRef<HTMLDivElement>(null);
  const start = useEffectEvent(onStart);
  const target = useEffectEvent(onTarget);
  const finish = useEffectEvent(onFinish);
  const wide = count > 5;
  const [capacity, setCapacity] = useState(0);
  const [first, setFirst] = useState(0);
  const visible = Math.min(capacity || count, count);
  const startIndex = Math.min(first, count - visible);

  useLayoutEffect(() => {
    if (!wide || typeof ResizeObserver === "undefined") return;
    const board = columns.current!;
    function measure() {
      const gap = parseFloat(getComputedStyle(board).columnGap);
      const rem = parseFloat(
        getComputedStyle(document.documentElement).fontSize,
      );
      setCapacity(
        Math.max(1, Math.floor((board.clientWidth + gap) / (14 * rem + gap))),
      );
    }
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(board);
    return () => observer.disconnect();
  }, [wide]);

  useLayoutEffect(() => {
    if (wide && capacity) onRange({ start: startIndex, size: visible });
  }, [wide, capacity, onRange, startIndex, visible]);

  // Reveal a match when the current horizontal viewport would show only
  // empty columns. Leave manual scrolling and live card moves alone.
  const previousQuery = useRef("");
  const align = useEffectEvent((board: HTMLElement, reset: boolean) => {
    const lanes = Array.from(
      board.querySelectorAll<HTMLElement>(".board-column"),
    );
    let left = reset ? 0 : startIndex;
    if (resultsKey) {
      const hasCard = (lane: HTMLElement) =>
        lane.querySelector(".board-card") !== null;
      if (!lanes.slice(left, left + visible).some(hasCard)) {
        const match = lanes.findIndex(hasCard);
        if (match >= 0) left = Math.min(match, count - visible);
      }
    }
    board.scrollLeft = left * stride(board);
    setFirst(left);
  });
  useLayoutEffect(() => {
    if (!wide || !capacity) return;
    const board = columns.current!;
    const reset = !resultsKey && !!previousQuery.current;
    previousQuery.current = resultsKey;
    // WebKit can apply its own snap after the grid changes track size.
    const frame = requestAnimationFrame(() => align(board, reset));
    return () => cancelAnimationFrame(frame);
  }, [wide, capacity, count, resultsKey]);

  function stride(board: HTMLElement) {
    return (
      (board.clientWidth + parseFloat(getComputedStyle(board).columnGap)) /
      visible
    );
  }
  function page(direction: -1 | 1) {
    const board = columns.current!;
    board.scrollTo({
      left: (startIndex + direction * visible) * stride(board),
      behavior: window.matchMedia("(prefers-reduced-motion: reduce)").matches
        ? "instant"
        : "smooth",
    });
  }

  useEffect(() => {
    const board = columns.current!;
    const ghost = preview.current!;
    const scroll = board.closest<HTMLElement>(".main-content");
    let cancel: (() => void) | undefined;

    function down(event: PointerEvent) {
      const origin = event.target;
      if (
        cancel ||
        !event.isPrimary ||
        event.button !== 0 ||
        !(origin instanceof Element)
      )
        return;
      if (
        origin.closest(
          "button, a, input, textarea, select, summary, label, [contenteditable], details[open]",
        )
      )
        return;
      const card = origin.closest<HTMLElement>('.board-card[draggable="true"]');
      const locationId = card?.dataset["boardLocation"];
      if (!card || !locationId) return;
      // Leave the browser's native mouse drag available outside the handle.
      const handle = origin.closest(".board-card__title");
      if (
        !handle &&
        (event.pointerType === "mouse" || board.scrollWidth > board.clientWidth)
      )
        return;
      event.preventDefault();
      const { pointerId, clientX: fromX, clientY: fromY } = event;
      board.setPointerCapture(pointerId);
      const listeners = new AbortController();
      const options = { signal: listeners.signal };
      let active = false;
      let x = fromX,
        y = fromY;
      let frame = 0;
      let lastStage: string | null = null;

      function update() {
        frame = 0;
        const stage = destination(board, x, y);
        if (stage !== lastStage) {
          lastStage = stage;
          target(stage);
        }
        if (board.scrollWidth > board.clientWidth) {
          const rect = board.getBoundingClientRect();
          const dx =
            Math.max(0, x - rect.right + 54) - Math.max(0, rect.left + 54 - x);
          if (dx && y >= rect.top && y <= rect.bottom) {
            const previous = board.scrollLeft;
            board.scrollLeft += Math.max(-18, Math.min(18, dx * 0.32));
            if (board.scrollLeft !== previous)
              frame = requestAnimationFrame(update);
          }
        }
        if (!scroll) return;
        const rect = scroll.getBoundingClientRect();
        const delta =
          Math.max(0, y - rect.bottom + 60) - Math.max(0, rect.top + 60 - y);
        if (!delta || x < rect.left || x > rect.right) return;
        const before = scroll.scrollTop;
        scroll.scrollTop += Math.max(-18, Math.min(18, delta * 0.32));
        if (!frame && scroll.scrollTop !== before)
          frame = requestAnimationFrame(update);
      }
      const move = (e: PointerEvent) => {
        if (e.pointerId !== pointerId) return;
        x = e.clientX;
        y = e.clientY;
        if (!active) {
          if (Math.hypot(x - fromX, y - fromY) < 7) return;
          if (!handle && Math.abs(y - fromY) > Math.abs(x - fromX)) {
            stop();
            return;
          }
          active = true;
          start(locationId);
          ghost.style.setProperty(
            "--stage-color",
            getComputedStyle(card).getPropertyValue("--stage-color"),
          );
          ghost.hidden = false;
        }
        ghost.style.setProperty("--drag-x", x + "px");
        ghost.style.setProperty("--drag-y", y + "px");
        if (!frame) frame = requestAnimationFrame(update);
      };
      const stop = (stage: string | null = null) => {
        listeners.abort();
        cancel = undefined;
        cancelAnimationFrame(frame);
        if (board.hasPointerCapture(pointerId))
          board.releasePointerCapture(pointerId);
        ghost.hidden = true;
        if (active) finish(card.isConnected ? stage : null, locationId);
      };
      cancel = () => stop();
      board.addEventListener("dragstart", (e) => e.preventDefault(), options);
      board.addEventListener("pointermove", move, options);
      board.addEventListener(
        "pointerup",
        (e) => {
          if (e.pointerId === pointerId)
            stop(active ? destination(board, e.clientX, e.clientY) : null);
        },
        options,
      );
      for (const type of ["pointercancel", "lostpointercapture"] as const) {
        board.addEventListener(
          type,
          (e) => {
            if (e.pointerId === pointerId && e.target === board) stop();
          },
          options,
        );
      }
      window.addEventListener("blur", cancel, options);
      window.addEventListener(
        "keydown",
        (e) => {
          if (e.key === "Escape") stop();
        },
        options,
      );
    }
    board.addEventListener("pointerdown", down);
    return () => {
      cancel?.();
      board.removeEventListener("pointerdown", down);
    };
  }, []);

  return (
    <>
      {wide && visible < count && (
        <StageRange
          start={startIndex}
          size={visible}
          count={count}
          move={page}
        />
      )}
      <div
        ref={columns}
        className="board-columns"
        data-wide={wide || undefined}
        style={wide ? ({ "--visible": visible } as CSSProperties) : undefined}
        onScroll={
          wide
            ? (event) => {
                const board = event.currentTarget;
                setFirst(
                  Math.max(0, Math.round(board.scrollLeft / stride(board))),
                );
              }
            : undefined
        }
        data-moving={moving ? true : undefined}
      >
        {children}
        {createPortal(
          <div
            ref={preview}
            className="board-drag-preview"
            hidden
            aria-hidden="true"
          >
            {moving && (
              <>
                <Cover id={moving.projectFileId} />
                <bdi>{moving.fileName}</bdi>
              </>
            )}
          </div>,
          document.body,
        )}
      </div>
    </>
  );
}
