import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { createMemoryRouter } from "react-router";
import { RouterProvider } from "react-router/dom";
import { describe, expect, it, vi } from "vitest";
import { createFakeBoardAdapter, makeBoardProject } from "../board/fake";
import { createFakeLibraryScanAdapter } from "../library/fake";
import { savedDetails } from "../library/projectDetails.fixture";
import type { PlatformPort } from "../platform/contracts";
import {
  createFailingPlatform,
  createFakePlatform,
  pendingScanRootMethods,
} from "../platform/fake";
import { createFruitboardMemoryRouter, createRoutes } from "./router";

const readyPlatform = createFakePlatform({
  status: "ok",
  runtime: "desktop",
  version: "1.2.3-test",
  mediaPlaybackAvailable: true,
});

const loadingPlatform: PlatformPort = {
  getAppHealth: () => new Promise(() => undefined),
  getStartupView: () => new Promise(() => undefined),
  setStartupView: () => new Promise(() => undefined),
  ...pendingScanRootMethods,
};

const errorPlatform = createFailingPlatform();

function BrokenPage(): never {
  throw new Error("Bearer secret C:\\Users\\producer\\private.flp");
}

function renderApp(initialEntry = "/", platform: PlatformPort = readyPlatform) {
  const router = createFruitboardMemoryRouter(platform, [initialEntry]);

  return {
    router,
    ...render(<RouterProvider router={router} />),
  };
}

function installCompactQuery(initialCompact: boolean) {
  let compact = initialCompact;
  const listeners = new Set<(event: MediaQueryListEvent) => void>();
  const originalMatchMedia = window.matchMedia?.bind(window);
  const mediaQueryList = {
    get matches() {
      return compact;
    },
    media: "(max-width: 47.999rem)",
    onchange: null,
    addEventListener: (
      _type: string,
      listener: (event: MediaQueryListEvent) => void,
    ) => listeners.add(listener),
    removeEventListener: (
      _type: string,
      listener: (event: MediaQueryListEvent) => void,
    ) => listeners.delete(listener),
    addListener: () => undefined,
    removeListener: () => undefined,
    dispatchEvent: () => true,
  } as unknown as MediaQueryList;
  Object.defineProperty(window, "matchMedia", {
    configurable: true,
    writable: true,
    value: vi.fn(() => mediaQueryList),
  });
  return {
    setCompact(next: boolean) {
      compact = next;
      for (const listener of listeners) {
        listener({ matches: compact } as MediaQueryListEvent);
      }
    },
    // Flip the query result without delivering a media-change or resize
    // event, simulating a viewport change whose notification was deferred
    // or dropped by the native host (see the Project Detail resize-clip
    // smoke defect). The shell must still recover through its other
    // viewport signals.
    setMatchesSilently(next: boolean) {
      compact = next;
    },
    restore() {
      if (originalMatchMedia === undefined) {
        Reflect.deleteProperty(window, "matchMedia");
        return;
      }
      Object.defineProperty(window, "matchMedia", {
        configurable: true,
        writable: true,
        value: originalMatchMedia,
      });
    },
  };
}

function installVisualViewport() {
  const listeners = new Set<EventListener>();
  const original = window.visualViewport ?? undefined;
  const fake = {
    width: 1280,
    height: 800,
    addEventListener: (_type: string, listener: EventListener) =>
      listeners.add(listener),
    removeEventListener: (_type: string, listener: EventListener) =>
      listeners.delete(listener),
  } as unknown as VisualViewport;
  Object.defineProperty(window, "visualViewport", {
    configurable: true,
    value: fake,
  });
  return {
    fireResize() {
      for (const listener of listeners) {
        listener(new Event("resize"));
      }
    },
    restore() {
      if (original === undefined) {
        Reflect.deleteProperty(window, "visualViewport");
        return;
      }
      Object.defineProperty(window, "visualViewport", {
        configurable: true,
        value: original,
      });
    },
  };
}

