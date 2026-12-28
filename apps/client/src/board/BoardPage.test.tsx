import { chooseOption } from "../test/chooseOption";
import { AlbumProvider } from "../app/Albums";
import { InitialCatalog, type Album } from "../app/albumSession";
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
import { customStageStyle } from "./stageColor";
import { createFakeBoardAdapter, makeBoardProject } from "./fake";
import type { BoardAdapter, BoardProject, JournalEntry } from "./contracts";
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
  sortBoardProjects,
  type BoardFreshness,
  type ProjectTask,
  validateBoardTags,
} from "./contracts";

describe("stage colors", () => {
  it("keeps custom colors distinct across name and position changes", () => {
    const stages = ["A", "B", "C"].map((id, rankKey) => ({
      id,
      rankKey,
      builtInKey: null,
      name: id,
      isTerminal: false,
    }));
    const renamed = stages
      .map((stage) => ({
        ...stage,
        name: "Stage " + stage.id,
        rankKey: 2 - stage.rankKey,
      }))
      .reverse();
    const colors = stages.map(
      (stage) => customStageStyle(stage, stages)?.["--stage-color"],
    );
    expect(new Set(colors).size).toBe(3);
    expect(
      renamed.map(
        (stage) => customStageStyle(stage, renamed)?.["--stage-color"],
      ),
    ).toEqual(colors.reverse());
  });
});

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

it("filters by chosen album versions and copies, with all, any, archive and clear", async () => {
  const user = userEvent.setup();
  const adapter = createFakeBoardAdapter({
    projects: ["a", "a", "b", "c", "other"].map((id, i) =>
      makeBoardProject({
        projectFileId: id,
        locationId: "location-" + i,
        fileName: "Take " + i + ".flp",
        stageId: "ws_idea",
      }),
    ),
  });
  const album: Album = {
    id: "one",
    title: "First",
    kind: "album",
    archived: false,
    notes: "",
    cover: null,
    tracks: ["a", "b", "b"],
  };
  render(
    <MemoryRouter>
      <InitialCatalog.Provider
        value={{
          albums: [
            album,
            {
              ...album,
              id: "two",
              title: "Second",
              kind: "ep",
              tracks: ["a", "c"],
            },
            { ...album, id: "empty", title: "Empty", tracks: [] },
            { ...album, id: "past", title: "Retired", archived: true },
          ],
          songs: [
            {
              title: "Song",
              versions: [
                { id: "a", name: "Album take" },
                { id: "other", name: "Alternate" },
              ],
            },
          ],
        }}
      >
        <AlbumProvider>
          <BoardPage adapter={adapter} />
        </AlbumProvider>
      </InitialCatalog.Provider>
    </MemoryRouter>,
  );
  const picker = await screen.findByLabelText("Release / album");
  const expectFiles = async (...ids: number[]) => {
    await waitFor(() =>
      expect(
        Array.from(document.querySelectorAll("[data-board-location]"), (el) =>
          el.getAttribute("data-board-location"),
        ).sort(),
      ).toEqual(ids.map((i) => "location-" + i)),
    );
  };
  await chooseOption(user, picker, "one");
  await expectFiles(0, 1, 2);
  expect(screen.queryByRole("option", { name: /Retired/ })).toBeNull();
  expect(screen.getByRole("listbox").getAttribute("aria-multiselectable")).toBe(
    "true",
  );
  await chooseOption(user, picker, "two");
  await user.keyboard("{Escape}");
  await expectFiles(0, 1);
  expect(screen.getByLabelText("2 matches in Idea")).toBeTruthy();
  await user.click(screen.getByRole("button", { name: "Match any" }));
  await expectFiles(0, 1, 2, 3);
  await user.click(screen.getByRole("button", { name: /Remove First/ }));
  await expectFiles(0, 1, 3);
  await chooseOption(user, picker, "");
  await expectFiles(0, 1, 2, 3, 4);
  await chooseOption(user, picker, "empty");
  await user.keyboard("{Escape}");
  expect(await screen.findByText("no matching projects")).toBeTruthy();
  await user.click(screen.getByRole("button", { name: "clear filters" }));
  await expectFiles(0, 1, 2, 3, 4);
});

it("debounces note search, preserves its terms across scopes, and refreshes after note edits", async () => {
  const archive = createFakeBoardAdapter({
    projects: [
      makeBoardProject({ projectFileId: "active", fileName: "Active.flp" }),
      makeBoardProject({
        projectFileId: "archived",
        fileName: "Archived.flp",
        locationId: "archived-1",
      }),
    ],
    notes: {
      active: { title: "Báss", body: "- **verse**" },
      archived: { title: "Báss", body: "verse" },
    },
  });
  await archive.setProjectArchived("archived", true);
  const getBoard = vi.fn((filters: Parameters<BoardAdapter["getBoard"]>[0]) =>
    archive.getBoard(filters),
  );
  renderBoard({ ...archive, getBoard });
  await screen.findByRole("heading", { name: "Active.flp" });
  const noteInput = screen.getByRole("searchbox", { name: "Search notes" });
  await userEvent.click(
    screen.getByRole("searchbox", { name: "find a project" }),
  );
  await userEvent.tab();
  expect(document.activeElement).toBe(noteInput);
  fireEvent.change(noteInput, { target: { value: "unknown" } });
  fireEvent.change(noteInput, { target: { value: 'verse "bass"' } });
  expect(getBoard).not.toHaveBeenCalledWith(
    expect.objectContaining({ noteSearch: "unknown" }),
  );
  await waitFor(() =>
    expect(getBoard).toHaveBeenCalledWith(
      expect.objectContaining({ noteSearch: 'verse "bass"' }),
    ),
  );
  await screen.findByText("1 match.");
  expect(screen.queryByRole("heading", { name: "Archived.flp" })).toBeNull();
  await userEvent.click(screen.getByRole("button", { name: "Archive" }));
  await screen.findByRole("heading", { name: "Archived.flp" });
  expect(screen.queryByRole("heading", { name: "Active.flp" })).toBeNull();
  expect(
    screen.getByRole<HTMLInputElement>("searchbox", { name: "Search notes" })
      .value,
  ).toBe('verse "bass"');
  await act(async () => {
    await archive.setProjectNote("archived", "", "", 1);
  });
  await waitFor(() => {
    expect(screen.queryByRole("heading", { name: "Archived.flp" })).toBeNull();
  });
});

it("keeps the matching note editor and its focus through a delayed refresh after saving", async () => {
  const board = createFakeBoardAdapter({
    projects: [
      makeBoardProject({ projectFileId: "demo", fileName: "Demo.flp" }),
    ],
    notes: { demo: { title: "Arrangement", body: "First draft" } },
  });
  const getBoard = vi.fn((filters: Parameters<BoardAdapter["getBoard"]>[0]) =>
    board.getBoard(filters),
  );
  const user = userEvent.setup();
  renderBoard({ ...board, getBoard });
  await screen.findByRole("heading", { name: "Demo.flp" });
  fireEvent.change(screen.getByRole("searchbox", { name: "Search notes" }), {
    target: { value: "Arrangement" },
  });
  await screen.findByText("1 match.");
  await user.click(screen.getByRole("button", { name: "project note" }));
  const body = await screen.findByLabelText<HTMLTextAreaElement>("note body");
  fireEvent.change(body, { target: { value: "Revised body" } });
  const save = screen.getByRole("button", { name: "save note" });

  let finishRefresh!: () => void;
  const refreshGate = new Promise<void>((resolve) => {
    finishRefresh = resolve;
  });
  const refresh = vi.fn(
    async (...args: Parameters<BoardAdapter["getBoard"]>) => {
      await refreshGate;
      return board.getBoard(...args);
    },
  );
  getBoard.mockImplementationOnce(refresh);
  await user.click(save);
  await waitFor(() => expect(refresh).toHaveBeenCalledOnce());
  const announcement = await screen.findByText("note saved.");
  expect(screen.getByLabelText("note body")).toBe(body);
  expect(document.activeElement).toBe(save);

  await act(async () => {
    finishRefresh();
    await refresh.mock.results[0]!.value;
  });
  expect(screen.getByLabelText("note body")).toBe(body);
  expect(body.value).toBe("Revised body");
  expect(document.activeElement).toBe(save);
  expect(screen.getByText("note saved.")).toBe(announcement);
});

