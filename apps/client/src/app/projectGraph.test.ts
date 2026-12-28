import { describe, expect, it } from "vitest";
import { createFakeBoardAdapter, makeBoardProject } from "../board/fake";
import {
  cluster,
  defaults,
  network,
  sphereRadius,
  step,
  translate,
} from "./projectGraph";
import { mapScale } from "./networkDrawing";

async function projects(count: number) {
  const stages = [
    "ws_mix",
    "ws_idea",
    "ws_arrangement",
    "ws_sketch",
    "ws_finished",
    "ws_idea",
    "ws_arrangement",
  ];
  const data = await createFakeBoardAdapter({
    projects: Array.from({ length: count }, (_, i) =>
      makeBoardProject({
        projectFileId: String(i),
        stageId: stages[i % stages.length]!,
      }),
    ),
  }).getBoard();
  return network(
    data,
    [{ title: "A", archived: false, tracks: ["0", "1", "2"] }],
    (key) => key,
  );
}

describe("Neural map globe", () => {
  it.each([15, 96])(
    "distributes %i real projects across the center and rim, including after a turn",
    async (count) => {
      const nodes = await projects(count);
      const radius = sphereRadius(count);
      expect(nodes).toHaveLength(count);
      for (const yaw of [0, Math.PI / 4, Math.PI / 2]) {
        for (let i = 0; i < 64; i++) step(nodes, defaults, yaw);
        const xs = nodes.map((n) => n.x * Math.cos(yaw) + n.z * Math.sin(yaw));
        const ys = nodes.map((n) => n.y);
        const distances = nodes.map((n, i) => Math.hypot(xs[i]!, n.y) / radius);
        expect(Math.min(...distances)).toBeLessThan(0.55);
        expect(Math.max(...distances)).toBeLessThan(1.08);
        const width = Math.max(...xs) - Math.min(...xs);
        const height = Math.max(...ys) - Math.min(...ys);
        expect(Math.abs(1 - width / height)).toBeLessThan(0.12);
        // Equal width and height alone could also describe a cross.
        // Check the support of the silhouette along intermediate directions.
        for (let i = 0; i < 24; i++) {
          const angle = (i * Math.PI) / 12;
          const edge = Math.max(
            ...xs.map((x, j) => x * Math.cos(angle) + ys[j]! * Math.sin(angle)),
          );
          expect(edge / radius).toBeGreaterThan(count === 15 ? 0.64 : 0.88);
        }
      }
    },
  );

  it("uses the shorter viewport dimension and scales both axes together", () => {
    const scale = (clientWidth: number, clientHeight: number, zoom = 1) =>
      mapScale({ clientWidth, clientHeight }, 96, zoom);
    expect(scale(940, 340)).toBe(scale(340, 940));
    expect(scale(340, 340, 2)).toBe(scale(940, 340) * 2);
    expect(scale(940, 340) * 2 * sphereRadius(96)).toBeLessThan(340);
  });

  it("restores depth when a pulled cluster is released under a different camera angle", async () => {
    const nodes = await projects(15);
    for (let i = 0; i < 64; i++) step(nodes, defaults);
    const held = cluster(nodes.find((n) => n.project.projectFileId === "0")!);
    expect(held.size).toBe(3);
    const before = nodes.map(({ x, y, z }) => ({ x, y, z }));
    for (const node of held) translate(node, 200, -40, Math.PI / 2);
    for (let i = 0; i < 104; i++) step(nodes, defaults);
    for (const n of nodes) {
      const initial = before[n.index]!;
      expect(
        Math.hypot(n.x - initial.x, n.y - initial.y, n.z - initial.z),
      ).toBeLessThan(0.5);
    }
  });
});