function renderProjectDetailApp() {
  const boardAdapter = createFakeBoardAdapter({
    projects: [
      makeBoardProject({
        projectFileId: "song-1",
        fileName: "Amber.flp",
        stageId: "ws_arrangement",
        progressPercent: 43,
        bpm: 128,
        flTimeMs: "11520000",
      }),
    ],
    notes: { "song-1": { title: "Bridge lift", body: "Try minor lift" } },
  });
  const libraryAdapter = {
    ...createFakeLibraryScanAdapter(),
    getProjectDetails: (record: { rootId: string; locationId: string }) =>
      Promise.resolve({
        ...savedDetails(),
        rootId: record.rootId,
        locationId: record.locationId,
      }),
    listScanStatuses: () => Promise.resolve([]),
  };
  const router = createFruitboardMemoryRouter(
    readyPlatform,
    ["/project/song-1"],
    libraryAdapter,
    "native",
    boardAdapter,
  );
  return render(<RouterProvider router={router} />);
}

async function expectPopulatedProjectDetail() {
  await waitFor(() => {
    expect(
      document.querySelector('[data-project-detail-state="populated"]'),
    ).toBeTruthy();
  });
}

function shellLayout(): string | null {
  return (
    document
      .querySelector(".app-enclosure")
      ?.getAttribute("data-shell-layout") ?? null
  );
}

