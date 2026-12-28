import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter } from "react-router";
import { describe, expect, it, vi } from "vitest";
import { createFakeBoardAdapter, makeBoardProject } from "../board/fake";
import { cluster, defaults, network, step, translate } from "./projectGraph";
import { HomePage } from "./Workspace";

describe("studio overview", () => {
  it("fits seven folders and keeps extra stages selectable in numbered drawers", async () => {
    const user = userEvent.setup();
    const original = (await createFakeBoardAdapter().getBoard()).stages;
    const stages = [
      ...original,
      ...Array.from({ length: 9 }, (_, i) => ({
        id: "custom-" + i,
        rankKey: 5 + i,
        name: "Custom " + i,
        builtInKey: null,
        isTerminal: false,
      })),
    ];
    const adapter = createFakeBoardAdapter({
      stages,
      projects: [
        makeBoardProject({
          projectFileId: "ending",
          fileName: "Ending.flp",
          stageId: "custom-8",
        }),
      ],
    });
    render(
      <MemoryRouter>
        <HomePage adapter={adapter} />
      </MemoryRouter>,
    );
    const region = within(
      await screen.findByRole("region", { name: "Production stages" }),
    );
    expect(region.getByText("1–7 of 14")).toBeTruthy();
    expect(region.queryByText("Custom 8")).toBeNull();
    await user.click(region.getByRole("button", { name: "Next stages" }));
    expect(region.getByText("8–14 of 14")).toBeTruthy();
    expect(region.getByText("14")).toBeTruthy();
    await user.click(region.getByRole("button", { name: /Custom 8/ }));
    expect(
      region
        .getByRole("button", { name: /Custom 8/ })
        .getAttribute("aria-pressed"),
    ).toBe("true");
    await user.click(region.getByRole("button", { name: "Previous stages" }));
    expect(region.getByText("Idea")).toBeTruthy();
  });
  it("shows one point per listed project, even with copies and a bounded board", async () => {
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "track",
          locationId: "a",
          stageId: "ws_mix",
        }),
        makeBoardProject({
          projectFileId: "track",
          locationId: "b",
          stageId: "ws_mix",
        }),
      ],
    });
    const data = await adapter.getBoard();
    const nodes = network(
      {
        ...data,
        counts: data.counts.map((c) =>
          c.stageId === "ws_mix" ? { ...c, totalCount: 110 } : c,
        ),
      },
      [],
      (key) => key,
    );
    expect(nodes).toHaveLength(1);
    expect(nodes[0]).toMatchObject({
      color: "stage-mix",
      stage: "Mix",
      project: { projectFileId: "track" },
    });
    expect(nodes[0]?.links.size).toBe(0);
  });

  it("links only chosen project versions sharing an active album, with one line per pair", async () => {
    const adapter = createFakeBoardAdapter({
      projects: ["a", "b", "c", "d", "other-version"].map((projectFileId, i) =>
        makeBoardProject({
          projectFileId,
          fileName: "Take.flp",
          tags: ["Live"],
          stageId: i === 1 ? "ws_finished" : "ws_idea",
        }),
      ),
    });
    const data = await adapter.getBoard();
    const nodes = network(
      data,
      [
        {
          title: "One",
          tracks: ["a", "b", "b", "c", "unlisted"],
          archived: false,
        },
        { title: "Two", tracks: ["b", "c", "d"], archived: false },
        { title: "Old", tracks: ["a", "other-version"], archived: true },
      ],
      (key) => key,
    );
    expect(nodes).toHaveLength(5);
    const byId = new Map(nodes.map((n) => [n.project.projectFileId, n]));
    const links = (id: string) =>
      [...byId.get(id)!.links].map((n) => n.project.projectFileId).sort();
    expect(links("a")).toEqual(["b", "c"]);
    expect(links("b")).toEqual(["a", "c", "d"]);
    expect(links("c")).toEqual(["a", "b", "d"]);
    expect(links("d")).toEqual(["b", "c"]);
    expect(links("other-version")).toEqual([]);
    expect(byId.get("b")!.color).toBe("stage-finalized");
    expect(byId.get("b")!.albums).toEqual(["One", "Two"]);
    expect(cluster(byId.get("a")!).size).toBe(4);
    expect(
      network(data, [], (key) => key).every((n) => n.links.size === 0),
    ).toBe(true);
  });

  it("regroups by stage after dragging without adding links between same-color projects", async () => {
    const data = await createFakeBoardAdapter({
      projects: ["a", "b", "c", "d"].map((projectFileId, i) =>
        makeBoardProject({
          projectFileId,
          stageId: i % 2 ? "ws_mix" : "ws_idea",
        }),
      ),
    }).getBoard();
    const nodes = network(
      data,
      [{ title: "Pair", tracks: ["a", "b"], archived: false }],
      (key) => key,
    );
    const find = (id: string) =>
      nodes.find((n) => n.project.projectFileId === id)!;
    const a = find("a"),
      b = find("b"),
      c = find("c");
    expect(a.color).toBe(c.color);
    expect([...a.links]).toEqual([b]);
    expect(c.links.size).toBe(0);
    const assertGrouped = () => {
      for (const n of nodes) {
        const distance = (p: typeof n) => Math.hypot(n.x - p.x, n.y - p.y);
        const peer = nodes.find((p) => p !== n && p.color === n.color)!;
        for (const other of nodes.filter((p) => p.color !== n.color))
          expect(distance(peer)).toBeLessThan(distance(other));
      }
    };
    for (let i = 0; i < 64; i++) step(nodes, defaults);
    assertGrouped();
    translate(a, b.x - a.x, b.y - a.y, 0);
    for (let i = 0; i < 104; i++) step(nodes, defaults);
    assertGrouped();
    expect([...a.links]).toEqual([b]);
    expect(c.links.size).toBe(0);
  });

  it("keeps a dragged project under the pointer while its neighbor follows and settles, without editing a track", async () => {
    const data = await createFakeBoardAdapter({
      projects: ["a", "b"].map((projectFileId) =>
        makeBoardProject({ projectFileId }),
      ),
    }).getBoard();
    const albums = [{ title: "Demo", tracks: ["a", "b"], archived: false }];
    const before = JSON.stringify({ data, albums });
    const nodes = network(data, albums, (key) => key);
    const a = nodes[0]!,
      b = nodes[1]!;
    for (let i = 0; i < 72; i++) step(nodes, defaults);
    const start = b.x;
    translate(a, 190, 0, 0);
    const pin = a.x;
    const held = new Set([a]);
    for (let i = 0; i < 20; i++) step(nodes, defaults, 0, held);
    expect(a.x).toBe(pin);
    expect(b.x).toBeGreaterThan(start + 35);
    let speed = 0;
    for (let i = 0; i < 140; i++) speed = step(nodes, defaults);
    expect(speed).toBeLessThan(0.5);
    expect(nodes.every((n) => Number.isFinite(n.x + n.y + n.z))).toBe(true);
    const z = a.z;
    translate(a, 20, 5, Math.PI / 2);
    expect(a.z - z).toBeCloseTo(20);
    expect(JSON.stringify({ data, albums })).toBe(before);
  });

  it("filters by stage and favorite without losing location identity", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "first",
          locationId: "a & b",
          fileName: "Sun.flp",
          stageId: "ws_mix",
          isFavorite: true,
          modifiedAt: "2026-11-01T10:00:00Z",
        }),
        makeBoardProject({
          projectFileId: "second",
          fileName: "Moon.flp",
          modifiedAt: "2026-12-11T10:00:00Z",
        }),
      ],
    });
    render(
      <MemoryRouter>
        <HomePage adapter={adapter} />
      </MemoryRouter>,
    );
    const list = await screen.findByRole("region", { name: "Recent projects" });
    expect(within(list).getAllByRole("link")[0]?.textContent).toContain(
      "Moon.flp",
    );
    const map = screen.getByRole("button", { name: "Neural map" });
    await user.click(map);
    expect(map.getAttribute("aria-pressed")).toBe("true");
    expect(
      screen.getByRole("group", { name: "Projects linked by album" }),
    ).toBeTruthy();
    const camera = screen.getByRole("button", { name: "Stage monitor" });
    await user.click(camera);
    expect(camera.getAttribute("aria-pressed")).toBe("true");
    const mix = screen.getByRole("button", { name: /Mix/ });
    await user.click(mix);
    expect(mix.getAttribute("aria-pressed")).toBe("true");
    expect(mix.getAttribute("data-stage")).toBe("mix");
    expect(screen.queryByText("Moon.flp")).toBeNull();
    expect(
      screen.getByRole("link", { name: /Sun.flp/ }).getAttribute("href"),
    ).toBe("/project/first?location=a%20%26%20b");
    await user.click(mix);
    await user.click(screen.getByRole("button", { name: "Favorites" }));
    expect(screen.queryByText("Moon.flp")).toBeNull();
    await user.click(screen.getByRole("button", { name: /Idea/ }));
    await user.click(screen.getByRole("button", { name: "Show all stages" }));
    expect(screen.getByText("Moon.flp")).toBeTruthy();
    expect(adapter.calls.getBoard).toBe(1);
  });
  it("reveals more files in order and labels a missing file independently of its date", async () => {
    const adapter = createFakeBoardAdapter({
      projects: Array.from({ length: 6 }, (_, i) =>
        makeBoardProject({
          projectFileId: String(i),
          fileName: "Track " + i + ".flp",
          modifiedAt: "2026-11-0" + (i + 1) + "T00:00:00Z",
          presence: i === 0 ? "missing" : "present",
        }),
      ),
    });
    render(
      <MemoryRouter>
        <HomePage adapter={adapter} />
      </MemoryRouter>,
    );
    const more = await screen.findByRole("button", { name: "Show more" });
    expect(screen.queryByText("Track 0.flp")).toBeNull();
    await userEvent.click(more);
    expect(
      screen.getByRole("link", { name: /Track 0.flp.*Missing/ }),
    ).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: "Show fewer" }));
    expect(screen.queryByText("Track 0.flp")).toBeNull();
  });

  it("distinguishes same-name copies by their folders and location links", async () => {
    const adapter = createFakeBoardAdapter({
      projects: ["Mixes", "Bounces"].map((folder, i) =>
        makeBoardProject({
          projectFileId: "file-" + i,
          locationId: "copy-" + i,
          fileName: "Arrival.flp",
          relativePath: folder + "/Arrival.flp",
        }),
      ),
    });
    render(
      <MemoryRouter>
        <HomePage adapter={adapter} />
      </MemoryRouter>,
    );
    const mix = await screen.findByRole("link", { name: /Arrival.flp.*Mixes/ });
    const bounce = screen.getByRole("link", { name: /Arrival.flp.*Bounces/ });
    expect(mix.getAttribute("href")).toContain("location=copy-0");
    expect(bounce.getAttribute("href")).toContain("location=copy-1");
  });

  it("keeps total counts and marks bounded lists without inventing missing tempos", async () => {
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "partial",
          bpm: 149,
          compactFacts: {
            baseTempoStatus: "unavailable",
            snapshotOutcome: "partial",
          },
        }),
      ],
      totalProjects: 157,
      truncated: true,
    });
    render(
      <MemoryRouter>
        <HomePage adapter={adapter} />
      </MemoryRouter>,
    );
    expect(await screen.findByText("157")).toBeTruthy();
    expect(screen.getByText(/within the first 100/)).toBeTruthy();
    expect(screen.queryByText("149 bpm")).toBeNull();
    expect(screen.getByText(/partial coverage/)).toBeTruthy();
  });
  it("allows retry after a failed read and provides setup actions without sample data", async () => {
    const adapter = createFakeBoardAdapter();
    vi.spyOn(adapter, "getBoard").mockRejectedValueOnce(new Error("private"));
    render(
      <MemoryRouter>
        <HomePage adapter={adapter} />
      </MemoryRouter>,
    );
    await userEvent.click(
      await screen.findByRole("button", { name: "Reload summary" }),
    );
    expect(await screen.findByText(/Choose a folder/)).toBeTruthy();
    expect(screen.queryByText(/private/)).toBeNull();
    expect(
      screen.getByRole("link", { name: "manage folders" }).getAttribute("href"),
    ).toBe("/preferences");
  });
});
