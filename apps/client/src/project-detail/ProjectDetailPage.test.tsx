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
import type { PublishedFileLocation, ScanStatus } from "../library/contracts";
import { createFakeLibraryScanAdapter } from "../library/fake";
import type { ProjectDetails } from "../library/projectDetails";
import { savedDetails } from "../library/projectDetails.fixture";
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
  };
}

function renderDetail({
  boardProjects,
  boardAdapter: boardAdapterOverride,
  details,
  detailsFor,
  scanStatuses,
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
  render(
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
    go: (to: string) => {
      act(() => {
        void navigateFn?.(to);
      });
    },
  };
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
    expect(screen.getByText(/Arrangement/)).toBeTruthy();
    expect(screen.getByText(/Current file:/)).toBeTruthy();
    const openButton = screen.getByRole("button", {
      name: "Open in FL Studio Glass take 7.flp",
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
      "Metadata",
      "Versions",
      "Dependencies",
      "Tasks",
      "Timeline",
    ]) {
      expect(
        screen.getByRole("heading", { name: new RegExp(title) }),
      ).toBeTruthy();
    }
    expect(await screen.findByText(/120 BPM/)).toBeTruthy();
    expect(
      screen.getByText(/Fruitboard has not checked plugin installation/),
    ).toBeTruthy();
    expect(screen.getByText("No tasks yet")).toBeTruthy();
    expect(screen.getByText(/Nothing recorded yet|File modified/)).toBeTruthy();
    // Progress meter vocabulary matches the Board.
    expect(
      screen.getByRole("img", { name: "Progress 43 percent" }),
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
    expect(screen.getByText("File missing")).toBeTruthy();
    expect(
      screen.getByRole("button", {
        name: "Open in FL Studio Gone.flp",
      }),
    ).toHaveProperty("disabled", true);
    expect(
      screen.getByText(/The project file is missing, so it cannot be opened/),
    ).toBeTruthy();
  });

  it("renders the whole-view not-found state for unknown ids", async () => {
    renderDetail({ projectId: "nope" });
    expect(
      await screen.findByRole("heading", { name: "Project not found" }),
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
    await user.click(screen.getByRole("button", { name: /Advance to Mix/ }));
    const detail = await boardAdapter.getProjectDetail!("song-1");
    expect(detail.project.stageId).toBe("ws_mix");
    expect(screen.getAllByText("Mix").length).toBeGreaterThan(0);
  });

  it("focuses section headings from the shortcuts without changing the route", async () => {
    const user = userEvent.setup();
    renderDetail();
    await screen.findByRole("heading", { name: "Glass take 7.flp" });
    const nav = screen.getByRole("navigation", { name: "Project sections" });
    await user.click(within(nav).getByRole("button", { name: /Tasks/ }));
    expect(document.activeElement).toBe(
      screen.getByRole("heading", { name: /Tasks/ }),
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
      await screen.findByText(/Reading project and sections/),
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
      await screen.findByRole("heading", { name: "Project not found" }),
    ).toBeTruthy();
    expect(screen.queryByRole("heading", { name: "Slow A.flp" })).toBeNull();
    expect(
      screen.queryByRole("button", {
        name: "Open in FL Studio Slow A.flp",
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
    await user.click(screen.getByRole("button", { name: "Advance to Mix" }));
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

  it("disables open actions until source eligibility is known", async () => {
    const user = userEvent.setup();
    const statuses = deferred<readonly ScanStatus[]>();
    const { libraryAdapter } = renderDetail({
      scanStatuses: () => statuses.promise,
    });
    await screen.findByRole("heading", { name: "Glass take 7.flp" });
    const openButton = screen.getByRole("button", {
      name: "Open in FL Studio Glass take 7.flp",
    });
    expect(openButton).toHaveProperty("disabled", true);
    expect(
      screen.getByText(
        /Open actions are available when this project comes from an enabled scan root/,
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
    expect(screen.getByText(/Current file:/).textContent).toContain(
      "Song B.flp",
    );
    expect(screen.getByText(/Selected for this view/)).toBeTruthy();
    expect(screen.getByTestId("test-location").textContent).toBe(
      "/project/project-1?location=loc-b",
    );
    const openB = screen.getByRole("button", {
      name: "Open in FL Studio Song B.flp",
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
        ) as ProjectDetails,
      ),
    );
    expect(await screen.findByText(/111 BPM/)).toBeTruthy();

    await user.click(
      screen.getByRole("button", { name: "Make Song A.flp the current file" }),
    );
    expect(screen.getByTestId("test-location").textContent).toBe(
      "/project/project-1?location=loc-a",
    );
    expect(
      screen.getByText("Song A.flp is now the current file."),
    ).toBeTruthy();
    expect(screen.getByText(/Current file:/).textContent).toContain(
      "Song A.flp",
    );
    const openA = screen.getByRole("button", {
      name: "Open in FL Studio Song A.flp",
    });
    // The previous location's eligible state is not attributed to loc-a.
    expect(openA).toHaveProperty("disabled", true);
    expect(screen.getByText("Loading saved metadata…")).toBeTruthy();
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
        ) as ProjectDetails,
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
    expect(screen.getByText(/Current file:/).textContent).toContain(
      "Song A.flp",
    );
    expect(screen.queryByText(/Selected for this view/)).toBeNull();
    const openA = screen.getByRole("button", {
      name: "Open in FL Studio Song A.flp",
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
    expect(await screen.findByText(/Newer scan available\./)).toBeTruthy();
    expect(
      screen.getByText(
        /Board 2026-12-14 14:08:10\.123 UTC · Scan 2026-12-14 14:08:10\.456 UTC · 2 of 3 folders scanned/,
      ),
    ).toBeTruthy();

    await user.click(screen.getByRole("button", { name: "Refresh project" }));
    expect(await screen.findByText("Updating project…")).toBeTruthy();
    expect(
      screen.getByRole("heading", { name: "Glass take 7.flp" }),
    ).toBeTruthy();
    act(() => failedRefresh.reject(new LibraryAdapterError("unavailable")));
    expect(
      await screen.findByText(
        /Refresh failed\. Showing stale project from 2026-12-14 14:08:10\.123 UTC\. Board 2026-12-14 14:08:10\.123 UTC · Scan 2026-12-14 14:08:10\.456 UTC · 2 of 3 folders scanned/,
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

    await user.click(screen.getByRole("button", { name: "Refresh project" }));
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
        /Board 2026-12-14 14:10:00 UTC · Scan 2026-12-14 14:09:00 UTC/,
      ),
    ).toBeTruthy();
    expect(
      document
        .querySelector(".project-detail-freshness")
        ?.getAttribute("data-freshness"),
    ).toBe("current");
  });
});