describe("FruitboardApp", () => {
  it("renders the routed shell, navigation, Home plane and native health", async () => {
    renderApp();

    expect(screen.getByRole("banner")).toBeTruthy();
    expect(screen.getByRole("navigation", { name: "primary" })).toBeTruthy();
    const main = screen.getByRole("main");
    expect(main.getAttribute("aria-labelledby")).toBe("page-title");
    const heading = screen.getByRole("heading", { level: 1, name: "home" });
    expect(main.contains(heading)).toBe(true);
    expect(heading.getAttribute("tabindex")).toBe("-1");
    expect(document.title).toBe("home · Fruitboard");
    expect(document.querySelector('[data-shell-state="initial"]')).toBeTruthy();

    expect(await screen.findByText("connected")).toBeTruthy();
    expect(screen.getByText("v1.2.3-test")).toBeTruthy();
    expect(screen.getByText("fb-01")).toBeTruthy();
    expect(
      screen
        .getByRole("link", { name: "fruitboard fb-01 home" })
        .getAttribute("aria-current"),
    ).toBeNull();
    expect(
      screen.getByRole("link", { name: /^preferences / }).getAttribute("href"),
    ).toBe("/preferences");

    const primary = screen.getByRole("navigation", { name: "primary" });
    const tabs = within(primary).getAllByRole("link");
    expect(tabs.map((tab) => tab.getAttribute("data-tab"))).toEqual([
      "home",
      "releases",
      "board",
      "library",
      "plugins",
      "preferences",
    ]);
    expect(tabs.map((tab) => tab.getAttribute("href"))).toEqual([
      "/",
      "/releases",
      "/board",
      "/library",
      "/library?view=plugins",
      "/preferences",
    ]);
    expect(
      screen.getByRole("link", { name: /^home / }).getAttribute("aria-current"),
    ).toBe("page");
    expect(primary.querySelector('[data-tab="project"]')).toBeNull();

    expect(screen.getAllByRole("link", { name: "open library" })).toHaveLength(
      1,
    );
    expect(
      screen.getByRole("link", { name: "manage folders" }).getAttribute("href"),
    ).toBe("/preferences");
  });

  it("keeps skip navigation first and focuses the one routed h1 on forward navigation", async () => {
    const user = userEvent.setup();
    renderApp();
    await screen.findByText("connected");

    await user.tab();
    expect(document.activeElement).toBe(
      screen.getByRole("link", { name: "skip to main content" }),
    );

    await user.tab();
    expect(document.activeElement).toBe(
      screen.getByRole("link", { name: "fruitboard fb-01 home" }),
    );

    await user.tab();
    expect(document.activeElement).toBe(
      screen.getByRole("link", { name: /^home / }),
    );

    await user.tab();
    expect(document.activeElement).toBe(
      screen.getByRole("link", { name: /^releases / }),
    );

    await user.tab();
    expect(document.activeElement).toBe(
      screen.getByRole("link", { name: /^board / }),
    );

    await user.tab();
    const libraryLink = screen.getByRole("link", { name: /^library / });
    expect(document.activeElement).toBe(libraryLink);

    await user.keyboard("{Enter}");
    const libraryHeading = await screen.findByRole("heading", {
      level: 1,
      name: "library",
    });
    await waitFor(() => {
      expect(document.activeElement).toBe(libraryHeading);
    });
    expect(document.title).toBe("library · Fruitboard");
    expect(screen.getByRole("main").getAttribute("aria-labelledby")).toBe(
      "page-title",
    );
    expect(
      screen
        .getByRole("link", { name: /^library / })
        .getAttribute("aria-current"),
    ).toBe("page");
    expect(
      screen
        .getByRole("navigation", { name: "primary" })
        .querySelectorAll('[aria-current="page"]'),
    ).toHaveLength(1);
  });

  it("lets the skip link focus the named main content without changing routes", async () => {
    const user = userEvent.setup();
    const { router } = renderApp();

    await user.click(
      screen.getByRole("link", { name: "skip to main content" }),
    );

    expect(document.activeElement).toBe(screen.getByRole("main"));
    expect(router.state.location.pathname).toBe("/");
  });

  it("renders Preferences as a primary tab without a back key", async () => {
    const user = userEvent.setup();
    renderApp("/board");
    await screen.findByRole("heading", { level: 1, name: "board" });

    await user.click(screen.getByRole("link", { name: /^preferences / }));
    await screen.findByRole("heading", { level: 1, name: "preferences" });
    expect(document.title).toBe("preferences · Fruitboard");
    expect(
      screen
        .getByRole("link", { name: /^preferences / })
        .getAttribute("aria-current"),
    ).toBe("page");
    const screenHeader = screen
      .getByRole("main")
      .querySelector<HTMLElement>(".screen-head");
    if (screenHeader === null) {
      throw new Error("Preferences screen header should be rendered");
    }
    expect(
      within(screenHeader).queryByRole("button", { name: /^back/ }),
    ).toBeNull();
  });

  it("opens Releases with an English unavailable state", async () => {
    const user = userEvent.setup();
    renderApp("/preferences");
    await screen.findByRole("heading", { level: 1, name: "preferences" });

    await user.click(screen.getByRole("link", { name: /^releases / }));

    const heading = await screen.findByRole("heading", {
      level: 2,
      name: "release organization is not available yet",
    });
    expect(heading.textContent).toContain("release organization");
    expect(
      screen.getByRole("link", { name: "open library" }).getAttribute("href"),
    ).toBe("/library");
  });

  it("moves the primary tabs to the bottom navigation after main in compact layout", async () => {
    const media = installCompactQuery(true);
    try {
      renderApp();
      await screen.findByText("connected");
      expect(
        document
          .querySelector(".app-enclosure")
          ?.getAttribute("data-shell-layout"),
      ).toBe("compact");
      expect(document.querySelector(".rail-footer")).toBeNull();
      const main = screen.getByRole("main");
      const navigation = screen.getByRole("navigation", { name: "primary" });
      expect(
        main.compareDocumentPosition(navigation) &
          Node.DOCUMENT_POSITION_FOLLOWING,
      ).toBeTruthy();
      expect(screen.getByRole("link", { name: /^preferences / })).toBeTruthy();
      expect(
        screen.getByRole("link", { name: "fruitboard fb-01 home" }),
      ).toBeTruthy();

      const libraryLink = screen.getByRole("link", { name: /^library / });
      libraryLink.focus();
      act(() => {
        media.setCompact(false);
      });
      await waitFor(() => {
        expect(
          document
            .querySelector(".app-enclosure")
            ?.getAttribute("data-shell-layout"),
        ).toBe("wide");
      });
      expect(document.querySelector(".rail-footer")).toBeTruthy();
      const wideMain = screen.getByRole("main");
      const wideNavigation = screen.getByRole("navigation", {
        name: "primary",
      });
      expect(
        wideNavigation.compareDocumentPosition(wideMain) &
          Node.DOCUMENT_POSITION_FOLLOWING,
      ).toBeTruthy();
      expect(document.activeElement).toBe(
        screen.getByRole("link", { name: /^library / }),
      );
    } finally {
      media.restore();
    }
  });

  it("marks only Plugins current in the Library subview and updates the title", async () => {
    const user = userEvent.setup();
    renderApp();
    await screen.findByRole("heading", { level: 1, name: "home" });
    await user.click(screen.getByRole("link", { name: /^plugins / }));

    expect(
      await screen.findByRole("heading", { level: 1, name: "plugins" }),
    ).toBeTruthy();
    await waitFor(() =>
      expect(document.activeElement).toBe(
        screen.getByRole("heading", { level: 1, name: "plugins" }),
      ),
    );
    expect(document.title).toBe("plugins · Fruitboard");
    const primary = screen.getByRole("navigation", { name: "primary" });
    expect(
      within(primary).getByRole("link", { name: /^plugins / }).ariaCurrent,
    ).toBe("page");
    expect(
      within(primary).getByRole("link", { name: /^library / }).ariaCurrent,
    ).toBeNull();
  });

  it("represents loading, empty, and plain unknown-page states", () => {
    const loadingView = renderApp("/", loadingPlatform);
    expect(
      screen.getByRole("status", { name: "desktop connection status" }),
    ).toHaveProperty("textContent", expect.stringContaining("connecting"));
    loadingView.unmount();

    const emptyView = renderApp("/library");
    expect(screen.getByText("library scanning is not enabled")).toBeTruthy();
    expect(
      emptyView.container.querySelector('[data-library-state="disabled"]'),
    ).toBeTruthy();
    emptyView.unmount();

    const errorView = renderApp("/missing");
    expect(
      screen.getByRole("heading", { level: 1, name: "page not found" }),
    ).toBeTruthy();
    expect(screen.getByText("that page is not available")).toBeTruthy();
    expect(
      screen.getByText(/this address does not match a page in Fruitboard/),
    ).toBeTruthy();
    expect(screen.queryByText(/foundation/i)).toBeNull();
    expect(
      screen.getByRole("link", { name: "open home" }).getAttribute("href"),
    ).toBe("/");
    expect(
      errorView.container.querySelector('[data-shell-state="error"]'),
    ).toBeTruthy();
    expect(document.title).toBe("page not found · Fruitboard");
  });

  it("contains native failures in a static connection frame with retry", async () => {
    renderApp("/", errorPlatform);

    expect(await screen.findByText("offline")).toBeTruthy();
    const status = screen.getByRole("status", {
      name: "desktop connection status",
    });
    expect(status.textContent).toContain("offline");
    expect(
      screen.getAllByRole("status", { name: "desktop connection status" }),
    ).toHaveLength(1);
    expect(screen.queryAllByRole("alert")).toHaveLength(0);
    const panel = screen.getByRole("heading", {
      level: 2,
      name: "connection unavailable",
    }).parentElement;
    expect(panel?.querySelector(".projected-frame__corner")).toBeTruthy();
    expect(panel?.textContent).toContain(
      "Fruitboard could not reach the desktop service.",
    );
    const tryAgain = screen.getByRole("button", { name: "try again" });
    expect(tryAgain).toBeTruthy();
    expect(panel?.contains(tryAgain)).toBe(true);
  });

  it("updates one persistent connection status node across loading, error, and retry without a duplicate alert", async () => {
    const user = userEvent.setup();
    let attempts = 0;
    const flakyPlatform: PlatformPort = {
      ...readyPlatform,
      getAppHealth: () => {
        attempts += 1;
        return attempts === 1
          ? Promise.reject(new Error("native host unavailable"))
          : Promise.resolve({
              status: "ok",
              runtime: "desktop",
              version: "1.2.3-test",
              mediaPlaybackAvailable: true,
            });
      },
    };
    renderApp("/", flakyPlatform);

    const status = screen.getByRole("status", {
      name: "desktop connection status",
    });
    expect(status.textContent).toContain("connecting");

    expect(await screen.findByText("offline")).toBeTruthy();
    expect(
      screen.getByRole("status", { name: "desktop connection status" }),
    ).toBe(status);
    expect(status.textContent).toContain("offline");
    expect(screen.queryAllByRole("alert")).toHaveLength(0);
    expect(
      screen.getByRole("heading", { level: 2, name: "connection unavailable" }),
    ).toBeTruthy();

    await user.click(screen.getByRole("button", { name: "try again" }));

    expect(await screen.findByText("connected")).toBeTruthy();
    expect(
      screen.getByRole("status", { name: "desktop connection status" }),
    ).toBe(status);
    expect(
      screen.getAllByRole("status", { name: "desktop connection status" }),
    ).toHaveLength(1);
    expect(screen.getByText("v1.2.3-test")).toBeTruthy();
    expect(
      screen.queryByRole("heading", { name: "connection unavailable" }),
    ).toBeNull();
    expect(screen.queryByRole("button", { name: "try again" })).toBeNull();
    expect(attempts).toBe(2);
  });

  it("renders correct metadata for case-insensitive and trailing-slash routes", async () => {
    for (const entry of ["/library/", "/LIBRARY"]) {
      const view = renderApp(entry);

      expect(
        await screen.findByRole("heading", { level: 1, name: "library" }),
      ).toBeTruthy();
      expect(document.title).toBe("library · Fruitboard");
      expect(screen.queryByText("page not found")).toBeNull();
      expect(
        screen
          .getByRole("link", { name: /^library / })
          .getAttribute("aria-current"),
      ).toBe("page");
      view.unmount();
    }
  });

  it("contains route render failures without displaying diagnostics", async () => {
    const routes = createRoutes(readyPlatform);
    const rootRoute = routes[0];
    if (!rootRoute?.children) {
      throw new Error("test route tree is missing its root children");
    }
    rootRoute.children.push({ path: "broken", element: <BrokenPage /> });
    const router = createMemoryRouter(routes, { initialEntries: ["/broken"] });
    const onError = vi.fn();
    const containUntrustedRendererDiagnostic = () => undefined;
    const consoleError = vi
      .spyOn(console, "error")
      .mockImplementation(() => undefined);

    try {
      render(<RouterProvider onError={onError} router={router} />, {
        onCaughtError: containUntrustedRendererDiagnostic,
      });

      expect(
        await screen.findByRole("heading", {
          level: 1,
          name: "Fruitboard needs to restart",
        }),
      ).toBeTruthy();
      expect(screen.queryByRole("alert")).toBeNull();
      expect(document.body.textContent).not.toContain("secret");
      expect(document.body.textContent).not.toContain("private.flp");
      await waitFor(() => {
        expect(document.title).toBe("application error · Fruitboard");
      });
      expect(onError).toHaveBeenCalledOnce();
      expect(consoleError).not.toHaveBeenCalled();
    } finally {
      consoleError.mockRestore();
    }
  });

  // Regression coverage for the Project Detail resize-clip smoke defect:
  // opening Project Detail at a wide size and then resizing the window
  // directly to a narrow size (no navigation) must switch the shell to
  // its compact layout instead of leaving the wide rail in place and
  // clipping the detail content.
  it("switches to compact layout on a direct wide-to-narrow resize while Project Detail stays open", async () => {
    const media = installCompactQuery(false);
    try {
      renderProjectDetailApp();
      await expectPopulatedProjectDetail();
      expect(shellLayout()).toBe("wide");

      act(() => {
        media.setCompact(true);
      });

      await waitFor(() => expect(shellLayout()).toBe("compact"));
      expect(
        document.querySelector('[data-project-detail-state="populated"]'),
      ).toBeTruthy();
      expect(document.querySelector(".rail-footer")).toBeNull();
      const main = screen.getByRole("main");
      const navigation = screen.getByRole("navigation", { name: "primary" });
      expect(
        main.compareDocumentPosition(navigation) &
          Node.DOCUMENT_POSITION_FOLLOWING,
      ).toBeTruthy();
    } finally {
      media.restore();
    }
  });

  it("re-syncs the compact shell from a visualViewport resize when the media change was not delivered", async () => {
    const media = installCompactQuery(false);
    const viewport = installVisualViewport();
    try {
      renderProjectDetailApp();
      await expectPopulatedProjectDetail();
      expect(shellLayout()).toBe("wide");

      // The viewport is now narrow, but no media-change or window resize
      // event arrives (deferred/dropped by the native host). The
      // visualViewport signal is the page-visible viewport changing, so
      // the shell must still switch to compact without a navigation.
      media.setMatchesSilently(true);
      act(() => {
        viewport.fireResize();
      });

      await waitFor(() => expect(shellLayout()).toBe("compact"));
      expect(
        document.querySelector('[data-project-detail-state="populated"]'),
      ).toBeTruthy();
    } finally {
      viewport.restore();
      media.restore();
    }
  });

  it("re-syncs the compact shell on window focus after a deferred resize", async () => {
    const media = installCompactQuery(false);
    try {
      renderProjectDetailApp();
      await expectPopulatedProjectDetail();
      expect(shellLayout()).toBe("wide");

      media.setMatchesSilently(true);
      act(() => {
        window.dispatchEvent(new Event("focus"));
      });

      await waitFor(() => expect(shellLayout()).toBe("compact"));
      expect(
        document.querySelector('[data-project-detail-state="populated"]'),
      ).toBeTruthy();
    } finally {
      media.restore();
    }
  });
});
