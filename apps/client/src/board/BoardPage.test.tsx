import { MemoryRouter } from "react-router";
import {
  act,
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import axe from "axe-core";
import { describe, expect, it, vi } from "vitest";
import { LibraryAdapterError } from "../library/contracts";
import { BoardPage } from "./BoardPage";
import { createFakeBoardAdapter, makeBoardProject } from "./fake";
import type { BoardAdapter, BoardProject } from "./contracts";
import {
  applyBoardFilters,
  availableBoardTags,
  displayBoardStageName,
  filterBoardProjects,
  formatBoardMeta,
  formatBoardTime,
  formatTaskDueDate,
  formatTaskSummary,
  groupBoardProjects,
  isBoardStale,
  nextStageId,
  normalizeBoardTag,
  parseBoardData,
  parseProjectTask,
  parseTaskDueDateInput,
  parseTaskList,
  progressSegments,
  sortBoardProjects,
  type BoardFreshness,
  type ProjectTask,
  validateBoardTags,
} from "./contracts";

describe("displayBoardStageName", () => {
  it("shows the English name for untouched legacy seeds", () => {
    expect(displayBoardStageName({ builtInKey: "idea", name: "ideia" })).toBe(
      "Idea",
    );
    expect(
      displayBoardStageName({ builtInKey: "sketch", name: "esboço" }),
    ).toBe("Sketch");
    expect(
      displayBoardStageName({ builtInKey: "arrangement", name: "arranjo" }),
    ).toBe("Arrangement");
    expect(displayBoardStageName({ builtInKey: "mix", name: "mix" })).toBe(
      "Mix",
    );
    expect(
      displayBoardStageName({ builtInKey: "finished", name: "finalizada" }),
    ).toBe("Finalized");
  });

  it("keeps custom and renamed stages exactly as stored", () => {
    expect(displayBoardStageName({ builtInKey: null, name: "Backlog" })).toBe(
      "Backlog",
    );
    expect(displayBoardStageName({ builtInKey: "idea", name: "Triage" })).toBe(
      "Triage",
    );
  });
});

function renderBoard(adapter: BoardAdapter) {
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
    ).toBe("128 BPM · FL 3h12");
    expect(
      formatBoardMeta(
        makeBoardProject({ projectFileId: "y", bpm: null, flTimeMs: null }),
      ),
    ).toBe("— BPM · FL —");
    expect(progressSegments(null).filter(Boolean)).toHaveLength(0);
    expect(progressSegments(40).filter(Boolean)).toHaveLength(4);
    expect(progressSegments(100).filter(Boolean)).toHaveLength(10);
  });

  it("rejects malformed board payloads", () => {
    expect(() =>
      parseBoardData({ stages: [], projects: [{ locationId: "x" }] }),
    ).toThrow();
    expect(() =>
      parseBoardData({
        stages: [],
        projects: [{ ...makeBoardProject({ projectFileId: "x" }), rating: 6 }],
      }),
    ).toThrow();
    expect(() =>
      parseBoardData({
        stages: [],
        projects: [
          { ...makeBoardProject({ projectFileId: "x" }), priority: "urgent" },
        ],
      }),
    ).toThrow();
  });

  it("combines stage, favorite, and tag filters", () => {
    const projects = [
      makeBoardProject({
        projectFileId: "a",
        fileName: "Alpha.flp",
        stageId: "ws_idea",
        isFavorite: true,
        tags: ["Demo", "Live"],
      }),
      makeBoardProject({
        projectFileId: "b",
        fileName: "Beta.flp",
        stageId: "ws_mix",
        isFavorite: false,
        tags: ["Demo"],
      }),
    ];
    expect(
      applyBoardFilters(projects, {
        search: "",
        presence: null,
        stageId: "ws_idea",
        favoritesOnly: true,
        tags: ["demo"],
      }),
    ).toHaveLength(1);
    expect(
      applyBoardFilters(projects, {
        search: "",
        presence: null,
        stageId: null,
        favoritesOnly: false,
        tags: ["demo", "live"],
      }),
    ).toHaveLength(1);
    expect(availableBoardTags(projects)).toEqual(["Demo", "Live"]);
    expect(normalizeBoardTag("  Demo ")).toBe("demo");
    expect(validateBoardTags(["a", "A"])).not.toBeNull();
  });

  it("sorts by name, tempo, progress, and stage", () => {
    const adapter = createFakeBoardAdapter({ projects: [] });
    return adapter.getBoard().then(({ stages }) => {
      const projects = [
        makeBoardProject({
          projectFileId: "b",
          fileName: "B.flp",
          bpm: 100,
          progressPercent: 10,
          stageId: "ws_mix",
        }),
        makeBoardProject({
          projectFileId: "a",
          fileName: "A.flp",
          bpm: null,
          progressPercent: null,
          stageId: "ws_idea",
        }),
        makeBoardProject({
          projectFileId: "c",
          fileName: "C.flp",
          bpm: 140,
          progressPercent: 90,
          stageId: "ws_idea",
        }),
      ];
      expect(
        sortBoardProjects(projects, stages, "name", "asc").map(
          (project) => project.projectFileId,
        ),
      ).toEqual(["a", "b", "c"]);
      expect(
        sortBoardProjects(projects, stages, "bpm", "asc").map(
          (project) => project.projectFileId,
        ),
      ).toEqual(["b", "c", "a"]);
      expect(
        sortBoardProjects(projects, stages, "progress", "desc").map(
          (project) => project.projectFileId,
        ),
      ).toEqual(["c", "b", "a"]);
      expect(
        sortBoardProjects(projects, stages, "stage", "asc").map(
          (project) => project.projectFileId,
        ),
      ).toEqual(["a", "c", "b"]);
    });
  });

  it("detects stale freshness markers and formats UTC labels", () => {
    const freshness: BoardFreshness = {
      generatedAt: "2026-01-02T00:00:00Z",
      lastSuccessfulScanAt: "2026-01-02T00:01:00Z",
      lastSuccessfulGeneration: 4,
      scannedRoots: 1,
      totalRoots: 1,
      cardLimit: 100,
    };
    expect(isBoardStale(freshness)).toBe(true);
    expect(
      isBoardStale({ ...freshness, generatedAt: "2026-01-02T00:01:00Z" }),
    ).toBe(false);
    expect(
      isBoardStale({ ...freshness, generatedAt: "2026-01-02T00:02:00Z" }),
    ).toBe(false);
    expect(isBoardStale({ ...freshness, lastSuccessfulScanAt: null })).toBe(
      false,
    );
    expect(formatBoardTime("2026-01-02T03:04:05Z")).toBe(
      "2026-01-02 03:04:05 UTC",
    );
    // Sub-minute scan races must stay distinguishable in the stale warning.
    expect(formatBoardTime("2026-01-02T11:43:10Z")).not.toBe(
      formatBoardTime("2026-01-02T11:43:50Z"),
    );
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
    expect(screen.getByRole("heading", { name: "Idea" })).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Finalized" })).toBeTruthy();
    expect(screen.getByTitle("128 BPM · FL 3h12")).toBeTruthy();
    expect(screen.getByTitle("— BPM · FL —")).toBeTruthy();
    expect(screen.getAllByText(/Time spent in FL Studio/).length).toBe(2);
    expect(screen.getByText("Missing")).toBeTruthy();
    const sketchSection = screen
      .getByRole("heading", { name: "Sketch" })
      .closest("section");
    expect(sketchSection?.textContent).toContain("No projects here");
    const ideaSection = screen
      .getByRole("heading", { name: "Idea" })
      .closest("section");
    expect(
      within(ideaSection as HTMLElement).getByRole("heading", {
        name: "Song A.flp",
      }),
    ).toBeTruthy();
  });

  it("shows bounded column totals without hiding the full lane count", async () => {
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "song-a",
          fileName: "Song A.flp",
          stageId: "ws_idea",
        }),
      ],
      counts: [{ stageId: "ws_idea", totalCount: 250 }],
      totalProjects: 250,
      truncated: true,
    });
    renderBoard(adapter);
    const ideaSection = (
      await screen.findByRole("heading", { name: "Idea" })
    ).closest("section");
    expect(ideaSection?.textContent).toContain("1/250");
    expect(ideaSection?.textContent).toContain("1/250");
    expect(screen.getByText(/250 projects on the board/)).toBeTruthy();
    expect(screen.getByText(/100 per stage on load/)).toBeTruthy();
    expect(
      within(ideaSection as HTMLElement).getByLabelText(
        "250 projects in Idea; showing 1 in this view",
      ),
    ).toBeTruthy();
  });

  it("shows a visible stale state when data predates the last scan", async () => {
    const adapter = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "song-a" })],
      freshness: {
        generatedAt: "2026-01-02T00:00:00Z",
        lastSuccessfulScanAt: "2026-01-02T00:05:00Z",
        lastSuccessfulGeneration: 2,
        scannedRoots: 1,
        totalRoots: 1,
        cardLimit: 100,
      },
    });
    const view = renderBoard(adapter);
    await screen.findByRole("heading", { name: "Production board" });
    expect(await screen.findByText(/Newer scan/)).toBeTruthy();
    expect(await screen.findByText("2026-01-02 00:00:00 UTC")).toBeTruthy();
    expect(await screen.findByText("2026-01-02 00:05:00 UTC")).toBeTruthy();
    const line = view.container.querySelector('[data-board-freshness="stale"]');
    expect(line).not.toBeNull();
    expect(screen.getByRole("button", { name: "Refresh board" })).toBeTruthy();
  });

  it("refreshes the bounded snapshot after a completed scan event", async () => {
    const adapter = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "song-a" })],
    });
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "Production board" });
    expect(adapter.calls.getBoard).toBe(1);
    act(() => adapter.triggerScanCompleted());
    await waitFor(() => expect(adapter.calls.getBoard).toBe(2));
    expect(await screen.findByText(/No completed scan yet/)).toBeTruthy();
  });

  it("moves a card to any stage forward and backward", async () => {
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
    const move = await screen.findByLabelText("Move Song A.flp to stage");
    await user.selectOptions(move, "ws_mix");
    expect(await screen.findByText("Song A.flp moved to Mix.")).toBeTruthy();
    expect(adapter.calls.setStage).toBe(1);
    // The manual progress must not change on a stage move.
    const { projects } = await adapter.getBoard();
    expect(projects[0]?.progressPercent).toBe(40);
    expect(projects[0]?.stageId).toBe("ws_mix");

    const movedBack = await screen.findByLabelText("Move Song A.flp to stage");
    await user.selectOptions(movedBack, "ws_idea");
    expect(await screen.findByText("Song A.flp moved to Idea.")).toBeTruthy();
    expect(adapter.calls.setStage).toBe(2);
    const afterBack = await adapter.getBoard();
    expect(afterBack.projects[0]?.stageId).toBe("ws_idea");
    expect(afterBack.projects[0]?.progressPercent).toBe(40);
  });

  it("moves focus with the card and keeps counts correct", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "song-a",
          fileName: "Song A.flp",
          relativePath: "Song A.flp",
          stageId: "ws_idea",
        }),
        makeBoardProject({
          projectFileId: "song-b",
          fileName: "Song B.flp",
          relativePath: "Song B.flp",
          stageId: "ws_idea",
        }),
      ],
    });
    renderBoard(adapter);
    await screen.findByLabelText("Move Song A.flp to stage");
    expect(screen.getByLabelText("2 projects in Idea")).toBeTruthy();
    expect(screen.getByLabelText("0 projects in Mix")).toBeTruthy();

    await user.selectOptions(
      screen.getByLabelText("Move Song A.flp to stage"),
      "ws_mix",
    );
    await screen.findByText("Song A.flp moved to Mix.");
    // A keyboard move follows the card to its new enabled action; the
    // focus helper leaves pointer and background refreshes alone.
    expect(document.activeElement?.getAttribute("data-board-action")).toBe(
      "location-song-a",
    );
    expect(screen.getByLabelText("1 projects in Idea")).toBeTruthy();
    expect(screen.getByLabelText("1 projects in Mix")).toBeTruthy();
    const mixSection = screen
      .getByRole("heading", { name: "Mix" })
      .closest("section");
    expect(
      within(mixSection as HTMLElement).getByRole("heading", {
        name: "Song A.flp",
      }),
    ).toBeTruthy();
  });

  it("keeps search and presence filters correct after a move", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "alpha",
          fileName: "Alpha.flp",
          relativePath: "Alpha.flp",
          presence: "present",
          stageId: "ws_idea",
        }),
        makeBoardProject({
          projectFileId: "beta",
          fileName: "Beta.flp",
          relativePath: "Beta.flp",
          presence: "missing",
          stageId: "ws_idea",
        }),
      ],
    });
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "Alpha.flp" });

    await user.selectOptions(
      screen.getByLabelText("Move Alpha.flp to stage"),
      "ws_mix",
    );
    await screen.findByText("Alpha.flp moved to Mix.");
    expect(screen.getByLabelText("1 projects in Idea")).toBeTruthy();
    expect(screen.getByLabelText("1 projects in Mix")).toBeTruthy();

    await user.type(screen.getByLabelText("Find a project"), "alpha");
    expect(screen.getByRole("heading", { name: "Alpha.flp" })).toBeTruthy();
    expect(screen.queryByRole("heading", { name: "Beta.flp" })).toBeNull();

    await user.clear(screen.getByLabelText("Find a project"));
    await user.selectOptions(screen.getByLabelText("File status"), "missing");
    expect(screen.queryByRole("heading", { name: "Alpha.flp" })).toBeNull();
    expect(screen.getByRole("heading", { name: "Beta.flp" })).toBeTruthy();
  });

  it("edits manual progress from 0 to 100", async () => {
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
    const input = await screen.findByLabelText(
      "Progress for Song A.flp, 0 to 100",
    );
    await user.clear(input);
    await user.type(input, "75");
    await user.click(screen.getByRole("button", { name: "Save" }));
    expect(
      await screen.findByText("Song A.flp progress set to 75 percent."),
    ).toBeTruthy();
    expect(adapter.calls.setProgress).toBe(1);
    const { projects } = await adapter.getBoard();
    expect(projects[0]?.progressPercent).toBe(75);
    expect(projects[0]?.stageId).toBe("ws_idea");

    const reopened = await screen.findByLabelText(
      "Progress for Song A.flp, 0 to 100",
    );
    await user.clear(reopened);
    await user.type(reopened, "0");
    await user.click(screen.getByRole("button", { name: "Save" }));
    expect(
      await screen.findByText("Song A.flp progress set to 0 percent."),
    ).toBeTruthy();

    const capped = await screen.findByLabelText(
      "Progress for Song A.flp, 0 to 100",
    );
    await user.clear(capped);
    await user.type(capped, "100");
    await user.click(screen.getByRole("button", { name: "Save" }));
    expect(
      await screen.findByText("Song A.flp progress set to 100 percent."),
    ).toBeTruthy();
    const final = await adapter.getBoard();
    expect(final.projects[0]?.progressPercent).toBe(100);
  });

  it("rejects out-of-range progress without calling the adapter", async () => {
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
    const input = await screen.findByLabelText(
      "Progress for Song A.flp, 0 to 100",
    );
    await user.clear(input);
    await user.type(input, "101");
    await user.click(screen.getByRole("button", { name: "Save" }));
    expect(
      await screen.findByText("Enter a whole number from 0 to 100."),
    ).toBeTruthy();
    expect(adapter.calls.setProgress).toBe(0);
    const { projects } = await adapter.getBoard();
    expect(projects[0]?.progressPercent).toBe(40);
  });

  it("rolls back stage and progress on typed errors", async () => {
    const user = userEvent.setup();
    const base = createFakeBoardAdapter({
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
    const failingStage: BoardAdapter = {
      ...base,
      setStage: async () => {
        await Promise.resolve();
        throw new LibraryAdapterError("not_found");
      },
    };
    const stageView = renderBoard(failingStage);
    const move = await screen.findByLabelText("Move Song A.flp to stage");
    await user.selectOptions(move, "ws_mix");
    expect(
      await screen.findByText(
        "That stage or project was not found. No changes were made.",
      ),
    ).toBeTruthy();
    expect(screen.getByLabelText("Move Song A.flp to stage")).toHaveProperty(
      "value",
      "ws_idea",
    );
    stageView.unmount();

    const failingProgress: BoardAdapter = {
      ...base,
      setProgress: async () => {
        await Promise.resolve();
        throw new LibraryAdapterError("unavailable");
      },
      getProjectNote: (projectFileId) => base.getProjectNote(projectFileId),
      setProjectNote: (projectFileId, title, body) =>
        base.setProjectNote(projectFileId, title, body),
      setFields: (projectFileId, patch) => base.setFields(projectFileId, patch),
      setTags: (projectFileId, tags) => base.setTags(projectFileId, tags),
    };
    renderBoard(failingProgress);
    const input = await screen.findByLabelText(
      "Progress for Song A.flp, 0 to 100",
    );
    await user.clear(input);
    await user.type(input, "80");
    await user.click(screen.getByRole("button", { name: "Save" }));
    expect(
      await screen.findByText(
        "The board service is unavailable. Progress was reverted. Try again.",
      ),
    ).toBeTruthy();
    expect(
      screen.getByLabelText("Progress for Song A.flp, 0 to 100"),
    ).toHaveProperty("value", "40");
  });

  it("re-reads the bounded snapshot after advancing a card", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "song-a",
          fileName: "Song A.flp",
          relativePath: "Song A.flp",
          stageId: "ws_idea",
        }),
      ],
    });
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "Production board" });
    expect(adapter.calls.getBoard).toBe(1);
    await user.click(
      await screen.findByRole("button", { name: "Advance to Sketch" }),
    );
    // The bounded page cannot reconcile the move locally (a full source lane
    // would leave a gap, a full destination lane would render over the
    // bound), so the move must re-read the committed snapshot.
    await waitFor(() => expect(adapter.calls.getBoard).toBe(2));
    expect(
      await screen.findByRole("button", { name: "Advance to Arrangement" }),
    ).toBeTruthy();
  });

  it("keeps the destination lane within the per-lane bound after a move", async () => {
    const user = userEvent.setup();
    const alpha = makeBoardProject({
      projectFileId: "alpha",
      fileName: "Alpha.flp",
      relativePath: "Alpha.flp",
      stageId: "ws_sketch",
    });
    const beta = makeBoardProject({
      projectFileId: "beta",
      fileName: "Beta.flp",
      relativePath: "Beta.flp",
      stageId: "ws_sketch",
    });
    const gamma = makeBoardProject({
      projectFileId: "gamma",
      fileName: "Gamma.flp",
      relativePath: "Gamma.flp",
      stageId: "ws_idea",
    });
    const movedGamma = { ...gamma, stageId: "ws_sketch" };
    const stages = (await createFakeBoardAdapter().getBoard()).stages;
    const freshness = {
      generatedAt: "2026-01-02T00:00:00Z",
      lastSuccessfulScanAt: null,
      lastSuccessfulGeneration: null,
      scannedRoots: 1,
      totalRoots: 1,
      cardLimit: 2,
    } as const;
    const firstPage = {
      stages,
      projects: [gamma, alpha, beta],
      counts: [
        { stageId: "ws_idea", totalCount: 1 },
        { stageId: "ws_sketch", totalCount: 2 },
        { stageId: "ws_arrangement", totalCount: 0 },
        { stageId: "ws_mix", totalCount: 0 },
        { stageId: "ws_finished", totalCount: 0 },
      ],
      totalProjects: 3,
      truncated: false,
      freshness: { ...freshness },
    };
    // After Gamma joins a full sketch lane the bounded re-read still shows
    // only the first two cards while the exact total reports three.
    const secondPage = {
      stages,
      projects: [alpha, beta],
      counts: [
        { stageId: "ws_idea", totalCount: 0 },
        { stageId: "ws_sketch", totalCount: 3 },
        { stageId: "ws_arrangement", totalCount: 0 },
        { stageId: "ws_mix", totalCount: 0 },
        { stageId: "ws_finished", totalCount: 0 },
      ],
      totalProjects: 3,
      truncated: true,
      freshness: { ...freshness },
    };
    let reads = 0;
    let setStageCalls = 0;
    const adapter = {
      getBoard() {
        reads += 1;
        return Promise.resolve(reads === 1 ? firstPage : secondPage);
      },
      setStage() {
        setStageCalls += 1;
        return Promise.resolve(movedGamma);
      },
      setProgress() {
        return Promise.reject(new Error("not used"));
      },
      setFields() {
        return Promise.reject(new Error("not used"));
      },
      setTags() {
        return Promise.reject(new Error("not used"));
      },
      getTimeline() {
        return Promise.reject(new Error("not used"));
      },
      createStage() {
        return Promise.reject(new Error("not used"));
      },
      renameStage() {
        return Promise.reject(new Error("not used"));
      },
      reorderStages() {
        return Promise.reject(new Error("not used"));
      },
      deleteStage() {
        return Promise.reject(new Error("not used"));
      },
      getProjectNote() {
        return Promise.reject(new Error("not used"));
      },
      setProjectNote() {
        return Promise.reject(new Error("not used"));
      },
      getJournal() {
        return Promise.reject(new Error("not used"));
      },
      createJournalEntry() {
        return Promise.reject(new Error("not used"));
      },
      updateJournalEntry() {
        return Promise.reject(new Error("not used"));
      },
      getJournalHistory() {
        return Promise.reject(new Error("not used"));
      },
      listProjectTasks() {
        return Promise.reject(new Error("not used"));
      },
      addProjectTask() {
        return Promise.reject(new Error("not used"));
      },
      updateProjectTask() {
        return Promise.reject(new Error("not used"));
      },
      setTaskCompleted() {
        return Promise.reject(new Error("not used"));
      },
      deleteProjectTask() {
        return Promise.reject(new Error("not used"));
      },
      reorderProjectTasks() {
        return Promise.reject(new Error("not used"));
      },
    };
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "Gamma.flp" });
    await user.click(
      await screen.findByRole("button", { name: "Advance to Sketch" }),
    );
    await waitFor(() => expect(reads).toBe(2));
    expect(setStageCalls).toBe(1);
    const sketchSection = screen
      .getByRole("heading", { name: "Sketch" })
      .closest("section") as HTMLElement;
    expect(sketchSection.textContent).toContain("2/3");
    expect(sketchSection.textContent).toContain("2/3");
    expect(
      within(sketchSection).queryByRole("heading", { name: "Gamma.flp" }),
    ).toBeNull();
  });

  it("discloses the bounded search scope when a truncated lane has no match", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "song-a",
          fileName: "Song A.flp",
          relativePath: "Song A.flp",
          stageId: "ws_idea",
        }),
      ],
      counts: [
        { stageId: "ws_idea", totalCount: 101 },
        { stageId: "ws_sketch", totalCount: 0 },
        { stageId: "ws_arrangement", totalCount: 0 },
        { stageId: "ws_mix", totalCount: 0 },
        { stageId: "ws_finished", totalCount: 0 },
      ],
      totalProjects: 101,
      truncated: true,
    });
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "Production board" });
    await user.type(screen.getByLabelText("Find a project"), "zzz-no-match");
    expect(await screen.findByText("No matches in listed cards")).toBeTruthy();
    expect(
      screen.getByText(/Search covers only the listed cards/),
    ).toBeTruthy();
    expect(screen.getByText(/Filters search listed cards only/)).toBeTruthy();
  });

  it("moves a card to another lane with pointer drag-and-drop", async () => {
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
    await screen.findByRole("heading", { name: "Song A.flp" });

    const sourceCard = screen
      .getByRole("heading", { name: "Song A.flp" })
      .closest("li");
    expect(sourceCard).not.toBeNull();
    const getData = vi.fn(() => "song-a");
    fireEvent.dragStart(sourceCard as HTMLElement, {
      dataTransfer: {
        setData: vi.fn(),
        getData,
        effectAllowed: "move",
        dropEffect: "none",
      },
    });

    const sketchSection = screen
      .getByRole("heading", { name: "Sketch" })
      .closest("section") as HTMLElement;
    fireEvent.dragOver(sketchSection, {
      dataTransfer: { dropEffect: "none" },
    });
    expect(sketchSection.className).toContain("board-column--drop-target");
    expect(screen.getByText("Release to move here")).toBeTruthy();

    fireEvent.drop(sketchSection, {
      dataTransfer: { getData },
    });
    fireEvent.dragEnd(sourceCard as HTMLElement);

    expect(
      await screen.findByRole("button", {
        name: "Advance to Arrangement",
      }),
    ).toBeTruthy();
    expect(adapter.calls.setStage).toBe(1);
    const { projects } = await adapter.getBoard();
    expect(projects[0]?.stageId).toBe("ws_sketch");
    // The single-card reply preserves manual progress.
    expect(projects[0]?.progressPercent).toBe(40);
  });

  it("ignores a drop onto the card's current lane", async () => {
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "song-a",
          fileName: "Song A.flp",
          relativePath: "Song A.flp",
          stageId: "ws_idea",
        }),
      ],
    });
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "Song A.flp" });

    const sourceCard = screen
      .getByRole("heading", { name: "Song A.flp" })
      .closest("li") as HTMLElement;
    const getData = vi.fn(() => "song-a");
    fireEvent.dragStart(sourceCard, {
      dataTransfer: {
        setData: vi.fn(),
        getData,
        effectAllowed: "move",
        dropEffect: "none",
      },
    });

    const ideaSection = screen
      .getByRole("heading", { name: "Idea" })
      .closest("section") as HTMLElement;
    fireEvent.drop(ideaSection, {
      dataTransfer: { getData },
    });
    fireEvent.dragEnd(sourceCard);

    expect(adapter.calls.setStage).toBe(0);
    expect(
      await screen.findByRole("button", {
        name: "Advance to Sketch",
      }),
    ).toBeTruthy();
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
      await screen.findByRole("link", { name: "Open Library" }),
    ).toHaveProperty("textContent", expect.stringContaining("Open Library"));
    expect(await screen.findByLabelText("Move Done.flp to stage")).toBeTruthy();
    expect(
      await screen.findByLabelText("Progress for Done.flp, 0 to 100"),
    ).toBeTruthy();
  });

  it("edits rating, priority, favorite, disposition, progress, and tags", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "song-a",
          fileName: "Song A.flp",
          relativePath: "Song A.flp",
          stageId: "ws_idea",
        }),
      ],
    });
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "Song A.flp" });

    await user.click(screen.getByRole("button", { name: "Rate 4 of 5" }));
    expect(
      await screen.findByText("Rated 4 of 5 · none · normal"),
    ).toBeTruthy();
    expect(adapter.calls.setFields).toBe(1);

    await user.selectOptions(
      screen.getByLabelText("Priority for Song A.flp"),
      "high",
    );
    expect(
      await screen.findByText("Rated 4 of 5 · high · normal"),
    ).toBeTruthy();

    await user.selectOptions(
      screen.getByLabelText("Disposition for Song A.flp"),
      "abandoned",
    );
    expect(
      await screen.findByText("Rated 4 of 5 · high · abandoned"),
    ).toBeTruthy();

    await user.click(
      screen.getByRole("button", { name: "Mark Song A.flp as favorite" }),
    );
    expect(
      await screen.findByRole("button", {
        name: "Remove Song A.flp from favorites",
      }),
    ).toBeTruthy();

    const progress = await screen.findByLabelText(
      "Progress for Song A.flp, 0 to 100",
    );
    await user.clear(progress);
    await user.type(progress, "55");
    await user.click(screen.getByRole("button", { name: "Save" }));
    expect(
      await screen.findByText("Song A.flp progress set to 55 percent."),
    ).toBeTruthy();
    const { projects } = await adapter.getBoard();
    expect(projects[0]?.progressPercent).toBe(55);
    expect(adapter.calls.setProgress).toBe(1);

    const tags = screen.getByLabelText("Tags (comma-separated)");
    await user.clear(tags);
    await user.type(tags, "Demo, live");
    await user.click(screen.getByRole("button", { name: "Save tags" }));
    expect(
      await screen.findByText("Rated 4 of 5 · high · abandoned · Demo, live"),
    ).toBeTruthy();
    expect(adapter.calls.setTags).toBe(1);
  });

  it("filters by stage, favorites, tags and sorts by tempo", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "alpha",
          fileName: "Alpha.flp",
          relativePath: "Alpha.flp",
          stageId: "ws_idea",
          bpm: 100,
          isFavorite: true,
          tags: ["Demo"],
        }),
        makeBoardProject({
          projectFileId: "beta",
          fileName: "Beta.flp",
          relativePath: "Beta.flp",
          stageId: "ws_mix",
          bpm: 140,
          isFavorite: false,
          tags: ["Live"],
        }),
      ],
    });
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "Alpha.flp" });

    await user.selectOptions(screen.getByLabelText("Stage"), "ws_mix");
    expect(screen.queryByRole("heading", { name: "Alpha.flp" })).toBeNull();
    expect(screen.getByRole("heading", { name: "Beta.flp" })).toBeTruthy();
    await user.selectOptions(screen.getByLabelText("Stage"), "");

    await user.click(screen.getByLabelText("Favorites only"));
    expect(screen.queryByRole("heading", { name: "Beta.flp" })).toBeNull();
    expect(screen.getByRole("heading", { name: "Alpha.flp" })).toBeTruthy();
    await user.click(screen.getByLabelText("Favorites only"));

    await user.type(screen.getByLabelText("Filter tags"), "live");
    expect(screen.queryByRole("heading", { name: "Alpha.flp" })).toBeNull();
    expect(screen.getByRole("heading", { name: "Beta.flp" })).toBeTruthy();
    await user.clear(screen.getByLabelText("Filter tags"));

    await user.selectOptions(screen.getByLabelText("Sort by"), "bpm");
    await user.selectOptions(screen.getByLabelText("Direction"), "desc");
    const ideaSection = screen
      .getByRole("heading", { name: "Idea" })
      .closest("section");
    expect(ideaSection?.textContent).toContain("Alpha.flp");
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

  it("uses a visually hidden Production board heading in state panels", async () => {
    const loading = renderBoard({
      ...createFakeBoardAdapter(),
      getBoard: () => new Promise(() => {}),
    });
    expect(
      loading.getByRole("heading", { name: "Production board" }),
    ).toBeTruthy();
    expect(loading.container.querySelector(".eyebrow")).toBeNull();
    loading.unmount();

    const error = renderBoard({
      ...createFakeBoardAdapter(),
      getBoard: () => Promise.reject(new Error("unavailable")),
    });
    expect(
      await error.findByRole("heading", { name: "Board unavailable" }),
    ).toBeTruthy();
    expect(
      error.getByRole("heading", { name: "Production board" }),
    ).toBeTruthy();
    expect(error.container.querySelector(".eyebrow")).toBeNull();
    error.unmount();
  });

  it("shows per-column and whole-board empty states", async () => {
    const adapter = createFakeBoardAdapter({ projects: [] });
    const view = renderBoard(adapter);
    expect(
      await screen.findByRole("heading", {
        name: "No projects on the board yet",
      }),
    ).toBeTruthy();
    expect(
      screen.getByRole("heading", { name: "Production board" }),
    ).toBeTruthy();
    expect(view.container.querySelector(".eyebrow")).toBeNull();
    expect(screen.getByRole("link", { name: "Open Library" })).toBeTruthy();
    view.unmount();

    const single = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "only" })],
    });
    renderBoard(single);
    await screen.findByRole("heading", { name: "Production board" });
    expect(screen.getAllByText(/No projects here/).length).toBeGreaterThan(0);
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

  it("loads a saved note into the editor and saves edits", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "song-a",
          fileName: "Song A.flp",
          relativePath: "Song A.flp",
        }),
      ],
      notes: {
        "song-a": {
          title: "Bassline ideas",
          body: "Second bar needs a shorter tail.",
        },
      },
    });
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "Song A.flp" });

    await user.click(
      screen.getByRole("button", {
        name: "Project note",
        expanded: false,
      }),
    );
    const heading = await screen.findByLabelText("Note heading");
    expect((heading as HTMLInputElement).value).toBe("Bassline ideas");
    expect(screen.getByLabelText<HTMLTextAreaElement>("Note body").value).toBe(
      "Second bar needs a shorter tail.",
    );
    expect(screen.getByText("Last saved 2023-11-14")).toBeTruthy();

    await user.clear(screen.getByLabelText("Note body"));
    await user.type(screen.getByLabelText("Note body"), "Second bar fixed.");
    await user.click(screen.getByRole("button", { name: "Save note" }));
    expect(await screen.findByText("Note saved.")).toBeTruthy();
    expect(adapter.calls.setProjectNote).toBe(1);
    const saved = await adapter.getProjectNote("song-a");
    expect(saved.body).toBe("Second bar fixed.");
    expect(saved.updatedAtMs).not.toBeNull();
  });

  it("creates a note from empty and clears it by saving blank fields", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "song-b" })],
    });
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "song-b.flp" });

    await user.click(screen.getByRole("button", { name: "Project note" }));
    await screen.findByLabelText("Note heading");
    expect(screen.queryByText(/Last saved/)).toBeNull();

    await user.type(screen.getByLabelText("Note heading"), "New idea");
    await user.type(screen.getByLabelText("Note body"), "First sketch.");
    await user.click(screen.getByRole("button", { name: "Save note" }));
    expect(await screen.findByText("Note saved.")).toBeTruthy();

    await user.clear(screen.getByLabelText("Note heading"));
    await user.clear(screen.getByLabelText("Note body"));
    await user.click(screen.getByRole("button", { name: "Save note" }));
    expect(await screen.findByText("Note cleared.")).toBeTruthy();
    expect(await adapter.getProjectNote("song-b")).toEqual({
      projectFileId: "song-b",
      title: "",
      body: "",
      updatedAtMs: null,
    });
  });

  it("shows a load error with retry and keeps the draft on a save error", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "song-c" })],
    });
    const originalGet = adapter.getProjectNote.bind(adapter);
    let getAttempts = 0;
    adapter.getProjectNote = async (projectFileId: string) => {
      getAttempts += 1;
      if (getAttempts === 1) throw new Error("load failed");
      return originalGet(projectFileId);
    };
    adapter.setProjectNote = async () => {
      await Promise.resolve();
      throw new Error("save failed");
    };
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "song-c.flp" });

    await user.click(screen.getByRole("button", { name: "Project note" }));
    expect(
      await screen.findByText("The note could not be loaded."),
    ).toBeTruthy();
    await user.click(screen.getByRole("button", { name: "Try again" }));
    await screen.findByLabelText("Note heading");

    await user.type(screen.getByLabelText("Note body"), "Draft text");
    await user.click(screen.getByRole("button", { name: "Save note" }));
    expect(
      await screen.findByText("The note could not be saved. Try again."),
    ).toBeTruthy();
    expect(screen.getByLabelText<HTMLTextAreaElement>("Note body").value).toBe(
      "Draft text",
    );
  });

  it("adds a journal entry, edits it, and shows the revision history", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "song-a",
          fileName: "Song A.flp",
          relativePath: "Song A.flp",
        }),
      ],
    });
    const view = renderBoard(adapter);
    await screen.findByRole("heading", { name: "Song A.flp" });

    await user.click(
      screen.getByRole("button", { name: "Journal", expanded: false }),
    );
    expect(await screen.findByText("No journal entries yet.")).toBeTruthy();

    await user.type(screen.getByLabelText("Entry"), "First sketch.");
    await user.click(screen.getByRole("button", { name: "Add entry" }));
    expect(await screen.findByText("First sketch.")).toBeTruthy();
    expect(adapter.calls.createJournalEntry).toBe(1);

    // The journal date defaults to today; the saved entry shows that date.
    const today = new Date().toISOString().slice(0, 10);
    expect(await screen.findByText(today)).toBeTruthy();

    await user.click(screen.getByRole("button", { name: "Edit" }));
    const editForm = screen.getByRole("form", { name: "Edit journal entry" });
    const editBody = within(editForm).getByLabelText("Entry");
    await user.clear(editBody);
    await user.type(editBody, "First sketch, refined.");
    await user.click(
      within(editForm).getByRole("button", { name: "Save entry" }),
    );
    expect(await screen.findByText("First sketch, refined.")).toBeTruthy();
    expect(await screen.findByText(/edited/)).toBeTruthy();

    await user.click(screen.getByRole("button", { name: "History" }));
    expect(await screen.findByText(/Revision 1/)).toBeTruthy();
    expect(screen.getByText(/Revision 2/)).toBeTruthy();
    expect(screen.getAllByText("First sketch.").length).toBeGreaterThan(0);

    const results = await axe.run(view.container, {
      rules: { "color-contrast": { enabled: false } },
    });
    expect(results.violations).toEqual([]);
    view.unmount();
  });

  it("validates the journal date and shows a load error with retry", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "song-b" })],
    });
    const originalGet = adapter.getJournal.bind(adapter);
    let getAttempts = 0;
    adapter.getJournal = async (projectFileId: string) => {
      getAttempts += 1;
      if (getAttempts === 1) throw new Error("load failed");
      return originalGet(projectFileId);
    };
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "song-b.flp" });

    await user.click(screen.getByRole("button", { name: "Journal" }));
    expect(
      await screen.findByText("The journal could not be loaded."),
    ).toBeTruthy();
    await user.click(screen.getByRole("button", { name: "Try again" }));
    expect(await screen.findByText("No journal entries yet.")).toBeTruthy();

    await user.clear(screen.getByLabelText("Entry date"));
    await user.click(screen.getByRole("button", { name: "Add entry" }));
    expect(await screen.findByText("Enter a valid journal date.")).toBeTruthy();
    expect(adapter.calls.createJournalEntry).toBe(0);
  });

  it("parses ordered task lists and validates count consistency", () => {
    const task: ProjectTask = {
      id: "task-1",
      projectFileId: "song-a",
      title: "Mix drums",
      notes: "Kick first",
      completedAtMs: null,
      dueDateMs: 1_700_000_000_000,
      rankKey: 0,
      createdAtMs: 1_700_000_000_000,
      updatedAtMs: 1_700_000_000_000,
    };
    expect(parseProjectTask(task)).toEqual(task);
    expect(
      parseTaskList({
        projectFileId: "song-a",
        tasks: [task],
        totalCount: 1,
        completedCount: 0,
      }).tasks,
    ).toHaveLength(1);
    expect(() =>
      parseTaskList({
        projectFileId: "song-a",
        tasks: [task],
        totalCount: 1,
        completedCount: 1,
      }),
    ).toThrow();
    expect(() =>
      parseTaskList({
        projectFileId: "other",
        tasks: [task],
        totalCount: 1,
        completedCount: 0,
      }),
    ).toThrow();
    expect(() => parseProjectTask({ ...task, title: "" })).toThrow();
    expect(formatTaskSummary(3, 1)).toBe("1 of 3 done");
  });

  it("round-trips due dates as UTC calendar days", () => {
    expect(parseTaskDueDateInput("")).toBeNull();
    expect(parseTaskDueDateInput("2026-12-20")).toBe(
      Date.parse("2026-12-20T00:00:00Z"),
    );
    expect(formatTaskDueDate(Date.parse("2026-12-20T00:00:00Z"))).toBe(
      "2026-12-20",
    );
    expect(formatTaskDueDate(null)).toBe("");
    expect(() => parseTaskDueDateInput("2026-02-30")).toThrow();
    expect(() => parseTaskDueDateInput("20-12-2026")).toThrow();
  });

  describe("project tasks", () => {
    it("adds a task and shows the completion summary", async () => {
      const user = userEvent.setup();
      const adapter = createFakeBoardAdapter({
        projects: [
          makeBoardProject({
            projectFileId: "song-a",
            fileName: "Song A.flp",
            relativePath: "Song A.flp",
          }),
        ],
      });
      renderBoard(adapter);
      await screen.findByRole("heading", { name: "Song A.flp" });

      await user.click(screen.getByRole("button", { name: "Tasks" }));
      expect(await screen.findByText("No tasks yet.")).toBeTruthy();

      await user.type(
        screen.getByLabelText("New task title"),
        "Tighten low end",
      );
      await user.type(screen.getByLabelText("Notes (optional)"), "Cut at 40Hz");
      await user.click(screen.getByRole("button", { name: "Add task" }));
      expect(await screen.findByText("0 of 1 done")).toBeTruthy();
      expect(screen.getByText("Tighten low end")).toBeTruthy();
      expect(screen.getByRole("button", { name: "Hide tasks" })).toBeTruthy();
      expect(adapter.calls.addProjectTask).toBe(1);
    });

    it("toggles completion and reorders with move buttons", async () => {
      const user = userEvent.setup();
      const adapter = createFakeBoardAdapter({
        projects: [makeBoardProject({ projectFileId: "song-a" })],
        tasks: {
          "song-a": [{ title: "First" }, { title: "Second" }],
        },
      });
      renderBoard(adapter);
      await screen.findByRole("heading", { name: "song-a.flp" });

      await user.click(screen.getByRole("button", { name: "Tasks" }));
      expect(await screen.findByText("0 of 2 done")).toBeTruthy();

      await user.click(screen.getByRole("checkbox", { name: "First" }));
      expect(await screen.findByText("1 of 2 done")).toBeTruthy();
      expect(screen.getByText('"First" done.')).toBeTruthy();

      const order = () =>
        screen
          .getAllByRole("checkbox")
          .map((box) => box.id)
          .filter((id) => id.startsWith("board-task-check-"));
      expect(order()[0]).toContain("task-song-a-0");
      await user.click(screen.getByRole("button", { name: "Move First down" }));
      expect(await screen.findByText('"First" moved down.')).toBeTruthy();
      expect(order()[0]).toContain("task-song-a-1");
      expect(order()[1]).toContain("task-song-a-0");
      expect(
        screen.getByRole("button", { name: "Move Second up" }),
      ).toHaveProperty("disabled", true);
    });

    it("edits title, notes, and due date, then deletes with confirmation", async () => {
      const user = userEvent.setup();
      const adapter = createFakeBoardAdapter({
        projects: [makeBoardProject({ projectFileId: "song-a" })],
        tasks: {
          "song-a": [
            { title: "Draft", notes: "Old", dueDateMs: 1_700_000_000_000 },
          ],
        },
      });
      renderBoard(adapter);
      await screen.findByRole("heading", { name: "song-a.flp" });

      await user.click(screen.getByRole("button", { name: "Tasks" }));
      await screen.findByText("Draft");
      expect(screen.getByText("Due 2023-11-14")).toBeTruthy();

      await user.click(screen.getByRole("button", { name: "Edit" }));
      await user.clear(screen.getByLabelText("Task title"));
      await user.type(screen.getByLabelText("Task title"), "Draft v2");
      await user.clear(screen.getByLabelText("Task notes"));
      await user.click(screen.getByRole("button", { name: "Save task" }));
      expect(await screen.findByText('"Draft v2" saved.')).toBeTruthy();
      expect(screen.queryByText("Old")).toBeNull();

      await user.click(screen.getByRole("button", { name: "Delete" }));
      expect(
        screen.getByRole("button", { name: "Confirm delete" }),
      ).toBeTruthy();
      await user.click(screen.getByRole("button", { name: "Confirm delete" }));
      expect(await screen.findByText("Task deleted.")).toBeTruthy();
      expect(await screen.findByText("No tasks yet.")).toBeTruthy();
      expect(adapter.calls.deleteProjectTask).toBe(1);
    });

    it("shows a load error with retry and keeps the add form on a save error", async () => {
      const user = userEvent.setup();
      const adapter = createFakeBoardAdapter({
        projects: [makeBoardProject({ projectFileId: "song-a" })],
      });
      const originalList = adapter.listProjectTasks.bind(adapter);
      let listAttempts = 0;
      adapter.listProjectTasks = async (projectFileId: string) => {
        listAttempts += 1;
        if (listAttempts === 1) throw new LibraryAdapterError("unavailable");
        return originalList(projectFileId);
      };
      adapter.addProjectTask = async () => {
        await Promise.resolve();
        throw new LibraryAdapterError("unavailable");
      };
      renderBoard(adapter);
      await screen.findByRole("heading", { name: "song-a.flp" });

      await user.click(screen.getByRole("button", { name: "Tasks" }));
      expect(
        await screen.findByText("The checklist could not be loaded."),
      ).toBeTruthy();
      await user.click(screen.getByRole("button", { name: "Try again" }));
      expect(await screen.findByText("No tasks yet.")).toBeTruthy();

      await user.type(screen.getByLabelText("New task title"), "Kept draft");
      await user.click(screen.getByRole("button", { name: "Add task" }));
      expect(
        await screen.findByText("The task could not be added. Try again."),
      ).toBeTruthy();
      expect(screen.getByLabelText("New task title")).toHaveProperty(
        "value",
        "Kept draft",
      );
    });

    it("has no automated axe violations with an open checklist", async () => {
      const user = userEvent.setup();
      const adapter = createFakeBoardAdapter({
        projects: [makeBoardProject({ projectFileId: "song-a" })],
        tasks: {
          "song-a": [
            { title: "Done", completedAtMs: 1_700_000_000_000 },
            { title: "Open", dueDateMs: Date.parse("2026-12-20T00:00:00Z") },
          ],
        },
      });
      const view = renderBoard(adapter);
      await screen.findByRole("heading", { name: "song-a.flp" });
      await user.click(screen.getByRole("button", { name: "Tasks" }));
      await screen.findByText("1 of 2 done");
      const results = await axe.run(view.container, {
        rules: { "color-contrast": { enabled: false } },
      });
      expect(results.violations).toEqual([]);
      view.unmount();
    });
  });

  it("maps legacy seed names to English display names without rewriting stored names", async () => {
    const adapter = createFakeBoardAdapter();
    const { stages } = await adapter.getBoard();
    expect(stages.map((stage) => stage.name)).toEqual([
      "ideia",
      "esboço",
      "arranjo",
      "mix",
      "finalizada",
    ]);
    expect(stages.map(displayBoardStageName)).toEqual([
      "Idea",
      "Sketch",
      "Arrangement",
      "Mix",
      "Finalized",
    ]);
    const renamed = { ...stages[0]!, name: "Intake" };
    expect(displayBoardStageName(renamed)).toBe("Intake");
    const custom = {
      id: "ws_custom_1",
      name: "Review",
      rankKey: 5,
      builtInKey: null,
      isTerminal: false,
    };
    expect(displayBoardStageName(custom)).toBe("Review");
    // A rename identical to the legacy seed cannot be distinguished from
    // an untouched default, so it displays the English default.
    expect(displayBoardStageName({ ...stages[0]!, name: "ideia" })).toBe(
      "Idea",
    );
  });

  it("shows every stage in English with positions and exact totals", async () => {
    const adapter = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "song-a" })],
    });
    renderBoard(adapter);
    for (const name of ["Idea", "Sketch", "Arrangement", "Mix", "Finalized"]) {
      expect(await screen.findByRole("heading", { name })).toBeTruthy();
    }
    expect(screen.queryByText("ideia")).toBeNull();
    expect(screen.queryByText("esboço")).toBeNull();
    expect(screen.queryByText("arranjo")).toBeNull();
    expect(screen.queryByText("finalizada")).toBeNull();
    expect(await screen.findByText("01")).toBeTruthy();
    expect(screen.getByLabelText("1 projects in Idea")).toBeTruthy();
  });

  it("renders full filenames with the distinguishing folder for duplicates", async () => {
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "take-a",
          fileName: "Glass take 7.flp",
          relativePath: "sessions/a/Glass take 7.flp",
          rootDisplayName: "Drive",
          stageId: "ws_idea",
        }),
        makeBoardProject({
          projectFileId: "take-b",
          fileName: "Glass take 7.flp",
          relativePath: "Glass take 7.flp",
          rootDisplayName: "Laptop",
          stageId: "ws_idea",
        }),
        makeBoardProject({
          projectFileId: "unique",
          fileName: "مقطع_تجربة_نهائي_07.flp",
          relativePath: "مقطع_تجربة_نهائي_07.flp",
          stageId: "ws_sketch",
        }),
      ],
    });
    renderBoard(adapter);
    expect(
      await screen.findAllByRole("heading", { name: "Glass take 7.flp" }),
    ).toHaveLength(2);
    expect(screen.getByText("sessions/a")).toBeTruthy();
    expect(screen.getByText("Laptop")).toBeTruthy();
    expect(
      screen.getByRole("heading", { name: "مقطع_تجربة_نهائي_07.flp" }),
    ).toBeTruthy();
  });

  it("draws the meter for null, zero, partial, and complete progress", async () => {
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({ projectFileId: "unset", progressPercent: null }),
        makeBoardProject({
          projectFileId: "zero",
          progressPercent: 0,
          stageId: "ws_sketch",
        }),
        makeBoardProject({
          projectFileId: "partial",
          progressPercent: 43,
          stageId: "ws_arrangement",
        }),
        makeBoardProject({
          projectFileId: "full",
          progressPercent: 100,
          stageId: "ws_mix",
        }),
      ],
    });
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "Production board" });
    expect(screen.getByLabelText("Progress not set")).toBeTruthy();
    expect(screen.getByText("Not set")).toBeTruthy();
    expect(screen.getByLabelText("Progress 0 percent")).toBeTruthy();
    expect(screen.getByText("0%")).toBeTruthy();
    expect(screen.getByLabelText("Progress 43 percent")).toBeTruthy();
    expect(screen.getByText("43%")).toBeTruthy();
    expect(screen.getByLabelText("Progress 100 percent")).toBeTruthy();
    expect(screen.getByText("100%")).toBeTruthy();
  });

  it("keeps the move and progress editors behind an Edit project disclosure", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "song-a",
          fileName: "Song A.flp",
          relativePath: "Song A.flp",
          stageId: "ws_idea",
        }),
      ],
    });
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "Song A.flp" });
    expect(
      screen.getByText("Edit project", { selector: "summary" }),
    ).toBeTruthy();
    // The native disclosure keeps both editors keyboard reachable.
    await user.click(screen.getByText("Edit project", { selector: "summary" }));
    const move = await screen.findByLabelText("Move Song A.flp to stage");
    expect(move).toBeTruthy();
    expect(
      screen.getByLabelText("Progress for Song A.flp, 0 to 100"),
    ).toBeTruthy();
  });

  it("jumps from a stage shortcut to its heading without changing the hash", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "song-a" })],
    });
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "Production board" });
    const nav = screen.getByRole("navigation", { name: "Stage shortcuts" });
    for (const name of ["Idea", "Sketch", "Arrangement", "Mix", "Finalized"]) {
      expect(within(nav).getByRole("button", { name })).toBeTruthy();
    }
    expect(window.location.hash).toBe("");
    await user.click(within(nav).getByRole("button", { name: "Mix" }));
    expect(document.activeElement?.id).toBe("board-column-ws_mix");
    expect(window.location.hash).toBe("");
  });

  it("links terminal and successor-less lanes to Open Library", async () => {
    const base = await createFakeBoardAdapter().getBoard();
    const stages = base.stages.map((stage) =>
      stage.id === "ws_finished"
        ? { ...stage, rankKey: 2 }
        : stage.id === "ws_mix"
          ? { ...stage, rankKey: 3 }
          : stage,
    );
    const adapter = createFakeBoardAdapter({
      stages,
      projects: [
        makeBoardProject({
          projectFileId: "done",
          fileName: "Done.flp",
          relativePath: "Done.flp",
          stageId: "ws_finished",
        }),
        makeBoardProject({
          projectFileId: "mixing",
          fileName: "Mixing.flp",
          relativePath: "Mixing.flp",
          stageId: "ws_mix",
        }),
      ],
    });
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "Finalized" });
    // isTerminal stays authoritative even when the terminal lane sits
    // mid-row, and a last nonterminal lane without a successor also links
    // out instead of advancing to itself.
    const links = screen.getAllByRole("link", { name: "Open Library" });
    expect(links).toHaveLength(2);
    for (const link of links) {
      expect(link.getAttribute("href")).toBe("/library");
    }
    expect(screen.queryByRole("button", { name: /Advance to/ })).toBeNull();
  });

  it("announces renames with the edited display name", async () => {
    const user = userEvent.setup();
    const base = await createFakeBoardAdapter().getBoard();
    const adapter = createFakeBoardAdapter({
      stages: base.stages.map((stage) =>
        stage.id === "ws_idea" ? { ...stage, name: "Intake" } : stage,
      ),
      projects: [
        makeBoardProject({
          projectFileId: "song-a",
          fileName: "Song A.flp",
          relativePath: "Song A.flp",
          stageId: "ws_idea",
        }),
      ],
    });
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "Intake" });
    await user.selectOptions(
      screen.getByLabelText("Move Song A.flp to stage"),
      "ws_sketch",
    );
    expect(await screen.findByText("Song A.flp moved to Sketch.")).toBeTruthy();
  });

  it("renders missing files as movable danger text without a stage line", async () => {
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "gone",
          fileName: "Gone.flp",
          relativePath: "Gone.flp",
          stageId: "ws_sketch",
          presence: "missing",
          bpm: null,
          flTimeMs: null,
          progressPercent: null,
        }),
      ],
    });
    renderBoard(adapter);
    const card = (
      await screen.findByRole("heading", { name: "Gone.flp" })
    ).closest("li") as HTMLElement;
    expect(within(card).getByText("Missing")).toBeTruthy();
    expect(within(card).getByTitle("— BPM · FL —")).toBeTruthy();
    expect(within(card).queryByText(/in Sketch/)).toBeNull();
    expect(within(card).getByLabelText("Move Gone.flp to stage")).toBeTruthy();
  });

  it("converges totals through the bounded reread after leaving a full lane", async () => {
    const user = userEvent.setup();
    const stages = (await createFakeBoardAdapter().getBoard()).stages;
    const freshness = {
      generatedAt: "2026-01-02T00:00:00Z",
      lastSuccessfulScanAt: null,
      lastSuccessfulGeneration: null,
      scannedRoots: 1,
      totalRoots: 1,
      cardLimit: 100,
    } as const;
    const gamma = makeBoardProject({
      projectFileId: "gamma",
      fileName: "Gamma.flp",
      relativePath: "Gamma.flp",
      stageId: "ws_idea",
    });
    const firstPage = {
      stages,
      projects: [gamma],
      counts: [
        { stageId: "ws_idea", totalCount: 101 },
        { stageId: "ws_sketch", totalCount: 0 },
        { stageId: "ws_arrangement", totalCount: 0 },
        { stageId: "ws_mix", totalCount: 0 },
        { stageId: "ws_finished", totalCount: 0 },
      ],
      totalProjects: 101,
      truncated: true,
      freshness: { ...freshness },
    };
    const secondPage = {
      stages,
      projects: [{ ...gamma, stageId: "ws_sketch" }],
      counts: [
        { stageId: "ws_idea", totalCount: 100 },
        { stageId: "ws_sketch", totalCount: 1 },
        { stageId: "ws_arrangement", totalCount: 0 },
        { stageId: "ws_mix", totalCount: 0 },
        { stageId: "ws_finished", totalCount: 0 },
      ],
      totalProjects: 101,
      truncated: false,
      freshness: { ...freshness },
    };
    let reads = 0;
    const adapter = {
      getBoard() {
        reads += 1;
        return Promise.resolve(reads === 1 ? firstPage : secondPage);
      },
      setStage: () => Promise.resolve({ ...gamma, stageId: "ws_sketch" }),
      setProgress: () => Promise.reject(new Error("not used")),
      setFields: () => Promise.reject(new Error("not used")),
      setTags: () => Promise.reject(new Error("not used")),
      getProjectNote: () => Promise.reject(new Error("not used")),
      setProjectNote: () => Promise.reject(new Error("not used")),
      getJournal: () => Promise.reject(new Error("not used")),
      createJournalEntry: () => Promise.reject(new Error("not used")),
      updateJournalEntry: () => Promise.reject(new Error("not used")),
      getJournalHistory: () => Promise.reject(new Error("not used")),
      getTimeline: () => Promise.reject(new Error("not used")),
      createStage: () => Promise.reject(new Error("not used")),
      renameStage: () => Promise.reject(new Error("not used")),
      reorderStages: () => Promise.reject(new Error("not used")),
      deleteStage: () => Promise.reject(new Error("not used")),
      listProjectTasks: () => Promise.reject(new Error("not used")),
      addProjectTask: () => Promise.reject(new Error("not used")),
      updateProjectTask: () => Promise.reject(new Error("not used")),
      setTaskCompleted: () => Promise.reject(new Error("not used")),
      deleteProjectTask: () => Promise.reject(new Error("not used")),
      reorderProjectTasks: () => Promise.reject(new Error("not used")),
    };
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "Gamma.flp" });
    expect(screen.getByText(/100 per stage on load/)).toBeTruthy();
    await user.selectOptions(
      screen.getByLabelText("Move Gamma.flp to stage"),
      "ws_sketch",
    );
    await waitFor(() => expect(reads).toBe(2));
    const ideaSection = screen
      .getByRole("heading", { name: "Idea" })
      .closest("section") as HTMLElement;
    expect(ideaSection.textContent).toContain("No cards listed here");
    expect(
      within(ideaSection).getByLabelText(
        "100 projects in Idea; showing 0 in this view",
      ),
    ).toBeTruthy();
    expect(screen.queryByText(/per stage on load/)).toBeNull();
  });

  it("keeps the moved card and reports a failed bounded reread", async () => {
    const user = userEvent.setup();
    const stages = (await createFakeBoardAdapter().getBoard()).stages;
    const freshness = {
      generatedAt: "2026-01-02T00:00:00Z",
      lastSuccessfulScanAt: null,
      lastSuccessfulGeneration: null,
      scannedRoots: 1,
      totalRoots: 1,
      cardLimit: 100,
    } as const;
    const gamma = makeBoardProject({
      projectFileId: "gamma",
      fileName: "Gamma.flp",
      relativePath: "Gamma.flp",
      stageId: "ws_idea",
    });
    const page = {
      stages,
      projects: [gamma],
      counts: [
        { stageId: "ws_idea", totalCount: 1 },
        { stageId: "ws_sketch", totalCount: 0 },
        { stageId: "ws_arrangement", totalCount: 0 },
        { stageId: "ws_mix", totalCount: 0 },
        { stageId: "ws_finished", totalCount: 0 },
      ],
      totalProjects: 1,
      truncated: false,
      freshness: { ...freshness },
    };
    let reads = 0;
    const adapter = {
      getBoard() {
        reads += 1;
        if (reads === 1) return Promise.resolve(page);
        return Promise.reject(new Error("reread failed"));
      },
      setStage: () => Promise.resolve({ ...gamma, stageId: "ws_sketch" }),
      setProgress: () => Promise.reject(new Error("not used")),
      setFields: () => Promise.reject(new Error("not used")),
      setTags: () => Promise.reject(new Error("not used")),
      getProjectNote: () => Promise.reject(new Error("not used")),
      setProjectNote: () => Promise.reject(new Error("not used")),
      getJournal: () => Promise.reject(new Error("not used")),
      createJournalEntry: () => Promise.reject(new Error("not used")),
      updateJournalEntry: () => Promise.reject(new Error("not used")),
      getJournalHistory: () => Promise.reject(new Error("not used")),
      getTimeline: () => Promise.reject(new Error("not used")),
      createStage: () => Promise.reject(new Error("not used")),
      renameStage: () => Promise.reject(new Error("not used")),
      reorderStages: () => Promise.reject(new Error("not used")),
      deleteStage: () => Promise.reject(new Error("not used")),
      listProjectTasks: () => Promise.reject(new Error("not used")),
      addProjectTask: () => Promise.reject(new Error("not used")),
      updateProjectTask: () => Promise.reject(new Error("not used")),
      setTaskCompleted: () => Promise.reject(new Error("not used")),
      deleteProjectTask: () => Promise.reject(new Error("not used")),
      reorderProjectTasks: () => Promise.reject(new Error("not used")),
    };
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "Gamma.flp" });
    await user.selectOptions(
      screen.getByLabelText("Move Gamma.flp to stage"),
      "ws_sketch",
    );
    await screen.findByText("Gamma.flp moved to Sketch.");
    await waitFor(() => expect(reads).toBe(2));
    expect(
      await screen.findByText(/Refresh failed. Showing board from/),
    ).toBeTruthy();
    const sketchSection = screen
      .getByRole("heading", { name: "Sketch" })
      .closest("section") as HTMLElement;
    expect(
      within(sketchSection).getByRole("heading", { name: "Gamma.flp" }),
    ).toBeTruthy();
    expect(screen.getByRole("button", { name: "Refresh board" })).toBeTruthy();
  });

  it("follows a keyboard advance only when focus stays with the move", async () => {
    const user = userEvent.setup();
    let resolveMove!: (value: BoardProject) => void;
    const project = makeBoardProject({
      projectFileId: "song-a",
      fileName: "Song A.flp",
      relativePath: "Song A.flp",
      stageId: "ws_idea",
    });
    const adapter = {
      ...createFakeBoardAdapter({ projects: [project] }),
      setStage: () =>
        new Promise<BoardProject>((resolve) => {
          resolveMove = resolve;
        }),
    };
    renderBoard(adapter);
    const advance = await screen.findByRole("button", {
      name: "Advance to Sketch",
    });
    advance.focus();
    await user.click(advance);
    expect(await screen.findByText("Moving…")).toBeTruthy();
    // The user tabs to search while the move is still pending.
    screen.getByLabelText("Find a project").focus();
    act(() => {
      resolveMove({ ...project, stageId: "ws_sketch" });
    });
    await screen.findByText("Song A.flp moved to Sketch.");
    expect(document.activeElement?.id).toBe("board-search");
  });

  it("returns focus to the initiating control when a move is reverted", async () => {
    const user = userEvent.setup();
    const base = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "song-a",
          fileName: "Song A.flp",
          relativePath: "Song A.flp",
          stageId: "ws_idea",
        }),
      ],
    });
    const failing: BoardAdapter = {
      ...base,
      setStage: async () => {
        await Promise.resolve();
        throw new LibraryAdapterError("unavailable");
      },
    };
    renderBoard(failing);
    const advance = await screen.findByRole("button", {
      name: "Advance to Sketch",
    });
    advance.focus();
    await user.click(advance);
    expect(
      await screen.findByText(
        "The board service is unavailable. Your move was reverted. Try again.",
      ),
    ).toBeTruthy();
    // The optimistic lane change remounts the card, so rollback resolves
    // the initiating action's current incarnation in the original lane.
    expect(document.activeElement?.getAttribute("data-board-action")).toBe(
      "location-song-a",
    );
    expect(document.activeElement?.textContent).toMatch(/Advance to Sketch/);
  });

  it("blocks repeat writes while a move is pending", async () => {
    const user = userEvent.setup();
    let resolveMove!: (value: BoardProject) => void;
    const project = makeBoardProject({
      projectFileId: "song-a",
      fileName: "Song A.flp",
      relativePath: "Song A.flp",
      stageId: "ws_idea",
    });
    const adapter = {
      ...createFakeBoardAdapter({ projects: [project] }),
      setStage: () =>
        new Promise<BoardProject>((resolve) => {
          resolveMove = resolve;
        }),
    };
    renderBoard(adapter);
    const advance = await screen.findByRole("button", {
      name: "Advance to Sketch",
    });
    await user.click(advance);
    // The optimistic lane change remounts the card, so resolve the
    // pending action's current incarnation in the destination lane.
    const moving = await screen.findByRole("button", { name: "Moving…" });
    expect(moving).toHaveProperty("disabled", true);
    expect(screen.getByLabelText("Move Song A.flp to stage")).toHaveProperty(
      "disabled",
      true,
    );
    act(() => {
      resolveMove({ ...project, stageId: "ws_sketch" });
    });
    await screen.findByText("Song A.flp moved to Sketch.");
  });

  it("reads the refreshing, failed, and quiet freshness states", async () => {
    const adapter = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "song-a" })],
    });
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "Production board" });
    expect(screen.getByText("No completed scan yet")).toBeTruthy();
    act(() => adapter.triggerScanCompleted());
    expect(await screen.findByText("Updating board…")).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Refresh board" })).toBeNull();
  });

  it("shows labeled Board and Scan times with partial folder coverage", async () => {
    const adapter = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "song-a" })],
      freshness: {
        generatedAt: "2026-12-14T14:08:10.123Z",
        lastSuccessfulScanAt: "2026-12-14T14:08:10.456Z",
        lastSuccessfulGeneration: 9,
        scannedRoots: 0,
        totalRoots: 3,
        cardLimit: 100,
      },
    });
    renderBoard(adapter);
    await screen.findByText("Newer scan");
    // Distinct instants that print alike at second precision show
    // milliseconds on both sides.
    expect(screen.getByText(/14:08:10\.123 UTC/)).toBeTruthy();
    expect(screen.getByText(/14:08:10\.456 UTC/)).toBeTruthy();
    expect(screen.getByText("0 of 3 folders scanned")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Refresh board" })).toBeTruthy();
  });

  it("moves focus to the freshness group when a focused retry settles", async () => {
    const user = userEvent.setup();
    const stalePage = await createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "song-a" })],
      freshness: {
        generatedAt: "2026-01-02T00:00:00Z",
        lastSuccessfulScanAt: "2026-01-02T00:05:00Z",
        lastSuccessfulGeneration: 2,
        scannedRoots: 1,
        totalRoots: 1,
        cardLimit: 100,
      },
    }).getBoard();
    const currentPage = {
      ...stalePage,
      freshness: {
        ...stalePage.freshness,
        lastSuccessfulScanAt: "2026-01-02T00:00:00Z",
      },
    };
    let reads = 0;
    const adapter = {
      ...createFakeBoardAdapter(),
      getBoard() {
        reads += 1;
        return Promise.resolve(reads === 1 ? stalePage : currentPage);
      },
    };
    renderBoard(adapter);
    const retry = await screen.findByRole("button", {
      name: "Refresh board",
    });
    await user.click(retry);
    await waitFor(() =>
      expect(document.activeElement?.getAttribute("data-board-freshness")).toBe(
        "current",
      ),
    );
  });

  it("keeps the empty board ordered, labeled, and refreshable", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({ projects: [] });
    renderBoard(adapter);
    await screen.findByRole("heading", {
      name: "No projects on the board yet",
    });
    expect(
      screen.getByText(/Add and scan a folder\. New projects start in Idea\./),
    ).toBeTruthy();
    expect(screen.queryByText(/discover projects/)).toBeNull();
    expect(screen.getByText("No completed scan yet")).toBeTruthy();
    const links = screen.getAllByRole("link");
    expect(links.map((link) => link.textContent)).toEqual([
      "Manage folders",
      "Open Library",
    ]);
    const callsBefore = adapter.calls.getBoard;
    await user.click(screen.getByRole("button", { name: "Refresh board" }));
    await waitFor(() =>
      expect(adapter.calls.getBoard).toBeGreaterThan(callsBefore),
    );
  });

  it("uses a renamed default stage in the empty-board sentence", async () => {
    const base = await createFakeBoardAdapter().getBoard();
    const stages = base.stages.map((stage) =>
      stage.builtInKey === "idea" ? { ...stage, name: "Intake" } : stage,
    );
    const adapter = createFakeBoardAdapter({ stages, projects: [] });
    renderBoard(adapter);
    await screen.findByRole("heading", {
      name: "No projects on the board yet",
    });
    expect(
      screen.getByText(
        /Add and scan a folder\. New projects start in Intake\./,
      ),
    ).toBeTruthy();
  });

  it("omits the default-stage sentence when Idea is deleted", async () => {
    const base = await createFakeBoardAdapter().getBoard();
    const adapter = createFakeBoardAdapter({
      stages: base.stages.filter((stage) => stage.id !== "ws_idea"),
      projects: [],
    });
    renderBoard(adapter);
    await screen.findByRole("heading", {
      name: "No projects on the board yet",
    });
    expect(screen.queryByText(/New projects start in/)).toBeNull();
  });

  it("moves both locations of one file, preserves each location row, and repairs hidden-alias counts", async () => {
    const user = userEvent.setup();
    const stages = (await createFakeBoardAdapter().getBoard()).stages;
    const freshness: BoardFreshness = {
      generatedAt: "2026-01-02T00:00:00Z",
      lastSuccessfulScanAt: null,
      lastSuccessfulGeneration: null,
      scannedRoots: 1,
      totalRoots: 1,
      cardLimit: 2,
    };
    const makeAlias = (
      locationId: string,
      relativePath: string,
      rootId: string,
    ) =>
      makeBoardProject({
        projectFileId: "shared",
        locationId,
        rootId,
        rootDisplayName: rootId === "root-1" ? "Root A" : "Root B",
        fileName: "Song.flp",
        relativePath,
        stageId: "ws_idea",
        progressPercent: 10,
        tags: ["demo"],
      });
    const aliasA = makeAlias("loc-a", "A/Song.flp", "root-1");
    const aliasB = makeAlias("loc-b", "B/Song.flp", "root-2");
    const hiddenAlias = makeAlias("loc-c", "C/Song.flp", "root-3");
    const base = createFakeBoardAdapter({
      projects: [aliasA, aliasB, hiddenAlias],
      stages,
      freshness,
    });
    let reads = 0;
    const adapter: BoardAdapter = {
      ...base,
      async getBoard() {
        reads += 1;
        const page = await base.getBoard();
        return {
          ...page,
          projects: page.projects.slice(0, 2),
          truncated: true,
        };
      },
    };
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "Production board" });
    expect(
      screen.getByLabelText("3 projects in Idea; showing 2 in this view"),
    ).toBeTruthy();
    expect(
      document.querySelectorAll('[data-board-action="loc-a"]'),
    ).toHaveLength(1);
    expect(
      document.querySelectorAll('[data-board-action="loc-b"]'),
    ).toHaveLength(1);
    const openProjectLinks = screen.getAllByRole("link", {
      name: "Open project",
    });
    expect(openProjectLinks).toHaveLength(2);
    expect(
      openProjectLinks.map((link) => link.getAttribute("href")).sort(),
    ).toEqual([
      "/project/shared?location=loc-a",
      "/project/shared?location=loc-b",
    ]);

    const initiating = document.querySelector(
      '[data-board-action="loc-b"]',
    ) as HTMLButtonElement;
    initiating.focus();
    await user.click(initiating);
    expect(await screen.findByText("Song.flp moved to Sketch.")).toBeTruthy();
    await waitFor(() => expect(reads).toBe(2));
    expect(screen.getByLabelText("0 projects in Idea")).toBeTruthy();
    expect(
      screen.getByLabelText("3 projects in Sketch; showing 2 in this view"),
    ).toBeTruthy();
    expect(screen.getAllByRole("heading", { name: "Song.flp" })).toHaveLength(
      2,
    );
    const cardA = document
      .querySelector('[data-board-action="loc-a"]')
      ?.closest("li") as HTMLElement;
    const cardB = document
      .querySelector('[data-board-action="loc-b"]')
      ?.closest("li") as HTMLElement;
    expect(within(cardA).getByText("A")).toBeTruthy();
    expect(within(cardB).getByText("B")).toBeTruthy();
    expect(document.activeElement?.getAttribute("data-board-action")).toBe(
      "loc-b",
    );
  });

  it("restores both locations, exact counts, and focus when a multi-location move fails", async () => {
    const user = userEvent.setup();
    const stages = (await createFakeBoardAdapter().getBoard()).stages;
    const freshness: BoardFreshness = {
      generatedAt: "2026-01-02T00:00:00Z",
      lastSuccessfulScanAt: null,
      lastSuccessfulGeneration: null,
      scannedRoots: 1,
      totalRoots: 1,
      cardLimit: 2,
    };
    const makeAlias = (
      locationId: string,
      relativePath: string,
      rootId: string,
    ) =>
      makeBoardProject({
        projectFileId: "shared",
        locationId,
        rootId,
        rootDisplayName: rootId === "root-1" ? "Root A" : "Root B",
        fileName: "Song.flp",
        relativePath,
        stageId: "ws_idea",
        progressPercent: 10,
        tags: ["demo"],
      });
    const aliasA = makeAlias("loc-a", "A/Song.flp", "root-1");
    const aliasB = makeAlias("loc-b", "B/Song.flp", "root-2");
    const hiddenAlias = makeAlias("loc-c", "C/Song.flp", "root-3");
    const base = createFakeBoardAdapter({
      projects: [aliasA, aliasB, hiddenAlias],
      stages,
      freshness,
    });
    const adapter: BoardAdapter = {
      ...base,
      async getBoard() {
        const page = await base.getBoard();
        return {
          ...page,
          projects: page.projects.slice(0, 2),
          truncated: true,
        };
      },
      async setStage() {
        await Promise.resolve();
        throw new LibraryAdapterError("unavailable");
      },
    };
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "Production board" });
    expect(
      screen.getByLabelText("3 projects in Idea; showing 2 in this view"),
    ).toBeTruthy();
    const initiating = document.querySelector(
      '[data-board-action="loc-b"]',
    ) as HTMLButtonElement;
    initiating.focus();
    await user.click(initiating);
    expect(
      await screen.findByText(
        "The board service is unavailable. Your move was reverted. Try again.",
      ),
    ).toBeTruthy();
    expect(
      screen.getByLabelText("3 projects in Idea; showing 2 in this view"),
    ).toBeTruthy();
    expect(screen.getByLabelText("0 projects in Sketch")).toBeTruthy();
    expect(screen.getAllByRole("heading", { name: "Song.flp" })).toHaveLength(
      2,
    );
    const cardA = document
      .querySelector('[data-board-action="loc-a"]')
      ?.closest("li") as HTMLElement;
    const cardB = document
      .querySelector('[data-board-action="loc-b"]')
      ?.closest("li") as HTMLElement;
    expect(within(cardA).getByText("A")).toBeTruthy();
    expect(within(cardB).getByText("B")).toBeTruthy();
    expect(document.activeElement?.getAttribute("data-board-action")).toBe(
      "loc-b",
    );
  });

  it("merges a progress write into both location rows and re-reads the board", async () => {
    const user = userEvent.setup();
    const aliasA = makeBoardProject({
      projectFileId: "shared",
      locationId: "loc-a",
      rootId: "root-1",
      rootDisplayName: "Root A",
      fileName: "Song.flp",
      relativePath: "A/Song.flp",
      stageId: "ws_idea",
      progressPercent: 10,
    });
    const aliasB = makeBoardProject({
      projectFileId: "shared",
      locationId: "loc-b",
      rootId: "root-2",
      rootDisplayName: "Root B",
      fileName: "Song.flp",
      relativePath: "B/Song.flp",
      stageId: "ws_idea",
      progressPercent: 10,
    });
    const adapter = createFakeBoardAdapter({
      projects: [aliasA, aliasB],
    });
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "Production board" });
    expect(adapter.calls.getBoard).toBe(1);
    expect(screen.getAllByText("10%")).toHaveLength(2);
    const input = screen.getAllByLabelText(
      "Progress for Song.flp, 0 to 100",
    )[0] as HTMLInputElement;
    const card = input.closest("li") as HTMLElement;
    await user.clear(input);
    await user.type(input, "75");
    await user.click(within(card).getByRole("button", { name: "Save" }));
    expect(
      await screen.findByText("Song.flp progress set to 75 percent."),
    ).toBeTruthy();
    await waitFor(() => expect(adapter.calls.getBoard).toBe(2));
    expect(screen.getAllByText("75%")).toHaveLength(2);
    expect(
      document.querySelectorAll('[data-board-action="loc-a"]'),
    ).toHaveLength(1);
    expect(
      document.querySelectorAll('[data-board-action="loc-b"]'),
    ).toHaveLength(1);
    const cardA = document
      .querySelector('[data-board-action="loc-a"]')
      ?.closest("li") as HTMLElement;
    const cardB = document
      .querySelector('[data-board-action="loc-b"]')
      ?.closest("li") as HTMLElement;
    expect(within(cardA).getByText("A")).toBeTruthy();
    expect(within(cardB).getByText("B")).toBeTruthy();
  });
});
