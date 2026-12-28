import { sphereRadius, type Node } from "./projectGraph";

export type Hit = {
  node: Node;
  x: number;
  y: number;
  radius: number;
  depth: number;
  label?: { x: number; y: number; width: number };
};
export type Camera = { zoom: number; x: number; y: number; yaw: number };

export function mapScale(
  view: Pick<HTMLCanvasElement, "clientWidth" | "clientHeight">,
  count: number,
  zoom: number,
) {
  const diameter = Math.max(
    1,
    Math.min(view.clientWidth, view.clientHeight) - 36,
  );
  return (diameter * zoom) / (2 * sphereRadius(count));
}

// Prefer a dot or its label over a nearby line. The caller can grab the
// whole cluster by dragging a line between two points.
export function linkAt(hits: Hit[], x: number, y: number, tolerance: number) {
  let closest: Node | undefined;
  for (const a of hits)
    for (const neighbor of a.node.links) {
      if (neighbor.index >= a.node.index) continue;
      const b = hits[neighbor.index]!;
      const dx = b.x - a.x,
        dy = b.y - a.y;
      const t = ((x - a.x) * dx + (y - a.y) * dy) / (dx * dx + dy * dy);
      if (!(t > 0 && t < 1)) continue;
      const d = Math.hypot(a.x + dx * t - x, a.y + dy * t - y);
      if (d < tolerance) {
        closest = a.node;
        tolerance = d;
      }
    }
  return closest;
}

export function drawNetwork(
  ctx: CanvasRenderingContext2D,
  nodes: Node[],
  camera: Camera,
  selected: string | null,
  current: Node | undefined,
  progress: number,
  group?: ReadonlySet<Node>,
) {
  const { clientWidth: w, clientHeight: h } = ctx.canvas;
  ctx.clearRect(0, 0, w, h);
  if (!nodes.length) return [];
  const globe = sphereRadius(nodes.length);
  const scale = mapScale(ctx.canvas, nodes.length, camera.zoom);
  const space = (globe * 2 * scale) / Math.sqrt(nodes.length);
  const size = Math.min(1, Math.max(0.46, space / 57));
  const cos = Math.cos(camera.yaw),
    sin = Math.sin(camera.yaw);
  const hits: Hit[] = nodes.map((node) => {
    const z = node.z * cos - node.x * sin;
    const depth = Math.min(1, Math.max(-1, z / globe));
    const radius =
      (3.2 + Math.min(4.8, Math.sqrt(node.links.size) * 0.93)) *
      Math.min(1.7, Math.sqrt(camera.zoom)) *
      size *
      (1 + 0.25 * depth);
    return {
      node,
      x: w / 2 + (node.x * cos + node.z * sin) * scale + camera.x,
      y: h / 2 + node.y * scale + camera.y,
      depth,
      radius,
    };
  });
  const visible = (n: Node): boolean =>
    group
      ? group.has(n)
      : current
        ? n === current || current.links.has(n)
        : !selected || n.project.stageId === selected;
  // Batch the faint links separately so dense albums stay legible.
  ctx.beginPath();
  for (const a of hits) {
    for (const neighbor of a.node.links) {
      if (neighbor.index >= a.node.index) continue;
      const b = hits[neighbor.index]!;
      ctx.moveTo(a.x, a.y);
      ctx.lineTo(b.x, b.y);
    }
  }
  ctx.strokeStyle = "#a9bfd4";
  ctx.lineWidth = 0.9;
  const links = nodes.reduce((sum, n) => sum + n.links.size, 0) / 2;
  const strength = Math.max(0.055, Math.min(0.38, 2.5 / Math.sqrt(links + 1)));
  ctx.globalAlpha = progress * strength * (current || group ? 0.25 : 1);
  ctx.stroke();
  if (current || group) {
    ctx.beginPath();
    for (const a of hits) {
      if (group ? !group.has(a.node) : a.node !== current) continue;
      for (const neighbor of a.node.links) {
        if (group && neighbor.index >= a.node.index) continue;
        const b = hits[neighbor.index]!;
        ctx.moveTo(a.x, a.y);
        ctx.lineTo(b.x, b.y);
      }
    }
    ctx.globalAlpha = 0.87;
    ctx.strokeStyle = current?.color ?? "#c9dbeb";
    ctx.lineWidth = 1.3;
    ctx.stroke();
  }
  for (const { node, x, y, radius, depth } of hits) {
    const focused = node === current,
      lit = visible(node);
    ctx.globalAlpha =
      (lit ? (focused ? 1 : 0.86 + depth * 0.14) : 0.21) * progress;
    ctx.fillStyle = node.color;
    ctx.beginPath();
    ctx.arc(x, y, radius + (focused ? 1 : 0), 0, Math.PI * 2);
    ctx.fill();
    if (focused) {
      ctx.strokeStyle = node.color;
      ctx.lineWidth = 1;
      ctx.beginPath();
      ctx.arc(x, y, radius + 5, 0, Math.PI * 2);
      ctx.stroke();
    }
  }
  const labels: { x: number; y: number; width: number }[] = [];
  // Keep dense views clear, even on large screens. Reveal names on hover,
  // keyboard selection or deliberate zoom.
  const labelSpace = Math.min(
    space,
    (420 * camera.zoom) / Math.sqrt(nodes.length),
  );
  const opacity =
    Math.min(0.92, Math.max(0, (labelSpace - 51) / 12)) * progress;
  if (!current && !opacity) {
    ctx.globalAlpha = 1;
    return hits;
  }
  const order = (n: Node) => (n === current ? Infinity : n.links.size);
  for (const hit of [...hits].sort((a, b) => order(b.node) - order(a.node))) {
    const { node, x, y, radius } = hit;
    if (!visible(node) || x < 0 || x > w || y < 0 || y > h) continue;
    const text = node.label;
    ctx.font =
      (node === current ? "600 13px" : "450 12px") + " Inter Tight, sans-serif";
    const title = text.length > 26 ? text.slice(0, 24) + "…" : text;
    const width = ctx.measureText(title).width;
    const left = Math.max(4, Math.min(w - width - 5, x - width / 2));
    const gap = radius + 13;
    for (const top of [y + gap, y - gap]) {
      if (
        top < 8 ||
        top > h - 8 ||
        labels.some(
          (l) =>
            Math.abs(l.y - top) < 16 &&
            l.x < left + width + 6 &&
            l.x + l.width > left - 6,
        )
      )
        continue;
      if (
        node !== current &&
        hits.some(
          (p) =>
            p !== hit &&
            Math.abs(p.y - top) < p.radius + 7 &&
            p.x >= left - p.radius - 3 &&
            p.x <= left + width + p.radius + 3,
        )
      )
        continue;
      hit.label = { x: left, y: top, width };
      labels.push(hit.label);
      ctx.globalAlpha = current ? 1 : opacity;
      ctx.textBaseline = "middle";
      ctx.lineJoin = "round";
      ctx.lineWidth = 4;
      ctx.strokeStyle = "#050a10";
      ctx.strokeText(title, left, top);
      ctx.fillStyle = node === current ? node.color : "#d9e1eb";
      ctx.fillText(title, left, top);
      break;
    }
  }
  ctx.globalAlpha = 1;
  return hits;
}
