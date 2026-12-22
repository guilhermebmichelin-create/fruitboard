import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import axe from "axe-core";
import {
  MemoryRouter,
  Route,
  Routes,
  useLocation,
  useNavigate,
} from "react-router";
import { describe, expect, it, vi } from "vitest";
import { createFakeBoardAdapter, makeBoardProject } from "../board/fake";
import type {
  BoardAdapter,
  BoardFreshness,
  BoardProject,
  ProjectDetailData,
} from "../board/contracts";
import { LibraryAdapterError } from "../library/contracts";
import type {
  LibraryScanAdapter,
  PublishedFileLocation,
  ScanStatus,
} from "../library/contracts";
import { createFakeLibraryScanAdapter } from "../library/fake";
import type { ProjectDetails } from "../library/projectDetails";
import { savedDetails } from "../library/projectDetails.fixture";
import type { SampleCheckRequest } from "../library/samplePresence";
import { ProjectDetailPage } from "./ProjectDetailPage";

type Deferred<T> = {
  readonly promise: Promise<T>;
  readonly resolve: (value: T) => void;
  readonly reject: (error: unknown) => void;
};

function deferred<T>(): Deferred<T> {
  let resolve!: (value: T) => void;
  let reject!: (error: unknown) => void;
  const promise = new Promise<T>((nextResolve, nextReject) => {
    resolve = nextResolve;
    reject = nextReject;
  });
  return { promise, resolve, reject };
}

function makeStatus(rootId: string, enabled = true): ScanStatus {
  return {
    root: {
      id: rootId,
      displayName: "Projects",
      canonicalPath: `C:\\Synthetic\\${rootId}`,
      availability: "available",
      enabled,
      mode: "localNtfs",
      lastErrorCode: null,
      mediaReadGranted: false,
      mediaReadGrantedAtMs: null,
    },
    state: "completed",
    jobId: "job-1",
    runId: "run-1",
    cancellationRequested: false,
    retryAvailable: false,
    counters: { filesObserved: 1, directoriesVisited: 1, totalFiles: 1 },
    lastSuccessfulScanAt: "2026-01-02T00:00:00Z",
    lastOutcomeAt: "2026-01-02T00:00:00Z",
    errorCode: null,
  };
}

function defaultDetailsFor(
  record: Pick<
    PublishedFileLocation,
    "rootId" | "locationId" | "byteSize" | "modifiedAt"
  >,
  details: Partial<ReturnType<typeof savedDetails>> | null | undefined,
  tempo?: string,
): ReturnType<typeof savedDetails> {
  const base = savedDetails();
  const facts = base.facts.map((fact) =>
    tempo !== undefined && fact.key === "baseTempoBpm"
      ? { ...fact, value: tempo }
      : fact,
  );
  return {
    ...base,
    facts,
    rootId: record.rootId,
    locationId: record.locationId,
    pluginReferences: {
      coverage: "top-level-saved-references" as const,
      items: [
        {
          position: 1,
          name: { status: "extracted" as const, value: "FLEX" },
          className: { status: "extracted" as const, value: "FLEX" },
          vendor: {
            status: "unavailable" as const,
            value: null,
            reason: "PLUGIN_VENDOR_NOT_STORED" as const,
          },
        },
      ],
    },
    sampleReferences: [
      { position: 1, status: "extracted" as const, value: "kick.wav" },
      { position: 2, status: "unavailable" as const, value: null },
      { position: 3, status: "unavailable" as const, value: null },
    ],
    ...(details ?? {}),
  };
}

function createLibraryAdapter({
  details,
  detailsFor,
  scanStatuses,
  checkSavedSamples,
  cancelSampleCheck,
}: {
  readonly details?:
    Partial<ReturnType<typeof savedDetails>> | null | undefined;
  readonly detailsFor?:
    | ((
        record: Pick<
          PublishedFileLocation,
          "rootId" | "locationId" | "byteSize" | "modifiedAt"
        >,
      ) => Promise<ProjectDetails>)
    | undefined;
  readonly scanStatuses?: (() => Promise<readonly ScanStatus[]>) | undefined;
  readonly checkSavedSamples?: LibraryScanAdapter["checkSavedSamples"];
  readonly cancelSampleCheck?: LibraryScanAdapter["cancelSampleCheck"];
} = {}) {
  return {
    ...createFakeLibraryScanAdapter(),
    getProjectDetails: vi.fn(
      (
        record: Pick<
          PublishedFileLocation,
          "rootId" | "locationId" | "byteSize" | "modifiedAt"
        >,
      ) =>
        detailsFor
          ? detailsFor(record)
          : Promise.resolve(defaultDetailsFor(record, details)),
    ),
    openInFlStudio: vi.fn(() =>
      Promise.resolve({ action: "flStudio" as const }),
    ),
    openContainingFolder: vi.fn(() =>
      Promise.resolve({ action: "containingFolder" as const }),
    ),
    listScanStatuses: vi.fn(() =>
      scanStatuses ? scanStatuses() : Promise.resolve([makeStatus("root-1")]),
    ),
    ...(checkSavedSamples === undefined ? {} : { checkSavedSamples }),
    ...(cancelSampleCheck === undefined ? {} : { cancelSampleCheck }),
  };
}

function renderDetail({
  boardProjects,
  boardAdapter: boardAdapterOverride,
  details,
  detailsFor,
  scanStatuses,
  checkSavedSamples,
  cancelSampleCheck,
  projectId = "song-1",
  initialEntry,
  locationId,
}: {
  readonly boardProjects?: readonly BoardProject[];
  readonly boardAdapter?: BoardAdapter;
  readonly details?: Partial<ReturnType<typeof savedDetails>> | null;
  readonly detailsFor?:
    | ((
        record: Pick<
          PublishedFileLocation,
          "rootId" | "locationId" | "byteSize" | "modifiedAt"
        >,
      ) => Promise<ProjectDetails>)
    | undefined;
  readonly scanStatuses?: (() => Promise<readonly ScanStatus[]>) | undefined;
  readonly checkSavedSamples?: LibraryScanAdapter["checkSavedSamples"];
  readonly cancelSampleCheck?: LibraryScanAdapter["cancelSampleCheck"];
  readonly projectId?: string;
  readonly initialEntry?: string;
  readonly locationId?: string;
} = {}) {
  const projects = boardProjects ?? [
    makeBoardProject({
      projectFileId: "song-1",
      fileName: "Glass take 7.flp",
      stageId: "ws_arrangement",
      progressPercent: 43,
      bpm: 128,
      flTimeMs: "11520000",
    }),
  ];
  const boardAdapter =
    boardAdapterOverride ??
    createFakeBoardAdapter({
      projects,
      notes: {
        "song-1": { title: "Bridge lift", body: "Try minor lift" },
      },
    });
  const libraryAdapter = createLibraryAdapter({
    details,
    detailsFor,
    scanStatuses,
    checkSavedSamples,
    cancelSampleCheck,
  });
  let navigateFn: ReturnType<typeof useNavigate> | null = null;
  function NavigationProbe() {
    navigateFn = useNavigate();
    const location = useLocation();
    return (
      <div data-testid="test-location">
        {location.pathname}
        {location.search}
      </div>
    );
  }
  const entry =
    initialEntry ??
    `/project/${projectId}${
      locationId === undefined
        ? ""
        : `?location=${encodeURIComponent(locationId)}`
    }`;
  const view = render(
    <MemoryRouter initialEntries={[entry]}>
      <main>
        <NavigationProbe />
        <Routes>
          <Route
            element={
              <ProjectDetailPage
                boardAdapter={boardAdapter}
                libraryAdapter={libraryAdapter as never}
              />
            }
            path="/project/:projectId"
          />
        </Routes>
      </main>
    </MemoryRouter>,
  );
  return {
    boardAdapter,
    libraryAdapter,
    unmount: view.unmount,
    go: (to: string) => {
      act(() => {
        void navigateFn?.(to);
      });
    },
  };
}

