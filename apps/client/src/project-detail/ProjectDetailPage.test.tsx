import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import axe from "axe-core";
import { MemoryRouter, Route, Routes } from "react-router";
import { describe, expect, it, vi } from "vitest";
import { createFakeBoardAdapter, makeBoardProject } from "../board/fake";
import { createFakeLibraryScanAdapter } from "../library/fake";
import { savedDetails } from "../library/projectDetails.fixture";
import { ProjectDetailPage } from "./ProjectDetailPage";

function renderDetail({
  boardProjects,
  details,
  projectId = "song-1",
}: {
  readonly boardProjects?: Parameters<typeof makeBoardProject>[0][];
  readonly details?: ReturnType<typeof savedDetails> | null;
  readonly projectId?: string;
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
  const boardAdapter = createFakeBoardAdapter({
    projects: projects as never,
    notes: {
      "song-1": { title: "Bridge lift", body: "Try minor lift" },
    },
  });
  const baseDetails = savedDetails();
  const libraryAdapter = {
    ...createFakeLibraryScanAdapter(),
    getProjectDetails: vi.fn(() =>
      Promise.resolve({
        ...baseDetails,
        rootId: projects[0]!.rootId,
        locationId: projects[0]!.locationId,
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
      }),
    ),
    openInFlStudio: vi.fn(() =>
      Promise.resolve({ action: "flStudio" as const }),
    ),
    openContainingFolder: vi.fn(() =>
      Promise.resolve({ action: "containingFolder" as const }),
    ),
    listScanStatuses: vi.fn(() =>
      Promise.resolve([
        {
          root: {
            id: "root-1",
            displayName: "Projects",
            canonicalPath: "C:\\Synthetic",
            availability: "available" as const,
            enabled: true,
            mode: "localNtfs" as const,
          },
          state: "completed" as const,
          jobId: "job-1",
          runId: "run-1",
          cancellationRequested: false,
          retryAvailable: false,
          counters: { filesObserved: 1, directoriesVisited: 1, totalFiles: 1 },
          lastSuccessfulScanAt: "2026-01-02T00:00:00Z",
          lastOutcomeAt: "2026-01-02T00:00:00Z",
          errorCode: null,
        },
      ]),
    ),
  };
  render(
    <MemoryRouter initialEntries={[`/project/${projectId}`]}>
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
    </MemoryRouter>,
  );
  return { boardAdapter, libraryAdapter };
}

describe("ProjectDetailPage", () => {
  it("renders the five sections with safe open actions and English stage names", async () => {
    const user = userEvent.setup();
    const { libraryAdapter } = renderDetail({
      details: {
        ...savedDetails(),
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
    expect(
      screen.getByRole("button", {
        name: "Open in FL Studio Glass take 7.flp",
      }),
    ).toBeTruthy();
    await user.click(
      screen.getByRole("button", {
        name: "Open in FL Studio Glass take 7.flp",
      }),
    );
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
});
