import { chooseOption } from "../test/chooseOption";
import { act, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { PlatformPort } from "../platform/contracts";
import { createFakePlatform, failingScanRootMethods } from "../platform/fake";
import { StartupViewPreference } from "./StartupViewPreference";

describe("StartupViewPreference", () => {
  it("loads the safe Home default without enabling an unnecessary save", async () => {
    render(<StartupViewPreference platform={createFakePlatform()} />);

    const select = await screen.findByRole("combobox");
    const saveButton = screen.getByRole("button", {
      name: "save preference",
    });
    if (
      !(select instanceof HTMLButtonElement) ||
      !(saveButton instanceof HTMLButtonElement)
    ) {
      throw new Error("preference controls should use native form elements");
    }
    expect(select.value).toBe("home");
    expect(screen.getByText("home is the default startup view.")).toBeTruthy();
    expect(saveButton.disabled).toBe(true);
  });

  it("saves a valid selection with the keyboard through the platform port", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatform();
    render(<StartupViewPreference platform={platform} />);
    const select = await screen.findByRole("combobox", {
      name: "open Fruitboard on",
    });

    await chooseOption(user, select, "library");
    await user.tab();
    expect(document.activeElement).toBe(
      screen.getByRole("button", { name: "save preference" }),
    );
    await user.keyboard("{Enter}");

    expect(
      (await screen.findByText("startup view saved.")).textContent,
    ).toContain("startup view saved.");
    await expect(platform.getStartupView()).resolves.toEqual({
      startupView: "library",
    });
  });

  it("shows loading and a retryable, diagnostic-free load error", async () => {
    const user = userEvent.setup();
    const getStartupView = vi
      .fn()
      .mockRejectedValueOnce(
        new Error("C:\\Users\\producer\\private-master.flp"),
      )
      .mockResolvedValueOnce({ startupView: "preferences" });
    const platform: PlatformPort = {
      getAppHealth: vi.fn(),
      getStartupView,
      setStartupView: vi.fn(),
      ...failingScanRootMethods(new Error("startup preference unavailable")),
    };
    render(<StartupViewPreference platform={platform} />);

    expect(screen.getByRole("status").textContent).toContain(
      "loading your preference",
    );
    expect(
      (
        await waitFor(() => {
          const alert = screen.getByRole("alert");
          expect(alert.textContent).not.toBe("");
          return alert;
        })
      ).textContent,
    ).toContain("your existing preference was not changed.");
    expect(document.body.textContent).not.toContain("private-master.flp");

    await user.click(screen.getByRole("button", { name: "try again" }));

    const select = await screen.findByRole("combobox");
    if (!(select instanceof HTMLButtonElement)) {
      throw new Error("startup preference should use a combobox button");
    }
    expect(select.value).toBe("preferences");
    expect(getStartupView).toHaveBeenCalledTimes(2);
  });

  it("keeps the same live regions through load failure, retry, and success", async () => {
    const user = userEvent.setup();
    let fail!: (reason: Error) => void;
    let succeed!: (value: { startupView: "home" }) => void;
    const first = new Promise<{ startupView: "home" }>((_resolve, reject) => {
      fail = reject;
    });
    const second = new Promise<{ startupView: "home" }>((resolve) => {
      succeed = resolve;
    });
    const platform = createFakePlatform();
    vi.spyOn(platform, "getStartupView")
      .mockReturnValueOnce(first)
      .mockReturnValueOnce(second);
    render(<StartupViewPreference platform={platform} />);
    const status = screen.getByRole("status");
    const alert = screen.getByRole("alert");
    const card = status.closest("section");
    expect(card).not.toBeNull();
    expect(alert.closest("section")).toBe(card);
    expect(alert.style.position).toBe("absolute");
    expect(status.textContent).toContain("loading your preference");
    expect(alert.textContent).toBe("");
    await act(async () => {
      fail(new Error("private"));
      await first.catch(() => {});
    });
    expect(screen.getByRole("status")).toBe(status);
    expect(screen.getByRole("alert")).toBe(alert);
    expect(status.closest("section")).toBe(card);
    expect(alert.closest("section")).toBe(card);
    expect(status.style.position).toBe("absolute");
    expect(status.textContent).toBe("");
    expect(alert.textContent).toContain(
      "your existing preference was not changed",
    );
    await user.click(screen.getByRole("button", { name: "try again" }));
    expect(screen.getByRole("status")).toBe(status);
    expect(screen.getByRole("alert")).toBe(alert);
    expect(status.textContent).toContain("loading your preference");
    expect(alert.textContent).toBe("");
    await act(async () => {
      succeed({ startupView: "home" });
      await second;
    });
    expect(await screen.findByRole("combobox")).toBeTruthy();
    expect(screen.getByRole("status")).toBe(status);
    expect(screen.getByRole("alert")).toBe(alert);
    expect(status.textContent).toBe("");
    expect(alert.textContent).toBe("");
    expect(status.closest("section")).toBe(card);
    expect(alert.closest("section")).toBe(card);
    expect(status.style.position).toBe("absolute");
    expect(alert.style.position).toBe("absolute");
  });

  it("keeps the draft selected when saving fails", async () => {
    const user = userEvent.setup();
    const platform: PlatformPort = {
      getAppHealth: vi.fn(),
      getStartupView: () => Promise.resolve({ startupView: "home" }),
      setStartupView: () =>
        Promise.reject(new Error("Bearer private diagnostic")),
      ...failingScanRootMethods(new Error("Bearer private diagnostic")),
    };
    render(<StartupViewPreference platform={platform} />);
    const select = await screen.findByRole("combobox");

    await chooseOption(user, select, "board");
    await user.click(screen.getByRole("button", { name: "save preference" }));

    expect(
      (
        await waitFor(() => {
          const alert = screen.getByRole("alert");
          expect(alert.textContent).not.toBe("");
          return alert;
        })
      ).textContent,
    ).toContain("Fruitboard could not save this preference. try again.");
    expect((select as HTMLButtonElement).value).toBe("board");
    expect(document.body.textContent).not.toContain("Bearer");
  });
  it.each(["success", "failure", "tab away"])(
    "keeps announcements and focus correct on delayed %s",
    async (outcome) => {
      const user = userEvent.setup();
      let finish!: () => void;
      const pending = new Promise<void>((resolve) => {
        finish = resolve;
      });
      const platform = createFakePlatform();
      vi.spyOn(platform, "setStartupView").mockImplementation(async () => {
        await pending;
        if (outcome === "failure") throw new Error("private");
        return { startupView: "library" };
      });
      render(
        <>
          <button>elsewhere</button>
          <StartupViewPreference platform={platform} />
        </>,
      );
      const select = await screen.findByRole("combobox");
      const status = screen.getByRole("status");
      const alert = screen.getByRole("alert");
      expect(status.textContent).toBe("");
      expect(alert.textContent).toBe("");
      await chooseOption(user, select, "library");
      await user.click(screen.getByRole("button", { name: "save preference" }));
      expect(status.textContent).toContain("saving preference");
      if (outcome === "tab away") await user.tab();
      const focused = document.activeElement;
      await act(async () => {
        finish();
        await pending;
      });
      await waitFor(() =>
        expect(
          outcome === "failure" ? alert.textContent : status.textContent,
        ).toContain(
          outcome === "failure" ? "could not save" : "startup view saved",
        ),
      );
      expect(screen.getByRole("status")).toBe(status);
      expect(screen.getByRole("alert")).toBe(alert);
      expect(document.activeElement).toBe(
        outcome === "tab away" ? focused : select,
      );
    },
  );
});
