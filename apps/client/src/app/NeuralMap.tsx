import { useEffect, useRef, useState, type RefObject } from "react";
import { Link, useNavigate } from "react-router";
import { OpenProjectIcon, SetupSlidersIcon } from "../icons";
import type { BoardData, BoardProject } from "../board/contracts";
import {
  mapScale,
  linkAt,
  drawNetwork,
  type Camera,
  type Hit,
} from "./networkDrawing";
import { useAlbums } from "./albumSession";
import {
  cluster,
  defaults,
  network,
  step,
  translate,
  type Forces,
  type Node,
  type Membership,
} from "./projectGraph";
import { Sheet } from "./Sheet";

type Props = {
  data: BoardData;
  selected: string | null;
  remember: (id: string) => void;
};
function projectPath(p: BoardProject) {
  return (
    "/project/" +
    encodeURIComponent(p.projectFileId) +
    "?location=" +
    encodeURIComponent(p.locationId)
  );
}
const reset = (): Camera => ({ x: 0, y: 0, zoom: 1, yaw: 0 });
type Command = "in" | "out" | "reset" | "next" | "previous" | "rotate";
const noAlbums: Membership[] = [];
type Layout = {
  data: BoardData;
  albums: readonly Membership[];
  nodes: Node[];
  yaw: number;
};
export function NeuralMap(props: Props) {
  const [expanded, setExpanded] = useState(false);
  const layout = useRef<Layout | null>(null);
  const [forces, setForces] = useState(defaults);
  const explorer = (
    <Explorer
      {...props}
      expanded={expanded}
      toggle={() => setExpanded(!expanded)}
      layout={layout}
      forces={forces}
      setForces={setForces}
    />
  );
  return expanded ? (
    <Sheet
      label="Neural map"
      dismiss={() => setExpanded(false)}
      className="network-sheet"
    >
      {explorer}
    </Sheet>
  ) : (
    explorer
  );
}
function Explorer({
  data,
  selected,
  layout,
  forces,
  setForces,
  remember,
  expanded,
  toggle,
}: Props & {
  expanded: boolean;
  toggle: () => void;
  layout: RefObject<Layout | null>;
  forces: Forces;
  setForces: (value: Forces) => void;
}) {
  const albums = useAlbums()?.albums ?? noAlbums;
  const tuning = useRef(forces);
  const restart = useRef(() => {});
  const canvas = useRef<HTMLCanvasElement>(null);
  const command = useRef<(action: Command) => void>(() => {});
  const [active, setActive] = useState<Node>();
  const navigate = useNavigate();
  const callbacks = useRef({ remember, navigate });
  const stage = useRef(selected);
  const redraw = useRef(() => {});
  useEffect(() => {
    callbacks.current = { remember, navigate };
    stage.current = selected;
    redraw.current();
  }, [selected, remember, navigate]);
  useEffect(() => {
    if (tuning.current === forces) return;
    tuning.current = forces;
    restart.current();
  }, [forces]);
  useEffect(() => {
    const el = canvas.current;
    if (!el || typeof ResizeObserver === "undefined") return;
    const context = el.getContext("2d");
    if (!context) return;
    const view = el,
      ctx = context;
    const colors = getComputedStyle(view);
    const reduced = window.matchMedia("(prefers-reduced-motion: reduce)");
    function make(steps: number, settings: Forces) {
      const nodes = network(data, albums, (key) =>
        colors.getPropertyValue("--" + key).trim(),
      );
      for (let i = 0; i < steps; i++) step(nodes, settings);
      return { nodes, data, albums };
    }
    const saved = layout.current;
    const restore = saved?.data === data && saved.albums === albums;
    // Let the last few spring steps play out as the map comes into view.
    let entering = restore || reduced.matches ? 0 : 24;
    let { nodes } = restore ? saved : make(64 - entering, tuning.current);
    const start = performance.now();
    let ticks = 0,
      lastTick = 0;
    let camera = restore ? { ...reset(), yaw: saved.yaw } : reset(),
      frame = 0,
      hits: Hit[] = [],
      current: Node | undefined;
    function paint(time: number) {
      frame = 0;
      if (entering) {
        const remaining = reduced.matches
          ? 0
          : Math.max(0, 24 - Math.floor((time - start) * 0.06));
        while (entering > remaining) {
          step(nodes, tuning.current);
          entering--;
        }
      }
      if (ticks > 0) {
        const held = drag?.members;
        const count = reduced.matches
          ? held
            ? 4
            : ticks
          : Math.min(4, Math.floor((time - lastTick) / (1000 / 60)));
        for (let i = 0; i < count && ticks > 0; i++) {
          const speed = step(nodes, tuning.current, camera.yaw, held);
          ticks = speed < 0.04 ? 0 : ticks - 1;
          lastTick += 1000 / 60;
        }
        if (reduced.matches) ticks = 0;
      }
      const t =
        reduced.matches || restore || drag
          ? 1
          : 1 - (1 - Math.min(1, Math.max(0, (time - start) / 490))) ** 3;
      hits = drawNetwork(
        ctx,
        nodes,
        camera,
        stage.current,
        current,
        t,
        drag?.group,
      );
      if (t < 1 || ticks || entering) request();
    }
    function request() {
      if (!frame) frame = requestAnimationFrame(paint);
    }
    function wake() {
      entering = 0;
      if (!ticks) lastTick = performance.now() - 1000 / 60;
      ticks = 104;
      request();
    }
    restart.current = wake;
    redraw.current = request;
    function reveal(node?: Node) {
      if (current === node) return;
      current = node;
      setActive(node);
      request();
    }
    function hitAt(e: PointerEvent) {
      const b = view.getBoundingClientRect(),
        x = e.clientX - b.left,
        y = e.clientY - b.top;
      let nearest: Node | undefined,
        distance = Infinity;
      for (const hit of hits) {
        const tag = hit.label;
        const d = Math.hypot(hit.x - x, hit.y - y);
        if (
          d < distance &&
          d < Math.max(e.pointerType === "touch" ? 18 : 9, hit.radius + 3)
        ) {
          nearest = hit.node;
          distance = d;
        } else if (
          !nearest &&
          tag &&
          x >= tag.x &&
          x <= tag.x + tag.width &&
          Math.abs(y - tag.y) < 8
        )
          nearest = hit.node;
      }
      return nearest;
    }
    function zoom(factor: number, x = 0, y = 0) {
      entering = 0;
      const next = Math.max(0.5, Math.min(6, camera.zoom * factor)),
        ratio = next / camera.zoom;
      camera.x = x - (x - camera.x) * ratio;
      camera.y = y - (y - camera.y) * ratio;
      camera.zoom = next;
      request();
    }
    function wheel(e: WheelEvent) {
      e.preventDefault();
      const b = view.getBoundingClientRect();
      zoom(
        Math.exp(-e.deltaY * 0.002),
        e.clientX - b.left - b.width / 2,
        e.clientY - b.top - b.height / 2,
      );
    }
    const pointers = new Map<number, [number, number]>();
    let drag:
      | {
          x: number;
          y: number;
          node: Node | undefined;
          members?: Set<Node> | undefined;
          group?: Set<Node> | undefined;
          moved: boolean;
          rotate: boolean;
        }
      | undefined;
    function pinch() {
      const [a, b] = [...pointers.values()];
      return a && b ? Math.hypot(a[0] - b[0], a[1] - b[1]) : 0;
    }
    function down(e: PointerEvent) {
      if (e.button !== 0) return;
      entering = 0;
      // Keep a pan or node drag from starting a browser selection.
      e.preventDefault();
      view.focus({ preventScroll: true });
      pointers.set(e.pointerId, [e.clientX, e.clientY]);
      view.setPointerCapture(e.pointerId);
      if (pointers.size > 1) {
        if (drag?.members && drag.moved) wake();
        drag = undefined;
        reveal();
        request();
        return;
      }
      const node = e.shiftKey ? undefined : hitAt(e);
      const b = view.getBoundingClientRect();
      const line =
        node || e.shiftKey
          ? undefined
          : linkAt(
              hits,
              e.clientX - b.left,
              e.clientY - b.top,
              e.pointerType === "touch" ? 7 : 4,
            );
      const group = line ? cluster(line) : undefined;
      drag = {
        x: e.clientX,
        y: e.clientY,
        node,
        group,
        members: node ? new Set([node]) : group,
        moved: false,
        rotate: e.shiftKey,
      };
      reveal(node);
      request();
      view.style.cursor = "grabbing";
    }
    function move(e: PointerEvent) {
      if (!pointers.has(e.pointerId)) {
        if (e.pointerType === "mouse" && !drag) {
          const n = hitAt(e);
          reveal(n);
          view.style.cursor = n ? "pointer" : "grab";
        }
        return;
      }
      const before = pinch();
      pointers.set(e.pointerId, [e.clientX, e.clientY]);
      if (before) {
        const [a, b] = [...pointers.values()];
        const rect = view.getBoundingClientRect();
        zoom(
          pinch() / before,
          (a![0] + b![0] - rect.width) / 2 - rect.left,
          (a![1] + b![1] - rect.height) / 2 - rect.top,
        );
        return;
      }
      if (!drag) return;
      const dx = e.clientX - drag.x,
        dy = e.clientY - drag.y;
      if (
        !drag.moved &&
        Math.hypot(dx, dy) < (e.pointerType === "touch" ? 6 : 4)
      )
        return;
      drag.x = e.clientX;
      drag.y = e.clientY;
      drag.moved = true;
      if (drag.rotate) {
        camera.yaw += dx * 0.009;
        wake();
      } else if (drag.members) {
        const scale = mapScale(view, nodes.length, camera.zoom);
        for (const n of drag.members)
          translate(n, dx / scale, dy / scale, camera.yaw);
        wake();
      } else {
        camera.x += dx;
        camera.y += dy;
        reveal();
      }
      request();
    }
    function end(e: PointerEvent) {
      if (e.type === "pointerup" && drag && pointers.has(e.pointerId)) move(e);
      if (!pointers.delete(e.pointerId)) return;
      if (e.type === "pointerup" && drag && !drag.moved) {
        const n = drag.node;
        reveal(n);
        if (n?.project) {
          callbacks.current.remember(n.project.locationId);
          void callbacks.current.navigate(projectPath(n.project));
        }
      }
      if (drag?.members && drag.moved) wake();
      drag = undefined;
      request();
      view.style.cursor = "grab";
    }
    function leave() {
      if (!pointers.size) reveal();
    }
    command.current = (action) => {
      entering = 0;
      if (action === "reset") {
        tuning.current = defaults;
        ({ nodes } = make(64, defaults));
        ticks = 0;
        camera = reset();
        reveal();
        request();
      } else if (action === "in" || action === "out")
        zoom(action === "in" ? 1.35 : 1 / 1.35);
      else if (action === "rotate") {
        camera.yaw += Math.PI / 8;
        wake();
      } else {
        const index = current
          ? nodes.indexOf(current)
          : action === "previous"
            ? 0
            : -1;
        const next =
          nodes[
            (index + (action === "previous" ? -1 : 1) + nodes.length) %
              nodes.length
          ];
        const hit = hits.find((h) => h.node === next);
        if (hit) {
          camera.x += view.clientWidth / 2 - hit.x;
          camera.y += view.clientHeight / 2 - hit.y;
          request();
        }
        reveal(next);
      }
    };
    function onKey(e: KeyboardEvent) {
      if (e.altKey || e.metaKey || e.ctrlKey) return;
      const delta = e.shiftKey ? 96 : 32;
      switch (e.key) {
        case "+":
        case "=":
          zoom(1.25);
          break;
        case "-":
          zoom(0.8);
          break;
        case "ArrowRight":
          camera.x -= delta;
          break;
        case "ArrowLeft":
          camera.x += delta;
          break;
        case "ArrowUp":
          camera.y += delta;
          break;
        case "ArrowDown":
          camera.y -= delta;
          break;
        default:
          return;
      }
      entering = 0;
      e.preventDefault();
      request();
    }
    const observer = new ResizeObserver(() => {
      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      view.width = Math.round(view.clientWidth * dpr);
      view.height = Math.round(view.clientHeight * dpr);
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      request();
    });
    observer.observe(view);
    if (restore) wake();
    view.addEventListener("keydown", onKey);
    view.addEventListener("wheel", wheel, { passive: false });
    view.addEventListener("pointerdown", down);
    view.addEventListener("pointermove", move);
    view.addEventListener("pointerleave", leave);
    view.addEventListener("pointerup", end);
    view.addEventListener("pointercancel", end);
    view.addEventListener("lostpointercapture", end);
    return () => {
      layout.current = { data, albums, nodes, yaw: camera.yaw };
      observer.disconnect();
      view.removeEventListener("keydown", onKey);
      cancelAnimationFrame(frame);
      view.removeEventListener("wheel", wheel);
      view.removeEventListener("pointerdown", down);
      view.removeEventListener("pointermove", move);
      view.removeEventListener("pointerleave", leave);
      view.removeEventListener("pointerup", end);
      view.removeEventListener("pointercancel", end);
      view.removeEventListener("lostpointercapture", end);
    };
  }, [data, albums, layout]);
  const item = active?.project;
  const count = new Set(data.projects.map((p) => p.projectFileId)).size;
  const options: [Command, string, string][] = [
    ["previous", "Previous node", "m7 3-5 5 5 5M2 8h12"],
    ["next", "Next node", "m9 3 5 5-5 5M2 8h12"],
    ["out", "Zoom out", "M2 8h12"],
    ["in", "Zoom in", "M2 8h12M8 2v12"],
    ["rotate", "Rotate network", "M13.5 6A6 6 0 1 0 14 9m0-7v4.5H9.5"],
    ["reset", "Reset network", "M2 6V2h4m4 0h4v4M2 10v4h4m4 0h4v-4M6 8h4"],
  ];
  return (
    <div className="network" role="group" aria-label="Projects linked by album">
      {expanded && (
        <header>
          <h2>Neural map</h2>
          <span>
            Drag a project to pull its neighbors · Drag a line to move the
            cluster · Shift + drag to rotate
          </span>
          <ForceControls forces={forces} change={setForces} />
          <button className="sheet-action" onClick={toggle}>
            Close
          </button>
        </header>
      )}
      <canvas
        ref={canvas}
        tabIndex={0}
        role="img"
        aria-label="Project map. Colors indicate production stages. Lines connect projects on the same album. Pan with the arrow keys and zoom with plus or minus. Use the toolbar to browse projects."
      />
      <div className="network-toolbar">
        <div className="network-readout" aria-live="polite">
          {active && item ? (
            <Link
              title={[item.fileName, active.stage, ...active.albums].join(
                " · ",
              )}
              to={projectPath(item)}
              onClick={() => remember(item.locationId)}
            >
              <bdi>{item.fileName}</bdi>
              <span style={{ color: active.color }}>{active.stage}</span>
              {expanded && (
                <bdi className="network-albums">
                  {active.albums.join(" · ") || "No album"}
                </bdi>
              )}
              <OpenProjectIcon />
            </Link>
          ) : (
            <span>
              {count} {count === 1 ? "project" : "projects"} ·{" "}
              {albums.some((a) => !a.archived && a.tracks.length > 1)
                ? "Links by album"
                : "Color by stage"}
            </span>
          )}
        </div>
        <div className="network-tools">
          {options.map(([action, title, path]) => (
            <button
              type="button"
              key={action}
              title={title}
              aria-label={title}
              onClick={() => {
                if (action === "reset") setForces(defaults);
                command.current(action);
              }}
            >
              <svg
                width="16"
                height="16"
                fill="none"
                aria-hidden="true"
                stroke="currentColor"
                strokeWidth="1.5"
              >
                <path d={path} />
              </svg>
            </button>
          ))}
          {!expanded && (
            <button type="button" onClick={toggle}>
              Expand
            </button>
          )}
        </div>
      </div>
    </div>
  );
}

const sliders = [
  ["center", "Center force", 0, 1, 0.01],
  ["repel", "Repel force", 0, 2, 0.01],
  ["link", "Link force", 0, 2, 0.01],
  ["distance", "Link distance", 20, 160, 1],
] as const;
function ForceControls({
  forces,
  change,
}: {
  forces: Forces;
  change: (value: Forces) => void;
}) {
  return (
    <details className="network-forces">
      <summary className="sheet-action">
        <SetupSlidersIcon />
        Forces
      </summary>
      <div>
        {sliders.map(([key, label, min, max, step]) => (
          <label key={key}>
            {label}
            <output>{forces[key]}</output>
            <input
              aria-label={label}
              type="range"
              min={min}
              max={max}
              step={step}
              value={forces[key]}
              onChange={(e) =>
                change({ ...forces, [key]: e.currentTarget.valueAsNumber })
              }
            />
          </label>
        ))}
        <button className="sheet-action" onClick={() => change(defaults)}>
          Restore defaults
        </button>
      </div>
    </details>
  );
}
