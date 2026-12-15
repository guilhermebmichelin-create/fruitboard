import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { createMemoryRouter } from "react-router";
import { RouterProvider } from "react-router/dom";
import { describe, expect, it, vi } from "vitest";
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

describe("FruitboardApp", () => {
  it("renders the routed shell, navigation, Home plane and native health", async () => {
    renderApp();

    expect(screen.getByRole("banner")).toBeTruthy();
    expect(screen.getByRole("navigation", { name: "Primary" })).toBeTruthy();
    const main = screen.getByRole("main");
    expect(main.getAttribute("aria-labelledby")).toBe("page-title");
    const heading = screen.getByRole("heading", { level: 1, name: "Home" });
    expect(main.contains(heading)).toBe(true);
    expect(heading.getAttribute("tabindex")).toBe("-1");
    expect(document.title).toBe("Home · Fruitboard");
    expect(document.querySelector('[data-shell-state="initial"]')).toBeTruthy();

    expect(await screen.findByText("Connected")).toBeTruthy();
    expect(screen.getByText("v1.2.3-test")).toBeTruthy();
    expect(screen.getByText("fb-01")).toBeTruthy();
    expect(
      screen.getByRole("link", { name: "fruitboard fb-01 home" }).ariaCurrent,
    ).toBe("page");
    expect(
      screen.getByRole("link", { name: "preferences" }).getAttribute("href"),
    ).toBe("/preferences");

    const primary = screen.getByRole("navigation", { name: "Primary" });
    const tabs = within(primary).getAllByRole("link");
    expect(tabs.map((tab) => tab.getAttribute("data-tab"))).toEqual([
      "library",
      "project",
      "board",
      "plugins",
    ]);
    expect(
      tabs
        .filter((tab) => tab.tagName === "A")
        .map((tab) => tab.getAttribute("href")),
    ).toEqual(["/library", "/board", "/library?view=plugins"]);
    const disabledProject = within(primary).getByRole("link", {
      name: /project/,
    });
    expect(disabledProject.getAttribute("aria-disabled")).toBe("true");
    expect(disabledProject.textContent).toContain(
      "choose a project in library or board",
    );

    expect(screen.getAllByRole("link", { name: "Open Library" })).toHaveLength(
      1,
    );
    expect(
      screen.getByRole("link", { name: "Manage folders" }).getAttribute("href"),
    ).toBe("/preferences");
  });

  it("keeps skip navigation first and focuses the one routed h1 on forward navigation", async () => {
    const user = userEvent.setup();
    renderApp();
    await screen.findByText("Connected");

    await user.tab();
    expect(document.activeElement).toBe(
      screen.getByRole("link", { name: "Skip to main content" }),
    );

    await user.tab();
    expect(document.activeElement).toBe(
      screen.getByRole("link", { name: "fruitboard fb-01 home" }),
    );

    await user.tab();
    expect(document.activeElement).toBe(
      screen.getByRole("link", { name: "preferences" }),
    );

    await user.tab();
    const libraryLink = screen.getByRole("link", { name: /^library / });
    expect(document.activeElement).toBe(libraryLink);

    await user.keyboard("{Enter}");
    const libraryHeading = await screen.findByRole("heading", {
      level: 1,
      name: "Library",
    });
    await waitFor(() => {
      expect(document.activeElement).toBe(libraryHeading);
    });
    expect(document.title).toBe("Library · Fruitboard");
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
        .getByRole("navigation", { name: "Primary" })
        .querySelectorAll('[aria-current="page"]'),
    ).toHaveLength(1);
  });

  it("lets the skip link focus the named main content without changing routes", async () => {
    const user = userEvent.setup();
    const { router } = renderApp();

    await user.click(
      screen.getByRole("link", { name: "Skip to main content" }),
    );

    expect(document.activeElement).toBe(screen.getByRole("main"));
    expect(router.state.location.pathname).toBe("/");
  });

  it("renders Preferences with a shallow Back key to the prior view", async () => {
    const user = userEvent.setup();
    renderApp("/board");
    await screen.findByRole("heading", { level: 1, name: "Board" });

    await user.click(screen.getByRole("link", { name: "preferences" }));
    await screen.findByRole("heading", { level: 1, name: "Preferences" });
    expect(document.title).toBe("Preferences · Fruitboard");
    const back = screen.getByRole("button", { name: "Back" });
    expect(back.className).toContain("shallow-key");

    await user.click(back);
    await waitFor(() => {
      expect(
        screen.getByRole("heading", { level: 1, name: "Board" }),
      ).toBeTruthy();
    });
  });

  it("focuses the Home heading after the direct Preferences Back fallback", async () => {
    const user = userEvent.setup();
    renderApp("/preferences");
    await screen.findByRole("heading", { level: 1, name: "Preferences" });

    await user.click(screen.getByRole("button", { name: "Back" }));

    const homeHeading = await screen.findByRole("heading", {
      level: 1,
      name: "Home",
    });
    await waitFor(() => expect(document.activeElement).toBe(homeHeading));
  });

  it("moves the primary tabs to the bottom navigation after main in compact layout", async () => {
    const media = installCompactQuery(true);
    try {
      renderApp();
      await screen.findByText("Connected");
      expect(
        document
          .querySelector(".app-enclosure")
          ?.getAttribute("data-shell-layout"),
      ).toBe("compact");
      expect(document.querySelector(".rail-footer")).toBeNull();
      const main = screen.getByRole("main");
      const navigation = screen.getByRole("navigation", { name: "Primary" });
      expect(
        main.compareDocumentPosition(navigation) &
          Node.DOCUMENT_POSITION_FOLLOWING,
      ).toBeTruthy();
      expect(screen.getByRole("link", { name: "preferences" })).toBeTruthy();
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
        name: "Primary",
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
    await screen.findByRole("heading", { level: 1, name: "Home" });
    await user.click(screen.getByRole("link", { name: /^plugins / }));

    expect(
      await screen.findByRole("heading", { level: 1, name: "Plugins" }),
    ).toBeTruthy();
    await waitFor(() =>
      expect(document.activeElement).toBe(
        screen.getByRole("heading", { level: 1, name: "Plugins" }),
      ),
    );
    expect(document.title).toBe("Plugins · Fruitboard");
    const primary = screen.getByRole("navigation", { name: "Primary" });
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
      screen.getByRole("status", { name: "Desktop connection status" }),
    ).toHaveProperty("textContent", expect.stringContaining("Connecting"));
    loadingView.unmount();

    const emptyView = renderApp("/library");
    expect(screen.getByText("Library scanning is not enabled")).toBeTruthy();
    expect(
      emptyView.container.querySelector('[data-library-state="disabled"]'),
    ).toBeTruthy();
    emptyView.unmount();

    const errorView = renderApp("/missing");
    expect(
      screen.getByRole("heading", { level: 1, name: "Page not found" }),
    ).toBeTruthy();
    expect(screen.getByText("That page is not available")).toBeTruthy();
    expect(
      screen.getByText(/This address does not match a page in Fruitboard/),
    ).toBeTruthy();
    expect(screen.queryByText(/foundation/i)).toBeNull();
    expect(
      screen.getByRole("link", { name: "Open Home" }).getAttribute("href"),
    ).toBe("/");
    expect(
      errorView.container.querySelector('[data-shell-state="error"]'),
    ).toBeTruthy();
    expect(document.title).toBe("Page not found · Fruitboard");
  });

  it("contains native failures in a static connection frame with retry", async () => {
    renderApp("/", errorPlatform);

    const alert = await screen.findByRole("alert", {
      name: "Desktop connection error",
    });
    expect(alert).toHaveProperty(
      "textContent",
      expect.stringContaining("Connection unavailable"),
    );
    expect(alert.querySelector(".projected-frame__corner")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Try again" })).toBeTruthy();
    expect(screen.getByText("Offline")).toBeTruthy();
  });

  it("renders correct metadata for case-insensitive and trailing-slash routes", async () => {
    for (const entry of ["/library/", "/LIBRARY"]) {
      const view = renderApp(entry);

      expect(
        await screen.findByRole("heading", { level: 1, name: "Library" }),
      ).toBeTruthy();
      expect(document.title).toBe("Library · Fruitboard");
      expect(screen.queryByText("Page not found")).toBeNull();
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
      expect(screen.getByRole("alert")).toBeTruthy();
      expect(document.body.textContent).not.toContain("secret");
      expect(document.body.textContent).not.toContain("private.flp");
      await waitFor(() => {
        expect(document.title).toBe("Application error · Fruitboard");
      });
      expect(onError).toHaveBeenCalledOnce();
      expect(consoleError).not.toHaveBeenCalled();
    } finally {
      consoleError.mockRestore();
    }
  });
});
