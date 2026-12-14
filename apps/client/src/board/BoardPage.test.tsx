import { MemoryRouter } from "react-router";
import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import axe from "axe-core";
import { describe, expect, it } from "vitest";
import { BoardPage } from "./BoardPage";
import { createFakeBoardAdapter, makeBoardProject } from "./fake";
import {
  filterBoardProjects,
  formatBoardMeta,
  groupBoardProjects,
  nextStageId,
  parseBoardData,
  progressSegments,
} from "./contracts";

function renderBoard(adapter: ReturnType<typeof createFakeBoardAdapter>) {
  return render(
    <MemoryRouter>
      <BoardPage adapter={adapter} />
    </MemoryRouter>,
  );
}

describe("board contracts", () => {
  it("groups projects by stage in rank order", () => {
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({ projectFileId: "b", stageId: "ws_mix" }),
        makeBoardProject({ projectFileId: "a", stageId: "ws_idea" }),
        makeBoardProject({ projectFileId: "c", stageId: "ws_idea" }),
      ],
    });
    return adapter.getBoard().then(({ stages, projects }) => {
      const grouped = groupBoardProjects(stages, projects);
      expect([...grouped.keys()]).toEqual([
        "ws_idea",
        "ws_sketch",
        "ws_arrangement",
        "ws_mix",
        "ws_finished",
      ]);
      expect(grouped.get("ws_idea")?.map((p) => p.projectFileId)).toEqual([
        "a",
        "c",
      ]);
      expect(nextStageId(stages, "ws_idea")).toBe("ws_sketch");
      expect(nextStageId(stages, "ws_finished")).toBeNull();
    });
  });

  it("formats the mono meta line and progress segments", () => {
    expect(
      formatBoardMeta(
        makeBoardProject({
          projectFileId: "x",
          bpm: 128,
          flTimeMs: "11520000",
        }),
      ),
    ).toBe("128 bpm · 3h12 no fl");
    expect(
      formatBoardMeta(
        makeBoardProject({ projectFileId: "y", bpm: null, flTimeMs: null }),
      ),
    ).toBe("— bpm · — no fl");
    expect(progressSegments(null).filter(Boolean)).toHaveLength(0);
    expect(progressSegments(40).filter(Boolean)).toHaveLength(4);
    expect(progressSegments(100).filter(Boolean)).toHaveLength(10);
  });

  it("rejects malformed board payloads", () => {
    expect(() =>
      parseBoardData({ stages: [], projects: [{ locationId: "x" }] }),
    ).toThrow();
  });
});

