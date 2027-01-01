import { act, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { PlatformError } from "../platform/contracts";
import type { PlatformPort, ScanRoot } from "../platform/contracts";
import {
  createFakePlatform,
  createFakePlatformWithPickedDirectory,
} from "../platform/fake";
import { createFakeLibraryScanAdapter } from "../library/fake";
import { ScanRootsManager } from "./ScanRootsManager";

function renderManager(
  platform: PlatformPort,
  libraryAdapter = createFakeLibraryScanAdapter(),
) {
  return render(
    <ScanRootsManager libraryAdapter={libraryAdapter} platform={platform} />,
  );
}

describe("ScanRootsManager", () => {
  it("shows an empty state with folder management copy", async () => {
    renderManager(createFakePlatform());

    expect(
      await screen.findByRole("heading", { level: 2, name: "scan roots" }),
    ).toBeTruthy();
    expect(screen.getByText("No folders yet.", { exact: false }));
    expect(
      await screen.findByText(
        "no folders yet. add one, then open library to run its first scan.",
      ),
    ).toBeTruthy();
    expect(screen.queryByRole("button", { name: "try again" })).toBeNull();
    expect(
      screen.getByText(/keeps its files on disk/, { exact: false }),
    ).toBeTruthy();
  });

  it("adds a picked folder with a derived display name", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatformWithPickedDirectory(
      "C:\\Music\\Projects",
    );
    renderManager(platform);

    await screen.findByRole("button", { name: "add folder" });
    await user.click(screen.getByRole("button", { name: "add folder" }));

    expect(await screen.findByText("Projects")).toBeTruthy();
    expect(screen.getByText("C:\\Music\\Projects")).toBeTruthy();
    expect(screen.getByText("folder added.")).toBeTruthy();
  });

  it("does not offer the unsupported Google Drive virtual drive add action", async () => {
    const platform = createFakePlatform();
    await platform.addScanRoot("My Drive", "G:\\My Drive", "driveVirtual");
    renderManager(platform);

    expect(
      await screen.findByRole("button", { name: "add folder" }),
    ).toBeTruthy();
    expect(
      screen.queryByRole("button", {
        name: "add Google Drive virtual drive (experimental)",
      }),
    ).toBeNull();
    expect(document.getElementById("drive-virtual-help")).toBeNull();
    expect(
      screen.getByText("Google Drive virtual drive · experimental"),
    ).toBeTruthy();
  });

  it("treats picker cancellation as an ordinary no-change outcome", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatformWithPickedDirectory(null);
    const listScanRoots = vi.spyOn(platform, "listScanRoots");
    renderManager(platform);

    await screen.findByRole("button", { name: "add folder" });
    const calls = listScanRoots.mock.calls.length;
    await user.click(screen.getByRole("button", { name: "add folder" }));

    expect(screen.getByText("No folders yet.", { exact: false }));
    expect(screen.getByRole("alert").textContent).toBe("");
    expect(listScanRoots.mock.calls.length).toBe(calls);
  });

  it("explains duplicate roots without exposing diagnostics", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatformWithPickedDirectory("C:\\Music");
    const conflict = new PlatformError("conflict");
    const addScanRoot = vi
      .spyOn(platform, "addScanRoot")
      .mockRejectedValue(conflict);
    renderManager(platform);

    await screen.findByRole("button", { name: "add folder" });
    await user.click(screen.getByRole("button", { name: "add folder" }));

    expect(
      (
        await waitFor(() => {
          const alert = screen.getByRole("alert");
          expect(alert.textContent).not.toBe("");
          return alert;
        })
      ).textContent,
    ).toContain("already tracked or overlaps");
    expect(addScanRoot).toHaveBeenCalledOnce();
  });

  it("removes only after an explicit confirmation step", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatformWithPickedDirectory(
      "C:\\Music\\Projects",
    );
    renderManager(platform);
    await screen.findByRole("button", { name: "add folder" });
    await user.click(screen.getByRole("button", { name: "add folder" }));
    await screen.findByText("Projects");

    await user.click(screen.getByRole("button", { name: "remove Projects" }));
    expect(
      screen.getByRole("button", { name: "confirm removal of Projects" }),
    ).toBeTruthy();
    expect(screen.queryByText("Projects")).toBeTruthy();

    await user.click(screen.getByRole("button", { name: "keep Projects" }));
    expect(
      screen.queryByRole("button", { name: "confirm removal of Projects" }),
    ).toBeNull();
    expect(screen.getByText("Projects")).toBeTruthy();

    await user.click(screen.getByRole("button", { name: "remove Projects" }));
    await user.click(
      screen.getByRole("button", { name: "confirm removal of Projects" }),
    );

    expect(await screen.findByText("folder removed.")).toBeTruthy();
    expect(screen.queryByText("Projects")).toBeNull();
  });

  it("reports a stale list honestly when refresh fails after adding", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatformWithPickedDirectory(
      "C:\\Music\\Projects",
    );
    renderManager(platform);

    await screen.findByRole("button", { name: "add folder" });
    vi.spyOn(platform, "listScanRoots").mockRejectedValueOnce(
      new Error("storage busy"),
    );
    await user.click(screen.getByRole("button", { name: "add folder" }));

    expect(
      (
        await waitFor(() => {
          const alert = screen.getByRole("alert");
          expect(alert.textContent).not.toBe("");
          return alert;
        })
      ).textContent,
    ).toContain("saved, but the list could not be refreshed.");
    expect(
      (await platform.listScanRoots()).map((root) => root.displayName),
    ).toEqual(["Projects"]);
  });

  it("reports a stale list honestly when refresh fails after removing", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatformWithPickedDirectory(
      "C:\\Music\\Projects",
    );
    renderManager(platform);
    await screen.findByRole("button", { name: "add folder" });
    await user.click(screen.getByRole("button", { name: "add folder" }));
    await screen.findByText("Projects");

    vi.spyOn(platform, "listScanRoots").mockRejectedValueOnce(
      new Error("storage busy"),
    );
    await user.click(screen.getByRole("button", { name: "remove Projects" }));
    await user.click(
      screen.getByRole("button", { name: "confirm removal of Projects" }),
    );

    expect(
      (
        await waitFor(() => {
          const alert = screen.getByRole("alert");
          expect(alert.textContent).not.toBe("");
          return alert;
        })
      ).textContent,
    ).toContain("saved, but the list could not be refreshed.");
    await expect(platform.listScanRoots()).resolves.toEqual([]);
  });

  it("shows a retryable load error without changing folders", async () => {
    const user = userEvent.setup();
    const listScanRoots = vi
      .fn()
      .mockRejectedValueOnce(new Error("C:\\Private\\roots.db"))
      .mockResolvedValueOnce([]);
    const platform: PlatformPort = {
      ...createFakePlatform(),
      listScanRoots,
    };
    renderManager(platform);

    expect(
      (
        await waitFor(() => {
          const alert = screen.getByRole("alert");
          expect(alert.textContent).not.toBe("");
          return alert;
        })
      ).textContent,
    ).toContain("your folders were not changed.");
    expect(document.body.textContent).not.toContain("C:\\Private");

    await user.click(screen.getByRole("button", { name: "try again" }));
    expect(
      await screen.findByText("No folders yet.", { exact: false }),
    ).toBeTruthy();
    expect(listScanRoots).toHaveBeenCalledTimes(2);
  });

  it("keeps the same live regions through load failure, retry, and success", async () => {
    const user = userEvent.setup();
    let fail!: (reason: Error) => void;
    let succeed!: (
      value: Awaited<ReturnType<PlatformPort["listScanRoots"]>>,
    ) => void;
    const first = new Promise<
      Awaited<ReturnType<PlatformPort["listScanRoots"]>>
    >((_resolve, reject) => {
      fail = reject;
    });
    const second = new Promise<
      Awaited<ReturnType<PlatformPort["listScanRoots"]>>
    >((resolve) => {
      succeed = resolve;
    });
    const platform = createFakePlatform();
    vi.spyOn(platform, "listScanRoots")
      .mockReturnValueOnce(first)
      .mockReturnValueOnce(second);
    renderManager(platform);
    const status = screen.getByRole("status");
    const alert = screen.getByRole("alert");
    const card = status.closest("section");
    expect(card).not.toBeNull();
    expect(alert.closest("section")).toBe(card);
    expect(alert.style.position).toBe("absolute");
    expect(status.textContent).toContain("loading your folders");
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
    expect(alert.textContent).toContain("your folders were not changed");
    await user.click(screen.getByRole("button", { name: "try again" }));
    expect(screen.getByRole("status")).toBe(status);
    expect(screen.getByRole("alert")).toBe(alert);
    expect(status.textContent).toContain("loading your folders");
    expect(alert.textContent).toBe("");
    await act(async () => {
      succeed([]);
      await second;
    });
    expect(
      await screen.findByRole("button", { name: "add folder" }),
    ).toBeTruthy();
    expect(screen.getAllByRole("status")).toContain(status);
    expect(screen.getByRole("alert")).toBe(alert);
    expect(status.textContent).toBe("");
    expect(alert.textContent).toBe("");
    expect(status.closest("section")).toBe(card);
    expect(alert.closest("section")).toBe(card);
    expect(status.style.position).toBe("absolute");
    expect(alert.style.position).toBe("absolute");
  });

  it("onboards with honest copy that never claims scanning", async () => {
    renderManager(createFakePlatform());

    expect(
      await screen.findByText(/open library to run its first scan/, {
        exact: false,
      }),
    ).toBeTruthy();
    expect(screen.queryByText(/scan complete|scanning now/i)).toBeNull();
  });

  it("shows availability without implying a completed scan", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatformWithPickedDirectory(
      "C:\\Music\\Projects",
    );
    renderManager(platform);
    await screen.findByRole("button", { name: "add folder" });
    await user.click(screen.getByRole("button", { name: "add folder" }));

    expect(
      await screen.findByRole("checkbox", { name: /enabled/i }),
    ).toBeTruthy();
    expect(screen.queryByText(/not scanned yet\|scan complete/i)).toBeNull();
  });

  it("shows a newly added folder as available", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatformWithPickedDirectory(
      "C:\\Music\\Projects",
    );
    renderManager(platform);
    await screen.findByRole("button", { name: "add folder" });
    await user.click(screen.getByRole("button", { name: "add folder" }));

    expect(await screen.findByText("folder available")).toBeTruthy();
    expect(screen.getByText("Projects")).toBeTruthy();
  });

  it("shows each folder's availability, including unavailable and unknown", async () => {
    const roots: ScanRoot[] = [
      {
        id: "root-available",
        displayName: "Reachable",
        canonicalPath: "C:\\Music\\Reachable",
        mode: "localNtfs",
        enabled: true,
        availability: "available",
        lastErrorCode: null,
        mediaReadGranted: false,
        mediaReadGrantedAtMs: null,
      },
      {
        id: "root-unavailable",
        displayName: "Disconnected",
        canonicalPath: "D:\\Disconnected",
        mode: "localNtfs",
        enabled: true,
        availability: "unavailable",
        lastErrorCode: "unavailable",
        mediaReadGranted: false,
        mediaReadGrantedAtMs: null,
      },
      {
        id: "root-unknown",
        displayName: "Unchecked",
        canonicalPath: "E:\\Unchecked",
        mode: "localNtfs",
        enabled: false,
        availability: "unknown",
        lastErrorCode: null,
        mediaReadGranted: false,
        mediaReadGrantedAtMs: null,
      },
    ];
    const platform: PlatformPort = {
      ...createFakePlatform(),
      listScanRoots: () => Promise.resolve(roots),
    };
    renderManager(platform);

    expect(await screen.findByText("folder available")).toBeTruthy();
    expect(screen.getByText("folder unavailable")).toBeTruthy();
    expect(screen.getByText("folder availability unknown")).toBeTruthy();
    expect(screen.getAllByText("folder unavailable")).toHaveLength(1);
    expect(screen.getByText("Reachable")).toBeTruthy();
    expect(screen.getByText("Disconnected")).toBeTruthy();
    expect(screen.getByText("Unchecked")).toBeTruthy();
    // Reachability alone never implies a completed scan.
    expect(screen.queryByText(/scan complete/i)).toBeNull();
  });

  it("renames a root and keeps the new name after reload", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatformWithPickedDirectory(
      "C:\\Music\\Projects",
    );
    renderManager(platform);
    await screen.findByRole("button", { name: "add folder" });
    await user.click(screen.getByRole("button", { name: "add folder" }));
    await screen.findByText("Projects");

    await user.click(screen.getByRole("button", { name: "rename Projects" }));
    const input = screen.getByLabelText("folder name");
    if (!(input instanceof HTMLInputElement)) {
      throw new Error("rename should use a native input");
    }
    expect(input.value).toBe("Projects");
    await user.clear(input);
    await user.type(input, "Released");
    await user.click(screen.getByRole("button", { name: "save name" }));

    expect(await screen.findByText("Released")).toBeTruthy();
    expect(await screen.findByText("name saved.")).toBeTruthy();
    expect(screen.queryByText("Projects")).toBeNull();
  });

  it("preserves the rename draft when saving fails", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatformWithPickedDirectory(
      "C:\\Music\\Projects",
    );
    const updateScanRootDisplayName = vi
      .spyOn(platform, "updateScanRootDisplayName")
      .mockRejectedValue(new PlatformError("unavailable"));
    renderManager(platform);
    await screen.findByRole("button", { name: "add folder" });
    await user.click(screen.getByRole("button", { name: "add folder" }));
    await screen.findByText("Projects");

    await user.click(screen.getByRole("button", { name: "rename Projects" }));
    const input = screen.getByLabelText("folder name");
    await user.clear(input);
    await user.type(input, "Draft name");
    await user.click(screen.getByRole("button", { name: "save name" }));

    expect(
      (
        await waitFor(() => {
          const alert = screen.getByRole("alert");
          expect(alert.textContent).not.toBe("");
          return alert;
        })
      ).textContent,
    ).toContain("could not save that name");
    const draft = screen.getByLabelText("folder name");
    if (!(draft instanceof HTMLInputElement)) {
      throw new Error("rename should use a native input");
    }
    expect(draft.value).toBe("Draft name");
    expect(updateScanRootDisplayName).toHaveBeenCalledOnce();
  });

  it("toggles a root off and on through the platform port", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatformWithPickedDirectory(
      "C:\\Music\\Projects",
    );
    renderManager(platform);
    await screen.findByRole("button", { name: "add folder" });
    await user.click(screen.getByRole("button", { name: "add folder" }));
    await screen.findByText("Projects");

    const toggle = screen.getByRole("checkbox", { name: "Projects enabled" });
    if (!(toggle instanceof HTMLInputElement)) {
      throw new Error("enabled should use a native checkbox");
    }
    expect(toggle.checked).toBe(true);

    await user.click(toggle);
    expect(
      await screen.findByRole("checkbox", { name: "Projects enabled" }),
    ).toHaveProperty("checked", false);

    await user.click(
      screen.getByRole("checkbox", { name: "Projects enabled" }),
    );
    expect(
      await screen.findByRole("checkbox", { name: "Projects enabled" }),
    ).toHaveProperty("checked", true);
  });

  it("moves focus to add folder after a removal", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatformWithPickedDirectory(
      "C:\\Music\\Projects",
    );
    renderManager(platform);
    await screen.findByRole("button", { name: "add folder" });
    await user.click(screen.getByRole("button", { name: "add folder" }));
    await screen.findByText("Projects");

    await user.click(screen.getByRole("button", { name: "remove Projects" }));
    await user.click(
      screen.getByRole("button", { name: "confirm removal of Projects" }),
    );
    await screen.findByText("folder removed.");

    await waitFor(() => {
      expect(document.activeElement).toBe(
        screen.getByRole("button", { name: "add folder" }),
      );
    });
  });

  it("keeps later user focus when removing a folder finishes slowly", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatform();
    await platform.addScanRoot("Projects", "C:\\Music\\Projects");
    let releaseRemoval!: () => void;
    const pendingRemoval = new Promise<void>((resolve) => {
      releaseRemoval = resolve;
    });
    const removeScanRoot = platform.removeScanRoot.bind(platform);
    vi.spyOn(platform, "removeScanRoot").mockImplementation(async (id) => {
      await pendingRemoval;
      return removeScanRoot(id);
    });
    render(
      <>
        <button>Elsewhere</button>
        <ScanRootsManager
          libraryAdapter={createFakeLibraryScanAdapter()}
          platform={platform}
        />
      </>,
    );
    await user.click(
      await screen.findByRole("button", { name: "remove Projects" }),
    );
    await user.click(
      screen.getByRole("button", { name: "confirm removal of Projects" }),
    );
    const elsewhere = screen.getByRole("button", { name: "Elsewhere" });
    elsewhere.focus();
    await act(async () => {
      releaseRemoval();
      await pendingRemoval;
    });
    await screen.findByText("folder removed.");
    expect(document.activeElement).toBe(elsewhere);
  });

  it("keeps same-name removal confirmation and cancellation in the keyboard flow", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatform();
    const first = "C:\\Music\\Projects";
    const second = "D:\\Archive\\Projects";
    await platform.addScanRoot("Projects", first);
    await platform.addScanRoot("Projects", second);
    renderManager(platform);

    const firstRemove = await screen.findByRole("button", {
      name: `remove Projects (${first})`,
    });
    firstRemove.focus();
    await user.keyboard("{Enter}");

    const firstKeep = await screen.findByRole("button", {
      name: `keep Projects (${first})`,
    });
    await waitFor(() => expect(document.activeElement).toBe(firstKeep));

    await user.keyboard("{Enter}");
    await waitFor(() =>
      expect(document.activeElement).toBe(
        screen.getByRole("button", { name: `remove Projects (${first})` }),
      ),
    );
    expect(screen.getByText(first)).toBeTruthy();
    expect(screen.getByText(second)).toBeTruthy();

    await user.keyboard("{Enter}");
    await waitFor(() =>
      expect(document.activeElement).toBe(
        screen.getByRole("button", { name: `keep Projects (${first})` }),
      ),
    );
    await user.tab({ shift: true });
    expect(document.activeElement).toBe(
      screen.getByRole("button", {
        name: `confirm removal of Projects (${first})`,
      }),
    );
    await user.keyboard("{Enter}");

    await screen.findByText("folder removed.");
    await waitFor(() =>
      expect(document.activeElement).toBe(
        screen.getByRole("button", { name: "add folder" }),
      ),
    );
    expect(screen.queryByText(first)).toBeNull();
    expect(screen.getByText(second)).toBeTruthy();
  });

  it("reports a stale list when the toggle succeeds but refresh fails", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatformWithPickedDirectory(
      "C:\\Music\\Projects",
    );
    renderManager(platform);
    await screen.findByRole("button", { name: "add folder" });
    await user.click(screen.getByRole("button", { name: "add folder" }));
    await screen.findByText("Projects");

    vi.spyOn(platform, "listScanRoots").mockRejectedValueOnce(
      new Error("storage busy"),
    );
    await user.click(
      screen.getByRole("checkbox", { name: "Projects enabled" }),
    );

    expect(
      (
        await waitFor(() => {
          const alert = screen.getByRole("alert");
          expect(alert.textContent).not.toBe("");
          return alert;
        })
      ).textContent,
    ).toContain("saved, but the list could not be refreshed.");
    await expect(platform.listScanRoots()).resolves.toEqual([
      expect.objectContaining({ displayName: "Projects", enabled: false }),
    ]);
  });

  it("reports a toggle mutation failure without changing the checkbox", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatformWithPickedDirectory(
      "C:\\Music\\Projects",
    );
    vi.spyOn(platform, "setScanRootEnabled").mockRejectedValue(
      new PlatformError("unavailable"),
    );
    renderManager(platform);
    await screen.findByRole("button", { name: "add folder" });
    await user.click(screen.getByRole("button", { name: "add folder" }));
    await screen.findByText("Projects");

    await user.click(
      screen.getByRole("checkbox", { name: "Projects enabled" }),
    );

    expect(
      (
        await waitFor(() => {
          const alert = screen.getByRole("alert");
          expect(alert.textContent).not.toBe("");
          return alert;
        })
      ).textContent,
    ).toContain("Fruitboard could not save the enabled setting. try again.");
    expect(
      screen.getByRole("checkbox", { name: "Projects enabled" }),
    ).toHaveProperty("checked", true);
  });

  it("keeps a disabled folder disabled when enabling fails", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatform();
    await platform.addScanRoot("Projects", "C:\\Music\\Projects");
    const [root] = await platform.listScanRoots();
    await platform.setScanRootEnabled(root!.id, false);
    const setEnabled = vi
      .spyOn(platform, "setScanRootEnabled")
      .mockRejectedValue(new PlatformError("unavailable"));
    renderManager(platform);

    const toggle = await screen.findByRole("checkbox", {
      name: "Projects enabled",
    });
    expect(toggle).toHaveProperty("checked", false);
    await user.click(toggle);

    await waitFor(() =>
      expect(screen.getByRole("alert").textContent).toContain(
        "Fruitboard could not save the enabled setting. try again.",
      ),
    );
    expect(setEnabled).toHaveBeenCalledExactlyOnceWith(root!.id, true);
    expect(toggle).toHaveProperty("checked", false);
  });

  it("keeps audio playback unchanged when saving fails", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatform();
    await platform.addScanRoot("Projects", "C:\\Music\\Projects");
    const [root] = await platform.listScanRoots();
    const grant = vi
      .spyOn(platform, "grantScanRootMediaRead")
      .mockRejectedValue(new PlatformError("unavailable"));
    renderManager(platform);

    const toggle = await screen.findByRole("checkbox", {
      name: "Projects audio playback allowed",
    });
    expect(toggle).toHaveProperty("checked", false);
    await user.click(toggle);

    await waitFor(() =>
      expect(screen.getByRole("alert").textContent).toContain(
        "Fruitboard could not save the audio playback setting. try again.",
      ),
    );
    expect(grant).toHaveBeenCalledExactlyOnceWith(root!.id);
    expect(toggle).toHaveProperty("checked", false);
  });

  it("focuses the editor on rename and restores focus on save and cancel", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatformWithPickedDirectory(
      "C:\\Music\\Projects",
    );
    renderManager(platform);
    await screen.findByRole("button", { name: "add folder" });
    await user.click(screen.getByRole("button", { name: "add folder" }));
    await screen.findByText("Projects");

    await user.click(screen.getByRole("button", { name: "rename Projects" }));
    const input = await screen.findByLabelText("folder name");
    expect(document.activeElement).toBe(input);

    await user.clear(input);
    await user.type(input, "Released");
    await user.click(screen.getByRole("button", { name: "save name" }));
    await screen.findByText("Released");
    await waitFor(() => {
      expect(document.activeElement).toBe(
        screen.getByRole("button", { name: "rename Released" }),
      );
    });

    await user.click(screen.getByRole("button", { name: "rename Released" }));
    await screen.findByLabelText("folder name");
    await user.keyboard("{Escape}");
    await waitFor(() => {
      expect(document.activeElement).toBe(
        screen.getByRole("button", { name: "rename Released" }),
      );
    });
  });

  it("restores rename focus after explicit Cancel without saving the draft", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatform();
    await platform.addScanRoot("Projects", "C:\\Music\\Projects");
    const update = vi.spyOn(platform, "updateScanRootDisplayName");
    renderManager(platform);
    await user.click(
      await screen.findByRole("button", { name: "rename Projects" }),
    );
    await user.type(screen.getByLabelText("folder name"), " draft");
    await user.click(screen.getByRole("button", { name: "cancel" }));
    await waitFor(() =>
      expect(document.activeElement).toBe(
        screen.getByRole("button", { name: "rename Projects" }),
      ),
    );
    expect(screen.queryByLabelText("folder name")).toBeNull();
    expect(update).not.toHaveBeenCalled();
    expect((await platform.listScanRoots())[0]?.displayName).toBe("Projects");
  });

  it("distinguishes same-name roots and removes only the selected path", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatform();
    const first = "C:\\Music\\Projects";
    const second = "D:\\Archive\\Projects";
    await platform.addScanRoot("Projects", first);
    await platform.addScanRoot("Projects", second);
    renderManager(platform);
    for (const path of [first, second]) {
      expect(
        await screen.findByRole("button", {
          name: `rename Projects (${path})`,
        }),
      ).toBeTruthy();
      expect(
        screen.getByRole("checkbox", { name: `Projects (${path}) enabled` }),
      ).toBeTruthy();
      expect(
        screen.getByRole("button", { name: `remove Projects (${path})` }),
      ).toBeTruthy();
    }
    await user.click(
      screen.getByRole("button", { name: `remove Projects (${second})` }),
    );
    expect(
      screen.getByRole("button", { name: `keep Projects (${second})` }),
    ).toBeTruthy();
    await user.click(
      screen.getByRole("button", {
        name: `confirm removal of Projects (${second})`,
      }),
    );
    await screen.findByText("folder removed.");
    expect(screen.queryByText(second)).toBeNull();
    expect(screen.getByText(first)).toBeTruthy();
    expect(await platform.listScanRoots()).toEqual([
      expect.objectContaining({ canonicalPath: first }),
    ]);
  });

  it("gives repeated root controls distinguishable names", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatform();
    await platform.addScanRoot("Projects", "C:\\Music\\Projects");
    await platform.addScanRoot("Loops", "C:\\Music\\Loops");
    renderManager(platform);

    expect(
      await screen.findByRole("button", { name: "remove Projects" }),
    ).toBeTruthy();
    expect(screen.getByRole("button", { name: "remove Loops" })).toBeTruthy();
    expect(
      screen.getByRole("button", { name: "rename Projects" }),
    ).toBeTruthy();
    expect(
      screen.getByRole("checkbox", { name: "Loops enabled" }),
    ).toBeTruthy();

    await user.click(screen.getByRole("button", { name: "remove Loops" }));
    await user.click(
      screen.getByRole("button", { name: "confirm removal of Loops" }),
    );
    expect(await screen.findByText("folder removed.")).toBeTruthy();
    expect(screen.queryByText("Loops")).toBeNull();
    expect(screen.getByText("Projects")).toBeTruthy();
  });

  it("completes the add flow by keyboard alone", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatformWithPickedDirectory(
      "C:\\Music\\Projects",
    );
    let finishPicker!: (path: string) => void;
    const pendingPicker = new Promise<string>((resolve) => {
      finishPicker = resolve;
    });
    vi.spyOn(platform, "pickScanRootDirectory").mockReturnValueOnce(
      pendingPicker,
    );
    renderManager(platform);

    const addButton = await screen.findByRole("button", { name: "add folder" });
    await user.tab();
    expect(document.activeElement).toBe(addButton);
    await user.keyboard("{Enter}");
    expect(addButton).toHaveProperty("disabled", true);
    // A native picker can take focus from the disabled trigger.
    addButton.blur();
    expect(document.activeElement).toBe(document.body);
    await act(async () => {
      finishPicker("C:\\Music\\Projects");
      await pendingPicker;
    });
    expect(await screen.findByText("Projects")).toBeTruthy();
    expect(await screen.findByText("folder added.")).toBeTruthy();
    expect(document.activeElement).toBe(addButton);

    await user.tab();
    expect(document.activeElement).toBe(
      screen.getByRole("checkbox", { name: "Projects enabled" }),
    );
    await user.tab();
    expect(document.activeElement).toBe(
      screen.getByRole("checkbox", { name: "Projects audio playback allowed" }),
    );
    await user.tab();
    expect(document.activeElement).toBe(
      screen.getByRole("button", { name: "rename Projects" }),
    );
    await user.tab();
    expect(document.activeElement).toBe(
      screen.getByRole("button", { name: "remove Projects" }),
    );
    await user.tab({ shift: true });
    expect(document.activeElement).toBe(
      screen.getByRole("button", { name: "rename Projects" }),
    );
  });

  it("allows revoking a saved grant while explaining disabled playback", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatform();
    const root = await platform.addScanRoot("Projects", "C:\\Music\\Projects");
    await platform.grantScanRootMediaRead(root.id);
    vi.spyOn(platform, "getAppHealth").mockResolvedValue({
      status: "ok",
      runtime: "desktop",
      version: "test",
      mediaPlaybackAvailable: false,
    });
    const revoke = vi.spyOn(platform, "revokeScanRootMediaRead");
    renderManager(platform);
    expect(
      await screen.findByText(
        "audio playback is disabled in this build. a version with playback enabled is required to change this setting.",
      ),
    ).toBeTruthy();
    const toggle = screen.getByRole("checkbox", {
      name: "Projects audio playback allowed",
    });
    // A saved grant must stay revocable even when this build cannot play
    // audio or grant anew; otherwise the grant is a one-way trap.
    expect(toggle).toHaveProperty("disabled", false);
    expect(toggle).toHaveProperty("checked", true);
    expect(
      screen.getByRole("checkbox", { name: "Projects enabled" }),
    ).toHaveProperty("disabled", false);
    expect(revoke).not.toHaveBeenCalled();

    await user.click(toggle);

    await waitFor(() =>
      expect(
        screen.queryByText("audio playback allowed for this folder"),
      ).toBeNull(),
    );
    expect(revoke).toHaveBeenCalledExactlyOnceWith(root.id);
    expect((await platform.listScanRoots())[0]?.mediaReadGranted).toBe(false);
    // Granting anew stays unavailable in this build.
    expect(toggle).toHaveProperty("checked", false);
    expect(toggle).toHaveProperty("disabled", true);
  });

  it("explains why new folder playback grants are disabled in this build", async () => {
    const platform = createFakePlatform();
    await platform.addScanRoot("Projects", "C:\\Music\\Projects");
    vi.spyOn(platform, "getAppHealth").mockResolvedValue({
      status: "ok",
      runtime: "desktop",
      version: "test",
      mediaPlaybackAvailable: false,
    });
    renderManager(platform);

    expect(
      await screen.findByText(
        "audio playback is disabled in this build. a version with playback enabled is required to change this setting.",
      ),
    ).toBeTruthy();
    const toggle = screen.getByRole("checkbox", {
      name: "Projects audio playback allowed",
    });
    expect(toggle).toHaveProperty("checked", false);
    expect(toggle).toHaveProperty("disabled", true);
    expect(toggle.getAttribute("aria-describedby")).toBe(
      "playback-availability",
    );
  });

  it("retries an unknown capability without changing a grant", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatform();
    await platform.addScanRoot("Projects", "C:\\Music\\Projects");
    vi.spyOn(platform, "getAppHealth")
      .mockRejectedValueOnce(new Error("private details"))
      .mockResolvedValueOnce({
        status: "ok",
        runtime: "desktop",
        version: "test",
        mediaPlaybackAvailable: true,
      });
    renderManager(platform);
    expect(
      await screen.findByText(
        "audio playback availability could not be checked.",
      ),
    ).toBeTruthy();
    expect(
      screen.getByRole("checkbox", { name: "Projects audio playback allowed" }),
    ).toHaveProperty("disabled", true);
    await user.click(screen.getByRole("button", { name: "try again" }));
    await waitFor(() =>
      expect(
        screen.getByRole("checkbox", {
          name: "Projects audio playback allowed",
        }),
      ).toHaveProperty("disabled", false),
    );
    expect(screen.queryByText("private details")).toBeNull();
  });

  it("explains unavailable scanning while preserving folder management", async () => {
    const platform = createFakePlatform();
    await platform.addScanRoot("Projects", "C:\\Music\\Projects");
    const setEnabled = vi.spyOn(platform, "setScanRootEnabled");
    renderManager(
      platform,
      createFakeLibraryScanAdapter({ consoleEnabled: false }),
    );

    expect(
      await screen.findByText(
        "scanning is not enabled in this version of Fruitboard.",
      ),
    ).toBeTruthy();
    const enabled = screen.getByRole("checkbox", { name: "Projects enabled" });
    expect(enabled).toHaveProperty("disabled", true);
    expect(enabled).toHaveProperty("checked", true);
    expect(enabled.getAttribute("aria-describedby")).toBe(
      "scanning-availability",
    );
    await waitFor(() =>
      expect(
        screen.getByRole("checkbox", {
          name: "Projects audio playback allowed",
        }),
      ).toHaveProperty("disabled", false),
    );
    expect(screen.getByRole("button", { name: "add folder" })).toHaveProperty(
      "disabled",
      false,
    );
    expect(setEnabled).not.toHaveBeenCalled();
  });

  it("retries an unknown scanning capability without changing a root", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatform();
    await platform.addScanRoot("Projects", "C:\\Music\\Projects");
    const libraryAdapter = createFakeLibraryScanAdapter();
    vi.spyOn(libraryAdapter, "getConsoleState").mockRejectedValueOnce(
      new Error("private details"),
    );
    const setEnabled = vi.spyOn(platform, "setScanRootEnabled");
    renderManager(platform, libraryAdapter);

    expect(
      await screen.findByText("scanning availability could not be checked."),
    ).toBeTruthy();
    expect(
      screen.getByRole("checkbox", { name: "Projects enabled" }),
    ).toHaveProperty("disabled", true);
    await user.click(screen.getByRole("button", { name: "try again" }));
    await waitFor(() =>
      expect(
        screen.getByRole("checkbox", { name: "Projects enabled" }),
      ).toHaveProperty("disabled", false),
    );
    expect(screen.queryByText("private details")).toBeNull();
    expect(setEnabled).not.toHaveBeenCalled();
  });

  it("treats a missing library adapter as scanning not enabled", async () => {
    const platform = createFakePlatform();
    await platform.addScanRoot("Projects", "C:\\Music\\Projects");
    render(<ScanRootsManager platform={platform} />);

    expect(
      await screen.findByText(
        "scanning is not enabled in this version of Fruitboard.",
      ),
    ).toBeTruthy();
    expect(
      screen.getByRole("checkbox", { name: "Projects enabled" }),
    ).toHaveProperty("disabled", true);
  });

  it("does not promise a first scan when scanning is unavailable", async () => {
    renderManager(
      createFakePlatform(),
      createFakeLibraryScanAdapter({ consoleEnabled: false }),
    );

    expect(
      await screen.findByText(
        "no folders yet. scanning is not enabled in this version of Fruitboard.",
      ),
    ).toBeTruthy();
    expect(screen.queryByText(/run its first scan/)).toBeNull();
    expect(screen.queryByRole("button", { name: "try again" })).toBeNull();
  });

  it("offers a re-check instead of claiming disabled when empty scanning is unchecked", async () => {
    const user = userEvent.setup();
    const libraryAdapter = createFakeLibraryScanAdapter();
    vi.spyOn(libraryAdapter, "getConsoleState").mockRejectedValueOnce(
      new Error("private details"),
    );
    renderManager(createFakePlatform(), libraryAdapter);

    expect(
      await screen.findByText(
        "no folders yet. scanning availability could not be checked.",
      ),
    ).toBeTruthy();
    expect(
      screen.queryByText(/scanning is not enabled in this version/),
    ).toBeNull();
    expect(screen.queryByText(/run its first scan/)).toBeNull();
    expect(screen.queryByText("private details")).toBeNull();

    await user.click(screen.getByRole("button", { name: "try again" }));

    expect(
      await screen.findByText(
        "no folders yet. add one, then open library to run its first scan.",
      ),
    ).toBeTruthy();
    expect(screen.queryByRole("button", { name: "try again" })).toBeNull();
  });

  it("grants and revokes media-read authority explicitly by root", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatform();
    await platform.addScanRoot("Projects", "C:\\Music\\Projects");
    renderManager(platform);

    const toggle = await screen.findByRole("checkbox", {
      name: "Projects audio playback allowed",
    });
    expect(toggle).toHaveProperty("checked", false);
    expect(
      screen.queryByText("audio playback allowed for this folder"),
    ).toBeNull();

    await user.click(toggle);
    expect(
      await screen.findByText("audio playback allowed for this folder"),
    ).toBeTruthy();
    const roots = await platform.listScanRoots();
    expect(roots[0]?.mediaReadGranted).toBe(true);
    expect(roots[0]?.mediaReadGrantedAtMs).toBeGreaterThan(0);

    await user.click(toggle);
    expect(await platform.listScanRoots()).toHaveLength(1);
    expect((await platform.listScanRoots())[0]?.mediaReadGranted).toBe(false);
    expect(
      (await platform.listScanRoots())[0]?.mediaReadGrantedAtMs,
    ).toBeNull();
  });
  it("keeps the add folder action name stable while it is pending", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatform();
    let finish!: (path: string | null) => void;
    const pending = new Promise<string | null>((resolve) => {
      finish = resolve;
    });
    vi.spyOn(platform, "pickScanRootDirectory").mockReturnValue(pending);
    renderManager(platform);
    const button = await screen.findByRole("button", { name: "add folder" });
    const status = screen
      .getAllByRole("status")
      .find((node) => node.className === "preference-message")!;
    const alert = screen.getByRole("alert");
    await user.click(button);
    expect(button).toHaveProperty("disabled", true);
    expect(status.textContent).toContain("opening the folder picker");
    await act(async () => {
      finish(null);
      await pending;
    });
    await waitFor(() => expect(button).toHaveProperty("disabled", false));
    expect(status.textContent).toBe("");
    expect(screen.getByRole("alert")).toBe(alert);
    expect(document.activeElement).toBe(button);
  });

  it("re-queries add folder by name with aria-busy while adding and after", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatformWithPickedDirectory(
      "C:\\Music\\Projects",
    );
    let finish!: () => void;
    const pending = new Promise<void>((resolve) => {
      finish = resolve;
    });
    const addScanRoot = platform.addScanRoot.bind(platform);
    vi.spyOn(platform, "addScanRoot").mockImplementation(
      async (...args: Parameters<PlatformPort["addScanRoot"]>) => {
        await pending;
        return addScanRoot(...args);
      },
    );
    renderManager(platform);
    expect(
      await screen.findByRole("button", { name: "add folder" }),
    ).toBeTruthy();
    const status = screen
      .getAllByRole("status")
      .find((node) => node.className === "preference-message")!;
    await user.click(screen.getByRole("button", { name: "add folder" }));
    await waitFor(() =>
      expect(status.textContent).toContain("adding the folder"),
    );
    const pendingButton = screen.getByRole("button", { name: "add folder" });
    expect(pendingButton.getAttribute("aria-busy")).toBe("true");
    expect(pendingButton).toHaveProperty("disabled", true);
    await act(async () => {
      finish();
      await pending;
    });
    await waitFor(() => expect(status.textContent).toContain("folder added."));
    const settledButton = screen.getByRole("button", { name: "add folder" });
    expect(settledButton.getAttribute("aria-busy")).toBe("false");
    expect(settledButton).toHaveProperty("disabled", false);
    expect(
      screen.getByRole("button", { name: "rename Projects" }),
    ).toBeTruthy();
  });

  it("announces saving the name while rename is pending", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatform();
    await platform.addScanRoot("Projects", "C:\\Music\\Projects");
    let finish!: () => void;
    const pending = new Promise<void>((resolve) => {
      finish = resolve;
    });
    const update = platform.updateScanRootDisplayName.bind(platform);
    vi.spyOn(platform, "updateScanRootDisplayName").mockImplementation(
      async (
        ...args: Parameters<PlatformPort["updateScanRootDisplayName"]>
      ) => {
        await pending;
        return update(...args);
      },
    );
    renderManager(platform);
    expect(
      await screen.findByRole("button", { name: "rename Projects" }),
    ).toBeTruthy();
    const status = screen.getByRole("status");
    const alert = screen.getByRole("alert");
    await user.click(screen.getByRole("button", { name: "rename Projects" }));
    const input = await screen.findByLabelText("folder name");
    await user.clear(input);
    await user.type(input, "Released");
    await user.click(screen.getByRole("button", { name: "save name" }));
    await waitFor(() =>
      expect(status.textContent).toContain("saving the name"),
    );
    const pendingAdd = screen.getByRole("button", { name: "add folder" });
    expect(pendingAdd.getAttribute("aria-busy")).toBe("true");
    expect(pendingAdd).toHaveProperty("disabled", true);
    expect(screen.getByRole("button", { name: "save name" })).toHaveProperty(
      "disabled",
      true,
    );
    expect(screen.getByRole("alert")).toBe(alert);
    await act(async () => {
      finish();
      await pending;
    });
    await waitFor(() => expect(status.textContent).toContain("name saved."));
    const settledAdd = screen.getByRole("button", { name: "add folder" });
    expect(settledAdd.getAttribute("aria-busy")).toBe("false");
    expect(settledAdd).toHaveProperty("disabled", false);
    expect(
      screen.getByRole("button", { name: "rename Released" }),
    ).toBeTruthy();
  });

  it("announces removing the folder while removal is pending", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatform();
    await platform.addScanRoot("Projects", "C:\\Music\\Projects");
    let finish!: () => void;
    const pending = new Promise<void>((resolve) => {
      finish = resolve;
    });
    const remove = platform.removeScanRoot.bind(platform);
    vi.spyOn(platform, "removeScanRoot").mockImplementation(async (id) => {
      await pending;
      return remove(id);
    });
    renderManager(platform);
    expect(
      await screen.findByRole("button", { name: "remove Projects" }),
    ).toBeTruthy();
    const status = screen.getByRole("status");
    await user.click(screen.getByRole("button", { name: "remove Projects" }));
    await user.click(
      screen.getByRole("button", { name: "confirm removal of Projects" }),
    );
    await waitFor(() =>
      expect(status.textContent).toContain("removing the folder"),
    );
    const pendingAdd = screen.getByRole("button", { name: "add folder" });
    expect(pendingAdd.getAttribute("aria-busy")).toBe("true");
    expect(pendingAdd).toHaveProperty("disabled", true);
    expect(
      screen.queryByRole("button", { name: "confirm removal of Projects" }),
    ).toBeNull();
    expect(
      screen.getByRole("button", { name: "remove Projects" }),
    ).toHaveProperty("disabled", true);
    await act(async () => {
      finish();
      await pending;
    });
    await waitFor(() =>
      expect(status.textContent).toContain("folder removed."),
    );
    const settledAdd = screen.getByRole("button", { name: "add folder" });
    expect(settledAdd.getAttribute("aria-busy")).toBe("false");
    expect(settledAdd).toHaveProperty("disabled", false);
    expect(screen.queryByText("Projects")).toBeNull();
  });

  it.each(["enabled", "audio playback allowed"])(
    "restores focus and announces delayed %s toggle outcomes",
    async (setting) => {
      const user = userEvent.setup();
      const platform = createFakePlatform();
      await platform.addScanRoot("Projects", "C:\\Music\\Projects");
      let finish!: () => void;
      const pending = new Promise<void>((resolve) => {
        finish = resolve;
      });
      if (setting === "enabled") {
        const original = platform.setScanRootEnabled.bind(platform);
        vi.spyOn(platform, "setScanRootEnabled").mockImplementation(
          async (id, enabled) => {
            await pending;
            return original(id, enabled);
          },
        );
      } else {
        const original = platform.grantScanRootMediaRead.bind(platform);
        vi.spyOn(platform, "grantScanRootMediaRead").mockImplementation(
          async (id) => {
            await pending;
            return original(id);
          },
        );
      }
      render(
        <>
          <button>elsewhere</button>
          <ScanRootsManager
            libraryAdapter={createFakeLibraryScanAdapter()}
            platform={platform}
          />
        </>,
      );
      const toggle = await screen.findByRole("checkbox", {
        name: `Projects ${setting}`,
      });
      const status = screen.getByRole("status");
      const alert = screen.getByRole("alert");
      await user.click(toggle);
      expect(status.textContent).toContain("saving the setting");
      await act(async () => {
        finish();
        await pending;
      });
      await waitFor(() =>
        expect(status.textContent).toContain("setting saved"),
      );
      expect(document.activeElement).toBe(toggle);
      expect(screen.getByRole("alert")).toBe(alert);
    },
  );

  it("preserves later focus and reports a failed toggle", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatform();
    await platform.addScanRoot("Projects", "C:\\Music\\Projects");
    let finish!: () => void;
    const pending = new Promise<void>((resolve) => {
      finish = resolve;
    });
    vi.spyOn(platform, "setScanRootEnabled").mockImplementation(async () => {
      await pending;
      throw new Error("private");
    });
    render(
      <>
        <button>elsewhere</button>
        <ScanRootsManager
          libraryAdapter={createFakeLibraryScanAdapter()}
          platform={platform}
        />
      </>,
    );
    const toggle = await screen.findByRole("checkbox", {
      name: "Projects enabled",
    });
    const alert = screen.getByRole("alert");
    await user.click(toggle);
    await user.tab();
    const focused = document.activeElement;
    await act(async () => {
      finish();
      await pending;
    });
    await waitFor(() =>
      expect(alert.textContent).toContain(
        "Fruitboard could not save the enabled setting. try again.",
      ),
    );
    expect(document.activeElement).toBe(focused);
    expect(screen.getByRole("alert")).toBe(alert);
  });
});
