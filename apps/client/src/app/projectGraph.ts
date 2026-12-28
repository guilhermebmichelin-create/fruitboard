import {
  displayBoardStageLabel,
  type BoardData,
  type BoardProject,
} from "../board/contracts";
import { customStageStyle } from "../board/stageColor";
import type { Album } from "./albumSession";

export type Node = {
  project: BoardProject;
  label: string;
  stage: string;
  color: string;
  albums: string[];
  links: Set<Node>;
  index: number;
  home: { x: number; y: number; z: number };
  x: number;
  y: number;
  z: number;
  vx: number;
  vy: number;
  vz: number;
};

export type Membership = Pick<Album, "title" | "archived" | "tracks">;
export const defaults = { center: 0.12, repel: 1, link: 1, distance: 75 };
export type Forces = typeof defaults;

// The catalogue chooses a specific project version for each track. Copies
// of that file share a point, just as they share a row in Releases.
export function network(
  data: BoardData,
  albums: readonly Membership[],
  token: (key: string) => string,
) {
  const stages = new Map(
    data.stages.map((stage) => [
      stage.id,
      {
        stage: displayBoardStageLabel(stage, data.stages),
        color:
          customStageStyle(stage, data.stages)?.["--stage-color"] ??
          token(
            "stage-" +
              (stage.builtInKey === "finished"
                ? "finalized"
                : stage.builtInKey),
          ),
      },
    ]),
  );
  const files = new Map<string, Node>();
  for (const project of data.projects) {
    const id = project.projectFileId;
    if (files.has(id)) continue;
    const index = files.size;
    files.set(id, {
      index,
      project,
      label: project.fileName.replace(/\.flp$/i, ""),
      ...(stages.get(project.stageId) ?? {
        stage: "Unknown",
        color: token("muted"),
      }),
      albums: [],
      links: new Set(),
      home: { x: 0, y: 0, z: 0 },
      x: 0,
      y: 0,
      z: 0,
      vx: 0,
      vy: 0,
      vz: 0,
    });
  }
  for (const album of albums) {
    if (album.archived) continue;
    const members: Node[] = [];
    for (const id of new Set(album.tracks)) {
      const node = files.get(id);
      if (!node) continue;
      node.albums.push(album.title);
      for (const other of members) {
        node.links.add(other);
        other.links.add(node);
      }
      members.push(node);
    }
  }
  const nodes = [...files.values()];
  placeByStage(nodes, data);
  return nodes;
}

// The same world radius drives placement and the camera, even while a
// project is being pulled outside the globe.
export function sphereRadius(count: number) {
  return 28 * Math.sqrt(Math.max(1, count));
}

const goldenAngle = Math.PI * (3 - Math.sqrt(5));

// A Fibonacci sphere gives consecutive stages neighboring latitude bands.
// The bands stay together as the camera turns about the vertical axis.
function globePoint(i: number, count: number) {
  const angle = (i + 0.5) * goldenAngle;
  const y = (2 * i + 1) / count - 1;
  const r = Math.sqrt(1 - y * y);
  return { x: Math.cos(angle) * r, y, z: Math.sin(angle) * r };
}

// In a small collection a latitude band may contain only a pair of points
// on opposite sides of the globe. Give each stage an arc of the silhouette
// instead, with its other projects on the near and far faces.
function smallGlobe(groups: Node[][]) {
  const rim = groups.map(({ length }) =>
    Math.min(length, Math.max(2, Math.round(length * 0.6))),
  );
  const spacing = (2 * Math.PI) / rim.reduce((sum, n) => sum + n, 0);
  const inset = Math.min(0.22, (groups.length - 1) * 0.08);
  let edge = 0;
  return groups.map((group, index) => {
    const outer = rim[index]!,
      inner = group.length - outer;
    const mid = edge + (outer - rim[0]!) / 2;
    const points = group.map((_, i) => {
      const onRim = i < outer;
      const offset = onRim
        ? (i + 0.5 - outer / 2) * (1 - inset)
        : ((i - outer + 0.5) / inner - 0.5) * outer;
      const angle = Math.PI + spacing * (mid + offset);
      const z = onRim
        ? 0.42 * Math.sin((edge + i + 0.5) * goldenAngle)
        : (i % 2 ? -1 : 1) * (0.88 - (0.16 * (i - outer)) / inner);
      const r = Math.sqrt(1 - z * z);
      return { x: Math.cos(angle) * r, y: Math.sin(angle) * r, z };
    });
    edge += outer;
    return points;
  });
}

