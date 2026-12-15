import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { RouterProvider } from "react-router/dom";
import { describe, expect, it, vi } from "vitest";
import type { ScanRoot } from "../platform/contracts";
import { createFakePlatform } from "../platform/fake";
import type {
  LibraryScanAdapter,
  PublishedFileLocation,
} from "../library/contracts";
import { createFakeLibraryScanAdapter } from "../library/fake";
import { explorerFixture } from "../library/pluginExplorer.fixture";
import type { PluginExplorerResult } from "../library/pluginExplorer";
import { createFakeBoardAdapter, makeBoardProject } from "../board/fake";
import { createFruitboardMemoryRouter } from "./router";

const readyPlatform = createFakePlatform({
  status: "ok",
  runtime: "desktop",
  version: "1.2.3-test",
});

const rootAlpha: ScanRoot = {
  id: "root-a",
  displayName: "Alpha",
  canonicalPath: "C:\\Synthetic\\Alpha",
  mode: "localNtfs",
  enabled: true,
  availability: "available",
  lastErrorCode: null,
};

const rootBeta: ScanRoot = {
  id: "root-b",
  displayName: "Beta",
  canonicalPath: "D:\\Synthetic\\Beta",
  mode: "localNtfs",
  enabled: true,
  availability: "available",
  lastErrorCode: null,
};

const alphaOne: PublishedFileLocation = {
  projectFileId: "file-1",
  locationId: "loc-a1",
  rootId: rootAlpha.id,
  rootDisplayName: rootAlpha.displayName,
  rootCanonicalPath: rootAlpha.canonicalPath,
  fileName: "Alpha one.flp",
  relativePath: "a/Alpha one.flp",
  byteSize: "100",
  modifiedAt: "2026-01-01T00:00:00Z",
  presence: "present",
};

const alphaTwo: PublishedFileLocation = {
  projectFileId: "file-2",
  locationId: "loc-a2",
  rootId: rootAlpha.id,
  rootDisplayName: rootAlpha.displayName,
  rootCanonicalPath: rootAlpha.canonicalPath,
  fileName: "Alpha two.flp",
  relativePath: "b/Alpha two.flp",
  byteSize: "200",
  modifiedAt: "2026-01-02T00:00:00Z",
  presence: "present",
};

const betaMissing: PublishedFileLocation = {
  projectFileId: "file-3",
  locationId: "loc-b1",
  rootId: rootBeta.id,
  rootDisplayName: rootBeta.displayName,
  rootCanonicalPath: rootBeta.canonicalPath,
  fileName: "Beta.flp",
  relativePath: "Beta.flp",
  byteSize: "300",
  modifiedAt: "2026-01-03T00:00:00Z",
  presence: "missing",
};

function makeBoardAdapter(
  projects = [
    makeBoardProject({
      projectFileId: "file-1",
      locationId: "loc-a1",
      rootId: rootAlpha.id,
      rootDisplayName: rootAlpha.displayName,
      fileName: "Alpha one.flp",
      relativePath: "a/Alpha one.flp",
    }),
    makeBoardProject({
      projectFileId: "file-2",
      locationId: "loc-a2",
      rootId: rootAlpha.id,
      rootDisplayName: rootAlpha.displayName,
      fileName: "Alpha two.flp",
      relativePath: "b/Alpha two.flp",
      stageId: "ws_mix",
    }),
  ],
) {
  return createFakeBoardAdapter({ projects, notes: {} });
}

function renderApp({
  entry = "/library",
  libraryAdapter,
  boardAdapter,
}: {
  readonly entry?: string;
  readonly libraryAdapter: LibraryScanAdapter;
  readonly boardAdapter: ReturnType<typeof makeBoardAdapter>;
}) {
  const router = createFruitboardMemoryRouter(
    readyPlatform,
    [entry],
    libraryAdapter,
    "native",
    boardAdapter,
  );
  return {
    router,
    ...render(<RouterProvider router={router} />),
  };
}

