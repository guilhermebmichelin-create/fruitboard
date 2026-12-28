import { chooseOption } from "../test/chooseOption";
import {
  act,
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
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
  mediaPlaybackAvailable: true,
});

const rootAlpha: ScanRoot = {
  id: "root-a",
  displayName: "Alpha",
  canonicalPath: "C:\\Synthetic\\Alpha",
  mode: "localNtfs",
  enabled: true,
  availability: "available",
  lastErrorCode: null,
  mediaReadGranted: false,
  mediaReadGrantedAtMs: null,
};

const rootBeta: ScanRoot = {
  id: "root-b",
  displayName: "Beta",
  canonicalPath: "D:\\Synthetic\\Beta",
  mode: "localNtfs",
  enabled: true,
  availability: "available",
  lastErrorCode: null,
  mediaReadGranted: false,
  mediaReadGrantedAtMs: null,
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
  it("returns to the same recent project, stage and scroll position from details", async () => {
    const user = userEvent.setup();
    const libraryAdapter = createFakeLibraryScanAdapter({
      roots: [rootAlpha],
      files: [alphaOne, alphaTwo],
    });
    const { router } = renderApp({
      entry: "/",
      libraryAdapter,
      boardAdapter: makeBoardAdapter(),
    });
    await user.click(await screen.findByRole("button", { name: /Mix/ }));
    const main = screen.getByRole("main");
    main.scrollTop = 218;
    await user.click(screen.getByRole("link", { name: /Alpha two.flp/ }));
    await user.click(
      await screen.findByRole("button", { name: "back to home" }),
    );
    const link = await screen.findByRole("link", { name: /Alpha two.flp/ });
    expect(document.activeElement).toBe(link);
    expect(main.scrollTop).toBe(218);
    expect(screen.queryByText("Alpha one.flp")).toBeNull();
    expect(router.state.location.pathname).toBe("/");
  });

  it("restores the Library root, view, query, filters, sort, page, scroll and row link on Back", async () => {
    const user = userEvent.setup();
    const libraryAdapter = createFakeLibraryScanAdapter({
      roots: [rootAlpha, rootBeta],
      files: [alphaOne, alphaTwo, betaMissing],
      pageLimit: 1,
    });
    const boardAdapter = makeBoardAdapter();
    renderApp({ libraryAdapter, boardAdapter });

    await screen.findByRole("heading", { level: 1, name: "library" });
    await screen.findByRole("heading", { name: "Alpha one.flp" });

    await chooseOption(user, screen.getByLabelText("scan root"), rootBeta.id);
    await waitFor(() =>
      expect(screen.getByRole("heading", { name: "Beta.flp" })).toBeTruthy(),
    );
    await chooseOption(user, screen.getByLabelText("scan root"), rootAlpha.id);
    await screen.findByRole("heading", { name: "Alpha one.flp" });

    await chooseOption(user, screen.getByLabelText("file status"), "present");
    await chooseOption(user, screen.getByLabelText("sort by"), "newest");
    await screen.findByRole("heading", { name: "Alpha two.flp" });

    const search = screen.getByLabelText("find a project");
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

    await user.click(screen.getByRole("button", { name: "next library page" }));
    await screen.findByRole("heading", { name: "Alpha one.flp" });
    const main = document.querySelector<HTMLElement>(".main-content");
    expect(main).toBeTruthy();
    if (main !== null) main.scrollTop = 240;

    const openLink = screen.getByRole("link", {
      name: "open project Alpha one.flp",
    });
    await user.click(openLink);

    const detailHeading = await screen.findByRole("heading", {
      level: 1,
      name: "Alpha one.flp",
    });
    await waitFor(() => expect(document.activeElement).toBe(detailHeading));
    expect(document.title).toBe("Alpha one.flp · Fruitboard");
    expect(
      screen.getByRole("button", { name: "back to library" }).textContent,
    ).toBe("back to library");
    expect(
      screen
        .getByRole("link", { name: /^library / })
        .getAttribute("aria-current"),
    ).toBe("page");

    await user.click(screen.getByRole("button", { name: "back to library" }));

    const restoredHeading = await screen.findByRole("heading", {
      level: 1,
      name: "library",
    });
    const restoredLink = await screen.findByRole("link", {
      name: "open project Alpha one.flp",
    });
    await waitFor(() => expect(document.activeElement).toBe(restoredLink));
    expect(document.activeElement).not.toBe(restoredHeading);
    expect(screen.getByLabelText<HTMLButtonElement>("scan root").value).toBe(
      rootAlpha.id,
    );
    expect(screen.getByLabelText<HTMLButtonElement>("file status").value).toBe(
      "present",
    );
    expect(screen.getByLabelText<HTMLButtonElement>("sort by").value).toBe(
      "newest",
    );
    expect(
      screen.getByLabelText<HTMLInputElement>("find a project").value,
    ).toBe("Alpha");
    expect(
      within(
        screen.getByRole("navigation", { name: "library pages" }),
      ).getByText("page 2").textContent,
    ).toBe("page 2");
    expect(
      document.querySelector<HTMLElement>(".main-content")?.scrollTop,
    ).toBe(240);
    expect(
      screen
        .getByRole("link", { name: /^library / })
        .getAttribute("aria-current"),
    ).toBe("page");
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
    await chooseOption(user, screen.getByLabelText("file status"), "present");
    await chooseOption(user, screen.getByLabelText("sort by"), "newest");
    await screen.findByRole("heading", { name: "Alpha two.flp" });
    await user.type(screen.getByLabelText("find a project"), "Alpha");
    await waitFor(() =>
      expect(
        libraryAdapter.calls.pageRequests.some(
          (request) => request.view?.search === "Alpha",
        ),
      ).toBe(true),
    );
    await user.click(screen.getByRole("button", { name: "next library page" }));
    await screen.findByRole("heading", { name: "Alpha one.flp" });
    await user.click(
      screen.getByRole("link", { name: "open project Alpha one.flp" }),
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

    await user.click(screen.getByRole("button", { name: /^back/ }));

    await screen.findByRole("heading", { name: "Fresh Alpha.flp" });
    expect(
      await screen.findByText(/the committed library snapshot changed/),
    ).toBeTruthy();
    expect(screen.getByLabelText<HTMLButtonElement>("file status").value).toBe(
      "present",
    );
    expect(
      screen.getByLabelText<HTMLInputElement>("find a project").value,
    ).toBe("Alpha");
    expect(screen.queryByText(/page 2/)).toBeNull();
    const resultsHeading = screen.getByRole("heading", {
      name: "project files",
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

    await screen.findByRole("heading", { name: "production board" });
    await screen.findByRole("heading", { name: "Song A.flp" });
    await user.type(screen.getByLabelText("find a project"), "Song");
    await chooseOption(user, screen.getByLabelText("file status"), "present");
    await chooseOption(user, screen.getByLabelText("stage"), "ws_idea");
    await chooseOption(user, screen.getByLabelText("sort by"), "bpm");
    await chooseOption(user, screen.getByLabelText("direction"), "desc");
    await waitFor(() => {
      expect(screen.queryByRole("heading", { name: "Other B.flp" })).toBeNull();
    });
    const main = document.querySelector<HTMLElement>(".main-content");
    if (main !== null) main.scrollTop = 180;
    const openLink = screen.getByRole("link", { name: "open project" });
    await user.click(openLink);
    await screen.findByRole("heading", { level: 1, name: "Song A.flp" });
    expect(
      screen.getByRole("button", { name: "back to board" }).textContent,
    ).toBe("back to board");
    expect(
      screen
        .getByRole("link", { name: /^board / })
        .getAttribute("aria-current"),
    ).toBe("page");

    await user.click(screen.getByRole("button", { name: /^back/ }));

    const restoredLink = await screen.findByRole("link", {
      name: "open project",
    });
    await waitFor(() => expect(document.activeElement).toBe(restoredLink));
    expect(
      screen.getByLabelText<HTMLInputElement>("find a project").value,
    ).toBe("Song");
    expect(screen.getByLabelText<HTMLButtonElement>("file status").value).toBe(
      "present",
    );
    expect(screen.getByLabelText<HTMLButtonElement>("stage").value).toBe(
      "ws_idea",
    );
    expect(screen.getByLabelText<HTMLButtonElement>("sort by").value).toBe(
      "bpm",
    );
    expect(screen.getByLabelText<HTMLButtonElement>("direction").value).toBe(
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

  it("does not re-announce the restored note-search count on Back", async () => {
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
        }),
        makeBoardProject({
          projectFileId: "file-2",
          locationId: "loc-a2",
          fileName: "Other B.flp",
          relativePath: "Other B.flp",
          stageId: "ws_mix",
        }),
      ],
      notes: {
        "file-1": { title: "Verse ideas", body: "first draft" },
      },
    });
    renderApp({ entry: "/board", libraryAdapter, boardAdapter });

    await screen.findByRole("heading", { name: "Song A.flp" });
    await screen.findByRole("heading", { name: "Other B.flp" });
    fireEvent.change(screen.getByRole("searchbox", { name: "Search notes" }), {
      target: { value: "verse" },
    });
    await waitFor(() => {
      expect(screen.queryByRole("heading", { name: "Other B.flp" })).toBeNull();
    });
    const filterStatus = screen.getByRole("status", {
      name: "board filter results",
    });
    // Typing the note search mid-session still announces its match count.
    await waitFor(() => expect(filterStatus.textContent).toContain("1 match."));
    await user.click(screen.getByRole("link", { name: "open project" }));
    await screen.findByRole("heading", { level: 1, name: "Song A.flp" });

    await user.click(screen.getByRole("button", { name: /^back/ }));

    const restoredLink = await screen.findByRole("link", {
      name: "open project",
    });
    await waitFor(() => expect(document.activeElement).toBe(restoredLink));
    expect(
      screen.getByRole<HTMLInputElement>("searchbox", { name: "Search notes" })
        .value,
    ).toBe("verse");
    // Focus restoration is the single announcement on return. Past the
    // 300 ms settle debounce, the restored load must stay silent in the
    // persistent filter-results status instead of repeating the count.
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 450));
    });
    expect(
      screen.getByRole("status", { name: "board filter results" }).textContent,
    ).toBe("");
  });

  it("falls back to Library for direct Detail entry and keeps clicked project locations", async () => {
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
    expect(screen.getByText(/current file:/).textContent).toContain(
      "Alpha two.flp",
    );
    expect(
      screen.getByRole("button", { name: "back to library" }).textContent,
    ).toBe("back to library");
    expect(
      screen
        .getByRole("navigation", { name: "primary" })
        .querySelector('[data-tab="project"]'),
    ).toBeNull();

    await user.click(screen.getByRole("button", { name: "back to library" }));
    await screen.findByRole("heading", { level: 1, name: "library" });
    expect(router.state.location.pathname).toBe("/library");

    await user.click(
      await screen.findByRole("link", { name: "open project Alpha one.flp" }),
    );
    await screen.findByRole("heading", { level: 1, name: "Alpha one.flp" });
    expect(screen.getByText(/current file:/).textContent).toContain(
      "Alpha one.flp",
    );
    expect(router.state.location.search).toBe("?location=loc-a1");
    expect(
      screen.getByRole("button", { name: "back to library" }).textContent,
    ).toBe("back to library");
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
    const search = screen.getByLabelText("find a project");
    await user.type(search, "Alpha");
    await waitFor(() =>
      expect(
        base.calls.pageRequests.some(
          (request) => request.view?.search === "Alpha",
        ),
      ).toBe(true),
    );
    const jump = await screen.findByRole("link", { name: "plugins" });
    await user.click(jump);

    await waitFor(() => {
      expect(router.state.location.pathname).toBe("/library");
      expect(router.state.location.search).toBe("?view=plugins");
    });
    const explorerHeading = await screen.findByRole("heading", {
      name: "plugin explorer",
    });
    await waitFor(() => expect(document.activeElement).toBe(explorerHeading));
    expect(
      await screen.findByRole("button", { name: "close plugin explorer" }),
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
    await screen.findByRole("heading", { level: 1, name: "library" });
    const restoredJump = await screen.findByRole("link", { name: "plugins" });
    await waitFor(() => expect(document.activeElement).toBe(restoredJump));
    expect(
      screen.getByLabelText<HTMLInputElement>("find a project").value,
    ).toBe("Alpha");
    expect(
      screen.queryByRole("button", { name: "close plugin explorer" }),
    ).toBeNull();
    expect(
      screen.getByRole("button", { name: "open plugin explorer" }),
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
      name: "plugin explorer",
    });
    await waitFor(() => expect(document.activeElement).toBe(heading));
    expect(screen.getByText(/no scan root is selected/)).toBeTruthy();
    expect(
      screen
        .getByRole("link", { name: "open preferences" })
        .getAttribute("href"),
    ).toBe("/preferences");
    expect(
      screen.getByRole("heading", { level: 1, name: "plugins" }),
    ).toBeTruthy();
  });

  it("focuses the Library heading after Back from a direct Detail entry", async () => {
    const user = userEvent.setup();
    const libraryAdapter = createFakeLibraryScanAdapter({
      roots: [rootAlpha],
      files: [alphaOne],
    });
    const boardAdapter = makeBoardAdapter();
    renderApp({
      entry: "/project/file-1",
      libraryAdapter,
      boardAdapter,
    });

    await screen.findByRole("heading", { level: 1, name: "Alpha one.flp" });
    await user.click(screen.getByRole("button", { name: /^back/ }));

    const libraryHeading = await screen.findByRole("heading", {
      level: 1,
      name: "library",
    });
    await waitFor(() => expect(document.activeElement).toBe(libraryHeading));
  });

  it("restores Plugins heading focus and scroll on browser Back", async () => {
    const user = userEvent.setup();
    const fixture = explorerFixture(rootAlpha.id);
    const readExplorer = vi.fn((): Promise<PluginExplorerResult> =>
      Promise.resolve(fixture),
    );
    const base = createFakeLibraryScanAdapter({
      roots: [rootAlpha],
      files: [alphaOne],
    });
    const libraryAdapter: LibraryScanAdapter = {
      ...base,
      getPluginExplorer: readExplorer,
    };
    const { router } = renderApp({
      libraryAdapter,
      boardAdapter: makeBoardAdapter(),
    });

    await screen.findByRole("heading", { name: "Alpha one.flp" });
    await user.click(screen.getByRole("link", { name: "plugins" }));
    const heading = await screen.findByRole("heading", {
      name: "plugin explorer",
    });
    await waitFor(() => expect(document.activeElement).toBe(heading));
    await screen.findByRole("button", { name: "close plugin explorer" });
    const main = document.querySelector<HTMLElement>(".main-content");
    expect(main).not.toBeNull();
    if (main !== null) {
      main.scrollTop = 140;
      main.dispatchEvent(new Event("scroll"));
    }

    await user.click(
      screen.getByRole("link", { name: "preferences 06 · setup" }),
    );
    await screen.findByRole("heading", { level: 1, name: "preferences" });

    await act(async () => {
      await router.navigate(-1);
    });
    const restoredHeading = await screen.findByRole("heading", {
      name: "plugin explorer",
    });
    await waitFor(() => expect(document.activeElement).toBe(restoredHeading));
    await waitFor(() =>
      expect(
        document.querySelector<HTMLElement>(".main-content")?.scrollTop,
      ).toBe(140),
    );
  });

  it("focuses the Library error heading when the return read fails", async () => {
    const user = userEvent.setup();
    const libraryAdapter = createFakeLibraryScanAdapter({
      roots: [rootAlpha],
      files: [alphaOne],
    });
    renderApp({ libraryAdapter, boardAdapter: makeBoardAdapter() });

    await screen.findByRole("heading", { name: "Alpha one.flp" });
    await user.click(
      screen.getByRole("link", { name: "open project Alpha one.flp" }),
    );
    await screen.findByRole("heading", { level: 1, name: "Alpha one.flp" });
    libraryAdapter.setPageError("internal");

    await user.click(screen.getByRole("button", { name: /^back/ }));
    const errorHeading = await screen.findByRole("heading", {
      name: "library results unavailable",
    });
    expect(errorHeading.getAttribute("tabindex")).toBe("-1");
    await waitFor(() => expect(document.activeElement).toBe(errorHeading));
  });

  it("focuses the no-matches heading when the returned row is filtered out", async () => {
    const user = userEvent.setup();
    const libraryAdapter = createFakeLibraryScanAdapter({
      roots: [rootAlpha],
      files: [alphaOne, alphaTwo],
    });
    renderApp({ libraryAdapter, boardAdapter: makeBoardAdapter() });

    await screen.findByRole("heading", { name: "Alpha one.flp" });
    await user.type(screen.getByLabelText("find a project"), "Alpha");
    await waitFor(() =>
      expect(
        libraryAdapter.calls.pageRequests.some(
          (request) => request.view?.search === "Alpha",
        ),
      ).toBe(true),
    );
    await user.click(
      screen.getByRole("link", { name: "open project Alpha one.flp" }),
    );
    await screen.findByRole("heading", { level: 1, name: "Alpha one.flp" });

    libraryAdapter.completeScan(rootAlpha.id, [
      {
        ...alphaOne,
        locationId: "loc-other",
        projectFileId: "file-other",
        fileName: "Other.flp",
        relativePath: "Other.flp",
      },
    ]);

    await user.click(screen.getByRole("button", { name: /^back/ }));
    const emptyHeading = await screen.findByRole("heading", {
      name: "no matching projects",
    });
    expect(emptyHeading.getAttribute("tabindex")).toBe("-1");
    await waitFor(() => expect(document.activeElement).toBe(emptyHeading));
  });

  it("focuses the Board error heading when the return read fails", async () => {
    const user = userEvent.setup();
    const libraryAdapter = createFakeLibraryScanAdapter({
      roots: [rootAlpha],
      files: [alphaOne],
    });
    const baseBoard = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "file-1",
          locationId: "loc-a1",
          fileName: "Song A.flp",
          relativePath: "Song A.flp",
          stageId: "ws_idea",
        }),
      ],
      notes: {},
    });
    let failRead = false;
    const boardAdapter = {
      ...baseBoard,
      getBoard: () =>
        failRead
          ? Promise.reject(new Error("board read failed"))
          : baseBoard.getBoard(),
    };
    renderApp({
      entry: "/board",
      libraryAdapter,
      boardAdapter,
    });

    await screen.findByRole("heading", { name: "Song A.flp" });
    await user.click(screen.getByRole("link", { name: "open project" }));
    await screen.findByRole("heading", { level: 1, name: "Song A.flp" });
    failRead = true;

    await user.click(screen.getByRole("button", { name: "back to board" }));
    const errorHeading = await screen.findByRole("heading", {
      name: "board unavailable",
    });
    expect(errorHeading.getAttribute("tabindex")).toBe("-1");
    await waitFor(() => expect(document.activeElement).toBe(errorHeading));
  });

  it("closes Plugins without pushing a second Library history entry", async () => {
    const user = userEvent.setup();
    const fixture = explorerFixture(rootAlpha.id);
    const base = createFakeLibraryScanAdapter({
      roots: [rootAlpha],
      files: [alphaOne],
    });
    const libraryAdapter: LibraryScanAdapter = {
      ...base,
      getPluginExplorer: vi.fn((): Promise<PluginExplorerResult> =>
        Promise.resolve(fixture),
      ),
    };
    const { router } = renderApp({
      entry: "/",
      libraryAdapter,
      boardAdapter: makeBoardAdapter(),
    });
    await screen.findByRole("heading", { level: 1, name: "home" });

    await user.click(screen.getByRole("link", { name: /^plugins / }));
    await screen.findByRole("heading", { name: "plugin explorer" });
    await user.click(
      await screen.findByRole("button", { name: "close plugin explorer" }),
    );

    await waitFor(() => {
      expect(router.state.location.pathname).toBe("/library");
      expect(router.state.location.search).toBe("");
    });
    await act(async () => {
      await router.navigate(-1);
    });
    await waitFor(() => expect(router.state.location.pathname).toBe("/"));
  });

  it("reads Explorer once on a direct Plugins entry after the committed snapshot loads", async () => {
    const fixture = explorerFixture(rootAlpha.id);
    const readExplorer = vi.fn((): Promise<PluginExplorerResult> =>
      Promise.resolve(fixture),
    );
    const base = createFakeLibraryScanAdapter({
      roots: [rootAlpha],
      files: [alphaOne],
    });
    const libraryAdapter: LibraryScanAdapter = {
      ...base,
      getPluginExplorer: readExplorer,
    };
    renderApp({
      entry: "/library?view=plugins",
      libraryAdapter,
      boardAdapter: makeBoardAdapter(),
    });

    await screen.findByRole("heading", { name: "plugin explorer" });
    await screen.findByText(/exact saved plugin groups across/);
    expect(readExplorer).toHaveBeenCalledTimes(1);
    expect(readExplorer).toHaveBeenCalledWith(rootAlpha.id);
  });
});
