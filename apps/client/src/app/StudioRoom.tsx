import { useEffect, useRef, useState } from "react";
import { displayBoardStageLabel, type BoardData } from "../board/contracts";
import { customStageStyle } from "../board/stageColor";
import { NeuralMap } from "./NeuralMap";
import { drawStudio } from "./studioDrawing";

export function StudioRoom({
  data,
  selected,
  remember,
}: {
  remember: ((id: string) => void) | undefined;
  data: BoardData | null;
  selected: string | null;
}) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const [mode, setMode] = useState<"room" | "monitor" | "network">("room");
  const monitor = mode === "monitor";
  const showMap = mode === "network" && data && remember;
  const camera = useRef({ x: 0, y: 0, zoom: 0 });
  useEffect(() => {
    if (!canvas.current || typeof ResizeObserver === "undefined") return;
    const node = canvas.current;
    const context = node.getContext("2d");
    if (!context) return;
    const ctx = context;
    const style = getComputedStyle(node);
    const token = (name: string) => style.getPropertyValue("--" + name).trim();
    const stages = data?.stages ?? [];
    // Keep the selected row on the miniature display even with many custom stages.
    const offset = Math.max(0, stages.findIndex((s) => s.id === selected) - 7);
    const tracks = stages.slice(offset, offset + 8).map((stage) => ({
      label: displayBoardStageLabel(stage, stages),
      color:
        customStageStyle(stage, stages)?.["--stage-color"] ??
        token(
          "stage-" +
            (stage.builtInKey === "finished" ? "finalized" : stage.builtInKey),
        ),
      count:
        data?.counts.find((row) => row.stageId === stage.id)?.totalCount ?? 0,
      highlighted: !selected || selected === stage.id,
    }));
    const ink = token("blueprint"),
      guide = token("guide"),
      dark = token("deck"),
      surface = token("hover");
    const reduced = window.matchMedia("(prefers-reduced-motion: reduce)");
    const position = camera.current;
    let frame = 0,
      tx = 0,
      ty = 0;
    const target = monitor ? 1 : 0;
    function paint() {
      frame = 0;
      const step = reduced.matches ? 1 : 0.15;
      position.x += (tx - position.x) * step;
      position.y += (ty - position.y) * step;
      position.zoom += (target - position.zoom) * step;
      if (Math.abs(position.zoom - target) < 0.002) position.zoom = target;
      const { x, y, zoom } = position;
      drawStudio(
        ctx,
        (0.39 + x * 0.22) * (1 - zoom),
        (0.37 + y * 0.14) * (1 - zoom),
        zoom,
        tracks,
        ink,
        guide,
        dark,
        surface,
      );
      if (Math.abs(tx - x) + Math.abs(ty - y) > 0.003 || zoom !== target)
        queue();
    }
    function queue() {
      if (!frame) frame = requestAnimationFrame(paint);
    }
    function reset() {
      tx = ty = 0;
      queue();
    }
    function orbit(event: PointerEvent) {
      if (monitor || reduced.matches || event.pointerType === "touch") return;
      const bounds = node.getBoundingClientRect();
      tx = (2 * (event.clientX - bounds.left)) / bounds.width - 1;
      ty = 1 - (2 * (event.clientY - bounds.top)) / bounds.height;
      queue();
    }
    const resize = new ResizeObserver(() => {
      const pixelRatio = Math.min(2, window.devicePixelRatio || 1);
      node.width = Math.round(node.clientWidth * pixelRatio);
      node.height = Math.round(node.clientHeight * pixelRatio);
      queue();
    });
    resize.observe(node);
    node.addEventListener("pointermove", orbit);
    node.addEventListener("pointerleave", reset);
    reduced.addEventListener("change", reset);
    return () => {
      resize.disconnect();
      cancelAnimationFrame(frame);
      node.removeEventListener("pointermove", orbit);
      node.removeEventListener("pointerleave", reset);
      reduced.removeEventListener("change", reset);
    };
  }, [data, selected, monitor, mode]);
  return (
    <div className="studio-view">
      {showMap ? (
        <NeuralMap data={data} selected={selected} remember={remember} />
      ) : (
        <canvas ref={canvas} className="studio-room" aria-hidden="true" />
      )}
      {data && data.totalProjects > 0 && (
        <div className="studio-modes" role="group" aria-label="Studio view">
          <button
            className="studio-camera"
            type="button"
            aria-pressed={mode === "room"}
            onClick={() => setMode("room")}
          >
            Studio
          </button>
          <button
            type="button"
            className="studio-camera"
            title={
              monitor ? "Back to studio" : "Zoom in on project counts by stage"
            }
            aria-pressed={monitor}
            onClick={() => setMode(monitor ? "room" : "monitor")}
          >
            <svg
              width="16"
              height="16"
              viewBox="0 0 16 16"
              stroke="currentColor"
              fill="none"
              strokeWidth="1.5"
              aria-hidden="true"
            >
              <path
                d={
                  monitor
                    ? "M1 5h4V1m6 0v4h4M1 11h4v4m6 0v-4h4"
                    : "M1 6V1h5m4 0h5v5M1 10v5h5m4 0h5v-5"
                }
              />
            </svg>
            Stage monitor
          </button>
          {remember && (
            <button
              type="button"
              className="studio-camera"
              aria-pressed={mode === "network"}
              onClick={() => setMode(mode === "network" ? "room" : "network")}
            >
              <svg
                width="16"
                height="16"
                viewBox="0 0 18 18"
                stroke="currentColor"
                fill="none"
                aria-hidden="true"
              >
                <path d="m3 4 5 5 6-6M8 9l6 5M8 9l-5 5" />
                <g fill="currentColor">
                  <circle cx="3" cy="4" r="1.25" />
                  <circle cx="8" cy="9" r="2" />
                  <circle cx="14" cy="3" r="1" />
                  <circle cx="14" cy="14" r="1.5" />
                  <circle cx="3" cy="14" r="1" />
                </g>
              </svg>
              Neural map
            </button>
          )}
        </div>
      )}
    </div>
  );
}