function sectionFor(name: string): HTMLElement {
  const heading = screen.getByRole("heading", { name: new RegExp(name) });
  const section = heading.closest("section");
  if (section === null) throw new Error(`missing section ${name}`);
  return section;
}

describe("ProjectDetailPage", () => {
  it("renders the five sections with safe open actions and English stage names", async () => {
    const user = userEvent.setup();
    const { libraryAdapter } = renderDetail({
      details: {
        pluginReferences: {
          coverage: "top-level-saved-references",
          items: [
            {
              position: 1,
              name: { status: "extracted", value: "FLEX" },
              className: { status: "extracted", value: "FLEX" },
              vendor: {
                status: "unavailable",
                value: null,
                reason: "PLUGIN_VENDOR_NOT_STORED",
              },
            },
          ],
        },
        sampleReferences: [
          { position: 1, status: "extracted", value: "kick.wav" },
          { position: 2, status: "unavailable", value: null },
          { position: 3, status: "unavailable", value: null },
        ],
      } as never,
    });

    expect(
      await screen.findByRole("heading", { name: "Glass take 7.flp" }),
    ).toBeTruthy();
    expect(screen.getByText("03")).toBeTruthy();
    expect(screen.getAllByText(/Arrangement/).length).toBeGreaterThan(0);
    expect(screen.getByText(/current file:/)).toBeTruthy();
    const openButton = screen.getByRole("button", {
      name: "open in FL Studio Glass take 7.flp",
    });
    expect(openButton).toBeTruthy();
    await waitFor(() => expect(openButton).toHaveProperty("disabled", false));
    await user.click(openButton);
    expect(libraryAdapter.openInFlStudio).toHaveBeenCalledWith({
      rootId: "root-1",
      locationId: "location-song-1",
      byteSize: "1024",
      modifiedAt: "2026-01-02T00:00:00Z",
    });
    expect(
      await screen.findByText("FL Studio is opening the project."),
    ).toBeTruthy();

    for (const title of [
      "metadata",
      "versions",
      "dependencies",
      "exports",
      "tasks",
      "timeline",
    ]) {
      expect(
        screen.getByRole("heading", { name: new RegExp(title) }),
      ).toBeTruthy();
    }
    expect(await screen.findByText(/120 BPM/)).toBeTruthy();
    expect(
      screen.getByText(/Fruitboard has not checked plugin installation/),
    ).toBeTruthy();
    expect(await screen.findByText("no tasks yet")).toBeTruthy();
    expect(await screen.findByText("nothing recorded yet")).toBeTruthy();
    expect(
      within(sectionFor("timeline")).getByRole("slider", {
        name: "Pattern position in ticks",
      }),
    ).toBeTruthy();
    expect(screen.getByText("Bridge lift")).toBeTruthy();
    expect(screen.getByText("Try minor lift")).toBeTruthy();
    // Progress meter vocabulary matches the Board.
    expect(
      screen.getByRole("img", { name: "progress 43 percent" }),
    ).toBeTruthy();
  });

  it("shows the FL Studio version picker on the project detail page", async () => {
    const user = userEvent.setup();
    const { libraryAdapter } = renderDetail();
    const getFlStudioVersions = vi.fn().mockResolvedValue({
      versions: [
        { id: "fls-0000000000000001", name: "FL Studio 2026" },
        { id: "fls-0000000000000002", name: "FL Studio 2025" },
      ],
      lastSelectedVersionId: "fls-0000000000000001",
    });
    const openInFlStudioVersion = vi
      .fn()
      .mockResolvedValue({ action: "flStudio" as const });
    Object.assign(libraryAdapter, {
      getFlStudioVersions,
      openInFlStudioVersion,
    });

    const openButton = await screen.findByRole("button", {
      name: "open in FL Studio Glass take 7.flp",
    });
    await waitFor(() => expect(openButton).toHaveProperty("disabled", false));
    await user.click(openButton);
    await screen.findByRole("dialog", { name: "Choose FL Studio version" });
    expect(
      screen.getByRole("radio", { name: "FL Studio 2026" }),
    ).toHaveProperty("checked", true);
    await user.click(screen.getByRole("radio", { name: "FL Studio 2025" }));
    await user.click(screen.getByRole("button", { name: "Open project" }));
    expect(openInFlStudioVersion).toHaveBeenCalledWith(
      {
        rootId: "root-1",
        locationId: "location-song-1",
        byteSize: "1024",
        modifiedAt: "2026-01-02T00:00:00Z",
      },
      "fls-0000000000000002",
    );
    expect(
      await screen.findByText("FL Studio is opening the project."),
    ).toBeTruthy();
  });

  it("shows a missing file as populated-with-missing and disables open actions", async () => {
    renderDetail({
      boardProjects: [
        makeBoardProject({
          projectFileId: "song-1",
          fileName: "Gone.flp",
          presence: "missing",
        }),
      ],
    });
    expect(
      await screen.findByRole("heading", { name: "Gone.flp" }),
    ).toBeTruthy();
    expect(screen.getByText("file missing")).toBeTruthy();
    expect(
      screen.getByRole("button", {
        name: "open in FL Studio Gone.flp",
      }),
    ).toHaveProperty("disabled", true);
    expect(
      screen.getByText(/the project file is missing, so it cannot be opened/),
    ).toBeTruthy();
  });

  it("renders the whole-view not-found state for unknown ids", async () => {
    renderDetail({ projectId: "nope" });
    expect(
      await screen.findByRole("heading", { name: "project not found" }),
    ).toBeTruthy();
  });

  it("has no axe violations in the populated state", async () => {
    renderDetail();
    await screen.findByText(/120 BPM/);
    expect((await axe.run(document.body)).violations).toEqual([]);
  });

  it("moves the project forward from the header", async () => {
    const user = userEvent.setup();
    const { boardAdapter } = renderDetail();
    await screen.findByRole("heading", { name: "Glass take 7.flp" });
    const advance = screen.getByRole("button", { name: "advance to Mix" });
    // One inline label keeps the button's icon gap out of the sentence.
    expect(advance.firstElementChild?.textContent).toBe("advance to Mix");
    await user.click(advance);
    const detail = await boardAdapter.getProjectDetail!("song-1");
    expect(detail.project.stageId).toBe("ws_mix");
    expect(screen.getAllByText("Mix").length).toBeGreaterThan(0);
  });

  it("disambiguates duplicate stage names in the header, stage fact and advance action", async () => {
    const user = userEvent.setup();
    const base = await createFakeBoardAdapter().getBoard();
    const stages = [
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
    ];
    const project = makeBoardProject({
      projectFileId: "song-1",
      fileName: "Glass take 7.flp",
      stageId: "ws_review_a",
    });
    const boardAdapter = createFakeBoardAdapter({
      stages,
      projects: [project],
      notes: {
        "song-1": { title: "Bridge lift", body: "Try minor lift" },
      },
    });
    renderDetail({ boardAdapter, boardProjects: [project] });
    await screen.findByRole("heading", { name: "Glass take 7.flp" });

    expect(
      document.querySelector(".project-detail-header__stage")?.textContent,
    ).toContain("Review (stage 6)");
    expect(screen.getAllByText("Review (stage 6)").length).toBeGreaterThan(0);
    await user.click(
      screen.getByRole("button", { name: "advance to Review (stage 7)" }),
    );
    expect(
      (await boardAdapter.getProjectDetail!("song-1")).project.stageId,
    ).toBe("ws_review_b");
    expect(
      document.querySelector(".project-detail-header__stage")?.textContent,
    ).toContain("Review (stage 7)");
  });

  it("focuses section headings from the shortcuts without changing the route", async () => {
    const user = userEvent.setup();
    renderDetail();
    await screen.findByRole("heading", { name: "Glass take 7.flp" });
    const nav = screen.getByRole("navigation", { name: "project sections" });
    await user.click(within(nav).getByRole("button", { name: /tasks/ }));
    expect(document.activeElement).toBe(
      screen.getByRole("heading", { name: /tasks/ }),
    );
  });

  it("keys the page so a slow A response never appears after switching to B", async () => {
    const a = makeBoardProject({
      projectFileId: "song-a",
      fileName: "Slow A.flp",
      relativePath: "Slow A.flp",
    });
    const b = makeBoardProject({
      projectFileId: "song-b",
      fileName: "Fast B.flp",
      relativePath: "Fast B.flp",
    });
    const fake = createFakeBoardAdapter({ projects: [a, b] });
    const aDetail = await fake.getProjectDetail!("song-a");
    const bDetail = await fake.getProjectDetail!("song-b");
    const pendingA = deferred<ProjectDetailData>();
    const boardAdapter: BoardAdapter = {
      ...fake,
      getProjectDetail: vi.fn((projectFileId: string) =>
        projectFileId === "song-a"
          ? pendingA.promise
          : Promise.resolve(bDetail),
      ),
    };
    const { go } = renderDetail({
      boardAdapter,
      boardProjects: [a, b],
      projectId: "song-a",
    });
    expect(
      await screen.findByText(/reading project and sections/),
    ).toBeTruthy();
    go("/project/song-b");
    expect(
      await screen.findByRole("heading", { name: "Fast B.flp" }),
    ).toBeTruthy();
    expect(screen.queryByRole("heading", { name: "Slow A.flp" })).toBeNull();
    act(() => pendingA.resolve(aDetail));
    await waitFor(() => {
      expect(screen.queryByRole("heading", { name: "Slow A.flp" })).toBeNull();
    });
    expect(screen.getByRole("heading", { name: "Fast B.flp" })).toBeTruthy();
  });

  it("keeps nothing from a previous project when the next project is missing", async () => {
    const a = makeBoardProject({
      projectFileId: "song-a",
      fileName: "Slow A.flp",
      relativePath: "Slow A.flp",
    });
    const b = makeBoardProject({
      projectFileId: "song-b",
      fileName: "Fast B.flp",
      relativePath: "Fast B.flp",
    });
    const { go } = renderDetail({
      boardProjects: [a, b],
      projectId: "song-a",
    });
    expect(
      await screen.findByRole("heading", { name: "Slow A.flp" }),
    ).toBeTruthy();
    await screen.findByText(/120 BPM/);
    go("/project/missing");
    expect(
      await screen.findByRole("heading", { name: "project not found" }),
    ).toBeTruthy();
    expect(screen.queryByRole("heading", { name: "Slow A.flp" })).toBeNull();
    expect(
      screen.queryByRole("button", {
        name: "open in FL Studio Slow A.flp",
      }),
    ).toBeNull();
    expect(screen.queryByText(/120 BPM/)).toBeNull();
  });

  it("ignores a delayed write started on A after navigating to B", async () => {
    const user = userEvent.setup();
    const a = makeBoardProject({
      projectFileId: "song-a",
      fileName: "Slow A.flp",
      relativePath: "Slow A.flp",
      stageId: "ws_arrangement",
    });
    const b = makeBoardProject({
      projectFileId: "song-b",
      fileName: "Fast B.flp",
      relativePath: "Fast B.flp",
      stageId: "ws_arrangement",
    });
    const fake = createFakeBoardAdapter({ projects: [a, b] });
    const bDetail = await fake.getProjectDetail!("song-b");
    const pendingWrite = deferred<BoardProject>();
    const setStage = vi.fn(() => pendingWrite.promise);
    const boardAdapter: BoardAdapter = {
      ...fake,
      getProjectDetail: vi.fn((projectFileId: string) =>
        projectFileId === "song-b"
          ? Promise.resolve(bDetail)
          : fake.getProjectDetail!(projectFileId),
      ),
      setStage,
    };
    const { go } = renderDetail({
      boardAdapter,
      boardProjects: [a, b],
      projectId: "song-a",
    });
    await screen.findByRole("heading", { name: "Slow A.flp" });
    const advance = screen.getByRole("button", { name: "advance to Mix" });
    await user.click(advance);
    expect(document.activeElement).toBe(advance);
    expect(advance.getAttribute("aria-disabled")).toBe("true");
    expect(screen.getByText("moving...").getAttribute("role")).toBe("status");
    await user.click(advance);
    expect(setStage).toHaveBeenCalledTimes(1);
    expect(setStage).toHaveBeenCalledWith("song-a", "ws_mix");
    go("/project/song-b");
    expect(
      await screen.findByRole("heading", { name: "Fast B.flp" }),
    ).toBeTruthy();
    act(() =>
      pendingWrite.resolve({
        ...a,
        stageId: "ws_mix",
      }),
    );
    await waitFor(() => {
      expect(screen.queryByText("Slow A.flp moved.")).toBeNull();
    });
    expect(screen.getByRole("heading", { name: "Fast B.flp" })).toBeTruthy();
    expect(
      document.querySelector(".project-detail-header__stage")?.textContent,
    ).toContain("Arrangement");
  });

  it.each(["failure", "success"] as const)(
    "keeps a project-wide stage update pending across a location switch (%s)",
    async (outcome) => {
      const user = userEvent.setup();
      const a = makeBoardProject({
        projectFileId: "project-1",
        locationId: "loc-a",
        rootId: "root-1",
        fileName: "A.flp",
        stageId: "ws_arrangement",
      });
      const b = makeBoardProject({
        ...a,
        locationId: "loc-b",
        fileName: "B.flp",
      });
      const pending = deferred<BoardProject>();
      const setStage = vi.fn(() => pending.promise);
      const boardAdapter: BoardAdapter = {
        ...createFakeBoardAdapter({ projects: [a, b] }),
        setStage,
      };
      renderDetail({
        boardAdapter,
        boardProjects: [a, b],
        projectId: "project-1",
      });
      const advance = await screen.findByRole("button", {
        name: "advance to Mix",
      });
      await user.click(advance);
      expect(setStage).toHaveBeenCalledTimes(1);
      await user.click(
        screen.getByRole("button", { name: "make B.flp the current file" }),
      );
      const pendingButton = screen.getByRole("button", { name: /moving/ });
      expect(pendingButton.getAttribute("aria-disabled")).toBe("true");
      expect(screen.getByText("moving...").getAttribute("role")).toBe("status");
      await user.click(pendingButton);
      expect(setStage).toHaveBeenCalledTimes(1);
      if (outcome === "failure") {
        act(() => pending.reject(new Error("write failed")));
        expect(
          await screen.findByText("the project could not be moved. try again."),
        ).toBeTruthy();
        expect(
          screen
            .getByRole("button", { name: "advance to Mix" })
            .getAttribute("aria-disabled"),
        ).toBeNull();
      } else {
        act(() => pending.resolve({ ...a, stageId: "ws_mix" }));
        await waitFor(() =>
          expect(
            document.querySelector(".project-detail-header__stage")
              ?.textContent,
          ).toContain("Mix"),
        );
        expect(screen.getByText(/current file:/).textContent).toContain(
          "B.flp",
        );
      }
    },
  );

  it("keeps focus during open and ignores its late result after changing location", async () => {
    const user = userEvent.setup();
    const a = makeBoardProject({
      projectFileId: "project-1",
      locationId: "loc-a",
      rootId: "root-1",
      fileName: "A.flp",
    });
    const b = makeBoardProject({
      projectFileId: "project-1",
      locationId: "loc-b",
      rootId: "root-1",
      fileName: "B.flp",
    });
    const pending = deferred<{ action: "flStudio" }>();
    const { libraryAdapter } = renderDetail({
      boardProjects: [a, b],
      projectId: "project-1",
    });
    libraryAdapter.openInFlStudio.mockReturnValueOnce(pending.promise);
    const button = await screen.findByRole("button", {
      name: "open in FL Studio A.flp",
    });
    await waitFor(() => expect(button).toHaveProperty("disabled", false));
    const status = within(button.closest("section")!).getAllByRole(
      "status",
    )[0]!;
    await user.click(button);
    expect(button).toHaveProperty("disabled", false);
    expect(document.activeElement).toBe(button);
    expect(button.getAttribute("aria-disabled")).toBe("true");
    expect(status.textContent).toBe("opening...");
    await user.click(button);
    expect(libraryAdapter.openInFlStudio).toHaveBeenCalledTimes(1);
    await user.click(
      screen.getByRole("button", { name: "make B.flp the current file" }),
    );
    act(() => pending.resolve({ action: "flStudio" }));
    await waitFor(() =>
      expect(
        screen.queryByText("FL Studio is opening the project."),
      ).toBeNull(),
    );
    expect(
      screen.getByRole("button", { name: "open in FL Studio B.flp" }),
    ).toBeTruthy();
  });

  it("disables open actions until source eligibility is known", async () => {
    const user = userEvent.setup();
    const statuses = deferred<readonly ScanStatus[]>();
    const { libraryAdapter } = renderDetail({
      scanStatuses: () => statuses.promise,
    });
    await screen.findByRole("heading", { name: "Glass take 7.flp" });
    const openButton = screen.getByRole("button", {
      name: "open in FL Studio Glass take 7.flp",
    });
    expect(openButton).toHaveProperty("disabled", true);
    expect(
      screen.getByText(
        /open actions are available when this project comes from an enabled scan root/,
      ),
    ).toBeTruthy();
    await user.click(openButton);
    expect(libraryAdapter.openInFlStudio).not.toHaveBeenCalled();
    act(() => statuses.resolve([makeStatus("root-1", true)]));
    await waitFor(() => expect(openButton).toHaveProperty("disabled", false));
    await user.click(openButton);
    expect(libraryAdapter.openInFlStudio).toHaveBeenCalledTimes(1);
  });

  it("binds the initiating location, section facts, eligibility, and actions across a location switch", async () => {
    const user = userEvent.setup();
    const locationA = makeBoardProject({
      projectFileId: "project-1",
      locationId: "loc-a",
      rootId: "root-1",
      rootDisplayName: "Root A",
      fileName: "Song A.flp",
      relativePath: "A/Song A.flp",
      byteSize: "100",
      modifiedAt: "2026-01-01T00:00:00Z",
    });
    const locationB = makeBoardProject({
      projectFileId: "project-1",
      locationId: "loc-b",
      rootId: "root-2",
      rootDisplayName: "Root B",
      fileName: "Song B.flp",
      relativePath: "B/Song B.flp",
      byteSize: "200",
      modifiedAt: "2026-01-03T00:00:00Z",
    });
    const detailA = deferred<ProjectDetails>();
    const detailB = deferred<ProjectDetails>();
    const statusesAfterSwitch = deferred<readonly ScanStatus[]>();
    let statusCalls = 0;
    let detailCalls = 0;
    const { libraryAdapter } = renderDetail({
      boardProjects: [locationA, locationB],
      projectId: "project-1",
      locationId: "loc-b",
      detailsFor: (record) => {
        detailCalls += 1;
        return record.locationId === "loc-a"
          ? detailA.promise
          : detailB.promise;
      },
      scanStatuses: () => {
        statusCalls += 1;
        return statusCalls === 1
          ? Promise.resolve([makeStatus("root-2", true)])
          : statusesAfterSwitch.promise;
      },
    });

    expect(
      await screen.findByRole("heading", { name: "Song A.flp" }),
    ).toBeTruthy();
    expect(screen.getByText(/current file:/).textContent).toContain(
      "Song B.flp",
    );
    expect(screen.getByText(/selected for this view/)).toBeTruthy();
    expect(screen.getByTestId("test-location").textContent).toBe(
      "/project/project-1?location=loc-b",
    );
    const openB = screen.getByRole("button", {
      name: "open in FL Studio Song B.flp",
    });
    await waitFor(() => expect(openB).toHaveProperty("disabled", false));
    await waitFor(() => expect(detailCalls).toBe(1));
    act(() =>
      detailB.resolve(
        defaultDetailsFor(
          {
            rootId: "root-2",
            locationId: "loc-b",
            byteSize: "200",
            modifiedAt: "2026-01-03T00:00:00Z",
          },
          undefined,
          "111",
        ),
      ),
    );
    expect(await screen.findByText(/111 BPM/)).toBeTruthy();

    await user.click(
      screen.getByRole("button", { name: "make Song A.flp the current file" }),
    );
    expect(screen.getByTestId("test-location").textContent).toBe(
      "/project/project-1?location=loc-a",
    );
    expect(
      screen.getByText("Song A.flp is now the current file."),
    ).toBeTruthy();
    expect(screen.getByText(/current file:/).textContent).toContain(
      "Song A.flp",
    );
    const openA = screen.getByRole("button", {
      name: "open in FL Studio Song A.flp",
    });
    // The previous location's eligible state is not attributed to loc-a.
    expect(openA).toHaveProperty("disabled", true);
    expect(screen.getByText("loading saved metadata…")).toBeTruthy();
    expect(screen.queryByText(/111 BPM/)).toBeNull();
    await waitFor(() => expect(detailCalls).toBe(2));
    act(() =>
      detailA.resolve(
        defaultDetailsFor(
          {
            rootId: "root-1",
            locationId: "loc-a",
            byteSize: "100",
            modifiedAt: "2026-01-01T00:00:00Z",
          },
          undefined,
          "222",
        ),
      ),
    );
    expect(await screen.findByText(/222 BPM/)).toBeTruthy();
    expect(screen.queryByText(/111 BPM/)).toBeNull();
    act(() => statusesAfterSwitch.resolve([makeStatus("root-1", true)]));
    await waitFor(() => expect(openA).toHaveProperty("disabled", false));
    await user.click(openA);
    expect(libraryAdapter.openInFlStudio).toHaveBeenCalledWith({
      rootId: "root-1",
      locationId: "loc-a",
      byteSize: "100",
      modifiedAt: "2026-01-01T00:00:00Z",
    });
  });

  it("falls back to the native current location when the requested location is not a member", async () => {
    const user = userEvent.setup();
    const locationA = makeBoardProject({
      projectFileId: "project-1",
      locationId: "loc-a",
      rootId: "root-1",
      fileName: "Song A.flp",
      relativePath: "A/Song A.flp",
      byteSize: "100",
      modifiedAt: "2026-01-01T00:00:00Z",
    });
    const locationB = makeBoardProject({
      projectFileId: "project-1",
      locationId: "loc-b",
      rootId: "root-1",
      fileName: "Song B.flp",
      relativePath: "B/Song B.flp",
      byteSize: "200",
      modifiedAt: "2026-01-03T00:00:00Z",
    });
    const { libraryAdapter } = renderDetail({
      boardProjects: [locationA, locationB],
      projectId: "project-1",
      locationId: "not-a-member",
    });
    await screen.findByRole("heading", { name: "Song A.flp" });
    expect(screen.getByText(/current file:/).textContent).toContain(
      "Song A.flp",
    );
    expect(screen.queryByText(/selected for this view/)).toBeNull();
    const openA = screen.getByRole("button", {
      name: "open in FL Studio Song A.flp",
    });
    await waitFor(() => expect(openA).toHaveProperty("disabled", false));
    await user.click(openA);
    expect(libraryAdapter.openInFlStudio).toHaveBeenCalledWith({
      rootId: "root-1",
      locationId: "loc-a",
      byteSize: "100",
      modifiedAt: "2026-01-01T00:00:00Z",
    });
  });

  it("retains only the same project as stale on a failed refresh and recovers on retry", async () => {
    const user = userEvent.setup();
    const project = makeBoardProject({
      projectFileId: "song-1",
      fileName: "Glass take 7.flp",
      stageId: "ws_arrangement",
    });
    const staleFreshness: BoardFreshness = {
      generatedAt: "2026-12-14T14:08:10.123Z",
      lastSuccessfulScanAt: "2026-12-14T14:08:10.456Z",
      lastSuccessfulGeneration: 9,
      scannedRoots: 2,
      totalRoots: 3,
      cardLimit: 100,
    };
    const currentFreshness: BoardFreshness = {
      generatedAt: "2026-12-14T14:10:00Z",
      lastSuccessfulScanAt: "2026-12-14T14:09:00Z",
      lastSuccessfulGeneration: 10,
      scannedRoots: 3,
      totalRoots: 3,
      cardLimit: 100,
    };
    const base = await createFakeBoardAdapter({
      projects: [project],
      freshness: staleFreshness,
    }).getBoard();
    const stages = base.stages;
    const staleDetail: ProjectDetailData = {
      project,
      versions: [project],
      stages,
      freshness: staleFreshness,
    };
    const currentDetail: ProjectDetailData = {
      project: { ...project, stageId: "ws_mix" },
      versions: [{ ...project, stageId: "ws_mix" }],
      stages,
      freshness: currentFreshness,
    };
    const failedRefresh = deferred<ProjectDetailData>();
    let calls = 0;
    const boardAdapter: BoardAdapter = {
      ...createFakeBoardAdapter({
        projects: [project],
        freshness: staleFreshness,
      }),
      getProjectDetail: vi.fn(() => {
        calls += 1;
        if (calls === 1) return Promise.resolve(staleDetail);
        if (calls === 2) return failedRefresh.promise;
        return Promise.resolve(currentDetail);
      }),
    };
    renderDetail({ boardAdapter, boardProjects: [project] });
    await screen.findByRole("heading", { name: "Glass take 7.flp" });
    expect(await screen.findByText(/newer scan available\./)).toBeTruthy();
    expect(
      screen.getByText(
        /board 2026-12-14 14:08:10\.123 UTC · scan 2026-12-14 14:08:10\.456 UTC · 2 of 3 folders scanned/,
      ),
    ).toBeTruthy();

    await user.click(screen.getByRole("button", { name: "refresh project" }));
    expect(await screen.findByText("updating project…")).toBeTruthy();
    expect(
      screen.getByRole("heading", { name: "Glass take 7.flp" }),
    ).toBeTruthy();
    act(() => failedRefresh.reject(new LibraryAdapterError("unavailable")));
    expect(
      await screen.findByText(
        /refresh failed\. showing stale project from 2026-12-14 14:08:10\.123 UTC\. board 2026-12-14 14:08:10\.123 UTC · scan 2026-12-14 14:08:10\.456 UTC · 2 of 3 folders scanned/,
      ),
    ).toBeTruthy();
    expect(
      screen.getByRole("heading", { name: "Glass take 7.flp" }),
    ).toBeTruthy();
    expect(
      document.querySelector(".project-detail-header__stage")?.textContent,
    ).toContain("Arrangement");
    expect(
      document
        .querySelector(".project-detail-freshness")
        ?.getAttribute("data-freshness"),
    ).toBe("stale");

    await user.click(screen.getByRole("button", { name: "refresh project" }));
    await waitFor(() =>
      expect(
        document.querySelector(".project-detail-header__stage")?.textContent,
      ).toContain("Mix"),
    );
    await waitFor(() =>
      expect(screen.queryByText(/Refresh failed/)).toBeNull(),
    );
    expect(
      screen.getByText(
        /board 2026-12-14 14:10:00 UTC · scan 2026-12-14 14:09:00 UTC/,
      ),
    ).toBeTruthy();
    expect(
      document
        .querySelector(".project-detail-freshness")
        ?.getAttribute("data-freshness"),
    ).toBe("current");
  });

  it("shows saved tasks, updates the completion summary, and announces once", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "song-1",
          fileName: "Glass take 7.flp",
          relativePath: "Glass take 7.flp",
        }),
      ],
      tasks: {
        "song-1": [
          { title: "Bounce a reference mix" },
          { title: "Re-record the bridge", completedAtMs: 1_700_000_000_000 },
        ],
      },
    });
    renderDetail({ boardAdapter: adapter });
    await screen.findByText("Bounce a reference mix");
    const tasks = sectionFor("tasks");
    expect(await within(tasks).findByText("1 of 2 done")).toBeTruthy();
    expect(within(tasks).getByText("done")).toBeTruthy();

    const checkbox = within(tasks).getByRole<HTMLInputElement>("checkbox", {
      name: "Bounce a reference mix",
    });
    await user.click(checkbox);
    expect(
      await screen.findByText('"Bounce a reference mix" done, 2 of 2 done.'),
    ).toBeTruthy();
    expect(
      screen.getAllByText('"Bounce a reference mix" done, 2 of 2 done.'),
    ).toHaveLength(1);
    expect(within(tasks).getByText("2 of 2 done")).toBeTruthy();
    expect(document.activeElement).toBe(
      within(tasks).getByRole("checkbox", { name: "Re-record the bridge" }),
    );
  });

  it("shows task load errors without a false count, retries, and keeps failed add drafts", async () => {
    const user = userEvent.setup();
    const base = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "song-1" })],
    });
    const originalList = base.listProjectTasks.bind(base);
    let listAttempts = 0;
    const boardAdapter: BoardAdapter = {
      ...base,
      async listProjectTasks(projectFileId) {
        listAttempts += 1;
        if (listAttempts === 1) throw new Error("load failed");
        return originalList(projectFileId);
      },
      async addProjectTask() {
        await Promise.resolve();
        throw new Error("save failed");
      },
    };
    renderDetail({ boardAdapter });
    expect(await screen.findByText("tasks could not be read.")).toBeTruthy();
    const tasks = sectionFor("tasks");
    expect(within(tasks).queryByText("0 of 0 done")).toBeNull();
    expect(
      within(tasks).getByLabelText<HTMLInputElement>("new task title").disabled,
    ).toBe(true);
    await user.click(within(tasks).getByRole("button", { name: "try again" }));
    expect(await screen.findByText("no tasks yet")).toBeTruthy();
    expect(screen.getByText("add the first task")).toBeTruthy();
    expect(within(tasks).getByText("0 of 0 done")).toBeTruthy();

    await user.type(
      within(tasks).getByLabelText("new task title"),
      "Kept draft",
    );
    await user.click(within(tasks).getByRole("button", { name: "add task" }));
    expect(
      await screen.findByText("the task could not be added. try again."),
    ).toBeTruthy();
    expect(
      within(tasks).getByLabelText<HTMLInputElement>("new task title").value,
    ).toBe("Kept draft");
  });

  it("merges journal entries with paged activity history newest first", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "song-1" })],
      timelinePageSize: 1,
      timelines: {
        "song-1": [
          {
            id: "event-2",
            projectFileId: "song-1",
            eventType: "progress_changed",
            occurredAt: "2026-01-03T00:00:00Z",
            actor: "local_user",
            detail: {
              kind: "progress_changed",
              fromProgress: null,
              toProgress: 40,
            },
            sourceId: null,
          },
          {
            id: "event-1",
            projectFileId: "song-1",
            eventType: "stage_changed",
            occurredAt: "2026-01-01T00:00:00Z",
            actor: "local_user",
            detail: {
              kind: "stage_changed",
              fromStageId: "ws_idea",
              toStageId: "ws_mix",
            },
            sourceId: null,
          },
        ],
      },
    });
    const occurredAtMs = Date.parse("2026-01-02T00:00:00Z");
    await adapter.createJournalEntry("song-1", occurredAtMs, "Bridge idea");
    const journal = await adapter.getJournal("song-1");
    const entry = journal.entries[0]!;
    await adapter.updateJournalEntry(
      entry.id,
      entry.occurredAtMs,
      "Bridge idea, try minor lift",
    );
    renderDetail({ boardAdapter: adapter });

    expect(await screen.findByText("progress set to 40%")).toBeTruthy();
    const timeline = sectionFor("timeline");
    const initialItems = within(timeline).getAllByRole("listitem");
    expect(initialItems).toHaveLength(2);
    expect(initialItems[0]?.textContent).toContain("progress set to 40%");
    expect(initialItems[1]?.textContent).toContain("journal");
    expect(initialItems[1]?.textContent).toContain(
      "Bridge idea, try minor lift",
    );
    expect(initialItems[1]?.textContent).toContain("2026-01-02");
    expect(initialItems[1]?.textContent).toContain("edited");

    await user.click(
      within(timeline).getByRole("button", { name: "show older entries" }),
    );
    expect(await screen.findByText("moved from Idea to Mix")).toBeTruthy();
    const mergedItems = within(timeline).getAllByRole("listitem");
    expect(mergedItems).toHaveLength(3);
    expect(mergedItems[0]?.textContent).toContain("progress set to 40%");
    expect(mergedItems[1]?.textContent).toContain("journal");
    expect(mergedItems[2]?.textContent).toContain("moved from Idea to Mix");
    expect(adapter.calls.getTimeline).toBe(2);
  });

  it("keeps focus on show older entries while loading and moves it to the timeline heading at the end", async () => {
    const user = userEvent.setup();
    const base = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "song-1" })],
      timelinePageSize: 1,
      timelines: {
        "song-1": [
          {
            id: "event-2",
            projectFileId: "song-1",
            eventType: "progress_changed",
            occurredAt: "2026-01-03T00:00:00Z",
            actor: "local_user",
            detail: {
              kind: "progress_changed",
              fromProgress: null,
              toProgress: 40,
            },
            sourceId: null,
          },
          {
            id: "event-1",
            projectFileId: "song-1",
            eventType: "stage_changed",
            occurredAt: "2026-01-01T00:00:00Z",
            actor: "local_user",
            detail: {
              kind: "stage_changed",
              fromStageId: "ws_idea",
              toStageId: "ws_mix",
            },
            sourceId: null,
          },
        ],
      },
    });
    let releaseLoadMore = () => {};
    const loadMoreGate = new Promise<void>((resolve) => {
      releaseLoadMore = resolve;
    });
    let timelineCalls = 0;
    const adapter = {
      ...base,
      getTimeline: async (...args: Parameters<typeof base.getTimeline>) => {
        timelineCalls += 1;
        if (timelineCalls > 1) await loadMoreGate;
        return base.getTimeline(...args);
      },
    };
    renderDetail({ boardAdapter: adapter });
    expect(await screen.findByText("progress set to 40%")).toBeTruthy();
    const timeline = sectionFor("timeline");
    const timelineStatus = within(timeline).getByRole("status");
    expect(timelineStatus.textContent).toBe("");
    const button = within(timeline).getByRole("button", {
      name: "show older entries",
    });
    button.focus();
    await user.click(button);
    await waitFor(() => {
      const loading = within(timeline).getByRole("button", {
        name: "loading…",
      });
      expect(loading.getAttribute("aria-disabled")).toBe("true");
      expect(document.activeElement).toBe(loading);
      expect(timelineStatus.textContent).toBe("loading older entries…");
    });
    releaseLoadMore();
    expect(await screen.findByText("moved from Idea to Mix")).toBeTruthy();
    await waitFor(() =>
      expect(document.activeElement).toBe(
        document.getElementById("project-detail-timeline-title"),
      ),
    );
  });

  it("does not restore focus after a failed older-entries load", async () => {
    const user = userEvent.setup();
    const base = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "song-1" })],
      timelinePageSize: 1,
      timelines: {
        "song-1": [
          {
            id: "event-2",
            projectFileId: "song-1",
            eventType: "progress_changed",
            occurredAt: "2026-01-03T00:00:00Z",
            actor: "local_user",
            detail: {
              kind: "progress_changed",
              fromProgress: null,
              toProgress: 40,
            },
            sourceId: null,
          },
          {
            id: "event-1",
            projectFileId: "song-1",
            eventType: "stage_changed",
            occurredAt: "2026-01-01T00:00:00Z",
            actor: "local_user",
            detail: {
              kind: "stage_changed",
              fromStageId: "ws_idea",
              toStageId: "ws_mix",
            },
            sourceId: null,
          },
        ],
      },
    });
    let releaseLoadMore = () => {};
    const loadMoreGate = new Promise<void>((resolve) => {
      releaseLoadMore = resolve;
    });
    let timelineCalls = 0;
    const adapter = {
      ...base,
      getTimeline: async (...args: Parameters<typeof base.getTimeline>) => {
        timelineCalls += 1;
        if (timelineCalls === 2) {
          await loadMoreGate;
          throw new Error("older page failed");
        }
        return base.getTimeline(...args);
      },
    };
    renderDetail({ boardAdapter: adapter });
    expect(await screen.findByText("progress set to 40%")).toBeTruthy();
    const timeline = sectionFor("timeline");
    const button = within(timeline).getByRole("button", {
      name: "show older entries",
    });
    button.focus();
    await user.click(button);
    await waitFor(() => {
      expect(
        within(timeline).getByRole("button", { name: "loading…" }),
      ).toBeTruthy();
      expect(document.activeElement).toBe(button);
    });
    // Let focus fall to the document while the page loads so that a
    // focus restore would show up as focus returning to a control.
    button.blur();
    expect(document.activeElement).toBe(document.body);
    releaseLoadMore();
    expect(
      await screen.findByText("older history could not be loaded."),
    ).toBeTruthy();
    const retry = within(timeline).getByRole("button", {
      name: "show older entries",
    });
    expect(retry).toBeTruthy();
    expect(document.activeElement).not.toBe(retry);
    expect(document.activeElement).not.toBe(
      document.getElementById("project-detail-timeline-title"),
    );
    expect(document.activeElement).toBe(document.body);
    await user.click(retry);
    expect(await screen.findByText("moved from Idea to Mix")).toBeTruthy();
    await waitFor(() =>
      expect(within(timeline).getByRole("alert").textContent).toBe(""),
    );
  });

  it("removes deleted journal entries from the timeline and restores them at their journal date", async () => {
    const adapter = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "song-1" })],
    });
    const entry = await adapter.createJournalEntry(
      "song-1",
      Date.parse("2026-01-02T00:00:00Z"),
      "Bridge idea",
    );

    const first = renderDetail({ boardAdapter: adapter });
    expect(await screen.findByText("Bridge idea")).toBeTruthy();
    expect(within(sectionFor("timeline")).getByText("2026-01-02")).toBeTruthy();
    first.unmount();

    await adapter.deleteJournalEntry(entry.id);
    const deleted = renderDetail({ boardAdapter: adapter });
    expect(await screen.findByText("nothing recorded yet")).toBeTruthy();
    expect(screen.queryByText("Bridge idea")).toBeNull();
    deleted.unmount();

    await adapter.restoreJournalEntry(entry.id);
    const restored = renderDetail({ boardAdapter: adapter });
    expect(await screen.findByText("Bridge idea")).toBeTruthy();
    expect(within(sectionFor("timeline")).getByText("2026-01-02")).toBeTruthy();
    // Journal create/edit/delete/restore never emit activity events.
    const timeline = await adapter.getTimeline("song-1");
    expect(timeline.totalCount).toBe(0);
    expect(timeline.events).toEqual([]);
    restored.unmount();
  });

  it("shows timeline load errors with retry instead of an empty claim", async () => {
    const user = userEvent.setup();
    const base = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "song-1" })],
    });
    const originalTimeline = base.getTimeline.bind(base);
    let attempts = 0;
    const boardAdapter: BoardAdapter = {
      ...base,
      async getTimeline(projectFileId, cursor) {
        attempts += 1;
        if (attempts === 1) throw new Error("timeline failed");
        return originalTimeline(projectFileId, cursor);
      },
    };
    renderDetail({ boardAdapter });
    expect(await screen.findByText("timeline could not be read.")).toBeTruthy();
    const timeline = sectionFor("timeline");
    expect(within(timeline).queryByText("nothing recorded yet")).toBeNull();
    await user.click(
      within(timeline).getByRole("button", { name: "try again" }),
    );
    expect(await screen.findByText("nothing recorded yet")).toBeTruthy();
  });

  it("shows the manual note even when metadata cannot be read, with retry", async () => {
    const user = userEvent.setup();
    const base = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "song-1" })],
      notes: { "song-1": { title: "Bridge lift", body: "Try minor lift" } },
    });
    const originalNote = base.getProjectNote.bind(base);
    let noteAttempts = 0;
    const boardAdapter: BoardAdapter = {
      ...base,
      async getProjectNote(projectFileId) {
        noteAttempts += 1;
        if (noteAttempts === 1) throw new Error("note failed");
        return originalNote(projectFileId);
      },
    };
    renderDetail({
      boardAdapter,
      detailsFor: () => Promise.reject(new Error("metadata failed")),
    });
    expect(
      await screen.findByText("metadata could not be read safely."),
    ).toBeTruthy();
    expect(await screen.findByText("note could not be read.")).toBeTruthy();
    await user.click(screen.getByRole("button", { name: "retry note" }));
    expect(await screen.findByText("Bridge lift")).toBeTruthy();
    expect(screen.getByText("Try minor lift")).toBeTruthy();
    const manualBadge = screen.getByText("manual");
    expect(manualBadge.className).toContain("--manual");
    expect(manualBadge.className).not.toContain("--extracted");
  });

  it("shows a cleared note with history and restores a revision from the read view", async () => {
    const user = userEvent.setup();
    const boardAdapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "song-1",
          fileName: "Glass take 7.flp",
          stageId: "ws_arrangement",
        }),
      ],
      notes: { "song-1": { title: "Bridge lift", body: "Try minor lift" } },
    });
    await boardAdapter.setProjectNote("song-1", "", "", 1);
    renderDetail({ boardAdapter });
    await screen.findByRole("heading", { name: "Glass take 7.flp" });

    expect(await screen.findByText("cleared note")).toBeTruthy();
    expect(screen.getByText("manual")).toBeTruthy();
    const historyToggle = screen.getByRole("button", { name: "note history" });
    expect(historyToggle.getAttribute("aria-expanded")).toBe("false");
    expect(historyToggle.getAttribute("aria-controls")).toBeNull();
    await user.click(historyToggle);
    expect(historyToggle.getAttribute("aria-expanded")).toBe("true");
    expect(
      await screen.findByText("showing 2 of 2 saved versions."),
    ).toBeTruthy();
    const controlsId = historyToggle.getAttribute("aria-controls");
    expect(controlsId).toBeTruthy();
    expect(document.getElementById(controlsId!)).toBeTruthy();
    expect(
      screen.getByText(/revision 2 · saved 2023-11-14 · cleared · current/),
    ).toBeTruthy();
    await user.click(
      screen.getByRole("button", { name: "preview revision 1" }),
    );
    const preview = screen.getByRole("region", {
      name: "preview of revision 1",
    });
    expect(within(preview).getByText("Bridge lift")).toBeTruthy();
    expect(within(preview).getByText("Try minor lift")).toBeTruthy();
    expect(within(preview).queryByRole("textbox")).toBeNull();
    await user.click(
      within(preview).getByRole("button", { name: "restore as new revision" }),
    );
    expect(
      await screen.findByText("revision 1 restored as revision 3."),
    ).toBeTruthy();
    expect(screen.getAllByText("Bridge lift").length).toBeGreaterThan(0);
    expect(screen.getAllByText("Try minor lift").length).toBeGreaterThan(0);
    expect(await boardAdapter.getProjectNote("song-1")).toMatchObject({
      title: "Bridge lift",
      body: "Try minor lift",
      revisionNumber: 3,
    });
    expect((await axe.run(document.body)).violations).toEqual([]);
  });

  it("renders v2 formatted notes in the saved view and revision preview", async () => {
    const user = userEvent.setup();
    const project = makeBoardProject({
      projectFileId: "song-1",
      fileName: "Glass take 7.flp",
      stageId: "ws_arrangement",
    });
    const boardAdapter = createFakeBoardAdapter({
      projects: [project],
      notes: {
        "song-1": {
          title: "Mix notes",
          body: "## Latest\n**Loud** *soft*\n- one\n1. first",
          documentVersion: 2,
        },
      },
    });
    renderDetail({ boardAdapter, boardProjects: [project] });
    await screen.findByRole("heading", { name: "Glass take 7.flp" });
    // The note read is asynchronous; wait for the saved view to arrive
    // before querying its container (the page heading can render first).
    const savedView = await waitFor(() => {
      const element = document.querySelector(".project-detail-note");
      expect(element).not.toBeNull();
      return element as HTMLElement;
    });
    expect(
      await within(savedView).findByRole("heading", { name: "Latest" }),
    ).toBeTruthy();
    expect(within(savedView).getByText("Loud").tagName).toBe("STRONG");
    expect(within(savedView).getByText("soft").tagName).toBe("EM");
    expect(within(savedView).getByText("one").tagName).toBe("LI");
    expect(within(savedView).getByText("first").tagName).toBe("LI");

    await user.click(screen.getByRole("button", { name: "note history" }));
    await user.click(
      await screen.findByRole("button", { name: "preview revision 1" }),
    );
    const preview = screen.getByRole("region", {
      name: "preview of revision 1",
    });
    expect(
      within(preview).getByRole("heading", { name: "Latest" }),
    ).toBeTruthy();
    expect(within(preview).getByText("Loud").tagName).toBe("STRONG");
    expect(preview.querySelector("a, img, script")).toBeNull();
    expect((await axe.run(document.body)).violations).toEqual([]);
  });

  it("keeps v1 note markup literal in the saved view and history preview", async () => {
    const user = userEvent.setup();
    const project = makeBoardProject({
      projectFileId: "song-1",
      fileName: "Glass take 7.flp",
      stageId: "ws_arrangement",
    });
    const boardAdapter = createFakeBoardAdapter({
      projects: [project],
      notes: {
        "song-1": {
          title: "Old notes",
          body: "## literal\n**not bold**\n- item",
          documentVersion: 1,
        },
      },
    });
    renderDetail({ boardAdapter, boardProjects: [project] });
    await screen.findByRole("heading", { name: "Glass take 7.flp" });
    expect(await screen.findByText("Old notes")).toBeTruthy();
    const saved = document.querySelector(".project-detail-note");
    expect(saved).not.toBeNull();
    expect(saved?.querySelector("h3, strong, em, ul, ol")).toBeNull();
    expect(saved?.textContent).toContain("## literal");
    expect(saved?.textContent).toContain("**not bold**");
    expect(saved?.textContent).toContain("- item");

    await user.click(screen.getByRole("button", { name: "note history" }));
    await user.click(
      await screen.findByRole("button", { name: "preview revision 1" }),
    );
    const preview = screen.getByRole("region", {
      name: "preview of revision 1",
    });
    expect(preview.querySelector("h3, strong, em, ul, ol")).toBeNull();
    expect(preview.textContent).toContain("## literal");
    expect(preview.textContent).toContain("**not bold**");
    expect(preview.textContent).toContain("- item");
  });

  it("shows the 02a tempo figure and jumps counts to their figure groups", async () => {
    const user = userEvent.setup();
    renderDetail();
    expect(await screen.findByText("02a · base tempo")).toBeTruthy();
    const durations = screen.getByLabelText(
      "Calculated durations at base tempo",
    );
    expect(durations.textContent).toContain("500 ms");
    expect(durations.textContent).toContain("250 ms");
    expect(durations.textContent).toContain("125 ms");
    expect(screen.getByText("120")).toBeTruthy();
    expect(screen.queryByText(/no pending suggestions/)).toBeNull();
    const channelsGroup = document.getElementById("project-detail-channels");
    expect(channelsGroup).toBeTruthy();
    expect(channelsGroup).not.toHaveProperty("open", true);
    await user.click(screen.getByRole("button", { name: "channels 3" }));
    expect(channelsGroup).toHaveProperty("open", true);
    expect(document.activeElement?.tagName).toBe("SUMMARY");
    for (const [name, id] of [
      ["patterns no verified count", "project-detail-patterns"],
      ["mixer inserts no verified count", "project-detail-mixer-inserts"],
    ] as const) {
      const shortcut = screen.getByRole("button", { name });
      expect(shortcut.getAttribute("aria-controls")).toBe(id);
      await user.click(shortcut);
      const group = document.getElementById(id);
      expect(group).toHaveProperty("open", true);
      expect(document.activeElement).toBe(group?.querySelector("summary"));
    }
  });

  it("omits duration calculations for an unverified build", async () => {
    renderDetail({ details: { warnings: ["unverified_build"] } });
    await screen.findByText("02a · base tempo");
    expect(
      screen.queryByLabelText("Calculated durations at base tempo"),
    ).toBeNull();
  });

  it("distinguishes unavailable dependency groups from verified empty ones", async () => {
    renderDetail({
      details: {
        pluginReferences: undefined,
        sampleReferences: undefined,
      } as never,
    });
    await screen.findByRole("heading", { name: /dependencies/ });
    const dependencies = sectionFor("dependencies");
    expect(
      await within(dependencies).findByText(
        /did not report plugin references for this result/,
      ),
    ).toBeTruthy();
    expect(
      within(dependencies).getByText(
        /did not report sample references for this result/,
      ),
    ).toBeTruthy();
    expect(
      within(dependencies).queryByText("no saved dependencies"),
    ).toBeNull();
    expect(dependencies.querySelector("h2")?.textContent).not.toContain(
      "0 plugin references",
    );
  });

  it("shows verified empty dependencies only when both groups were reported empty", async () => {
    renderDetail({
      details: {
        pluginReferences: {
          coverage: "top-level-saved-references",
          items: [],
        },
        sampleReferences: [],
      } as never,
    });
    await screen.findByRole("heading", { name: /dependencies/ });
    const dependencies = sectionFor("dependencies");
    expect(
      await within(dependencies).findByText("no saved dependencies"),
    ).toBeTruthy();
    expect(dependencies.querySelector("h2")?.textContent).toContain(
      "0 plugin references, 0 sample references",
    );
  });

  it("shows safe sample labels, provenance, and explicit check results without paths", async () => {
    const user = userEvent.setup();
    const checkSavedSamples = vi.fn((_request: SampleCheckRequest) => {
      void _request;
      return Promise.resolve({
        state: "complete" as const,
        report: {
          checkedAt: Date.parse("2026-01-02T00:00:00Z"),
          channels: [
            { position: 1, status: "present" as const },
            { position: 2, status: "not_found" as const },
            { position: 3, status: "no_saved_reference" as const },
          ],
        },
      });
    });
    const cancelSampleCheck = vi.fn((_request: SampleCheckRequest) => {
      void _request;
      return Promise.resolve({ state: "cancelled" as const });
    });
    renderDetail({
      details: {
        sampleReferences: [
          {
            position: 1,
            status: "extracted",
            value: "C:\\Synthetic\\Music\\Samples\\Kick.wav",
            provenance: "partial",
          },
          {
            position: 2,
            status: "extracted",
            value: "..\\Samples\\Vocal Chop.wav",
          },
          { position: 3, status: "unavailable", value: null },
        ],
      } as never,
      checkSavedSamples,
      cancelSampleCheck,
    });
    await screen.findByRole("heading", { name: /dependencies/ });
    const dependencies = sectionFor("dependencies");
    expect(
      (await within(dependencies).findAllByText("Kick.wav")).length,
    ).toBeGreaterThan(0);
    expect(within(dependencies).getAllByText("Vocal Chop.wav").length).toBe(1);
    expect(dependencies.textContent).toContain("absolute reference");
    expect(dependencies.textContent).toContain("relative reference");
    expect(dependencies.textContent).toContain("partial");
    expect(dependencies.textContent).not.toContain("Synthetic");
    expect(dependencies.textContent).not.toContain("C:\\");

    await user.click(
      within(dependencies).getByRole("button", {
        name: "check saved samples",
      }),
    );
    expect(
      await within(dependencies).findByText("checked in Projects: found"),
    ).toBeTruthy();
    expect(
      within(dependencies).getByText("checked in Projects: not found"),
    ).toBeTruthy();
    expect(checkSavedSamples).toHaveBeenCalledTimes(1);
    const request = checkSavedSamples.mock.calls[0]?.[0];
    expect(request?.rootId).toBe("root-1");
    expect(request?.locationId).toBe("location-song-1");
    expect(request?.snapshotId).toBe(savedDetails().snapshotId);
    expect(JSON.stringify(request)).not.toContain("Synthetic");
  });

  it("keeps sample check announcements and focus stable in Project Detail", async () => {
    const user = userEvent.setup();
    let finish!: (result: { state: "failed" }) => void;
    const checkSavedSamples = vi.fn(
      () =>
        new Promise<{ state: "failed" }>((resolve) => {
          finish = resolve;
        }),
    );
    const cancelSampleCheck = vi.fn(() =>
      Promise.resolve({ state: "cancelled" as const }),
    );
    renderDetail({
      details: {
        sampleReferences: [
          { position: 1, status: "extracted", value: "Kick.wav" },
        ],
      } as never,
      checkSavedSamples,
      cancelSampleCheck,
    });
    await screen.findByRole("button", { name: "check saved samples" });
    const controls =
      sectionFor("dependencies").querySelector(".sample-presence")!;
    const status = controls.querySelector('[role="status"]')!;
    const alert = controls.querySelector('[role="alert"]')!;
    const button = within(controls as HTMLElement).getByRole("button", {
      name: "check saved samples",
    });
    expect(status.textContent).toBe("");
    expect(alert.textContent).toBe("");
    await user.click(button);
    expect(document.activeElement).toBe(button);
    expect(status.textContent).toContain("checking saved samples");
    await act(async () => {
      finish({ state: "failed" });
      await Promise.resolve();
    });
    expect(document.activeElement).toBe(button);
    expect(alert.textContent).toContain("could not be checked safely");
    expect(status.textContent).toBe("");
    await user.click(button);
    expect(alert.textContent).toBe("");
    const cancel = within(controls as HTMLElement).getByRole("button", {
      name: "cancel sample check",
    });
    await user.click(cancel);
    expect(document.activeElement).toBe(button);
    expect(status.textContent).toContain("sample check cancelled");
    expect(controls.querySelector('[role="status"]')).toBe(status);
    expect(controls.querySelector('[role="alert"]')).toBe(alert);
    expect(cancelSampleCheck).toHaveBeenCalledTimes(1);
  });
});