it("archives and restores a Board project across separate views", async () => {
  const adapter = createFakeBoardAdapter({
    projects: [
      makeBoardProject({ projectFileId: "demo", fileName: "Archive demo.flp" }),
    ],
  });
  const user = userEvent.setup();
  renderBoard(adapter);
  const scope = screen.getByRole("button", { name: "Archive" });
  await user.click(
    await screen.findByRole("button", {
      name: "Archive project Archive demo.flp",
    }),
  );
  await screen.findByRole("heading", { name: "No active projects" });
  expect(screen.getByText(/restore them from the Archive view/i)).toBeTruthy();
  expect(screen.queryByText(/add and scan a folder/i)).toBeNull();
  expect(document.activeElement).toBe(scope);

  await user.click(scope);
  expect(scope.getAttribute("aria-pressed")).toBe("true");
  expect(await screen.findByText("showing 1 archived project.")).toBeTruthy();
  await user.click(
    await screen.findByRole("button", {
      name: "Restore project Archive demo.flp",
    }),
  );
  await screen.findByRole("heading", { name: "No archived projects" });
  await user.click(scope);
  await screen.findByRole("heading", { name: "Archive demo.flp" });
  expect(await screen.findByText("showing 1 project.")).toBeTruthy();
});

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

  it("formats the mono meta line", () => {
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

  it("combines tag modes, quick fields, and query clauses", () => {
    const projects = [
      makeBoardProject({
        projectFileId: "a",
        fileName: "Alpha.flp",
        relativePath: "mix/Alpha.flp",
        tags: ["demo"],
        rating: 4,
        priority: "high",
        disposition: "normal",
        isFavorite: true,
      }),
      makeBoardProject({
        projectFileId: "b",
        fileName: "Beta.flp",
        relativePath: "mix/Beta.flp",
        tags: ["live"],
        rating: 2,
        priority: "low",
      }),
    ];
    const filters = {
      search: "",
      presence: null,
      stageId: null,
      favoritesOnly: false,
      tags: ["demo", "live"],
    } as const;
    expect(applyBoardFilters(projects, filters)).toHaveLength(0);
    expect(
      applyBoardFilters(projects, { ...filters, tagMode: "or" }),
    ).toHaveLength(2);
    expect(
      applyBoardFilters(projects, {
        ...filters,
        tagMode: "or",
        rating: 4,
        priority: "high",
        disposition: "normal",
        query: 'path:mix name:"Alpha" favorite:true',
      }).map((p) => p.projectFileId),
    ).toEqual(["a"]);
    expect(() =>
      applyBoardFilters(projects, { ...filters, query: "rating:9" }),
    ).toThrow();
    expect(() =>
      applyBoardFilters(projects, { ...filters, query: 'name:"unfinished' }),
    ).toThrow();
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
      await screen.findByRole("heading", { name: "production board" }),
    ).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Idea" })).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Finalized" })).toBeTruthy();
    expect(screen.getByTitle("128 BPM · FL 3h12")).toBeTruthy();
    expect(screen.getByTitle("— BPM · FL —")).toBeTruthy();
    expect(screen.getAllByText(/time spent in FL Studio/).length).toBe(2);
    expect(screen.getByText("missing")).toBeTruthy();
    const sketchSection = screen
      .getByRole("heading", { name: "Sketch" })
      .closest("section");
    expect(sketchSection?.textContent).toContain("no projects here");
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
    await screen.findByRole("heading", { name: "production board" });
    expect(await screen.findByText(/newer scan/)).toBeTruthy();
    expect(await screen.findByText("2026-01-02 00:00:00 UTC")).toBeTruthy();
    expect(await screen.findByText("2026-01-02 00:05:00 UTC")).toBeTruthy();
    const line = view.container.querySelector('[data-board-freshness="stale"]');
    expect(line).not.toBeNull();
    expect(screen.getByRole("button", { name: "refresh board" })).toBeTruthy();
  });

  it("refreshes the bounded snapshot after a completed scan event", async () => {
    const adapter = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "song-a" })],
    });
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "production board" });
    expect(adapter.calls.getBoard).toBe(1);
    act(() => adapter.triggerScanCompleted());
    await waitFor(() => expect(adapter.calls.getBoard).toBe(2));
    expect(await screen.findByText(/no completed scan yet/)).toBeTruthy();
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
    const move = await screen.findByLabelText("move Song A.flp to stage");
    await chooseOption(user, move, "ws_mix");
    expect(await screen.findByText("Song A.flp moved to Mix.")).toBeTruthy();
    expect(adapter.calls.setStage).toBe(1);
    // The manual progress must not change on a stage move.
    const { projects } = await adapter.getBoard();
    expect(projects[0]?.progressPercent).toBe(40);
    expect(projects[0]?.stageId).toBe("ws_mix");

    const movedBack = await screen.findByLabelText("move Song A.flp to stage");
    await chooseOption(user, movedBack, "ws_idea");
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
    await screen.findByLabelText("move Song A.flp to stage");
    expect(screen.getByLabelText("2 projects in Idea")).toBeTruthy();
    expect(screen.getByLabelText("0 projects in Mix")).toBeTruthy();

    await chooseOption(
      user,
      screen.getByLabelText("move Song A.flp to stage"),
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

    await chooseOption(
      user,
      screen.getByLabelText("move Alpha.flp to stage"),
      "ws_mix",
    );
    await screen.findByText("Alpha.flp moved to Mix.");
    expect(screen.getByLabelText("1 projects in Idea")).toBeTruthy();
    expect(screen.getByLabelText("1 projects in Mix")).toBeTruthy();

    await user.type(screen.getByLabelText("find a project"), "alpha");
    expect(screen.getByRole("heading", { name: "Alpha.flp" })).toBeTruthy();
    expect(screen.queryByRole("heading", { name: "Beta.flp" })).toBeNull();

    await user.clear(screen.getByLabelText("find a project"));
    await chooseOption(user, screen.getByLabelText("file status"), "missing");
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
      "progress for Song A.flp, 0 to 100",
    );
    await user.clear(input);
    await user.type(input, "75");
    await user.click(screen.getByRole("button", { name: "save" }));
    expect(
      await screen.findByText("Song A.flp progress set to 75 percent."),
    ).toBeTruthy();
    expect(adapter.calls.setProgress).toBe(1);
    await waitFor(() =>
      expect(document.activeElement).toBe(
        screen.getByRole("button", { name: "save" }),
      ),
    );
    const { projects } = await adapter.getBoard();
    expect(projects[0]?.progressPercent).toBe(75);
    expect(projects[0]?.stageId).toBe("ws_idea");

    const reopened = await screen.findByLabelText(
      "progress for Song A.flp, 0 to 100",
    );
    await user.clear(reopened);
    await user.type(reopened, "0");
    await user.click(screen.getByRole("button", { name: "save" }));
    expect(
      await screen.findByText("Song A.flp progress set to 0 percent."),
    ).toBeTruthy();

    const capped = await screen.findByLabelText(
      "progress for Song A.flp, 0 to 100",
    );
    await user.clear(capped);
    await user.type(capped, "100");
    await user.click(screen.getByRole("button", { name: "save" }));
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
      "progress for Song A.flp, 0 to 100",
    );
    await user.clear(input);
    await user.type(input, "101");
    await user.click(screen.getByRole("button", { name: "save" }));
    expect(
      await screen.findByText("enter a whole number from 0 to 100."),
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
    const move = await screen.findByLabelText("move Song A.flp to stage");
    await chooseOption(user, move, "ws_mix");
    expect(
      await screen.findByText(
        "that stage or project was not found. no changes were made.",
      ),
    ).toBeTruthy();
    expect(screen.getByLabelText("move Song A.flp to stage")).toHaveProperty(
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
      setProjectNote: (projectFileId, title, body, baseRevision) =>
        base.setProjectNote(projectFileId, title, body, baseRevision),
      getProjectNoteHistory: (projectFileId, beforeRevision) =>
        base.getProjectNoteHistory(projectFileId, beforeRevision),
      restoreProjectNoteRevision: (
        projectFileId,
        revisionNumber,
        baseRevision,
      ) =>
        base.restoreProjectNoteRevision(
          projectFileId,
          revisionNumber,
          baseRevision,
        ),
      setFields: (projectFileId, patch) => base.setFields(projectFileId, patch),
      setTags: (projectFileId, tags) => base.setTags(projectFileId, tags),
    };
    renderBoard(failingProgress);
    const input = await screen.findByLabelText(
      "progress for Song A.flp, 0 to 100",
    );
    await user.clear(input);
    await user.type(input, "80");
    await user.click(screen.getByRole("button", { name: "save" }));
    expect(
      await screen.findByText(
        "the board service is unavailable. progress was reverted. try again.",
      ),
    ).toBeTruthy();
    expect(
      screen.getByLabelText("progress for Song A.flp, 0 to 100"),
    ).toHaveProperty("value", "40");
    await waitFor(() =>
      expect(document.activeElement).toBe(
        screen.getByRole("button", { name: "save" }),
      ),
    );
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
    await screen.findByRole("heading", { name: "production board" });
    expect(adapter.calls.getBoard).toBe(1);
    await user.click(
      await screen.findByRole("button", { name: "advance to Sketch" }),
    );
    // The bounded page cannot reconcile the move locally (a full source lane
    // would leave a gap, a full destination lane would render over the
    // bound), so the move must re-read the committed snapshot.
    await waitFor(() => expect(adapter.calls.getBoard).toBe(2));
    expect(
      await screen.findByRole("button", { name: "advance to Arrangement" }),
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
      matchedProjects: 3,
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
      matchedProjects: 3,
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
      getProjectNoteHistory() {
        return Promise.reject(new Error("not used"));
      },
      restoreProjectNoteRevision() {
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
      deleteJournalEntry() {
        return Promise.reject(new Error("not used"));
      },
      restoreJournalEntry() {
        return Promise.reject(new Error("not used"));
      },
      purgeJournalEntry() {
        return Promise.reject(new Error("not used"));
      },
      removeJournalRevision() {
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
      setProjectArchived() {
        return Promise.reject(new Error("not used"));
      },
    };
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "Gamma.flp" });
    await user.click(
      await screen.findByRole("button", { name: "advance to Sketch" }),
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

  it("shows the full-store no-match state after filtering a truncated lane", async () => {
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
    await screen.findByRole("heading", { name: "production board" });
    await user.type(screen.getByLabelText("find a project"), "zzz-no-match");
    expect(await screen.findByText("no matching projects")).toBeTruthy();
    expect(screen.queryByText(/filters search listed cards only/)).toBeNull();
  });

  it("keeps clear filters available after an invalid query follows zero matches", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "song",
          fileName: "Song.flp",
          relativePath: "Song.flp",
        }),
      ],
    });
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "Song.flp" });
    await user.type(screen.getByLabelText("find a project"), "no-match");
    await screen.findByText("no matching projects");
    await user.type(screen.getByRole("textbox", { name: /^query/ }), 'name:"');
    await screen.findByText(/filters could not be applied/);
    await user.click(screen.getByRole("button", { name: "clear filters" }));
    await screen.findByRole("heading", { name: "Song.flp" });
    expect(screen.getByRole("textbox", { name: /^query/ })).toHaveProperty(
      "value",
      "",
    );
    expect(screen.getByLabelText("find a project")).toHaveProperty("value", "");
  });

  it("moves a touch drag over an empty stage and ignores taps, controls and cancellations", async () => {
    const project = makeBoardProject({
      projectFileId: "song-a",
      fileName: "Song A.flp",
      stageId: "ws_idea",
    });
    const adapter = createFakeBoardAdapter({ projects: [project] });
    renderBoard(adapter);
    const title = await screen.findByRole("heading", {
      name: project.fileName,
    });
    const board = title.closest(".board-columns")!;
    const sketch = screen
      .getByRole("heading", { name: "Sketch" })
      .closest("section")!;
    const capture = vi.fn();
    Object.defineProperties(board, {
      setPointerCapture: { value: capture },
      hasPointerCapture: { value: () => true },
      releasePointerCapture: { value: vi.fn() },
    });
    const pointer = {
      pointerType: "touch",
      pointerId: 7,
      button: 0,
      isPrimary: true,
      clientX: 30,
      clientY: 50,
    };
    fireEvent.pointerDown(
      screen.getByRole("button", { name: "mark Song A.flp as favorite" }),
      pointer,
    );
    expect(capture).not.toHaveBeenCalled();
    fireEvent.pointerDown(title, pointer);
    fireEvent.pointerMove(board, { ...pointer, clientX: 32 });
    fireEvent.pointerUp(board, pointer);
    expect(board.hasAttribute("data-moving")).toBe(false);

    // jsdom has no layout or hit testing. Captured events always target the board.
    const previous = Object.getOwnPropertyDescriptor(
      document,
      "elementFromPoint",
    );
    Object.defineProperty(document, "elementFromPoint", {
      configurable: true,
      value: (x: number) =>
        x === 250 ? sketch.querySelector(".board-column__empty") : null,
    });
    const end = { ...pointer, clientX: 250 };
    try {
      fireEvent.pointerDown(title, pointer);
      fireEvent.pointerMove(board, end);
      await waitFor(() =>
        expect(sketch.getAttribute("data-drop-target")).toBe("true"),
      );
      fireEvent.pointerCancel(board, end);
      fireEvent.pointerUp(board, end);
      expect(board.hasAttribute("data-moving")).toBe(false);
      expect(sketch.hasAttribute("data-drop-target")).toBe(false);

      fireEvent.pointerDown(title, pointer);
      fireEvent.pointerMove(board, end);
      fireEvent.pointerUp(board, { ...end, clientX: 500 });
      expect(adapter.calls.setStage).toBe(0);

      fireEvent.pointerDown(title, pointer);
      fireEvent.pointerMove(board, end);
      fireEvent.pointerUp(board, end);
      fireEvent.lostPointerCapture(board, end);
      await within(sketch).findByRole("heading", { name: project.fileName });
      expect(adapter.calls.setStage).toBe(1);
    } finally {
      if (previous)
        Object.defineProperty(document, "elementFromPoint", previous);
      else Reflect.deleteProperty(document, "elementFromPoint");
    }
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
    expect(sourceCard?.getAttribute("draggable")).toBe("true");
    expect(screen.getByLabelText("move Song A.flp to stage")).toBeTruthy();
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
    // A quick drag can cross multiple descendants before the first dragover.
    fireEvent.dragEnter(
      within(sketchSection).getByRole("heading", { name: "Sketch" }),
      {
        dataTransfer: { dropEffect: "none" },
      },
    );
    expect(sketchSection.getAttribute("data-drop-target")).toBe("true");
    fireEvent.dragOver(sketchSection, {
      dataTransfer: { dropEffect: "none" },
    });
    expect(sketchSection.className).toContain("board-column--drop-target");
    expect(within(sketchSection).getByRole("status").textContent).toContain(
      "Drop to move to Sketch",
    );
    expect(document.querySelectorAll(".board-column__drop-slot")).toHaveLength(
      1,
    );

    fireEvent.drop(sketchSection, {
      dataTransfer: { getData },
    });
    fireEvent.dragEnd(sourceCard as HTMLElement);

    expect(
      await screen.findByRole("button", {
        name: "advance to Arrangement",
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
        name: "advance to Sketch",
      }),
    ).toBeTruthy();
  });

  it("shows one open-project action on the terminal column", async () => {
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
    const link = await screen.findByRole("link", { name: "open project" });
    expect(link.getAttribute("href")).toBe(
      "/project/done?location=location-done",
    );
    // The single destination carries the board-action focus hook so focus
    // restored after advancing into the terminal stage still resolves.
    expect(link.getAttribute("data-board-action")).toBe("location-done");
    expect(link.getAttribute("data-board-open-location")).toBe("location-done");
    expect(screen.queryByRole("link", { name: "open library" })).toBeNull();
    expect(await screen.findByLabelText("move Done.flp to stage")).toBeTruthy();
    expect(
      await screen.findByLabelText("progress for Done.flp, 0 to 100"),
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

    await user.click(screen.getByRole("button", { name: "rate 4 of 5" }));
    expect(
      await screen.findByText("rated 4 of 5 · none · normal"),
    ).toBeTruthy();
    expect(adapter.calls.setFields).toBe(1);

    await chooseOption(
      user,
      screen.getByLabelText("priority for Song A.flp"),
      "high",
    );
    expect(
      await screen.findByText("rated 4 of 5 · high · normal"),
    ).toBeTruthy();

    await chooseOption(
      user,
      screen.getByLabelText("disposition for Song A.flp"),
      "abandoned",
    );
    expect(
      await screen.findByText("rated 4 of 5 · high · abandoned"),
    ).toBeTruthy();

    await user.click(
      screen.getByRole("button", { name: "mark Song A.flp as favorite" }),
    );
    expect(
      await screen.findByRole("button", {
        name: "remove Song A.flp from favorites",
      }),
    ).toBeTruthy();

    const progress = await screen.findByLabelText(
      "progress for Song A.flp, 0 to 100",
    );
    await user.clear(progress);
    await user.type(progress, "55");
    await user.click(screen.getByRole("button", { name: "save" }));
    expect(
      await screen.findByText("Song A.flp progress set to 55 percent."),
    ).toBeTruthy();
    const { projects } = await adapter.getBoard();
    expect(projects[0]?.progressPercent).toBe(55);
    expect(adapter.calls.setProgress).toBe(1);

    await user.click(
      screen.getByRole("button", { name: "edit tags for Song A.flp" }),
    );
    const tags = screen.getByLabelText("tags (comma-separated)");
    expect(document.activeElement).toBe(tags);
    await user.type(tags, "Demo, live");
    await user.click(screen.getByRole("button", { name: "save tags" }));
    expect(
      await screen.findByText(/rated 4 of 5 · high · abandoned/),
    ).toBeTruthy();
    expect(adapter.calls.setTags).toBe(1);
  });

  it("previews tag removals, cancels with Escape and saves a batch with Enter", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "song",
          fileName: "Song.flp",
          tags: ["Demo", "Vocal"],
          rating: 3,
        }),
      ],
    });
    renderBoard(adapter);
    const toggle = await screen.findByRole("button", {
      name: "edit tags for Song.flp",
    });
    await user.click(toggle);
    await user.click(screen.getByRole("button", { name: "remove tag Demo" }));
    await user.keyboard("{Escape}");
    expect(document.activeElement).toBe(toggle);
    expect(adapter.calls.setTags).toBe(0);
    await user.click(toggle);
    await user.click(screen.getByRole("button", { name: "remove tag Demo" }));
    await user.keyboard("vocal{Enter}");
    expect(screen.getByText("Each tag must be unique.")).toBeTruthy();
    expect(adapter.calls.setTags).toBe(0);
    await user.clear(screen.getByLabelText("tags (comma-separated)"));
    await user.keyboard("Loop, Mix{Enter}");
    await screen.findByRole("button", { name: "remove tag Loop" });
    expect((await adapter.getBoard()).projects[0]?.tags).toEqual([
      "Vocal",
      "Loop",
      "Mix",
    ]);
    await user.click(
      screen.getByRole("button", { name: "clear rating for Song.flp" }),
    );
    await waitFor(() =>
      expect(document.activeElement).toBe(
        screen.getByRole("button", { name: "rate 1 of 5" }),
      ),
    );
    expect((await adapter.getBoard()).projects[0]?.rating).toBeNull();
    await user.keyboard("{ArrowRight}{End}{ArrowLeft}");
    expect(document.activeElement).toBe(
      screen.getByRole("button", { name: "rate 4 of 5" }),
    );
    expect((await adapter.getBoard()).projects[0]?.rating).toBeNull();
    await user.keyboard("{Enter}");
    expect((await adapter.getBoard()).projects[0]?.rating).toBe(4);
  });

  it("preserves tags added from a second location while the editor is open", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: ["a", "b"].map((locationId) =>
        makeBoardProject({
          projectFileId: "shared",
          locationId,
          fileName: "Song.flp",
          relativePath: locationId + "/Song.flp",
          tags: ["Draft"],
        }),
      ),
    });
    renderBoard(adapter);
    const toggles = await screen.findAllByRole("button", {
      name: "edit tags for Song.flp",
    });
    expect(toggles).toHaveLength(2);
    for (const toggle of toggles) await user.click(toggle);
    await user.keyboard("Vocal{Enter}");
    await waitFor(() =>
      expect(
        screen.getAllByRole("button", { name: "remove tag Vocal" }),
      ).toHaveLength(2),
    );
    const [first] = screen.getAllByLabelText("tags (comma-separated)");
    if (!first) throw new Error("Missing tag editor at first location");
    await user.type(first, "Mix{Enter}");
    expect((await adapter.getBoard()).projects.map((p) => p.tags)).toEqual([
      ["Draft", "Vocal", "Mix"],
      ["Draft", "Vocal", "Mix"],
    ]);
  });

  it("plots only set progress and links each terrain to the corresponding lane", async () => {
    const adapter = createFakeBoardAdapter({
      projects: [0, null, 80].map((progressPercent, i) =>
        makeBoardProject({
          projectFileId: "song" + i,
          stageId: "ws_idea",
          progressPercent,
        }),
      ),
    });
    renderBoard(adapter);
    const terrain = await screen.findByRole("navigation", {
      name: "Average progress of listed projects by stage",
    });
    expect(
      within(terrain).getByRole("button", {
        name: "Jump to Mix — No progress set",
      }),
    ).toBeTruthy();
    await userEvent.click(
      within(terrain).getByRole("button", {
        name: "Jump to Idea 40% average progress · 2 of 3 listed",
      }),
    );
    expect(document.activeElement?.id).toBe("board-column-ws_idea");
  });

  it("restores focus to board field and tag editors after saves", async () => {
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
    let releaseFields = () => {};
    const fieldsGate = new Promise<void>((resolve) => {
      releaseFields = resolve;
    });
    const adapter: BoardAdapter = {
      ...base,
      setFields: async (projectFileId, patch) => {
        await fieldsGate;
        return base.setFields(projectFileId, patch);
      },
    };
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "Song A.flp" });

    const star = screen.getByRole("button", { name: "rate 4 of 5" });
    star.focus();
    await user.click(star);
    await waitFor(() =>
      expect(
        screen.getByRole("button", { name: "rate 4 of 5" }),
      ).toHaveProperty("disabled", true),
    );
    releaseFields();
    expect(
      await screen.findByText("rated 4 of 5 · none · normal"),
    ).toBeTruthy();
    await waitFor(() =>
      expect(document.activeElement).toBe(
        screen.getByRole("button", { name: "rate 4 of 5" }),
      ),
    );

    const priority = screen.getByLabelText("priority for Song A.flp");
    await chooseOption(user, priority, "high");
    expect(
      await screen.findByText("rated 4 of 5 · high · normal"),
    ).toBeTruthy();
    await waitFor(() =>
      expect(document.activeElement).toBe(
        screen.getByLabelText("priority for Song A.flp"),
      ),
    );

    await user.click(
      screen.getByRole("button", { name: "edit tags for Song A.flp" }),
    );
    const tags = screen.getByLabelText("tags (comma-separated)");
    expect(document.activeElement).toBe(tags);
    await user.type(tags, "Demo, live");
    await user.click(screen.getByRole("button", { name: "save tags" }));
    await waitFor(() =>
      expect(document.activeElement).toBe(
        screen.getByRole("button", { name: "save tags" }),
      ),
    );
    expect(base.calls.setTags).toBe(1);
  });

  it("restores focus to a board field editor after a failed save", async () => {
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
    const adapter: BoardAdapter = {
      ...base,
      setFields: () => Promise.reject(new LibraryAdapterError("unavailable")),
    };
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "Song A.flp" });

    await user.click(screen.getByRole("button", { name: "rate 3 of 5" }));
    expect(
      await screen.findByText(
        "the board service is unavailable. the quick field was reverted. try again.",
      ),
    ).toBeTruthy();
    await waitFor(() =>
      expect(document.activeElement).toBe(
        screen.getByRole("button", { name: "rate 3 of 5" }),
      ),
    );
  });

  it("keeps the count visible when filters collapse and resets the whole tray", async () => {
    const user = userEvent.setup();
    renderBoard(
      createFakeBoardAdapter({
        projects: [
          makeBoardProject({ projectFileId: "song-a", isFavorite: true }),
        ],
      }),
    );
    const summary = await screen.findByText("Filters");
    expect(summary.closest("details")?.open).toBe(false);
    await user.click(summary);
    const favorites = screen.getByLabelText("favorites only");
    const direction = screen.getByLabelText("direction");
    await user.click(favorites);
    await chooseOption(user, direction, "desc");
    await user.click(summary);
    expect(summary.closest("details")?.open).toBe(false);
    expect(summary.textContent).toContain("2 active");
    await user.click(summary);
    await user.click(screen.getByRole("button", { name: "Reset filters" }));
    expect(favorites).toHaveProperty("checked", false);
    expect(direction).toHaveProperty("value", "asc");
    expect(summary.textContent).toBe("Filters");
    expect(document.activeElement?.id).toBe("board-search");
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

    await chooseOption(user, screen.getByLabelText("stage"), "ws_mix");
    expect(screen.queryByRole("heading", { name: "Alpha.flp" })).toBeNull();
    expect(screen.getByRole("heading", { name: "Beta.flp" })).toBeTruthy();
    await chooseOption(user, screen.getByLabelText("stage"), "");

    await user.click(screen.getByLabelText("favorites only"));
    expect(screen.queryByRole("heading", { name: "Beta.flp" })).toBeNull();
    expect(screen.getByRole("heading", { name: "Alpha.flp" })).toBeTruthy();
    await user.click(screen.getByLabelText("favorites only"));

    await user.type(screen.getByLabelText("filter tags"), "live");
    expect(screen.queryByRole("heading", { name: "Alpha.flp" })).toBeNull();
    expect(screen.getByRole("heading", { name: "Beta.flp" })).toBeTruthy();
    await user.clear(screen.getByLabelText("filter tags"));

    await chooseOption(user, screen.getByLabelText("sort by"), "bpm");
    await chooseOption(user, screen.getByLabelText("direction"), "desc");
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

    await user.type(screen.getByLabelText("find a project"), "alpha");
    expect(screen.queryByRole("heading", { name: "Beta.flp" })).toBeNull();
    expect(screen.getByRole("heading", { name: "Alpha.flp" })).toBeTruthy();

    await user.clear(screen.getByLabelText("find a project"));
    await chooseOption(user, screen.getByLabelText("file status"), "missing");
    expect(screen.queryByRole("heading", { name: "Alpha.flp" })).toBeNull();
    expect(screen.getByRole("heading", { name: "Beta.flp" })).toBeTruthy();

    await chooseOption(user, screen.getByLabelText("file status"), "");
    await user.type(screen.getByLabelText("find a project"), "zzz-no-match");
    expect(await screen.findByText("no matching projects")).toBeTruthy();
    const filterStatus = screen.getByRole("status", {
      name: "board filter results",
    });
    await waitFor(() =>
      expect(filterStatus.textContent).toContain("0 matches"),
    );
    expect(document.activeElement).toBe(
      screen.getByLabelText("find a project"),
    );
    await user.click(screen.getByRole("button", { name: "clear filters" }));
    await waitFor(() =>
      expect(filterStatus.textContent).toContain("filters cleared"),
    );
    expect(document.activeElement).toBe(
      screen.getByLabelText("find a project"),
    );
    expect(
      await screen.findByRole("heading", { name: "Alpha.flp" }),
    ).toBeTruthy();
  });

  it("announces consecutive settled filters with the same match count", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "song-a" })],
    });
    renderBoard(adapter);
    const search = await screen.findByLabelText("find a project");
    const status = screen.getByRole("status", { name: "board filter results" });

    await user.type(search, "no-such-project");
    await waitFor(() => expect(status.textContent).toContain("0 matches"));
    fireEvent.change(search, { target: { value: "another-missing-project" } });
    await waitFor(() => expect(status.textContent).toBe(""));
    await waitFor(() => expect(status.textContent).toContain("0 matches"));
    expect(document.activeElement).toBe(search);
  });

  it("uses a visually hidden production board heading in state panels", async () => {
    const loading = renderBoard({
      ...createFakeBoardAdapter(),
      getBoard: () => new Promise(() => {}),
    });
    expect(
      loading.getByRole("heading", { name: "production board" }),
    ).toBeTruthy();
    expect(loading.container.querySelector(".eyebrow")).toBeNull();
    loading.unmount();

    const error = renderBoard({
      ...createFakeBoardAdapter(),
      getBoard: () => Promise.reject(new Error("unavailable")),
    });
    expect(
      await error.findByRole("heading", { name: "board unavailable" }),
    ).toBeTruthy();
    expect(
      error.getByRole("heading", { name: "production board" }),
    ).toBeTruthy();
    expect(error.container.querySelector(".eyebrow")).toBeNull();
    error.unmount();
  });

  it("shows per-column and whole-board empty states", async () => {
    const adapter = createFakeBoardAdapter({ projects: [] });
    const view = renderBoard(adapter);
    expect(
      await screen.findByRole("heading", {
        name: "no projects on the board yet",
      }),
    ).toBeTruthy();
    expect(
      screen.getByRole("heading", { name: "production board" }),
    ).toBeTruthy();
    expect(view.container.querySelector(".eyebrow")).toBeNull();
    expect(screen.getByRole("link", { name: "open library" })).toBeTruthy();
    view.unmount();

    const single = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "only" })],
    });
    renderBoard(single);
    await screen.findByRole("heading", { name: "production board" });
    expect(screen.getAllByText(/no projects here/).length).toBeGreaterThan(0);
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
    await screen.findByRole("heading", { name: "production board" });
    const results = await axe.run(view.container, {
      rules: { "color-contrast": { enabled: false } },
    });
    expect(results.violations).toEqual([]);
    view.unmount();

    const empty = renderBoard(createFakeBoardAdapter({ projects: [] }));
    await screen.findByRole("heading", {
      name: "no projects on the board yet",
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
        name: "project note",
        expanded: false,
      }),
    );
    const heading = await screen.findByLabelText("note heading");
    expect((heading as HTMLInputElement).value).toBe("Bassline ideas");
    expect(screen.getByLabelText<HTMLTextAreaElement>("note body").value).toBe(
      "Second bar needs a shorter tail.",
    );
    expect(screen.getByText("last saved 2023-11-14")).toBeTruthy();

    await user.clear(screen.getByLabelText("note body"));
    await user.type(screen.getByLabelText("note body"), "Second bar fixed.");
    await user.click(screen.getByRole("button", { name: "save note" }));
    expect(await screen.findByText("note saved.")).toBeTruthy();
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

    await user.click(screen.getByRole("button", { name: "project note" }));
    await screen.findByLabelText("note heading");
    expect(screen.queryByText(/Last saved/)).toBeNull();

    await user.type(screen.getByLabelText("note heading"), "New idea");
    await user.type(screen.getByLabelText("note body"), "First sketch.");
    await user.click(screen.getByRole("button", { name: "save note" }));
    expect(await screen.findByText("note saved.")).toBeTruthy();

    await user.clear(screen.getByLabelText("note heading"));
    await user.clear(screen.getByLabelText("note body"));
    await user.click(screen.getByRole("button", { name: "save note" }));
    expect(await screen.findByText("note cleared.")).toBeTruthy();
    const clearedNote = await adapter.getProjectNote("song-b");
    expect(clearedNote).toMatchObject({
      projectFileId: "song-b",
      title: "",
      body: "",
      revisionNumber: 2,
      documentVersion: 2,
    });
    expect(clearedNote.updatedAtMs).not.toBeNull();
    expect(screen.getByText(/this note is cleared/)).toBeTruthy();
  });

  it("applies note formatting from the toolbar and keyboard shortcuts with persistent status and focus", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "song-format",
          fileName: "Format.flp",
          relativePath: "Format.flp",
        }),
      ],
    });
    const view = renderBoard(adapter);
    await screen.findByRole("heading", { name: "Format.flp" });
    await user.click(screen.getByRole("button", { name: "project note" }));
    const body = await screen.findByLabelText<HTMLTextAreaElement>("note body");
    const noteSection = screen.getByRole("region", {
      name: "project note for Format.flp",
    });
    const toolbar = within(noteSection).getByRole("toolbar", {
      name: "note formatting",
    });
    for (const name of [
      "heading",
      "bold",
      "italic",
      "bullet list",
      "numbered list",
    ]) {
      expect(within(toolbar).getByRole("button", { name })).toBeTruthy();
    }
    expect(
      within(toolbar)
        .getByRole("button", { name: "bold" })
        .getAttribute("aria-keyshortcuts"),
    ).toBe("Control+B Meta+B");
    // The polite status region is mounted before any action changes it.
    const status = noteSection.querySelector<HTMLParagraphElement>(
      'p.board-hint[role="status"]',
    );
    expect(status).not.toBeNull();
    expect(status?.textContent).toBe("");
    expect(status?.getAttribute("aria-atomic")).toBe("true");

    await user.type(body, "mix vocal");
    body.setSelectionRange(4, 9);
    await user.click(within(toolbar).getByRole("button", { name: "bold" }));
    expect(body.value).toBe("mix **vocal**");
    expect(document.activeElement).toBe(body);
    expect(body.selectionStart).toBe(6);
    expect(body.selectionEnd).toBe(11);
    expect(status?.textContent).toBe("bold applied.");

    await user.clear(body);
    await user.type(body, "soft");
    body.setSelectionRange(0, 4);
    body.focus();
    await user.keyboard("{Control>}i{/Control}");
    expect(body.value).toBe("*soft*");
    expect(document.activeElement).toBe(body);
    expect(body.selectionStart).toBe(1);
    expect(body.selectionEnd).toBe(5);
    expect(status?.textContent).toBe("italic applied.");

    await user.clear(body);
    body.focus();
    await user.click(within(toolbar).getByRole("button", { name: "italic" }));
    expect(body.value).toBe("*italic text*");
    expect(body.selectionStart).toBe(1);
    expect(body.selectionEnd).toBe(12);

    await user.clear(body);
    await user.type(body, "intro{enter}step one{enter}step two");
    body.setSelectionRange(0, body.value.length);
    await user.click(
      within(toolbar).getByRole("button", { name: "numbered list" }),
    );
    expect(body.value).toBe("1. intro\n2. step one\n3. step two");
    expect(document.activeElement).toBe(body);
    expect(status?.textContent).toBe("numbered list applied.");

    await user.clear(body);
    await user.type(body, "hook{enter}rest");
    body.setSelectionRange(0, body.value.length);
    await user.click(within(toolbar).getByRole("button", { name: "heading" }));
    expect(body.value).toBe("## hook\n## rest");
    expect(status?.textContent).toBe("heading applied.");

    await user.clear(body);
    await user.type(body, "drums{enter}bass");
    body.setSelectionRange(0, body.value.length);
    await user.click(
      within(toolbar).getByRole("button", { name: "bullet list" }),
    );
    expect(body.value).toBe("- drums\n- bass");
    expect(status?.textContent).toBe("bullet list applied.");

    const results = await axe.run(view.container, {
      rules: { "color-contrast": { enabled: false } },
    });
    expect(results.violations).toEqual([]);
    view.unmount();
  });

  it("toggles a safe live preview that renders only the markdown subset", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "song-preview",
          fileName: "Preview.flp",
          relativePath: "Preview.flp",
        }),
      ],
    });
    const view = renderBoard(adapter);
    await screen.findByRole("heading", { name: "Preview.flp" });
    await user.click(screen.getByRole("button", { name: "project note" }));
    const body = await screen.findByLabelText<HTMLTextAreaElement>("note body");
    const noteSection = screen.getByRole("region", {
      name: "project note for Preview.flp",
    });
    const toggle = within(noteSection).getByRole("button", { name: "preview" });
    expect(toggle.getAttribute("aria-pressed")).toBe("false");
    expect(
      within(noteSection).queryByRole("group", { name: "formatted preview" }),
    ).toBeNull();
    await user.click(toggle);
    expect(toggle.getAttribute("aria-pressed")).toBe("true");
    const preview = within(noteSection).getByRole("group", {
      name: "formatted preview",
    });
    expect(within(preview).getByText("nothing to preview.")).toBeTruthy();
    expect(toggle.getAttribute("aria-controls")).toBe(preview.id);

    await user.type(
      body,
      "## Hook{enter}{enter}**Loud** *soft*{enter}- one{enter}1. first",
    );
    expect(
      within(preview).getByRole("heading", { level: 3, name: "Hook" }),
    ).toBeTruthy();
    expect(within(preview).getByText("Loud").tagName).toBe("STRONG");
    expect(within(preview).getByText("soft").tagName).toBe("EM");
    expect(within(preview).getByText("one").tagName).toBe("LI");
    expect(within(preview).getByText("first").tagName).toBe("LI");

    await user.clear(body);
    await user.click(body);
    await user.paste(
      "<img src=x onerror=alert(1)> [link](https://example.com) https://example.com",
    );
    expect(preview.querySelector("img")).toBeNull();
    expect(preview.querySelector("a")).toBeNull();
    expect(preview.querySelector("script")).toBeNull();
    expect(
      within(preview).getByText(
        "<img src=x onerror=alert(1)> [link](https://example.com) https://example.com",
      ),
    ).toBeTruthy();
    const results = await axe.run(view.container, {
      rules: { "color-contrast": { enabled: false } },
    });
    expect(results.violations).toEqual([]);

    await user.click(toggle);
    expect(toggle.getAttribute("aria-pressed")).toBe("false");
    expect(toggle.getAttribute("aria-controls")).toBeNull();
    expect(
      within(noteSection).queryByRole("group", { name: "formatted preview" }),
    ).toBeNull();
    view.unmount();
  });

  it("renders formatted note revisions in history previews and keeps v1 snapshots literal", async () => {
    const user = userEvent.setup();
    const richAdapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "song-rich",
          fileName: "Rich.flp",
          relativePath: "Rich.flp",
        }),
      ],
      notes: {
        "song-rich": {
          title: "Mix",
          body: "## Latest\n**Bold** line\n- one",
          documentVersion: 2,
        },
      },
    });
    const richView = renderBoard(richAdapter);
    await screen.findByRole("heading", { name: "Rich.flp" });
    await user.click(screen.getByRole("button", { name: "project note" }));
    const richSection = await screen.findByRole("region", {
      name: "project note for Rich.flp",
    });
    await user.click(
      within(richSection).getByRole("button", { name: "note history" }),
    );
    expect(
      await within(richSection).findByText("showing 1 of 1 saved versions."),
    ).toBeTruthy();
    await user.click(
      within(richSection).getByRole("button", { name: "preview revision 1" }),
    );
    const richPreview = within(richSection).getByRole("region", {
      name: "preview of revision 1",
    });
    expect(
      within(richPreview).getByRole("heading", { name: "Latest" }),
    ).toBeTruthy();
    expect(within(richPreview).getByText("Bold").tagName).toBe("STRONG");
    expect(within(richPreview).getByText("one").tagName).toBe("LI");
    richView.unmount();

    const oldAdapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "song-old",
          fileName: "Old.flp",
          relativePath: "Old.flp",
        }),
      ],
      notes: {
        "song-old": {
          title: "Old",
          body: "## literal\n**not bold**",
          documentVersion: 1,
        },
      },
    });
    const oldView = renderBoard(oldAdapter);
    await screen.findByRole("heading", { name: "Old.flp" });
    await user.click(screen.getByRole("button", { name: "project note" }));
    const oldSection = await screen.findByRole("region", {
      name: "project note for Old.flp",
    });
    await user.click(
      within(oldSection).getByRole("button", { name: "note history" }),
    );
    await within(oldSection).findByText("showing 1 of 1 saved versions.");
    await user.click(
      within(oldSection).getByRole("button", { name: "preview revision 1" }),
    );
    const oldPreview = within(oldSection).getByRole("region", {
      name: "preview of revision 1",
    });
    expect(oldPreview.querySelector("h3, strong, em, ul, ol")).toBeNull();
    expect(oldPreview.textContent).toContain("## literal");
    expect(oldPreview.textContent).toContain("**not bold**");
    oldView.unmount();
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

    await user.click(screen.getByRole("button", { name: "project note" }));
    expect(
      await screen.findByText("the note could not be loaded."),
    ).toBeTruthy();
    await user.click(screen.getByRole("button", { name: "try again" }));
    await screen.findByLabelText("note heading");

    await user.type(screen.getByLabelText("note body"), "Draft text");
    await user.click(screen.getByRole("button", { name: "save note" }));
    expect(
      await screen.findByText("the note could not be saved. try again."),
    ).toBeTruthy();
    expect(screen.getByLabelText<HTMLTextAreaElement>("note body").value).toBe(
      "Draft text",
    );
  });

  it("shows dated note history from a cleared empty editor and restores a revision as new", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "song-note",
          fileName: "Note Song.flp",
          relativePath: "Note Song.flp",
        }),
      ],
      notes: {
        "song-note": { title: "Bassline ideas", body: "First draft." },
      },
    });
    const view = renderBoard(adapter);
    await screen.findByRole("heading", { name: "Note Song.flp" });
    await user.click(screen.getByRole("button", { name: "project note" }));
    const heading = await screen.findByLabelText("note heading");
    const body = screen.getByLabelText("note body");
    expect((heading as HTMLInputElement).value).toBe("Bassline ideas");

    await user.clear(body);
    await user.type(body, "Second draft.");
    await user.click(screen.getByRole("button", { name: "save note" }));
    expect(await screen.findByText("note saved.")).toBeTruthy();

    await user.clear(heading);
    await user.clear(body);
    await user.click(screen.getByRole("button", { name: "save note" }));
    expect(await screen.findByText("note cleared.")).toBeTruthy();
    expect(screen.getByText(/this note is cleared/)).toBeTruthy();

    const noteSection = screen.getByRole("region", {
      name: "project note for Note Song.flp",
    });
    // History stays reachable from the empty cleared editor.
    const historyToggle = within(noteSection).getByRole("button", {
      name: "note history",
    });
    expect(historyToggle.getAttribute("aria-expanded")).toBe("false");
    await user.click(historyToggle);
    expect(historyToggle.getAttribute("aria-expanded")).toBe("true");
    expect(
      await within(noteSection).findByText("showing 3 of 3 saved versions."),
    ).toBeTruthy();
    expect(
      screen.queryAllByRole("region", { name: "note revision history" }),
    ).toHaveLength(0);
    expect(
      within(noteSection)
        .getByText("showing 3 of 3 saved versions.")
        .closest("section.note-history")
        ?.getAttribute("aria-label"),
    ).toBeNull();
    expect(
      within(noteSection).getByText(
        /revision 3 · saved 2023-11-14 · cleared · current/,
      ),
    ).toBeTruthy();

    await user.click(
      within(noteSection).getByRole("button", { name: "preview revision 1" }),
    );
    const preview = within(noteSection).getByRole("region", {
      name: "preview of revision 1",
    });
    expect(within(preview).getByText("Bassline ideas")).toBeTruthy();
    expect(within(preview).getByText("First draft.")).toBeTruthy();
    expect(within(preview).queryByRole("textbox")).toBeNull();
    await user.click(
      within(preview).getByRole("button", { name: "restore as new revision" }),
    );
    expect(
      await within(noteSection).findByText(
        "revision 1 restored as revision 4.",
      ),
    ).toBeTruthy();
    expect(
      within(noteSection).getByLabelText<HTMLInputElement>("note heading")
        .value,
    ).toBe("Bassline ideas");
    expect(
      within(noteSection).getByLabelText<HTMLTextAreaElement>("note body")
        .value,
    ).toBe("First draft.");
    expect(adapter.calls.restoreProjectNoteRevision).toBe(1);
    expect(
      await within(noteSection).findByText("showing 4 of 4 saved versions."),
    ).toBeTruthy();
    expect(await adapter.getProjectNote("song-note")).toMatchObject({
      title: "Bassline ideas",
      body: "First draft.",
      revisionNumber: 4,
      documentVersion: 2,
    });

    const results = await axe.run(view.container, {
      rules: { "color-contrast": { enabled: false } },
    });
    expect(results.violations).toEqual([]);
    view.unmount();
  });

  it("pages older note history and handles a stale restore explicitly", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "song-pages",
          fileName: "Paged.flp",
          relativePath: "Paged.flp",
        }),
      ],
      notes: {
        "song-pages": { title: "Version one", body: "First body." },
      },
      noteHistoryPageSize: 2,
    });
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "Paged.flp" });
    await user.click(screen.getByRole("button", { name: "project note" }));
    const heading = await screen.findByLabelText("note heading");
    await user.clear(heading);
    await user.type(heading, "Version two");
    await user.click(screen.getByRole("button", { name: "save note" }));
    expect(await screen.findByText("note saved.")).toBeTruthy();
    await user.clear(heading);
    await user.type(heading, "Version three");
    await user.click(screen.getByRole("button", { name: "save note" }));
    expect(await screen.findByText("note saved.")).toBeTruthy();

    const noteSection = screen.getByRole("region", {
      name: "project note for Paged.flp",
    });
    await user.click(
      within(noteSection).getByRole("button", { name: "note history" }),
    );
    expect(
      await within(noteSection).findByText("showing 2 of 3 saved versions."),
    ).toBeTruthy();
    await user.click(
      within(noteSection).getByRole("button", { name: "load older versions" }),
    );
    expect(
      await within(noteSection).findByText("showing 3 of 3 saved versions."),
    ).toBeTruthy();
    expect(
      within(noteSection).queryByRole("button", {
        name: "load older versions",
      }),
    ).toBeNull();
    await waitFor(() =>
      expect(document.activeElement).toBe(
        noteSection.querySelector(".note-history"),
      ),
    );
    await user.click(
      within(noteSection).getByRole("button", { name: "preview revision 1" }),
    );

    // Another writer saves over revision 3 before the restore is attempted.
    await adapter.setProjectNote(
      "song-pages",
      "Competing work",
      "Latest work.",
      3,
    );
    await user.click(
      within(noteSection).getByRole("button", {
        name: "restore as new revision",
      }),
    );
    expect(
      await within(noteSection).findByText(
        /this note changed since this history was loaded/,
      ),
    ).toBeTruthy();
    expect(within(noteSection).getByText("Competing work")).toBeTruthy();
    expect(within(noteSection).getByText("Latest work.")).toBeTruthy();
    expect((await adapter.getProjectNote("song-pages")).revisionNumber).toBe(4);
    expect(adapter.calls.restoreProjectNoteRevision).toBe(1);

    await user.click(
      within(noteSection).getByRole("button", {
        name: "restore revision 1 onto latest",
      }),
    );
    expect(
      await within(noteSection).findByText(
        "revision 1 restored as revision 5.",
      ),
    ).toBeTruthy();
    expect(await adapter.getProjectNote("song-pages")).toMatchObject({
      title: "Version one",
      body: "First body.",
      revisionNumber: 5,
    });
    expect(adapter.calls.restoreProjectNoteRevision).toBe(2);
  });

  it("keeps an unsaved note draft when restoring a revision and updates the base revision", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "song-draft-restore",
          fileName: "Draft Restore.flp",
          relativePath: "Draft Restore.flp",
        }),
      ],
      notes: {
        "song-draft-restore": { title: "Version one", body: "First body." },
      },
    });
    const view = renderBoard(adapter);
    await screen.findByRole("heading", { name: "Draft Restore.flp" });
    await user.click(screen.getByRole("button", { name: "project note" }));
    const heading = await screen.findByLabelText("note heading");
    const body = screen.getByLabelText("note body");
    const noteSection = screen.getByRole("region", {
      name: "project note for Draft Restore.flp",
    });

    await user.clear(heading);
    await user.type(heading, "Version two");
    await user.click(screen.getByRole("button", { name: "save note" }));
    expect(await screen.findByText("note saved.")).toBeTruthy();
    expect(
      (await adapter.getProjectNote("song-draft-restore")).revisionNumber,
    ).toBe(2);

    await user.clear(heading);
    await user.type(heading, "Local draft heading");
    await user.clear(body);
    await user.type(body, "Local draft body.");
    await user.click(
      within(noteSection).getByRole("button", { name: "note history" }),
    );
    expect(
      await within(noteSection).findByText("showing 2 of 2 saved versions."),
    ).toBeTruthy();
    await user.click(
      within(noteSection).getByRole("button", { name: "preview revision 1" }),
    );
    await user.click(
      within(noteSection).getByRole("button", {
        name: "restore as new revision",
      }),
    );
    expect(
      await within(noteSection).findByText(
        "revision 1 restored as revision 3.",
      ),
    ).toBeTruthy();
    expect(
      await within(noteSection).findByText(/your unsaved draft is still here/),
    ).toBeTruthy();
    expect((heading as HTMLInputElement).value).toBe("Local draft heading");
    expect((body as HTMLTextAreaElement).value).toBe("Local draft body.");
    expect(await adapter.getProjectNote("song-draft-restore")).toMatchObject({
      title: "Version one",
      body: "First body.",
      revisionNumber: 3,
    });

    await user.click(
      within(noteSection).getByRole("button", {
        name: "discard draft and load restored revision",
      }),
    );
    expect(
      await within(noteSection).findByText("restored revision loaded."),
    ).toBeTruthy();
    expect((heading as HTMLInputElement).value).toBe("Version one");
    expect((body as HTMLTextAreaElement).value).toBe("First body.");
    expect(
      within(noteSection).queryByText(/your unsaved draft is still here/),
    ).toBeNull();
    expect(
      await within(noteSection).findByText("showing 3 of 3 saved versions."),
    ).toBeTruthy();

    await user.clear(heading);
    await user.type(heading, "Draft after reload");
    await user.clear(body);
    await user.type(body, "Draft body after reload.");
    await user.click(
      within(noteSection).getByRole("button", { name: "preview revision 2" }),
    );
    await user.click(
      within(noteSection).getByRole("button", {
        name: "restore as new revision",
      }),
    );
    expect(
      await within(noteSection).findByText(
        "revision 2 restored as revision 4.",
      ),
    ).toBeTruthy();
    expect(
      await within(noteSection).findByText(/your unsaved draft is still here/),
    ).toBeTruthy();
    expect((heading as HTMLInputElement).value).toBe("Draft after reload");
    expect((body as HTMLTextAreaElement).value).toBe(
      "Draft body after reload.",
    );
    await user.click(
      within(noteSection).getByRole("button", { name: "keep my draft" }),
    );
    expect(
      within(noteSection).queryByText(/your unsaved draft is still here/),
    ).toBeNull();
    expect((heading as HTMLInputElement).value).toBe("Draft after reload");
    await user.click(
      within(noteSection).getByRole("button", { name: "save note" }),
    );
    expect(await within(noteSection).findByText("note saved.")).toBeTruthy();
    expect(await adapter.getProjectNote("song-draft-restore")).toMatchObject({
      title: "Draft after reload",
      body: "Draft body after reload.",
      revisionNumber: 5,
    });

    const results = await axe.run(view.container, {
      rules: { "color-contrast": { enabled: false } },
    });
    expect(results.violations).toEqual([]);
    view.unmount();
  });

  it("keeps an unsaved note draft when restoring the already-current revision", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "song-noop",
          fileName: "Noop.flp",
          relativePath: "Noop.flp",
        }),
      ],
      notes: {
        "song-noop": { title: "Saved title", body: "Saved body" },
      },
    });
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "Noop.flp" });
    await user.click(screen.getByRole("button", { name: "project note" }));
    const heading = await screen.findByLabelText("note heading");
    const body = screen.getByLabelText("note body");
    const noteSection = screen.getByRole("region", {
      name: "project note for Noop.flp",
    });

    await user.clear(heading);
    await user.type(heading, "Unsaved heading");
    await user.clear(body);
    await user.type(body, "Unsaved body");
    await user.click(
      within(noteSection).getByRole("button", { name: "note history" }),
    );
    expect(
      await within(noteSection).findByText("showing 1 of 1 saved versions."),
    ).toBeTruthy();
    await user.click(
      within(noteSection).getByRole("button", { name: "preview revision 1" }),
    );
    await user.click(
      within(noteSection).getByRole("button", {
        name: "restore as new revision",
      }),
    );
    expect(
      await within(noteSection).findByText(
        "revision 1 is already the current note.",
      ),
    ).toBeTruthy();
    expect((heading as HTMLInputElement).value).toBe("Unsaved heading");
    expect((body as HTMLTextAreaElement).value).toBe("Unsaved body");
    expect(
      within(noteSection).queryByText(/your unsaved draft is still here/),
    ).toBeNull();
    expect((await adapter.getProjectNote("song-noop")).revisionNumber).toBe(1);
    expect(adapter.calls.restoreProjectNoteRevision).toBe(1);

    await user.click(
      within(noteSection).getByRole("button", { name: "save note" }),
    );
    expect(await within(noteSection).findByText("note saved.")).toBeTruthy();
    expect(await adapter.getProjectNote("song-noop")).toMatchObject({
      title: "Unsaved heading",
      body: "Unsaved body",
      revisionNumber: 2,
    });
  });

  it("keeps a stale draft local, then re-applies or reloads the latest saved version", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "song-stale",
          fileName: "Stale.flp",
          relativePath: "Stale.flp",
        }),
      ],
      notes: {
        "song-stale": { title: "Saved", body: "Base body" },
      },
    });
    const view = renderBoard(adapter);
    await screen.findByRole("heading", { name: "Stale.flp" });
    await user.click(screen.getByRole("button", { name: "project note" }));
    const heading = await screen.findByLabelText("note heading");
    const body = screen.getByLabelText("note body");

    await adapter.setProjectNote(
      "song-stale",
      "Other work",
      "## Newer\n**Bold** saved body",
      1,
    );
    await user.clear(body);
    await user.type(body, "My local draft.");
    await user.click(screen.getByRole("button", { name: "save note" }));
    expect(
      await screen.findByText(/this note changed since you loaded it/),
    ).toBeTruthy();
    expect((body as HTMLTextAreaElement).value).toBe("My local draft.");
    expect(screen.getByText("Other work")).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Newer" })).toBeTruthy();
    expect(screen.getByText("Bold").tagName).toBe("STRONG");
    expect(screen.getByText(/saved body/)).toBeTruthy();
    expect((await adapter.getProjectNote("song-stale")).revisionNumber).toBe(2);

    await user.click(
      screen.getByRole("button", { name: "reapply my draft to latest" }),
    );
    expect(
      await screen.findByText(
        "your draft is ready to save again on the latest version.",
      ),
    ).toBeTruthy();
    expect((body as HTMLTextAreaElement).value).toBe("My local draft.");
    await user.click(screen.getByRole("button", { name: "save note" }));
    expect(await screen.findByText("note saved.")).toBeTruthy();
    expect(await adapter.getProjectNote("song-stale")).toMatchObject({
      title: "Saved",
      body: "My local draft.",
      revisionNumber: 3,
    });

    await adapter.setProjectNote("song-stale", "Third party", "Even newer", 3);
    await user.clear(body);
    await user.type(body, "Second local draft");
    await user.click(screen.getByRole("button", { name: "save note" }));
    expect(
      await screen.findByText(/this note changed since you loaded it/),
    ).toBeTruthy();
    expect((body as HTMLTextAreaElement).value).toBe("Second local draft");
    expect((await adapter.getProjectNote("song-stale")).revisionNumber).toBe(4);

    const results = await axe.run(view.container, {
      rules: { "color-contrast": { enabled: false } },
    });
    expect(results.violations).toEqual([]);

    await user.click(
      screen.getByRole("button", { name: "reload latest saved version" }),
    );
    expect(
      await screen.findByText("latest saved version loaded."),
    ).toBeTruthy();
    expect((heading as HTMLInputElement).value).toBe("Third party");
    expect((body as HTMLTextAreaElement).value).toBe("Even newer");
    expect((await adapter.getProjectNote("song-stale")).revisionNumber).toBe(4);
    view.unmount();
  });

  it("keeps the draft when the latest saved version cannot be loaded after a conflict", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "song-offline",
          fileName: "Offline.flp",
          relativePath: "Offline.flp",
        }),
      ],
      notes: {
        "song-offline": { title: "Saved", body: "Base body" },
      },
    });
    const originalGet = adapter.getProjectNote.bind(adapter);
    let failLatest = false;
    adapter.getProjectNote = async (projectFileId: string) => {
      if (failLatest) throw new Error("offline");
      return originalGet(projectFileId);
    };
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "Offline.flp" });
    await user.click(screen.getByRole("button", { name: "project note" }));
    const body = await screen.findByLabelText("note body");
    await adapter.setProjectNote(
      "song-offline",
      "Competing",
      "Saved elsewhere",
      1,
    );
    await user.clear(body);
    await user.type(body, "Keep this draft");
    failLatest = true;
    await user.click(screen.getByRole("button", { name: "save note" }));
    expect(
      await screen.findByText(
        "the latest saved version could not be loaded. your draft is still here.",
      ),
    ).toBeTruthy();
    expect((body as HTMLTextAreaElement).value).toBe("Keep this draft");
    failLatest = false;
    await user.click(
      screen.getByRole("button", { name: "load latest saved version" }),
    );
    expect(await screen.findByText("Competing")).toBeTruthy();
    expect(screen.getByText("Saved elsewhere")).toBeTruthy();
    expect((body as HTMLTextAreaElement).value).toBe("Keep this draft");
  });

  it("shows a note history load error with retry and empty history", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "song-history-error",
          fileName: "History.flp",
          relativePath: "History.flp",
        }),
      ],
    });
    const originalHistory = adapter.getProjectNoteHistory.bind(adapter);
    let attempts = 0;
    adapter.getProjectNoteHistory = async (projectFileId, beforeRevision) => {
      attempts += 1;
      if (attempts === 1) throw new Error("history failed");
      return originalHistory(projectFileId, beforeRevision);
    };
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "History.flp" });
    await user.click(screen.getByRole("button", { name: "project note" }));
    const noteSection = await screen.findByRole("region", {
      name: "project note for History.flp",
    });
    await user.click(
      within(noteSection).getByRole("button", { name: "note history" }),
    );
    expect(
      await within(noteSection).findByText(
        "the note history could not be loaded.",
      ),
    ).toBeTruthy();
    await user.click(
      within(noteSection).getByRole("button", { name: "try again" }),
    );
    expect(
      await within(noteSection).findByText("no saved versions yet."),
    ).toBeTruthy();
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
      screen.getByRole("button", { name: "journal", expanded: false }),
    );
    expect(await screen.findByText("no journal entries yet.")).toBeTruthy();

    await user.type(screen.getByLabelText("entry"), "First sketch.");
    await user.click(screen.getByRole("button", { name: "add entry" }));
    expect(await screen.findByText("First sketch.")).toBeTruthy();
    expect(screen.getByText("entry added.").getAttribute("role")).toBe(
      "status",
    );
    expect(adapter.calls.createJournalEntry).toBe(1);

    // The journal date defaults to today; the saved entry shows that date.
    const today = new Date().toISOString().slice(0, 10);
    expect(await screen.findByText(today)).toBeTruthy();

    await user.click(
      screen.getByRole("button", { name: `edit journal entry ${today}` }),
    );
    const editForm = screen.getByRole("form", { name: "edit journal entry" });
    const editBody = within(editForm).getByLabelText("entry");
    await user.clear(editBody);
    await user.type(editBody, "First sketch, refined.");
    await user.click(
      within(editForm).getByRole("button", { name: "save entry" }),
    );
    expect(await screen.findByText("First sketch, refined.")).toBeTruthy();
    expect(screen.getByText("entry saved.").getAttribute("role")).toBe(
      "status",
    );
    expect(await screen.findByText(/edited/)).toBeTruthy();

    await user.click(
      screen.getByRole("button", {
        name: `history for journal entry ${today}`,
      }),
    );
    expect(await screen.findByText(/revision 1/)).toBeTruthy();
    expect(screen.getByText(/revision 2/)).toBeTruthy();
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

    await user.click(screen.getByRole("button", { name: "journal" }));
    expect(
      await screen.findByText("the journal could not be loaded."),
    ).toBeTruthy();
    await user.click(screen.getByRole("button", { name: "try again" }));
    expect(await screen.findByText("no journal entries yet.")).toBeTruthy();

    await user.clear(screen.getByLabelText("entry date"));
    await user.click(screen.getByRole("button", { name: "add entry" }));
    expect(await screen.findByText("enter a valid journal date.")).toBeTruthy();
    expect(adapter.calls.createJournalEntry).toBe(0);
  });

  it("confirms journal deletion inline with cancel focus first and moves focus on success", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "song-a" })],
    });
    const first = await adapter.createJournalEntry(
      "song-a",
      Date.parse("2026-01-01T00:00:00Z"),
      "Older entry.",
    );
    const second = await adapter.createJournalEntry(
      "song-a",
      Date.parse("2026-01-02T00:00:00Z"),
      "Newer entry.",
    );
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "song-a.flp" });
    await user.click(screen.getByRole("button", { name: "journal" }));
    expect(await screen.findByText("Older entry.")).toBeTruthy();

    const statusRegion = document.querySelector(
      ".board-card__journal-status",
    ) as HTMLElement;
    expect(statusRegion.getAttribute("role")).toBe("status");
    expect(statusRegion.getAttribute("aria-live")).toBe("polite");

    // Cancel is focused first; cancelling returns focus to the trigger.
    const firstDelete = screen.getByRole("button", {
      name: "delete journal entry 2026-01-01",
    });
    await user.click(firstDelete);
    expect(
      await screen.findByText(
        "move this entry to history? you can restore it later.",
      ),
    ).toBeTruthy();
    const cancel = screen.getByRole("button", { name: "cancel" });
    expect(document.activeElement).toBe(cancel);
    await user.click(cancel);
    expect(
      screen.queryByText(
        "move this entry to history? you can restore it later.",
      ),
    ).toBeNull();
    const firstDeleteAfterCancel = screen.getByRole("button", {
      name: "delete journal entry 2026-01-01",
    });
    expect(document.activeElement).toBe(firstDeleteAfterCancel);
    expect(adapter.calls.deleteJournalEntry).toBe(0);

    // Confirming moves the entry to the separate history section, removes it
    // from active totals, and focuses the next available entry.
    await user.click(firstDeleteAfterCancel);
    await user.click(screen.getByRole("button", { name: "confirm delete" }));
    expect(await screen.findByText("entry moved to history.")).toBeTruthy();
    expect(statusRegion.textContent).toBe("entry moved to history.");
    const activeList = screen.getByRole("list", { name: "journal entries" });
    expect(within(activeList).queryByText("Older entry.")).toBeNull();
    expect(within(activeList).getByText("Newer entry.")).toBeTruthy();
    const historyList = screen.getByRole("list", { name: "journal history" });
    expect(within(historyList).getByText("Older entry.")).toBeTruthy();
    expect(document.activeElement).toBe(
      document.getElementById(`board-journal-entry-${second.id}`),
    );
    expect(adapter.calls.deleteJournalEntry).toBe(1);

    // Deleting the last active entry focuses the list heading.
    await user.click(
      screen.getByRole("button", {
        name: "delete journal entry 2026-01-02",
      }),
    );
    await user.click(screen.getByRole("button", { name: "confirm delete" }));
    expect(await screen.findByText("no journal entries yet.")).toBeTruthy();
    expect(document.activeElement).toBe(
      document.getElementById("board-journal-entries-heading-location-song-a"),
    );
    expect(
      within(screen.getByRole("list", { name: "journal history" })).getByText(
        "Newer entry.",
      ),
    ).toBeTruthy();
    expect(first.id).not.toBe(second.id);
  });

  it("restores at the journal date, removes one older revision, and purges with exact prompts", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "song-a" })],
    });
    const occurredAtMs = Date.parse("2026-02-01T00:00:00Z");
    const entry = await adapter.createJournalEntry(
      "song-a",
      occurredAtMs,
      "Draft one.",
    );
    await adapter.updateJournalEntry(entry.id, occurredAtMs, "Draft two.");
    await adapter.updateJournalEntry(entry.id, occurredAtMs, "Draft three.");
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "song-a.flp" });
    await user.click(screen.getByRole("button", { name: "journal" }));
    expect(await screen.findByText("Draft three.")).toBeTruthy();

    // Remove one older revision with the revision-specific prompt.
    await user.click(
      screen.getByRole("button", {
        name: "history for journal entry 2026-02-01",
      }),
    );
    expect(await screen.findByText(/revision 1 ·/)).toBeTruthy();
    expect(
      screen.queryAllByRole("region", { name: "entry revision history" }),
    ).toHaveLength(0);
    const removeRevisionOne = screen.getByRole("button", {
      name: "remove revision 1",
    });
    await user.click(removeRevisionOne);
    expect(
      await screen.findByText(
        "remove revision 1 from this database? this cannot be undone here. restoring an earlier backup may bring them back.",
      ),
    ).toBeTruthy();
    const revisionCancel = screen.getByRole("button", { name: "cancel" });
    expect(document.activeElement).toBe(revisionCancel);
    await user.click(revisionCancel);
    const removeRevisionOneAfterCancel = screen.getByRole("button", {
      name: "remove revision 1",
    });
    expect(document.activeElement).toBe(removeRevisionOneAfterCancel);
    await user.click(removeRevisionOneAfterCancel);
    await user.click(screen.getByRole("button", { name: "confirm removal" }));
    expect(
      await screen.findByText("revision removed from this database."),
    ).toBeTruthy();
    expect(screen.queryByText(/revision 1 ·/)).toBeNull();
    expect(screen.getByText(/revision 2 ·/)).toBeTruthy();
    expect(screen.getByText(/revision 3 ·/)).toBeTruthy();
    expect(screen.getAllByText("Draft three.").length).toBeGreaterThan(0);
    expect(document.activeElement).toBe(
      document.getElementById(`board-journal-entry-${entry.id}`),
    );
    expect(adapter.calls.removeJournalRevision).toBe(1);

    // Move to history and restore at the original journal date.
    await user.click(
      screen.getByRole("button", {
        name: "delete journal entry 2026-02-01",
      }),
    );
    expect(
      await screen.findByText(
        "move this entry to history? you can restore it later.",
      ),
    ).toBeTruthy();
    await user.click(screen.getByRole("button", { name: "confirm delete" }));
    expect(await screen.findByText("entry moved to history.")).toBeTruthy();
    const restoredButton = screen.getByRole("button", {
      name: "restore journal entry 2026-02-01",
    });
    expect(restoredButton).toBeTruthy();
    await user.click(restoredButton);
    expect(await screen.findByText("entry restored.")).toBeTruthy();
    const activeList = screen.getByRole("list", { name: "journal entries" });
    expect(within(activeList).getByText("Draft three.")).toBeTruthy();
    expect(within(activeList).getByText(/2026-02-01/)).toBeTruthy();
    expect(
      screen.queryByRole("heading", { name: "journal history" }),
    ).toBeNull();
    expect(document.activeElement).toBe(
      document.getElementById(`board-journal-entry-${entry.id}`),
    );
    expect(adapter.calls.restoreJournalEntry).toBe(1);
    // Restored revisions remain readable after the earlier history removal.
    await user.click(
      screen.getByRole("button", {
        name: "history for journal entry 2026-02-01",
      }),
    );
    expect(await screen.findByText(/revision 2 ·/)).toBeTruthy();
    expect(screen.getByText(/revision 3 ·/)).toBeTruthy();
    expect(screen.queryByText(/revision 1 ·/)).toBeNull();

    // Move to history again, then purge with the entry-level prompt.
    await user.click(
      screen.getByRole("button", {
        name: "delete journal entry 2026-02-01",
      }),
    );
    await user.click(screen.getByRole("button", { name: "confirm delete" }));
    expect(await screen.findByText("entry moved to history.")).toBeTruthy();
    const removeFromDatabase = screen.getByRole("button", {
      name: "remove from database: journal entry 2026-02-01",
    });
    await user.click(removeFromDatabase);
    expect(
      await screen.findByText(
        "remove this entry and all its revisions from this database? this cannot be undone here. restoring an earlier backup may bring them back.",
      ),
    ).toBeTruthy();
    const purgeCancel = screen.getByRole("button", { name: "cancel" });
    expect(document.activeElement).toBe(purgeCancel);
    await user.click(purgeCancel);
    const removeFromDatabaseAfterCancel = screen.getByRole("button", {
      name: "remove from database: journal entry 2026-02-01",
    });
    expect(document.activeElement).toBe(removeFromDatabaseAfterCancel);
    await user.click(removeFromDatabaseAfterCancel);
    await user.click(screen.getByRole("button", { name: "confirm removal" }));
    expect(
      await screen.findByText("entry removed from this database."),
    ).toBeTruthy();
    expect(screen.queryByText("Draft three.")).toBeNull();
    expect(screen.getByText("no journal entries yet.")).toBeTruthy();
    expect(
      screen.queryByRole("heading", { name: "journal history" }),
    ).toBeNull();
    expect(await screen.findByText("no journal entries yet.")).toBeTruthy();
    expect(document.activeElement).toBe(
      document.getElementById("board-journal-entries-heading-location-song-a"),
    );
    expect(adapter.calls.purgeJournalEntry).toBe(1);
    await expect(adapter.getJournalHistory(entry.id)).rejects.toMatchObject({
      code: "not_found",
    });
    // Journal actions emit no activity timeline events.
    const timeline = await adapter.getTimeline("song-a");
    expect(timeline.totalCount).toBe(0);
    expect(timeline.events).toEqual([]);
  });

  it.each(["restore-first", "purge-first"] as const)(
    "applies concurrent restore and purge to the latest database state (%s)",
    async (order) => {
      const user = userEvent.setup();
      const adapter = createFakeBoardAdapter({
        projects: [makeBoardProject({ projectFileId: "song-a" })],
      });
      await adapter.createJournalEntry(
        "song-a",
        Date.parse("2026-03-01T00:00:00Z"),
        "Active one.",
      );
      await adapter.createJournalEntry(
        "song-a",
        Date.parse("2026-03-02T00:00:00Z"),
        "Active two.",
      );
      const hidden = await adapter.createJournalEntry(
        "song-a",
        Date.parse("2026-02-03T00:00:00Z"),
        "Hidden history.",
      );
      await adapter.deleteJournalEntry(hidden.id);
      const restoreTarget = await adapter.createJournalEntry(
        "song-a",
        Date.parse("2026-02-01T00:00:00Z"),
        "Restore target.",
      );
      await adapter.deleteJournalEntry(restoreTarget.id);
      const purgeTarget = await adapter.createJournalEntry(
        "song-a",
        Date.parse("2026-02-02T00:00:00Z"),
        "Purge target.",
      );
      await adapter.deleteJournalEntry(purgeTarget.id);

      const originalGetJournal = adapter.getJournal.bind(adapter);
      adapter.getJournal = async (projectFileId: string) => {
        const list = await originalGetJournal(projectFileId);
        const entries = list.entries.slice(0, 2);
        const deletedEntries = list.deletedEntries.slice(0, 2);
        return {
          entries,
          totalEntries: list.totalEntries,
          truncated: entries.length < list.totalEntries,
          deletedEntries,
          deletedTotalEntries: list.deletedTotalEntries,
          deletedTruncated: deletedEntries.length < list.deletedTotalEntries,
        };
      };

      const originalRestore = adapter.restoreJournalEntry.bind(adapter);
      const originalPurge = adapter.purgeJournalEntry.bind(adapter);
      let releaseRestore: (() => void) | null = null;
      let releasePurge: (() => void) | null = null;
      adapter.restoreJournalEntry = (entryId: string) => {
        if (entryId !== restoreTarget.id) return originalRestore(entryId);
        return new Promise<JournalEntry>((resolve, reject) => {
          releaseRestore = () => {
            void originalRestore(entryId).then(resolve, reject);
          };
        });
      };
      adapter.purgeJournalEntry = (entryId: string) => {
        if (entryId !== purgeTarget.id) return originalPurge(entryId);
        return new Promise<string>((resolve, reject) => {
          releasePurge = () => {
            void originalPurge(entryId).then(resolve, reject);
          };
        });
      };

      renderBoard(adapter);
      await screen.findByRole("heading", { name: "song-a.flp" });
      await user.click(screen.getByRole("button", { name: "journal" }));
      expect(await screen.findByText("Purge target.")).toBeTruthy();
      expect(screen.getByText("Restore target.")).toBeTruthy();
      expect(screen.getByText("showing 2 of 3 deleted entries.")).toBeTruthy();

      await user.click(
        screen.getByRole("button", {
          name: "restore journal entry 2026-02-01",
        }),
      );
      expect(await screen.findByText("restoring…")).toBeTruthy();
      expect(
        screen.getByRole<HTMLButtonElement>("button", {
          name: "remove from database: journal entry 2026-02-01",
        }).disabled,
      ).toBe(true);

      await user.click(
        screen.getByRole("button", {
          name: "remove from database: journal entry 2026-02-02",
        }),
      );
      await user.click(screen.getByRole("button", { name: "confirm removal" }));
      expect(
        screen.getByRole<HTMLButtonElement>("button", {
          name: "confirm removal",
        }).disabled,
      ).toBe(true);

      const release = async (action: "restore" | "purge") => {
        await act(async () => {
          if (action === "restore") releaseRestore?.();
          else releasePurge?.();
          await Promise.resolve();
        });
      };

      if (order === "restore-first") {
        await release("restore");
        expect(await screen.findByText("entry restored.")).toBeTruthy();
      } else {
        await release("purge");
        expect(
          await screen.findByText("entry removed from this database."),
        ).toBeTruthy();
      }
      expect(await screen.findByText("Hidden history.")).toBeTruthy();

      if (order === "restore-first") {
        await release("purge");
        expect(
          await screen.findByText("entry removed from this database."),
        ).toBeTruthy();
      } else {
        await release("restore");
        expect(await screen.findByText("entry restored.")).toBeTruthy();
      }
      expect(await screen.findByText("showing 2 of 3 entries.")).toBeTruthy();

      const db = await adapter.getJournal("song-a");
      expect(db.entries.map((entry) => entry.body)).toEqual([
        "Restore target.",
        "Active one.",
      ]);
      expect(db.deletedEntries.map((entry) => entry.body)).toEqual([
        "Hidden history.",
      ]);
      expect(db.totalEntries).toBe(3);
      expect(db.truncated).toBe(true);
      expect(db.deletedTotalEntries).toBe(1);
      expect(db.deletedTruncated).toBe(false);

      const activeList = screen.getByRole("list", { name: "journal entries" });
      const deletedList = screen.getByRole("list", { name: "journal history" });
      expect(within(activeList).getAllByRole("listitem")).toHaveLength(2);
      expect(within(activeList).getByText("Restore target.")).toBeTruthy();
      expect(within(activeList).getByText("Active one.")).toBeTruthy();
      expect(within(activeList).queryByText("Active two.")).toBeNull();
      expect(within(deletedList).getAllByRole("listitem")).toHaveLength(1);
      expect(within(deletedList).getByText("Hidden history.")).toBeTruthy();
      expect(within(deletedList).queryByText("Restore target.")).toBeNull();
      expect(within(deletedList).queryByText("Purge target.")).toBeNull();
      expect(screen.queryByText(/showing .* deleted entries\./)).toBeNull();

      const statusRegion = document.querySelector(
        ".board-card__journal-status",
      ) as HTMLElement;
      expect(statusRegion.textContent).toBe(
        order === "restore-first"
          ? "entry removed from this database."
          : "entry restored.",
      );
      expect(document.activeElement).toBe(
        document.getElementById(
          order === "restore-first"
            ? `board-journal-deleted-entry-${hidden.id}`
            : `board-journal-entry-${restoreTarget.id}`,
        ),
      );
    },
  );

  it("announces journal edit failures in the existing alert and allows retry", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "song-a" })],
    });
    await adapter.createJournalEntry(
      "song-a",
      Date.parse("2026-03-01T00:00:00Z"),
      "Original entry.",
    );
    const update = adapter.updateJournalEntry.bind(adapter);
    let attempts = 0;
    adapter.updateJournalEntry = async (...args) => {
      if (++attempts === 1) throw new Error("save failed");
      return update(...args);
    };
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "song-a.flp" });
    await user.click(screen.getByRole("button", { name: "journal" }));
    await screen.findByText("Original entry.");
    const alert = document.querySelector(
      '.board-card__journal-status[role="alert"]',
    ) as HTMLElement;
    expect(alert.textContent).toBe("");
    await user.click(
      screen.getByRole("button", { name: "edit journal entry 2026-03-01" }),
    );
    const form = screen.getByRole("form", { name: "edit journal entry" });
    await user.clear(within(form).getByLabelText("entry"));
    await user.type(within(form).getByLabelText("entry"), "Edited entry.");
    await user.click(within(form).getByRole("button", { name: "save entry" }));
    await waitFor(() =>
      expect(alert.textContent).toBe(
        "the entry could not be saved. try again.",
      ),
    );
    expect(within(form).getByLabelText("entry")).toHaveProperty(
      "value",
      "Edited entry.",
    );
    await user.click(within(form).getByRole("button", { name: "save entry" }));
    expect(await screen.findByText("Edited entry.")).toBeTruthy();
    expect(alert.textContent).toBe("");
  });

  it("keeps failed delete, restore, purge, and revision removal actions retryable", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "song-a" })],
    });
    const occurredAtMs = Date.parse("2026-03-01T00:00:00Z");
    const toDelete = await adapter.createJournalEntry(
      "song-a",
      occurredAtMs,
      "Delete retry entry.",
    );
    await adapter.updateJournalEntry(
      toDelete.id,
      occurredAtMs,
      "Delete retry entry, edited.",
    );
    const deletedBeforeRender = await adapter.createJournalEntry(
      "song-a",
      Date.parse("2026-03-02T00:00:00Z"),
      "Restore retry entry.",
    );
    await adapter.deleteJournalEntry(deletedBeforeRender.id);

    const originalDelete = adapter.deleteJournalEntry.bind(adapter);
    const originalRestore = adapter.restoreJournalEntry.bind(adapter);
    const originalPurge = adapter.purgeJournalEntry.bind(adapter);
    const originalRemoveRevision = adapter.removeJournalRevision.bind(adapter);
    let deleteAttempts = 0;
    let restoreAttempts = 0;
    let purgeAttempts = 0;
    let revisionAttempts = 0;
    adapter.deleteJournalEntry = async (entryId: string) => {
      deleteAttempts += 1;
      if (deleteAttempts === 1) throw new Error("delete failed");
      return originalDelete(entryId);
    };
    adapter.restoreJournalEntry = async (entryId: string) => {
      restoreAttempts += 1;
      if (restoreAttempts === 1) throw new Error("restore failed");
      return originalRestore(entryId);
    };
    adapter.purgeJournalEntry = async (entryId: string) => {
      purgeAttempts += 1;
      if (purgeAttempts === 1) throw new Error("purge failed");
      return originalPurge(entryId);
    };
    adapter.removeJournalRevision = async (
      entryId: string,
      revisionId: string,
    ) => {
      revisionAttempts += 1;
      if (revisionAttempts === 1) throw new Error("revision failed");
      return originalRemoveRevision(entryId, revisionId);
    };

    renderBoard(adapter);
    await screen.findByRole("heading", { name: "song-a.flp" });
    await user.click(screen.getByRole("button", { name: "journal" }));
    expect(await screen.findByText("Delete retry entry, edited.")).toBeTruthy();
    const statusRegion = document.querySelector(
      '.board-card__journal-status[role="status"]',
    ) as HTMLElement;
    const alertRegion = document.querySelector(
      '.board-card__journal-status[role="alert"]',
    ) as HTMLElement;

    // Delete failure keeps the inline confirmation open and focused.
    await user.click(
      screen.getByRole("button", {
        name: "delete journal entry 2026-03-01",
      }),
    );
    const confirmDelete = screen.getByRole("button", {
      name: "confirm delete",
    });
    await user.click(confirmDelete);
    expect(
      await screen.findByText("the entry could not be deleted. try again."),
    ).toBeTruthy();
    expect(statusRegion.textContent).toBe("");
    expect(alertRegion.textContent).toBe(
      "the entry could not be deleted. try again.",
    );
    expect(screen.getByRole("button", { name: "confirm delete" })).toBeTruthy();
    expect(
      screen.getByText("move this entry to history? you can restore it later."),
    ).toBeTruthy();
    expect(document.activeElement).toBe(
      document.getElementById(`board-journal-delete-confirm-${toDelete.id}`),
    );

    // Revision removal failure keeps its confirmation open and retryable.
    await user.click(screen.getByRole("button", { name: "cancel" }));
    await user.click(
      screen.getByRole("button", {
        name: "history for journal entry 2026-03-01",
      }),
    );
    expect(await screen.findByText(/revision 1 ·/)).toBeTruthy();
    await user.click(screen.getByRole("button", { name: "remove revision 1" }));
    await user.click(screen.getByRole("button", { name: "confirm removal" }));
    expect(
      await screen.findByText("the revision could not be removed. try again."),
    ).toBeTruthy();
    expect(screen.getByText(/revision 1 ·/)).toBeTruthy();
    expect(
      screen.getByText(
        "remove revision 1 from this database? this cannot be undone here. restoring an earlier backup may bring them back.",
      ),
    ).toBeTruthy();
    await user.click(screen.getByRole("button", { name: "cancel" }));

    // Delete now succeeds on retry.
    await user.click(
      screen.getByRole("button", {
        name: "delete journal entry 2026-03-01",
      }),
    );
    await user.click(screen.getByRole("button", { name: "confirm delete" }));
    expect(await screen.findByText("entry moved to history.")).toBeTruthy();
    expect(deleteAttempts).toBe(2);

    // Restore failure stays in history and is retryable.
    const restoreButton = screen.getByRole("button", {
      name: "restore journal entry 2026-03-02",
    });
    await user.click(restoreButton);
    expect(
      await screen.findByText("the entry could not be restored. try again."),
    ).toBeTruthy();
    expect(
      screen.getByRole("button", {
        name: "restore journal entry 2026-03-02",
      }),
    ).toBeTruthy();
    await user.click(
      screen.getByRole("button", {
        name: "restore journal entry 2026-03-02",
      }),
    );
    expect(await screen.findByText("entry restored.")).toBeTruthy();
    expect(restoreAttempts).toBe(2);

    // Purge failure keeps the entry in history and its confirmation open.
    const purgeButton = screen.getByRole("button", {
      name: "remove from database: journal entry 2026-03-01",
    });
    await user.click(purgeButton);
    await user.click(screen.getByRole("button", { name: "confirm removal" }));
    expect(
      await screen.findByText("the entry could not be removed. try again."),
    ).toBeTruthy();
    expect(
      screen.getByRole("button", { name: "confirm removal" }),
    ).toBeTruthy();
    expect(
      screen.getByText(
        "remove this entry and all its revisions from this database? this cannot be undone here. restoring an earlier backup may bring them back.",
      ),
    ).toBeTruthy();
    expect(document.activeElement).toBe(
      document.getElementById(`board-journal-remove-confirm-${toDelete.id}`),
    );
    await user.click(screen.getByRole("button", { name: "confirm removal" }));
    expect(
      await screen.findByText("entry removed from this database."),
    ).toBeTruthy();
    expect(purgeAttempts).toBe(2);
  });

  it("has no axe violations across journal loading, empty, error, saved, and delete states", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "song-a" })],
    });
    const originalGetJournal = adapter.getJournal.bind(adapter);
    let journalCalls = 0;
    let rejectFirst!: (error: unknown) => void;
    adapter.getJournal = async (projectFileId: string) => {
      journalCalls += 1;
      if (journalCalls === 1) {
        return new Promise((_, reject) => {
          rejectFirst = reject;
        });
      }
      if (journalCalls === 2) {
        return {
          entries: [],
          totalEntries: 0,
          truncated: false,
          deletedEntries: [],
          deletedTotalEntries: 0,
          deletedTruncated: false,
        };
      }
      return originalGetJournal(projectFileId);
    };
    const view = renderBoard(adapter);
    await screen.findByRole("heading", { name: "song-a.flp" });
    await user.click(screen.getByRole("button", { name: "journal" }));
    expect(await screen.findByText("loading journal…")).toBeTruthy();
    expect(
      (
        await axe.run(view.container, {
          rules: { "color-contrast": { enabled: false } },
        })
      ).violations,
    ).toEqual([]);

    await act(async () => {
      rejectFirst(new Error("journal failed"));
      await Promise.resolve();
    });
    expect(
      await screen.findByText("the journal could not be loaded."),
    ).toBeTruthy();
    expect(
      (
        await axe.run(view.container, {
          rules: { "color-contrast": { enabled: false } },
        })
      ).violations,
    ).toEqual([]);

    await user.click(screen.getByRole("button", { name: "try again" }));
    expect(await screen.findByText("no journal entries yet.")).toBeTruthy();
    expect(
      (
        await axe.run(view.container, {
          rules: { "color-contrast": { enabled: false } },
        })
      ).violations,
    ).toEqual([]);

    await user.type(screen.getByLabelText("entry"), "Saved entry.");
    await user.click(screen.getByRole("button", { name: "add entry" }));
    expect(await screen.findByText("Saved entry.")).toBeTruthy();
    expect(
      (
        await axe.run(view.container, {
          rules: { "color-contrast": { enabled: false } },
        })
      ).violations,
    ).toEqual([]);

    const today = new Date().toISOString().slice(0, 10);
    await user.click(
      screen.getByRole("button", {
        name: `delete journal entry ${today}`,
      }),
    );
    expect(
      await screen.findByText(
        "move this entry to history? you can restore it later.",
      ),
    ).toBeTruthy();
    expect(
      (
        await axe.run(view.container, {
          rules: { "color-contrast": { enabled: false } },
        })
      ).violations,
    ).toEqual([]);

    await user.click(screen.getByRole("button", { name: "confirm delete" }));
    expect(await screen.findByText("entry moved to history.")).toBeTruthy();
    expect(
      (
        await axe.run(view.container, {
          rules: { "color-contrast": { enabled: false } },
        })
      ).violations,
    ).toEqual([]);
    view.unmount();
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

      await user.click(screen.getByRole("button", { name: "tasks" }));
      expect(await screen.findByText("no tasks yet.")).toBeTruthy();

      await user.type(
        screen.getByLabelText("new task title"),
        "Tighten low end",
      );
      await user.type(screen.getByLabelText("notes (optional)"), "Cut at 40Hz");
      await user.click(screen.getByRole("button", { name: "add task" }));
      expect(await screen.findByText("0 of 1 done")).toBeTruthy();
      expect(screen.getByText("Tighten low end")).toBeTruthy();
      expect(screen.getByRole("button", { name: "hide tasks" })).toBeTruthy();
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

      await user.click(screen.getByRole("button", { name: "tasks" }));
      expect(await screen.findByText("0 of 2 done")).toBeTruthy();

      await user.click(screen.getByRole("checkbox", { name: "First" }));
      expect(await screen.findByText("1 of 2 done")).toBeTruthy();
      const taskStatus = screen.getByText('"First" done.');
      expect(taskStatus.getAttribute("role")).toBe("status");
      expect(taskStatus.getAttribute("aria-atomic")).toBe("true");

      const order = () =>
        screen
          .getAllByRole("checkbox")
          .map((box) => box.id)
          .filter((id) => id.startsWith("board-task-check-"));
      expect(order()[0]).toContain("task-song-a-0");
      await user.click(screen.getByRole("button", { name: "move First down" }));
      expect(await screen.findByText('"First" moved down.')).toBe(taskStatus);
      expect(order()[0]).toContain("task-song-a-1");
      expect(order()[1]).toContain("task-song-a-0");
      expect(
        screen.getByRole("button", { name: "move Second up" }),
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

      await user.click(screen.getByRole("button", { name: "tasks" }));
      await screen.findByText("Draft");
      expect(screen.getByText("due 2023-11-14")).toBeTruthy();

      await user.click(screen.getByRole("button", { name: "edit" }));
      await user.clear(screen.getByLabelText("task title"));
      await user.type(screen.getByLabelText("task title"), "Draft v2");
      await user.clear(screen.getByLabelText("task notes"));
      await user.click(screen.getByRole("button", { name: "save task" }));
      expect(await screen.findByText('"Draft v2" saved.')).toBeTruthy();
      expect(screen.queryByText("Old")).toBeNull();

      await user.click(screen.getByRole("button", { name: "delete" }));
      expect(
        screen.getByRole("button", { name: "confirm delete" }),
      ).toBeTruthy();
      await user.click(screen.getByRole("button", { name: "confirm delete" }));
      expect(await screen.findByText("task deleted.")).toBeTruthy();
      expect(await screen.findByText("no tasks yet.")).toBeTruthy();
      expect(adapter.calls.deleteProjectTask).toBe(1);
    });

    it("announces task edit failures in the existing alert and allows retry", async () => {
      const user = userEvent.setup();
      const adapter = createFakeBoardAdapter({
        projects: [makeBoardProject({ projectFileId: "song-a" })],
        tasks: { "song-a": [{ title: "Draft" }] },
      });
      const update = adapter.updateProjectTask.bind(adapter);
      let attempts = 0;
      adapter.updateProjectTask = async (...args) => {
        if (++attempts === 1) throw new Error("save failed");
        return update(...args);
      };
      renderBoard(adapter);
      await screen.findByRole("heading", { name: "song-a.flp" });
      await user.click(screen.getByRole("button", { name: "tasks" }));
      await screen.findByText("Draft");
      const panel = document.querySelector(".board-card__tasks") as HTMLElement;
      const alert = within(panel).getByRole("alert");
      expect(alert.textContent).toBe("");
      await user.click(within(panel).getByRole("button", { name: "edit" }));
      const title = within(panel).getByLabelText("task title");
      await user.clear(title);
      await user.type(title, "Edited draft");
      await user.click(
        within(panel).getByRole("button", { name: "save task" }),
      );
      await waitFor(() =>
        expect(alert.textContent).toBe(
          "the task could not be saved. try again.",
        ),
      );
      expect(title).toHaveProperty("value", "Edited draft");
      await user.click(
        within(panel).getByRole("button", { name: "save task" }),
      );
      expect(
        await within(panel).findByText('"Edited draft" saved.'),
      ).toBeTruthy();
      expect(alert.textContent).toBe("");
    });

    it.each(["add", "complete", "delete"] as const)(
      "shows the current %s failure after an edit failure",
      async (action) => {
        const user = userEvent.setup();
        const adapter = createFakeBoardAdapter({
          projects: [makeBoardProject({ projectFileId: "song-a" })],
          tasks: { "song-a": [{ title: "Draft" }] },
        });
        adapter.updateProjectTask = () =>
          Promise.reject(new Error("edit failed"));
        adapter.addProjectTask = () => Promise.reject(new Error("add failed"));
        adapter.setTaskCompleted = () =>
          Promise.reject(new Error("complete failed"));
        adapter.deleteProjectTask = () =>
          Promise.reject(new Error("delete failed"));
        renderBoard(adapter);
        await screen.findByRole("heading", { name: "song-a.flp" });
        await user.click(screen.getByRole("button", { name: "tasks" }));
        await screen.findByText("Draft");
        const panel = document.querySelector(
          ".board-card__tasks",
        ) as HTMLElement;
        const alert = within(panel).getByRole("alert");
        await user.click(within(panel).getByRole("button", { name: "edit" }));
        await user.click(
          within(panel).getByRole("button", { name: "save task" }),
        );
        await waitFor(() =>
          expect(alert.textContent).toBe(
            "the task could not be saved. try again.",
          ),
        );

        if (action === "add") {
          await user.type(
            within(panel).getByLabelText("new task title"),
            "New task",
          );
          await user.click(
            within(panel).getByRole("button", { name: "add task" }),
          );
        } else if (action === "complete") {
          await user.click(
            within(panel).getByRole("checkbox", { name: "Draft" }),
          );
        } else {
          await user.click(
            within(panel).getByRole("button", { name: "delete" }),
          );
          expect(alert.textContent).toBe("");
          expect(within(panel).queryByLabelText("task title")).toBeNull();
          await user.click(
            within(panel).getByRole("button", { name: "confirm delete" }),
          );
        }
        const expected = {
          add: "the task could not be added. try again.",
          complete: "the task could not be updated. try again.",
          delete: "the task could not be deleted. try again.",
        };
        await waitFor(() => expect(alert.textContent).toBe(expected[action]));
      },
    );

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

      await user.click(screen.getByRole("button", { name: "tasks" }));
      const tasksPanel = document.querySelector(
        ".board-card__tasks",
      ) as HTMLElement;
      const loadAlert = within(tasksPanel).getByRole("alert");
      expect(
        await screen.findByText("the checklist could not be loaded."),
      ).toBeTruthy();
      expect(within(tasksPanel).getByRole("alert")).toBe(loadAlert);
      await user.click(screen.getByRole("button", { name: "try again" }));
      expect(await screen.findByText("no tasks yet.")).toBeTruthy();
      expect(within(tasksPanel).getByRole("alert")).toBe(loadAlert);
      expect(loadAlert.textContent).toBe("");

      await user.type(screen.getByLabelText("new task title"), "Kept draft");
      await user.click(screen.getByRole("button", { name: "add task" }));
      expect(
        await screen.findByText("the task could not be added. try again."),
      ).toBeTruthy();
      expect(screen.getByLabelText("new task title")).toHaveProperty(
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
            { title: "done", completedAtMs: 1_700_000_000_000 },
            { title: "Open", dueDateMs: Date.parse("2026-12-20T00:00:00Z") },
          ],
        },
      });
      const view = renderBoard(adapter);
      await screen.findByRole("heading", { name: "song-a.flp" });
      await user.click(screen.getByRole("button", { name: "tasks" }));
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
    await screen.findByRole("heading", { name: "production board" });
    expect(
      screen.getByLabelText("progress not set").querySelector(".scale-index"),
    ).toBeNull();
    expect(screen.getByText("not set")).toBeTruthy();
    for (const percent of [0, 43, 100]) {
      const scale = screen
        .getByLabelText(`progress ${percent} percent`)
        .querySelector<HTMLElement>(".progress-scale");
      expect(scale?.style.getPropertyValue("--reading")).toBe(percent + "%");
      expect(scale?.querySelector(".scale-index")).toBeTruthy();
    }
    expect(screen.getByLabelText("progress 0 percent")).toBeTruthy();
    expect(
      within(screen.getByLabelText("progress 0 percent")).getByText("0%"),
    ).toBeTruthy();
    expect(screen.getByLabelText("progress 43 percent")).toBeTruthy();
    expect(
      within(screen.getByLabelText("progress 43 percent")).getByText("43%"),
    ).toBeTruthy();
    expect(screen.getByLabelText("progress 100 percent")).toBeTruthy();
    expect(
      within(screen.getByLabelText("progress 100 percent")).getByText("100%"),
    ).toBeTruthy();
  });

  it("shows the move and progress editors directly on the card", async () => {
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
      screen.queryByText("edit project", { selector: "summary" }),
    ).toBeNull();
    const move = await screen.findByLabelText("move Song A.flp to stage");
    expect(move).toBeTruthy();
    expect(
      screen.getByLabelText("progress for Song A.flp, 0 to 100"),
    ).toBeTruthy();
  });

  it("disambiguates duplicate stage names across lanes, filters, shortcuts, moves and announcements", async () => {
    const user = userEvent.setup();
    const base = await createFakeBoardAdapter().getBoard();
    const adapter = createFakeBoardAdapter({
      stages: [
        ...base.stages,
        {
          id: "ws_review_a",
          name: "Review",
          rankKey: 5,
          builtInKey: null,
          isTerminal: false,
        },
        {
          id: "ws_review_b",
          name: "Review",
          rankKey: 6,
          builtInKey: null,
          isTerminal: false,
        },
      ],
      projects: [
        makeBoardProject({
          projectFileId: "song-a",
          fileName: "Song A.flp",
          relativePath: "Song A.flp",
          stageId: "ws_review_a",
        }),
      ],
    });
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "production board" });

    expect(
      await screen.findByRole("heading", { name: "Review (stage 6)" }),
    ).toBeTruthy();
    expect(
      screen.getByRole("heading", { name: "Review (stage 7)" }),
    ).toBeTruthy();
    const nav = screen.getByRole("navigation", { name: "stage shortcuts" });
    expect(
      within(nav).getByRole("button", { name: "Review (stage 6)" }),
    ).toBeTruthy();
    expect(
      within(nav).getByRole("button", { name: "Review (stage 7)" }),
    ).toBeTruthy();
    await user.click(screen.getByLabelText("stage"));
    expect(
      screen.getByRole("option", {
        name: "Review (stage 6)",
      }),
    ).toBeTruthy();
    await user.keyboard("{Escape}");
    await user.click(screen.getByLabelText("move Song A.flp to stage"));
    expect(
      screen.getByRole("option", { name: "Review (stage 7)" }),
    ).toBeTruthy();
    expect(
      screen.getByLabelText("1 projects in Review (stage 6)"),
    ).toBeTruthy();

    await user.click(
      screen.getByRole("button", { name: "advance to Review (stage 7)" }),
    );
    expect(
      await screen.findByText("Song A.flp moved to Review (stage 7)."),
    ).toBeTruthy();
    expect(await adapter.getBoard()).toMatchObject({
      projects: [{ stageId: "ws_review_b" }],
    });
  });

  it("jumps from a stage shortcut to its heading without changing the hash", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "song-a" })],
    });
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "production board" });
    const jump = screen.getByText("Jump to");
    await user.click(jump);
    await user.keyboard("{Escape}");
    expect(jump.closest("details")?.open).toBe(false);
    expect(document.activeElement).toBe(jump);
    await user.click(jump);
    const nav = screen.getByRole("navigation", { name: "stage shortcuts" });
    for (const name of ["Idea", "Sketch", "Arrangement", "Mix", "Finalized"]) {
      expect(within(nav).getByRole("button", { name })).toBeTruthy();
    }
    expect(window.location.hash).toBe("");
    await user.click(within(nav).getByRole("button", { name: "Mix" }));
    expect(document.activeElement?.id).toBe("board-column-ws_mix");
    expect(jump.closest("details")?.open).toBe(false);
    expect(window.location.hash).toBe("");
  });

  it("collapses terminal and successor-less lanes to one open project link", async () => {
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
    // mid-row, and a last nonterminal lane without a successor also shows
    // the single open-project destination instead of advancing to itself.
    const links = screen.getAllByRole("link", { name: "open project" });
    expect(links).toHaveLength(2);
    expect(links[0]?.getAttribute("href")).toBe(
      "/project/done?location=location-done",
    );
    expect(links[1]?.getAttribute("href")).toBe(
      "/project/mixing?location=location-mixing",
    );
    for (const link of links) {
      expect(link.getAttribute("data-board-action")).not.toBeNull();
      expect(link.getAttribute("data-board-open-location")).not.toBeNull();
    }
    expect(screen.queryByRole("link", { name: "open library" })).toBeNull();
    expect(screen.queryByRole("button", { name: /advance to/i })).toBeNull();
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
    await chooseOption(
      user,
      screen.getByLabelText("move Song A.flp to stage"),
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
    expect(within(card).getByText("missing")).toBeTruthy();
    expect(within(card).getByTitle("— BPM · FL —")).toBeTruthy();
    expect(within(card).queryByText(/in Sketch/)).toBeNull();
    expect(within(card).getByLabelText("move Gone.flp to stage")).toBeTruthy();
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
      matchedProjects: 101,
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
      matchedProjects: 101,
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
      getProjectNoteHistory: () => Promise.reject(new Error("not used")),
      restoreProjectNoteRevision: () => Promise.reject(new Error("not used")),
      getJournal: () => Promise.reject(new Error("not used")),
      createJournalEntry: () => Promise.reject(new Error("not used")),
      updateJournalEntry: () => Promise.reject(new Error("not used")),
      getJournalHistory: () => Promise.reject(new Error("not used")),
      deleteJournalEntry: () => Promise.reject(new Error("not used")),
      restoreJournalEntry: () => Promise.reject(new Error("not used")),
      purgeJournalEntry: () => Promise.reject(new Error("not used")),
      removeJournalRevision: () => Promise.reject(new Error("not used")),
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
      setProjectArchived: () => Promise.reject(new Error("not used")),
    };
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "Gamma.flp" });
    expect(screen.getByText(/100 per stage on load/)).toBeTruthy();
    await chooseOption(
      user,
      screen.getByLabelText("move Gamma.flp to stage"),
      "ws_sketch",
    );
    await waitFor(() => expect(reads).toBe(2));
    const ideaSection = screen
      .getByRole("heading", { name: "Idea" })
      .closest("section") as HTMLElement;
    expect(ideaSection.textContent).toContain("no cards listed here");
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
      matchedProjects: 1,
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
      getProjectNoteHistory: () => Promise.reject(new Error("not used")),
      restoreProjectNoteRevision: () => Promise.reject(new Error("not used")),
      getJournal: () => Promise.reject(new Error("not used")),
      createJournalEntry: () => Promise.reject(new Error("not used")),
      updateJournalEntry: () => Promise.reject(new Error("not used")),
      getJournalHistory: () => Promise.reject(new Error("not used")),
      deleteJournalEntry: () => Promise.reject(new Error("not used")),
      restoreJournalEntry: () => Promise.reject(new Error("not used")),
      purgeJournalEntry: () => Promise.reject(new Error("not used")),
      removeJournalRevision: () => Promise.reject(new Error("not used")),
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
      setProjectArchived: () => Promise.reject(new Error("not used")),
    };
    renderBoard(adapter);
    await screen.findByRole("heading", { name: "Gamma.flp" });
    await chooseOption(
      user,
      screen.getByLabelText("move Gamma.flp to stage"),
      "ws_sketch",
    );
    await screen.findByText("Gamma.flp moved to Sketch.");
    await waitFor(() => expect(reads).toBe(2));
    expect(
      await screen.findByText(/refresh failed\. showing board from/),
    ).toBeTruthy();
    const sketchSection = screen
      .getByRole("heading", { name: "Sketch" })
      .closest("section") as HTMLElement;
    expect(
      within(sketchSection).getByRole("heading", { name: "Gamma.flp" }),
    ).toBeTruthy();
    expect(screen.getByRole("button", { name: "refresh board" })).toBeTruthy();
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
      name: "advance to Sketch",
    });
    advance.focus();
    await user.click(advance);
    expect(await screen.findByText("moving…")).toBeTruthy();
    // The user tabs to search while the move is still pending.
    screen.getByLabelText("find a project").focus();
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
      name: "advance to Sketch",
    });
    advance.focus();
    await user.click(advance);
    expect(
      await screen.findByText(
        "the board service is unavailable. your move was reverted. try again.",
      ),
    ).toBeTruthy();
    // The optimistic lane change remounts the card, so rollback resolves
    // the initiating action's current incarnation in the original lane.
    expect(document.activeElement?.getAttribute("data-board-action")).toBe(
      "location-song-a",
    );
    expect(document.activeElement?.textContent).toMatch(/advance to Sketch/);
  });

  it("restores focus to the single open project key after advancing into a terminal stage", async () => {
    const user = userEvent.setup();
    let resolveMove!: (value: BoardProject) => void;
    const project = makeBoardProject({
      projectFileId: "finale",
      fileName: "Finale.flp",
      relativePath: "Finale.flp",
      stageId: "ws_mix",
    });
    let currentStage = "ws_mix";
    const base = createFakeBoardAdapter({ projects: [project] });
    const adapter = {
      ...base,
      getBoard: async () => {
        const data = await base.getBoard();
        return {
          ...data,
          projects: data.projects.map((item) => ({
            ...item,
            stageId: currentStage,
          })),
        };
      },
      setStage: () =>
        new Promise<BoardProject>((resolve) => {
          resolveMove = resolve;
        }),
    };
    renderBoard(adapter);
    const advance = await screen.findByRole("button", {
      name: "advance to Finalized",
    });
    advance.focus();
    await user.click(advance);
    // The optimistic move lands the card in the terminal lane, where the
    // advance key is already replaced by the single open project key.
    expect(
      await screen.findByRole("link", { name: "open project" }),
    ).toBeTruthy();
    act(() => {
      currentStage = "ws_finished";
      resolveMove({ ...project, stageId: "ws_finished" });
    });
    expect(
      await screen.findByText("Finale.flp moved to Finalized."),
    ).toBeTruthy();
    // The advance key is gone in the terminal stage; its single full-width
    // open project replacement carries the board-action focus hook.
    await waitFor(() =>
      expect(document.activeElement?.getAttribute("data-board-action")).toBe(
        "location-finale",
      ),
    );
    expect(document.activeElement?.textContent).toBe("open project");
    expect(screen.getAllByRole("link", { name: "open project" })).toHaveLength(
      1,
    );
    expect(screen.queryByRole("button", { name: /advance to/i })).toBeNull();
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
      name: "advance to Sketch",
    });
    await user.click(advance);
    // The optimistic lane change remounts the card, so resolve the
    // pending action's current incarnation in the destination lane.
    const moving = await screen.findByRole("button", { name: "moving…" });
    expect(moving).toHaveProperty("disabled", true);
    expect(screen.getByLabelText("move Song A.flp to stage")).toHaveProperty(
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
    await screen.findByRole("heading", { name: "production board" });
    expect(screen.getByText("no completed scan yet")).toBeTruthy();
    act(() => adapter.triggerScanCompleted());
    expect(await screen.findByText("updating board…")).toBeTruthy();
    expect(screen.queryByRole("button", { name: "refresh board" })).toBeNull();
  });

  it("shows labeled board and Scan times with partial folder coverage", async () => {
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
    await screen.findByText("newer scan");
    // Distinct instants that print alike at second precision show
    // milliseconds on both sides.
    expect(screen.getByText(/14:08:10.123 UTC/)).toBeTruthy();
    expect(screen.getByText(/14:08:10.456 UTC/)).toBeTruthy();
    expect(screen.getByText("0 of 3 folders scanned")).toBeTruthy();
    expect(screen.getByRole("button", { name: "refresh board" })).toBeTruthy();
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
      name: "refresh board",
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
      name: "no projects on the board yet",
    });
    expect(
      screen.getByText(
        (_, element) =>
          element?.tagName === "P" &&
          (element.textContent ?? "").includes(
            "add and scan a folder. new projects start in Idea.",
          ),
      ),
    ).toBeTruthy();
    expect(screen.queryByText(/discover projects/)).toBeNull();
    expect(screen.getByText("no completed scan yet")).toBeTruthy();
    const links = screen.getAllByRole("link");
    expect(links.map((link) => link.textContent)).toEqual([
      "manage folders",
      "open library",
    ]);
    expect(links[0]?.classList.contains("inline-action--primary")).toBe(true);
    expect(links[1]?.classList.contains("inline-action--primary")).toBe(false);
    const callsBefore = adapter.calls.getBoard;
    await user.click(screen.getByRole("button", { name: "refresh board" }));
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
      name: "no projects on the board yet",
    });
    expect(
      screen.getByText(
        (_, element) =>
          element?.tagName === "P" &&
          (element.textContent ?? "").includes(
            "add and scan a folder. new projects start in Intake.",
          ),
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
      name: "no projects on the board yet",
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
    await screen.findByRole("heading", { name: "production board" });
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
      name: "open project",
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
    await screen.findByRole("heading", { name: "production board" });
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
        "the board service is unavailable. your move was reverted. try again.",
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
    await screen.findByRole("heading", { name: "production board" });
    expect(adapter.calls.getBoard).toBe(1);
    expect(screen.getAllByLabelText("progress 10 percent")).toHaveLength(2);
    for (const meter of screen.getAllByLabelText("progress 10 percent")) {
      expect(within(meter).getByText("10%")).toBeTruthy();
    }
    const input = screen.getAllByLabelText(
      "progress for Song.flp, 0 to 100",
    )[0] as HTMLInputElement;
    const card = input.closest("li") as HTMLElement;
    await user.clear(input);
    await user.type(input, "75");
    await user.click(within(card).getByRole("button", { name: "save" }));
    expect(
      await screen.findByText("Song.flp progress set to 75 percent."),
    ).toBeTruthy();
    await waitFor(() => expect(adapter.calls.getBoard).toBe(2));
    expect(screen.getAllByLabelText("progress 75 percent")).toHaveLength(2);
    for (const meter of screen.getAllByLabelText("progress 75 percent")) {
      expect(within(meter).getByText("75%")).toBeTruthy();
    }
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

describe("Board disclosure references", () => {
  it("keeps alias targets unique and reads panels only after opening", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "shared",
          locationId: "loc-a",
          fileName: "Song.flp",
        }),
        makeBoardProject({
          projectFileId: "shared",
          locationId: "loc-b",
          fileName: "Song.flp",
        }),
      ],
    });
    await adapter.createJournalEntry(
      "shared",
      Date.parse("2026-01-01T00:00:00Z"),
      "Entry.",
    );
    renderBoard(adapter);
    await screen.findAllByRole("heading", { name: "Song.flp" });
    expect(adapter.calls.getProjectNote).toBe(0);
    expect(adapter.calls.getJournal).toBe(0);
    expect(adapter.calls.getTimeline).toBe(0);
    expect(adapter.calls.getProjectNoteHistory).toBe(0);
    expect(adapter.calls.getJournalHistory).toBe(0);
    const cards = ["loc-a", "loc-b"].map(
      (id) =>
        document
          .querySelector(`[data-board-action="${id}"]`)
          ?.closest("li") as HTMLElement,
    );
    const checkPair = async (name: string) => {
      const buttons = cards.map((card) =>
        within(card).getByRole("button", { name }),
      );
      for (const button of buttons) {
        expect(button.getAttribute("aria-expanded")).toBe("false");
        expect(button.getAttribute("aria-controls")).toBeNull();
        await user.click(button);
        expect(document.activeElement).toBe(button);
        expect(button.getAttribute("aria-expanded")).toBe("true");
      }
      const ids = buttons.map(
        (button) => button.getAttribute("aria-controls") as string,
      );
      expect(new Set(ids).size).toBe(2);
      ids.forEach((id) => expect(document.getElementById(id)).toBeTruthy());
      await user.click(buttons[0]!);
      expect(buttons[0]!.getAttribute("aria-controls")).toBeNull();
      expect(document.activeElement).toBe(buttons[0]);
      await user.click(buttons[0]!);
      expect(buttons[0]!.getAttribute("aria-controls")).toBe(ids[0]);
    };
    await checkPair("project note");
    await screen.findAllByRole("button", { name: "note history" });
    await checkPair("note history");
    await checkPair("journal");
    await screen.findAllByRole("button", {
      name: "history for journal entry 2026-01-01",
    });
    await checkPair("history for journal entry 2026-01-01");
    await checkPair("tasks");
  });
});