describe("BoardPage", () => {
  it("renders five sequencer columns with counts and cards", async () => {
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "song-a",
          fileName: "Song A.flp",
          relativePath: "Song A.flp",
          stageId: "ws_idea",
          bpm: 128,
          flTimeMs: "11520000",
        }),
        makeBoardProject({
          projectFileId: "song-b",
          fileName: "Song B.flp",
          relativePath: "Song B.flp",
          stageId: "ws_mix",
          presence: "missing",
          progressPercent: 40,
          bpm: null,
          flTimeMs: null,
        }),
      ],
    });
    renderBoard(adapter);
    expect(
      await screen.findByRole("heading", { name: "Production board" }),
    ).toBeTruthy();
    expect(screen.getByRole("heading", { name: "ideia" })).toBeTruthy();
    expect(screen.getByRole("heading", { name: "finalizada" })).toBeTruthy();
    expect(screen.getByText("128 bpm · 3h12 no fl")).toBeTruthy();
    expect(screen.getByText("— bpm · — no fl")).toBeTruthy();
    expect(screen.getByText("Missing")).toBeTruthy();
    const sketchSection = screen
      .getByRole("heading", { name: "esboço" })
      .closest("section");
    expect(sketchSection?.textContent).toContain("No projects in esboço");
    const ideaSection = screen
      .getByRole("heading", { name: "ideia" })
      .closest("section");
    expect(
      within(ideaSection as HTMLElement).getByRole("heading", {
        name: "Song A.flp",
      }),
    ).toBeTruthy();
  });

  it("advances a card without touching its manual progress", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "song-a",
          fileName: "Song A.flp",
          relativePath: "Song A.flp",
          stageId: "ws_idea",
          progressPercent: 40,
        }),
      ],
    });
    renderBoard(adapter);
    const advance = await screen.findByRole("button", {
      name: "Advance to esboço",
    });
    await user.click(advance);
    expect(
      await screen.findByRole("button", {
        name: "Advance to arranjo",
      }),
    ).toBeTruthy();
    expect(adapter.calls.setStage).toBe(1);
    // The demo +18 rule must not apply: progress stays manual.
    const { projects } = await adapter.getBoard();
    expect(projects[0]?.progressPercent).toBe(40);
    expect(projects[0]?.stageId).toBe("ws_sketch");
  });

  it("shows an open-project action on the terminal column", async () => {
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "done",
          fileName: "Done.flp",
          relativePath: "Done.flp",
          stageId: "ws_finished",
        }),
      ],
    });
    renderBoard(adapter);
    expect(
      await screen.findByRole("link", { name: "Open project" }),
    ).toHaveProperty("textContent", expect.stringContaining("Open project"));
  });

  it("filters by name and presence like the Library", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "alpha",
          fileName: "Alpha.flp",
          relativePath: "Alpha.flp",
          presence: "present",
        }),
        makeBoardProject({
          projectFileId: "beta",
          fileName: "Beta.flp",
          relativePath: "Beta.flp",
          presence: "missing",
        }),
      ],
    });
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "Alpha.flp" });

    await user.type(screen.getByLabelText("Find a project"), "alpha");
    expect(screen.queryByRole("heading", { name: "Beta.flp" })).toBeNull();
    expect(screen.getByRole("heading", { name: "Alpha.flp" })).toBeTruthy();

    await user.clear(screen.getByLabelText("Find a project"));
    await user.selectOptions(screen.getByLabelText("File status"), "missing");
    expect(screen.queryByRole("heading", { name: "Alpha.flp" })).toBeNull();
    expect(screen.getByRole("heading", { name: "Beta.flp" })).toBeTruthy();

    await user.selectOptions(screen.getByLabelText("File status"), "");
    await user.type(screen.getByLabelText("Find a project"), "zzz-no-match");
    expect(await screen.findByText("No matching projects")).toBeTruthy();
    await user.click(screen.getByRole("button", { name: "Clear filters" }));
    expect(
      await screen.findByRole("heading", { name: "Alpha.flp" }),
    ).toBeTruthy();
  });

  it("shows per-column and whole-board empty states", async () => {
    const adapter = createFakeBoardAdapter({ projects: [] });
    const view = renderBoard(adapter);
    expect(
      await screen.findByRole("heading", {
        name: "No projects on the board yet",
      }),
    ).toBeTruthy();
    expect(screen.getByRole("link", { name: "Open Library" })).toBeTruthy();
    view.unmount();

    const single = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "only" })],
    });
    renderBoard(single);
    await screen.findByRole("heading", { name: "Production board" });
    expect(screen.getAllByText(/No projects in/).length).toBeGreaterThan(0);
  });

  it("has no automated axe violations in populated and empty states", async () => {
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({ projectFileId: "a", stageId: "ws_idea" }),
        makeBoardProject({
          projectFileId: "b",
          stageId: "ws_finished",
          presence: "missing",
        }),
      ],
    });
    const view = renderBoard(adapter);
    await screen.findByRole("heading", { name: "Production board" });
    const results = await axe.run(view.container, {
      rules: { "color-contrast": { enabled: false } },
    });
    expect(results.violations).toEqual([]);
    view.unmount();

    const empty = renderBoard(createFakeBoardAdapter({ projects: [] }));
    await screen.findByRole("heading", {
      name: "No projects on the board yet",
    });
    const emptyResults = await axe.run(empty.container, {
      rules: { "color-contrast": { enabled: false } },
    });
    expect(emptyResults.violations).toEqual([]);
    empty.unmount();
  });

  it("filters board projects by search and presence", () => {
    const projects = [
      makeBoardProject({
        projectFileId: "a",
        fileName: "Kick.flp",
        presence: "present",
      }),
      makeBoardProject({
        projectFileId: "b",
        fileName: "Bass.flp",
        presence: "missing",
      }),
    ];
    expect(filterBoardProjects(projects, "kick", null)).toHaveLength(1);
    expect(filterBoardProjects(projects, "", "missing")).toHaveLength(1);
    expect(filterBoardProjects(projects, "bass", "present")).toHaveLength(0);
  });
});
