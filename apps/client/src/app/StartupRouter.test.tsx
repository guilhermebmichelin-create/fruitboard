import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { PlatformPort } from "../platform/contracts";
import {
  createFakePlatform,
  failingScanRootMethods,
  pendingScanRootMethods,
} from "../platform/fake";
import { StartupRouter } from "./StartupRouter";

const containDiagnostic = () => undefined;

beforeEach(() => {
  window.history.replaceState(null, "", "/");
});

describe("StartupRouter", () => {
  it("shows an accessible loading state while reading the preference", () => {
    const platform: PlatformPort = {
      getAppHealth: () => new Promise(() => undefined),
      getStartupView: () => new Promise(() => undefined),
      setStartupView: () => new Promise(() => undefined),
      ...pendingScanRootMethods,
    };

    const view = render(
      <StartupRouter onError={containDiagnostic} platform={platform} />,
    );

    const main = screen.getByRole("main");
    expect(main.getAttribute("aria-busy")).toBe("true");
    expect(main.getAttribute("aria-labelledby")).toBe("startup-loading-title");
    expect(
      screen.getByRole("heading", { level: 1, name: "opening Fruitboard" }),
    ).toBeTruthy();
    expect(
      view.container.querySelector(".projected-frame__corner"),
    ).toBeTruthy();
    expect(screen.getByRole("status").textContent).toContain(
      "loading your startup view",
    );
  });

  it("opens a persisted startup view when no hash route was supplied", async () => {
    render(
      <StartupRouter
        onError={containDiagnostic}
        platform={createFakePlatform(undefined, "library")}
      />,
    );

    expect(
      await screen.findByRole("heading", { level: 1, name: "library" }),
    ).toBeTruthy();
    expect(window.location.hash).toBe("#/library");
  });

  it("preserves an explicit deep link without reading the startup view", async () => {
    window.history.replaceState(null, "", "/#/board");
    const getStartupView = vi.fn().mockResolvedValue({
      startupView: "preferences",
    });
    const platform: PlatformPort = {
      getAppHealth: () =>
        Promise.resolve({
          status: "ok",
          runtime: "desktop",
          version: "0.1.0-test",
          mediaPlaybackAvailable: true,
        }),
      getStartupView,
      setStartupView: vi.fn(),
      ...pendingScanRootMethods,
    };

    render(<StartupRouter onError={containDiagnostic} platform={platform} />);

    expect(
      await screen.findByRole("heading", { level: 1, name: "board" }),
    ).toBeTruthy();
    expect(window.location.hash).toBe("#/board");
    expect(getStartupView).not.toHaveBeenCalled();
  });

  it("contains a load failure and retries without exposing diagnostics", async () => {
    const user = userEvent.setup();
    const getStartupView = vi
      .fn()
      .mockRejectedValueOnce(
        new Error("Bearer secret C:\\Users\\producer\\private.flp"),
      )
      .mockResolvedValueOnce({ startupView: "board" });
    const platform: PlatformPort = {
      getAppHealth: () =>
        Promise.resolve({
          status: "ok",
          runtime: "desktop",
          version: "0.1.0-test",
          mediaPlaybackAvailable: true,
        }),
      getStartupView,
      setStartupView: vi.fn(),
      ...failingScanRootMethods(new Error("storage unavailable")),
    };

    const view = render(
      <StartupRouter onError={containDiagnostic} platform={platform} />,
    );

    expect(
      await screen.findByRole("heading", {
        level: 1,
        name: "startup preference unavailable",
      }),
    ).toBeTruthy();
    expect(screen.getByRole("main").getAttribute("aria-labelledby")).toBe(
      "startup-error-title",
    );
    expect(
      view.container.querySelector(".projected-frame__corner"),
    ).toBeTruthy();
    expect(screen.getByRole("button", { name: "open home" })).toBeTruthy();
    expect(document.body.textContent).not.toContain("private.flp");

    await user.click(screen.getByRole("button", { name: "try again" }));

    expect(
      await screen.findByRole("heading", { level: 1, name: "board" }),
    ).toBeTruthy();
    expect(getStartupView).toHaveBeenCalledTimes(2);
  });

  it("can safely continue to Home after a load failure", async () => {
    const user = userEvent.setup();
    const platform: PlatformPort = {
      getAppHealth: () =>
        Promise.resolve({
          status: "ok",
          runtime: "desktop",
          version: "0.1.0-test",
          mediaPlaybackAvailable: true,
        }),
      getStartupView: () => Promise.reject(new Error("storage unavailable")),
      setStartupView: vi.fn(),
      ...failingScanRootMethods(new Error("storage unavailable")),
    };

    render(<StartupRouter onError={containDiagnostic} platform={platform} />);
    await screen.findByRole("heading", {
      name: "startup preference unavailable",
    });
    expect(screen.queryByRole("alert")).toBeNull();
    await user.click(screen.getByRole("button", { name: "open home" }));

    expect(
      await screen.findByRole("heading", { level: 1, name: "home" }),
    ).toBeTruthy();
    expect(window.location.hash).toBe("#/");
  });

  it("focuses each startup error entry and preserves keyboard order and later focus", async () => {
    const user = userEvent.setup();
    const getStartupView = vi
      .fn()
      .mockRejectedValue(new Error("private diagnostic"));
    const platform: PlatformPort = {
      ...createFakePlatform(),
      getStartupView,
    };
    const view = render(
      <StartupRouter onError={containDiagnostic} platform={platform} />,
    );
    const heading = await screen.findByRole("heading", {
      name: "startup preference unavailable",
    });
    await waitFor(() => expect(document.activeElement).toBe(heading));
    expect(screen.queryByRole("alert")).toBeNull();
    expect(document.querySelector('[role="alert"]')).toBeNull();
    expect(heading.getAttribute("aria-describedby")).toBe(
      "startup-error-description",
    );
    expect(
      document.getElementById("startup-error-description")?.textContent,
    ).toContain("could not read your preferred page");
    expect(document.body.textContent).toContain(
      "your saved data was not changed",
    );
    expect(document.body.textContent).not.toContain("private diagnostic");
    await user.tab();
    expect(document.activeElement).toBe(
      screen.getByRole("button", { name: "try again" }),
    );
    await user.tab();
    expect(document.activeElement).toBe(
      screen.getByRole("button", { name: "open home" }),
    );
    view.rerender(
      <StartupRouter onError={containDiagnostic} platform={platform} />,
    );
    expect(document.activeElement).toBe(
      screen.getByRole("button", { name: "open home" }),
    );
    await user.tab({ shift: true });
    await user.keyboard("{Enter}");
    const nextHeading = await screen.findByRole("heading", {
      name: "startup preference unavailable",
    });
    await waitFor(() => expect(document.activeElement).toBe(nextHeading));
    expect(screen.queryByRole("alert")).toBeNull();
    expect(nextHeading.getAttribute("aria-describedby")).toBe(
      "startup-error-description",
    );
    expect(getStartupView).toHaveBeenCalledTimes(2);
  });
});