describe("shell return state and navigation mapping", () => {
  it("restores the Library root, view, query, filters, sort, page, scroll and row link on Back", async () => {
    const user = userEvent.setup();
    const libraryAdapter = createFakeLibraryScanAdapter({
      roots: [rootAlpha, rootBeta],
      files: [alphaOne, alphaTwo, betaMissing],
      pageLimit: 1,
    });
    const boardAdapter = makeBoardAdapter();
    renderApp({ libraryAdapter, boardAdapter });

    await screen.findByRole("heading", { level: 1, name: "Library" });
    await screen.findByRole("heading", { name: "Alpha one.flp" });

    await user.selectOptions(screen.getByLabelText("Scan root"), rootBeta.id);
    await waitFor(() =>
      expect(screen.getByRole("heading", { name: "Beta.flp" })).toBeTruthy(),
    );
    await user.selectOptions(screen.getByLabelText("Scan root"), rootAlpha.id);
    await screen.findByRole("heading", { name: "Alpha one.flp" });

    await user.selectOptions(screen.getByLabelText("File status"), "present");
    await user.selectOptions(screen.getByLabelText("Sort by"), "newest");
    await screen.findByRole("heading", { name: "Alpha two.flp" });

    const search = screen.getByLabelText("Find a project");
    await user.type(search, "Alpha");
    await waitFor(() =>
      expect(
        libraryAdapter.calls.pageRequests.some(
          (request) =>
            request.view?.search === "Alpha" &&
            request.view.presence === "present" &&
            request.view.sort === "newest",
        ),
      ).toBe(true),
    );

    await user.click(screen.getByRole("button", { name: "Next library page" }));
    await screen.findByRole("heading", { name: "Alpha one.flp" });
    const main = document.querySelector<HTMLElement>(".main-content");
    expect(main).toBeTruthy();
    if (main !== null) main.scrollTop = 240;

    const openLink = screen.getByRole("link", {
      name: "Open project Alpha one.flp",
    });
    await user.click(openLink);

    const detailHeading = await screen.findByRole("heading", {
      level: 1,
      name: "Alpha one.flp",
    });
    await waitFor(() => expect(document.activeElement).toBe(detailHeading));
    expect(document.title).toBe("Alpha one.flp · Fruitboard");
    expect(
      screen.getByRole("link", { name: /^project / }).getAttribute("href"),
    ).toBe("/project/file-1?location=loc-a1");

    await user.click(screen.getByRole("button", { name: "Back" }));

    const restoredHeading = await screen.findByRole("heading", {
      level: 1,
      name: "Library",
    });
    const restoredLink = await screen.findByRole("link", {
      name: "Open project Alpha one.flp",
    });
    await waitFor(() => expect(document.activeElement).toBe(restoredLink));
    expect(document.activeElement).not.toBe(restoredHeading);
    expect(screen.getByLabelText<HTMLSelectElement>("Scan root").value).toBe(
      rootAlpha.id,
    );
    expect(screen.getByLabelText<HTMLSelectElement>("File status").value).toBe(
      "present",
    );
    expect(screen.getByLabelText<HTMLSelectElement>("Sort by").value).toBe(
      "newest",
    );
    expect(
      screen.getByLabelText<HTMLInputElement>("Find a project").value,
    ).toBe("Alpha");
    expect(
      within(
        screen.getByRole("navigation", { name: "Library pages" }),
      ).getByText("Page 2").textContent,
    ).toBe("Page 2");
    expect(
      document.querySelector<HTMLElement>(".main-content")?.scrollTop,
    ).toBe(240);
    expect(
      screen.getByRole("link", { name: /^project / }).getAttribute("href"),
    ).toBe("/project/file-1?location=loc-a1");
  });

  it("restarts pagination, keeps filters and announces a changed snapshot on return", async () => {
    const user = userEvent.setup();
    const libraryAdapter = createFakeLibraryScanAdapter({
      roots: [rootAlpha],
      files: [alphaOne, alphaTwo],
      pageLimit: 1,
    });
    const boardAdapter = makeBoardAdapter();
    renderApp({ libraryAdapter, boardAdapter });

    await screen.findByRole("heading", { name: "Alpha one.flp" });
    await user.selectOptions(screen.getByLabelText("File status"), "present");
    await user.selectOptions(screen.getByLabelText("Sort by"), "newest");
    await screen.findByRole("heading", { name: "Alpha two.flp" });
    await user.type(screen.getByLabelText("Find a project"), "Alpha");
    await waitFor(() =>
      expect(
        libraryAdapter.calls.pageRequests.some(
          (request) => request.view?.search === "Alpha",
        ),
      ).toBe(true),
    );
    await user.click(screen.getByRole("button", { name: "Next library page" }));
    await screen.findByRole("heading", { name: "Alpha one.flp" });
    await user.click(
      screen.getByRole("link", { name: "Open project Alpha one.flp" }),
    );
    await screen.findByRole("heading", { level: 1, name: "Alpha one.flp" });

    libraryAdapter.completeScan(rootAlpha.id, [
      {
        ...alphaOne,
        locationId: "loc-new",
        projectFileId: "file-new",
        fileName: "Fresh Alpha.flp",
        relativePath: "Fresh Alpha.flp",
      },
    ]);

    await user.click(screen.getByRole("button", { name: "Back" }));

    await screen.findByRole("heading", { name: "Fresh Alpha.flp" });
    expect(
      await screen.findByText(/The committed Library snapshot changed/),
    ).toBeTruthy();
    expect(screen.getByLabelText<HTMLSelectElement>("File status").value).toBe(
      "present",
    );
    expect(
      screen.getByLabelText<HTMLInputElement>("Find a project").value,
    ).toBe("Alpha");
    expect(screen.queryByText(/Page 2/)).toBeNull();
    const resultsHeading = screen.getByRole("heading", {
      name: "Project files",
    });
    await waitFor(() => expect(document.activeElement).toBe(resultsHeading));
  });

  it("restores Board query, filters, sort, scroll and the original card link on Back", async () => {
    const user = userEvent.setup();
    const libraryAdapter = createFakeLibraryScanAdapter({
      roots: [rootAlpha],
      files: [alphaOne, alphaTwo],
    });
    const boardAdapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "file-1",
          locationId: "loc-a1",
          fileName: "Song A.flp",
          relativePath: "Song A.flp",
          stageId: "ws_idea",
          bpm: 128,
        }),
        makeBoardProject({
          projectFileId: "file-2",
          locationId: "loc-a2",
          fileName: "Other B.flp",
          relativePath: "Other B.flp",
          stageId: "ws_mix",
          bpm: 92,
        }),
      ],
      notes: {},
    });
    renderApp({ entry: "/board", libraryAdapter, boardAdapter });

    await screen.findByRole("heading", { name: "Production board" });
    await screen.findByRole("heading", { name: "Song A.flp" });
    await user.type(screen.getByLabelText("Find a project"), "Song");
    await user.selectOptions(screen.getByLabelText("File status"), "present");
    await user.selectOptions(screen.getByLabelText("Stage"), "ws_idea");
    await user.selectOptions(screen.getByLabelText("Sort by"), "bpm");
    await user.selectOptions(screen.getByLabelText("Direction"), "desc");
    await waitFor(() => {
      expect(screen.queryByRole("heading", { name: "Other B.flp" })).toBeNull();
    });
    const main = document.querySelector<HTMLElement>(".main-content");
    if (main !== null) main.scrollTop = 180;
    const openLink = screen.getByRole("link", { name: "Open project" });
    await user.click(openLink);
    await screen.findByRole("heading", { level: 1, name: "Song A.flp" });

    await user.click(screen.getByRole("button", { name: "Back" }));

    const restoredLink = await screen.findByRole("link", {
      name: "Open project",
    });
    await waitFor(() => expect(document.activeElement).toBe(restoredLink));
    expect(
      screen.getByLabelText<HTMLInputElement>("Find a project").value,
    ).toBe("Song");
    expect(screen.getByLabelText<HTMLSelectElement>("File status").value).toBe(
      "present",
    );
    expect(screen.getByLabelText<HTMLSelectElement>("Stage").value).toBe(
      "ws_idea",
    );
    expect(screen.getByLabelText<HTMLSelectElement>("Sort by").value).toBe(
      "bpm",
    );
    expect(screen.getByLabelText<HTMLSelectElement>("Direction").value).toBe(
      "desc",
    );
    expect(
      document.querySelector<HTMLElement>(".main-content")?.scrollTop,
    ).toBe(180);
    expect(
      screen
        .getByRole("link", { name: /^board / })
        .getAttribute("aria-current"),
    ).toBe("page");
  });

  it("falls back to Library for a direct Detail entry and reopens the selected location from the Project tab", async () => {
    const user = userEvent.setup();
    const libraryAdapter = createFakeLibraryScanAdapter({
      roots: [rootAlpha],
      files: [alphaOne, alphaTwo],
    });
    const aliasB = makeBoardProject({
      projectFileId: "file-1",
      locationId: "loc-a2",
      rootId: rootAlpha.id,
      rootDisplayName: rootAlpha.displayName,
      fileName: "Alpha two.flp",
      relativePath: "b/Alpha two.flp",
    });
    const boardAdapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "file-1",
          locationId: "loc-a1",
          rootId: rootAlpha.id,
          rootDisplayName: rootAlpha.displayName,
          fileName: "Alpha one.flp",
          relativePath: "a/Alpha one.flp",
        }),
        aliasB,
      ],
      notes: {},
    });
    const { router } = renderApp({
      entry: "/project/file-1?location=loc-a2",
      libraryAdapter,
      boardAdapter,
    });

    await screen.findByRole("heading", { level: 1, name: "Alpha one.flp" });
    expect(screen.getByText(/Current file:/).textContent).toContain(
      "Alpha two.flp",
    );
    expect(
      screen.getByRole("link", { name: /^project / }).getAttribute("href"),
    ).toBe("/project/file-1?location=loc-a2");

    await user.click(screen.getByRole("button", { name: "Back" }));
    await screen.findByRole("heading", { level: 1, name: "Library" });
    expect(router.state.location.pathname).toBe("/library");

    const projectTab = screen.getByRole("link", { name: /^project / });
    expect(projectTab.getAttribute("href")).toBe(
      "/project/file-1?location=loc-a2",
    );
    await user.click(projectTab);
    await screen.findByRole("heading", { level: 1, name: "Alpha one.flp" });
    expect(screen.getByText(/Current file:/).textContent).toContain(
      "Alpha two.flp",
    );
    expect(router.state.location.search).toBe("?location=loc-a2");
  });

  it("opens Plugins as an expanded Library subview, focuses its heading and preserves the Library return entry", async () => {
    const user = userEvent.setup();
    const fixture = explorerFixture();
    const readExplorer = vi.fn((): Promise<PluginExplorerResult> =>
      Promise.resolve(fixture),
    );
    const base = createFakeLibraryScanAdapter({
      roots: [rootAlpha],
      files: [alphaOne, alphaTwo],
    });
    const libraryAdapter: LibraryScanAdapter = {
      ...base,
      getPluginExplorer: readExplorer,
    };
    const boardAdapter = makeBoardAdapter();
    const { router } = renderApp({ libraryAdapter, boardAdapter });

    await screen.findByRole("heading", { name: "Alpha one.flp" });
    const search = screen.getByLabelText("Find a project");
    await user.type(search, "Alpha");
    await waitFor(() =>
      expect(
        base.calls.pageRequests.some(
          (request) => request.view?.search === "Alpha",
        ),
      ).toBe(true),
    );
    const jump = await screen.findByRole("link", { name: "Plugins" });
    await user.click(jump);

    await waitFor(() => {
      expect(router.state.location.pathname).toBe("/library");
      expect(router.state.location.search).toBe("?view=plugins");
    });
    const explorerHeading = await screen.findByRole("heading", {
      name: "Plugin Explorer",
    });
    await waitFor(() => expect(document.activeElement).toBe(explorerHeading));
    expect(
      await screen.findByRole("button", { name: "Close Plugin Explorer" }),
    ).toBeTruthy();
    expect(
      screen
        .getByRole("link", { name: /^plugins / })
        .getAttribute("aria-current"),
    ).toBe("page");
    expect(
      screen
        .getByRole("link", { name: /^library / })
        .getAttribute("aria-current"),
    ).toBeNull();
    await waitFor(() => expect(readExplorer).toHaveBeenCalledTimes(1));

    await act(async () => {
      await router.navigate(-1);
    });
    await screen.findByRole("heading", { level: 1, name: "Library" });
    const restoredJump = await screen.findByRole("link", { name: "Plugins" });
    await waitFor(() => expect(document.activeElement).toBe(restoredJump));
    expect(
      screen.getByLabelText<HTMLInputElement>("Find a project").value,
    ).toBe("Alpha");
    expect(
      screen.queryByRole("button", { name: "Close Plugin Explorer" }),
    ).toBeNull();
    expect(
      screen.getByRole("button", { name: "Open Plugin Explorer" }),
    ).toBeTruthy();
  });

  it("offers folder setup when Plugins has no root and keeps the Plugins heading focusable", async () => {
    const libraryAdapter = createFakeLibraryScanAdapter({
      roots: [],
      files: [],
    });
    const boardAdapter = makeBoardAdapter();
    renderApp({
      entry: "/library?view=plugins",
      libraryAdapter,
      boardAdapter,
    });

    const heading = await screen.findByRole("heading", {
      name: "Plugin Explorer",
    });
    await waitFor(() => expect(document.activeElement).toBe(heading));
    expect(screen.getByText(/No scan root is selected/)).toBeTruthy();
    expect(
      screen
        .getByRole("link", { name: "Open Preferences" })
        .getAttribute("href"),
    ).toBe("/preferences");
    expect(
      screen.getByRole("heading", { level: 1, name: "Plugins" }),
    ).toBeTruthy();
  });
});
