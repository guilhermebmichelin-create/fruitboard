import { act, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import {
  MemoryRouter,
  Route,
  Routes,
  useLocation,
  useNavigate,
} from "react-router";
import { describe, expect, it } from "vitest";
import { BoardPage } from "../board/BoardPage";
import { createFakeBoardAdapter, makeBoardProject } from "../board/fake";
import type { ScanRoot } from "../platform/contracts";
import { LibraryPage } from "../library/LibraryPage";
import { createFakeLibraryScanAdapter } from "../library/fake";
import type { PublishedFileLocation } from "../library/contracts";
import { ProjectDetailPage } from "../project-detail/ProjectDetailPage";

const root: ScanRoot = {
  id: "root-1",
  displayName: "Projects",
  canonicalPath: "C:\\Synthetic\\Projects",
  mode: "localNtfs",
  enabled: true,
  availability: "available",
  lastErrorCode: null,
  mediaReadGranted: false,
  mediaReadGrantedAtMs: null,
};

const recordB: PublishedFileLocation = {
  projectFileId: "file-1",
  locationId: "loc-b",
  rootId: root.id,
  rootDisplayName: root.displayName,
  rootCanonicalPath: root.canonicalPath,
  fileName: "Song B.flp",
  relativePath: "B/Song B.flp",
  byteSize: "200",
  modifiedAt: "2026-01-03T00:00:00Z",
  presence: "present",
};

describe("project navigation handoff", () => {
  it("keeps the initiating file and location through Library, Board, edits, and Back", async () => {
    const user = userEvent.setup();
    const aliasA = makeBoardProject({
      projectFileId: "file-1",
      locationId: "loc-a",
      rootId: root.id,
      rootDisplayName: root.displayName,
      fileName: "Song A.flp",
      relativePath: "A/Song A.flp",
      byteSize: "100",
      modifiedAt: "2026-01-01T00:00:00Z",
    });
    const aliasB = makeBoardProject({
      projectFileId: "file-1",
      locationId: "loc-b",
      rootId: root.id,
      rootDisplayName: root.displayName,
      fileName: "Song B.flp",
      relativePath: "B/Song B.flp",
      byteSize: "200",
      modifiedAt: "2026-01-03T00:00:00Z",
    });
    const libraryAdapter = createFakeLibraryScanAdapter({
      roots: [root],
      files: [recordB],
    });
    const boardAdapter = createFakeBoardAdapter({
      projects: [aliasA, aliasB],
      notes: {},
    });
    let navigateFn: ReturnType<typeof useNavigate> | null = null;
    function Probe() {
      navigateFn = useNavigate();
      const location = useLocation();
      return (
        <div data-testid="test-location">
          {location.pathname}
          {location.search}
        </div>
      );
    }
    render(
      <MemoryRouter initialEntries={["/library"]}>
        <main>
          <Probe />
          <Routes>
            <Route
              element={<LibraryPage adapter={libraryAdapter} />}
              path="/library"
            />
            <Route
              element={<BoardPage adapter={boardAdapter} />}
              path="/board"
            />
            <Route
              element={
                <ProjectDetailPage
                  boardAdapter={boardAdapter}
                  libraryAdapter={libraryAdapter}
                />
              }
              path="/project/:projectId"
            />
          </Routes>
        </main>
      </MemoryRouter>,
    );

    const openFromLibrary = await screen.findByRole("link", {
      name: "open project Song B.flp",
    });
    expect(openFromLibrary.getAttribute("href")).toBe(
      "/project/file-1?location=loc-b",
    );
    await user.click(openFromLibrary);
    expect(
      await screen.findByRole("heading", { name: "Song A.flp" }),
    ).toBeTruthy();
    expect(screen.getByText(/current file:/).textContent).toContain(
      "Song B.flp",
    );
    expect(screen.getByTestId("test-location").textContent).toBe(
      "/project/file-1?location=loc-b",
    );

    await user.click(screen.getByRole("button", { name: "advance to Sketch" }));
    await waitFor(() =>
      expect(
        document.querySelector(".project-detail-header__stage")?.textContent,
      ).toContain("Sketch"),
    );
    expect(screen.getByText(/current file:/).textContent).toContain(
      "Song B.flp",
    );
    expect(screen.getByTestId("test-location").textContent).toBe(
      "/project/file-1?location=loc-b",
    );

    await act(async () => {
      await navigateFn?.(-1);
    });
    expect(
      await screen.findByRole("heading", { name: "Song B.flp" }),
    ).toBeTruthy();
    expect(screen.getByTestId("test-location").textContent).toBe("/library");

    await act(async () => {
      await navigateFn?.("/board");
    });
    await screen.findByRole("heading", { name: "production board" });
    const boardLinks = screen.getAllByRole("link", { name: "open project" });
    const openFromBoard = boardLinks.find((link) =>
      link.getAttribute("href")?.includes("location=loc-b"),
    );
    expect(openFromBoard).toBeTruthy();
    await user.click(openFromBoard as HTMLAnchorElement);
    expect(
      await screen.findByRole("heading", { name: "Song A.flp" }),
    ).toBeTruthy();
    expect(screen.getByText(/current file:/).textContent).toContain(
      "Song B.flp",
    );
    expect(screen.getByTestId("test-location").textContent).toBe(
      "/project/file-1?location=loc-b",
    );
  });
});