function placeByStage(nodes: Node[], data: BoardData) {
  const count = nodes.length;
  if (count < 2) return;
  const groups = new Map(data.stages.map((s) => [s.id, [] as Node[]]));
  for (const node of nodes) {
    const id = node.project.stageId;
    const group = groups.get(id);
    if (group) group.push(node);
    else groups.set(id, [node]);
  }
  const occupied = [...groups.values()].filter((g) => g.length);
  const radius = sphereRadius(count);
  const sparse = count <= 8 || (count <= 32 && count <= occupied.length ** 2);
  const arcs = sparse ? smallGlobe(occupied) : null;
  let cursor = 0;
  occupied.forEach((group, index) => {
    const positions =
      arcs?.[index] ?? group.map(() => globePoint(cursor++, count));
    // Put busy junctions toward the interior and isolated files on the rim.
    positions.sort((a, b) => Math.abs(b.z) - Math.abs(a.z));
    group.sort((a, b) => b.links.size - a.links.size);
    group.forEach((node, i) => {
      const target = positions[i]!;
      node.x = node.home.x = target.x * radius;
      node.y = node.home.y = target.y * radius;
      node.z = node.home.z = target.z * radius;
    });
  });
}

// Only the view owns coordinates. Dragging a link translates its entire
// connected component, including projects that bridge two releases.
export function cluster(start: Node) {
  const members = new Set([start]);
  for (const node of members)
    for (const other of node.links) members.add(other);
  return members;
}

export function translate(n: Node, dx: number, dy: number, yaw: number) {
  n.x += dx * Math.cos(yaw);
  n.z += dx * Math.sin(yaw);
  n.y += dy;
}

// Resolve springs in world space. Only collision avoidance depends on the
// camera, so a drag followed by a rotation cannot leave hidden offsets.
export function step(
  nodes: Node[],
  forces: Forces,
  yaw = 0,
  held?: ReadonlySet<Node>,
) {
  const cos = Math.cos(yaw),
    sin = Math.sin(yaw);
  const xs = nodes.map((n) => n.x * cos + n.z * sin);
  const grid = new Map<number, Node[]>();
  const reach = 46;
  for (const n of nodes) {
    const x = xs[n.index]!;
    const pull = forces.center * 0.024;
    n.vx += (n.home.x - n.x) * 0.052 - n.x * pull;
    n.vy += (n.home.y - n.y) * 0.052 - n.y * pull;
    n.vz += (n.home.z - n.z) * 0.052 - n.z * pull;
    const cx = Math.floor(x / reach),
      cy = Math.floor(n.y / reach);
    // Repulsion is local. Visit each nearby pair only once.
    for (let i = cx - 1; i <= cx + 1; i++)
      for (let j = cy - 1; j <= cy + 1; j++) {
        const cell = grid.get(i * 10000 + j);
        if (!cell) continue;
        for (const v of cell) {
          const dx = x - xs[v.index]!,
            dy = n.y - v.y;
          const d2 = dx * dx + dy * dy;
          if (d2 >= reach * reach) continue;
          const gap = n.color === v.color ? 32 : reach;
          const d = Math.sqrt(d2);
          if (d >= gap) continue;
          const k = forces.repel * 0.09 * (gap - d);
          const fx = d ? (dx / d) * k : k,
            fy = d ? (dy / d) * k : 0;
          n.vx += fx * cos;
          n.vy += fy;
          n.vz += fx * sin;
          v.vx -= fx * cos;
          v.vy -= fy;
          v.vz -= fx * sin;
        }
      }
    const key = cx * 10000 + cy;
    const cell = grid.get(key);
    if (cell) cell.push(n);
    else grid.set(key, [n]);
    // Each album link transfers displacement relative to its own resting
    // chord. Long links can cross the sphere without collapsing the groups.
    for (const v of n.links) {
      if (v.index >= n.index) continue;
      const dx = v.home.x - n.home.x,
        dy = v.home.y - n.home.y,
        dz = v.home.z - n.home.z;
      const length =
        1 +
        (forces.distance - defaults.distance) /
          Math.max(defaults.distance, Math.hypot(dx, dy, dz));
      const k = (forces.link * 0.092) / Math.max(n.links.size, v.links.size);
      const fx = (v.x - n.x - dx * length) * k,
        fy = (v.y - n.y - dy * length) * k,
        fz = (v.z - n.z - dz * length) * k;
      n.vx += fx;
      n.vy += fy;
      n.vz += fz;
      v.vx -= fx;
      v.vy -= fy;
      v.vz -= fz;
    }
  }
  let speed = 0;
  for (const n of nodes) {
    if (held?.has(n)) {
      n.vx = n.vy = n.vz = 0;
      continue;
    }
    n.vx *= 0.76;
    n.vy *= 0.76;
    n.vz *= 0.76;
    n.x += n.vx;
    n.y += n.vy;
    n.z += n.vz;
    speed = Math.max(speed, Math.abs(n.vx), Math.abs(n.vy), Math.abs(n.vz));
  }
  return speed;
}
