import { chooseOption } from "../test/chooseOption";
import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import axe from "axe-core";
import { describe, expect, it } from "vitest";
import { createFakeLibraryScanAdapter } from "./fake";
import { InstalledPluginsPanel } from "./InstalledPluginsPanel";
import type {
  InventoryArtifact,
  InventoryClass,
  InventoryRefreshSummary,
  InventoryRoot,
} from "./installedPlugins";

function artifact(index: number): InventoryArtifact {
  return {
    id: `artifact_${index}`,
    format: "vst2",
    artifactKind: "file",
    displayLabel: `Synthetic ${String(index).padStart(3, "0")}`,
    verification: "filename_only",
    metadataStatus: "not_applicable",
    presence: "present",
    vendor: null,
    version: null,
    kind: "unknown",
    classCount: 0,
    sharedVst3Class: false,
  };
}

describe("installed plugin inventory", () => {
  it.each([
    ["partial", "access_denied", "A location could not be accessed."],
    ["limited", "time_limit", "The refresh time limit was reached."],
    ["cancelled", "cancelled", "The refresh was cancelled."],
    ["failed", "unreadable", "A location could not be read."],
  ] as const)(
    "explains a %s refresh without treating it as complete",
    async (outcome, reasonCode, explanation) => {
      const latest: InventoryRefreshSummary = {
        id: "request_1",
        generation: 0,
        outcome,
        reasonCode,
        startedAtMs: 1,
        completedAtMs: 2,
        budgetExceeded: outcome === "limited",
        inventoryVersion: 1,
        normalizationVersion: 1,
        counts: {
          rootsSeen: 1,
          rootsScanned: 0,
          rootsMissing: 0,
          rootsDeduplicated: 0,
          visitedEntries: 0,
          candidateArtifacts: 0,
          declaredClasses: 0,
          totalPathUtf16: 0,
          elapsedMs: 1,
        },
      };
      const adapter = createFakeLibraryScanAdapter({
        inventoryLatestRefresh: latest,
      });
      render(<InstalledPluginsPanel adapter={adapter} />);
      expect(
        await screen.findByText(
          new RegExp(explanation.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")),
        ),
      ).toBeTruthy();
      expect(screen.getByText(/The previous inventory was kept/)).toBeTruthy();
      expect(adapter.calls.inventoryRefreshes).toBe(0);
    },
  );

  it("discloses sources before explicit refresh and never discovers on opening or filter changes", async () => {
    const adapter = createFakeLibraryScanAdapter();
    const user = userEvent.setup();
    render(<InstalledPluginsPanel adapter={adapter} />);
    expect(await screen.findByText("Never refreshed")).toBeTruthy();
    expect(
      screen.getByText(
        /standard plugin locations, VST2 and FL Studio registry hints, CLAP_PATH/,
      ),
    ).toBeTruthy();
    expect(adapter.calls.inventoryRefreshes).toBe(0);
    await chooseOption(user, screen.getByLabelText("Format"), "vst3");
    await chooseOption(user, screen.getByLabelText("Presence"), "missing");
    await waitFor(() =>
      expect(adapter.calls.inventoryGets.at(-1)).toEqual({
        format: "vst3",
        presence: "missing",
      }),
    );
    expect(adapter.calls.inventoryRefreshes).toBe(0);
    await user.click(screen.getByRole("button", { name: "Refresh inventory" }));
    await waitFor(() => expect(adapter.calls.inventoryRefreshes).toBe(1));
    expect(
      await screen.findByRole("button", { name: "Cancel refresh" }),
    ).toBeTruthy();
    await user.click(screen.getByRole("button", { name: "Cancel refresh" }));
    await waitFor(() => expect(adapter.calls.inventoryCancels).toHaveLength(1));
  });

  it("requests bounded pages and reveals only twenty items at a time", async () => {
    const adapter = createFakeLibraryScanAdapter({
      inventoryArtifacts: Array.from({ length: 105 }, (_, index) =>
        artifact(index),
      ),
    });
    const user = userEvent.setup();
    render(<InstalledPluginsPanel adapter={adapter} />);
    expect(await screen.findByText("Synthetic 000")).toBeTruthy();
    expect(screen.queryByText("Synthetic 020")).toBeNull();
    expect(adapter.calls.inventoryGets).toHaveLength(1);
    for (let index = 0; index < 4; index += 1)
      await user.click(
        screen.getByRole("button", { name: "Show more inventory items" }),
      );
    expect(screen.getByText("Synthetic 099")).toBeTruthy();
    expect(screen.queryByText("Synthetic 100")).toBeNull();
    await user.click(
      screen.getByRole("button", { name: "Show more inventory items" }),
    );
    expect(await screen.findByText("Synthetic 100")).toBeTruthy();
    expect(adapter.calls.inventoryGets).toHaveLength(2);
    expect(screen.getAllByText("Unverified \u00b7 Filename only")).toHaveLength(
      105,
    );
  });

  it("uses the picker and opaque folder ID, and restores focus when clearing is cancelled", async () => {
    const root: InventoryRoot = {
      id: "folder_1",
      sourceKind: "user-folder",
      displayLabel: "Synthetic folder",
      active: true,
      lastOutcome: null,
    };
    const adapter = createFakeLibraryScanAdapter({
      inventoryPickerResult: root,
    });
    const user = userEvent.setup();
    render(<InstalledPluginsPanel adapter={adapter} />);
    await screen.findByText("Never refreshed");
    await user.click(screen.getByRole("button", { name: "Add search folder" }));
    expect(await screen.findByText("Synthetic folder")).toBeTruthy();
    expect(adapter.calls.inventoryFolderAdds).toBe(1);
    await user.click(
      screen.getByRole("button", {
        name: "Remove search folder Synthetic folder",
      }),
    );
    await waitFor(() =>
      expect(adapter.calls.inventoryFolderRemovals).toEqual(["folder_1"]),
    );
    const clear = screen.getByRole("button", { name: "Clear inventory" });
    await user.click(clear);
    expect(
      screen.getByText(
        "Clear inventory and refresh history? Your search folders, plugin files and saved references will stay.",
      ),
    ).toBeTruthy();
    expect(document.activeElement).toBe(
      screen.getByRole("button", { name: "Cancel" }),
    );
    await user.keyboard("{Escape}");
    expect(document.activeElement).toBe(clear);
    expect(adapter.calls.inventoryClears).toBe(0);
    await user.click(clear);
    const confirmation = screen.getByText(
      /Clear inventory and refresh history/,
    ).parentElement!;
    await user.click(
      within(confirmation).getByRole("button", { name: "Clear inventory" }),
    );
    await waitFor(() => expect(adapter.calls.inventoryClears).toBe(1));
    await waitFor(() => expect(document.activeElement).toBe(clear));
  });

  it("renders hostile metadata as inert isolated text and queries classes separately", async () => {
    const item: InventoryArtifact = {
      ...artifact(0),
      format: "vst3",
      artifactKind: "bundle",
      verification: "metadata_backed",
      metadataStatus: "valid",
      displayLabel: "<img src=x>\u202e",
      vendor: "Vendor\u0001",
      classCount: 1,
      sharedVst3Class: true,
    };
    const declared: InventoryClass = {
      id: "class_1",
      artifactId: item.id,
      format: "vst3",
      displayName: "<script>bad</script>",
      vendor: "Vendor\u0001",
      version: null,
      category: "Audio Module Class",
      subCategories: [],
      kind: "effect",
      metadataSource: "resources",
      inventoryVersion: 1,
      normalizationVersion: 1,
      sharedVst3Class: true,
    };
    const adapter = createFakeLibraryScanAdapter({
      inventoryArtifacts: [item],
      inventoryClasses: [declared],
    });
    const user = userEvent.setup();
    const { container } = render(<InstalledPluginsPanel adapter={adapter} />);
    expect(await screen.findByText("<img src=x>\\u202e")).toBeTruthy();
    expect(screen.getByText("Shared VST3 class")).toBeTruthy();
    expect(container.querySelector("img")).toBeNull();
    await user.click(
      screen.getByRole("button", { name: "Show declared classes" }),
    );
    expect(await screen.findByText("<script>bad</script>")).toBeTruthy();
    expect(container.querySelector("script")).toBeNull();
    expect(adapter.calls.inventoryGets.at(-1)).toEqual({ artifactId: item.id });
  });

  it("keeps declared-class live regions mounted while loading resolves", async () => {
    const item: InventoryArtifact = {
      ...artifact(7),
      classCount: 1,
    };
    const declared: InventoryClass = {
      id: "class_1",
      artifactId: item.id,
      format: "vst3",
      displayName: "Synthetic Class",
      vendor: null,
      version: null,
      category: "Audio Module Class",
      subCategories: [],
      kind: "effect",
      metadataSource: "resources",
      inventoryVersion: 1,
      normalizationVersion: 1,
      sharedVst3Class: false,
    };
    const fake = createFakeLibraryScanAdapter({
      inventoryArtifacts: [item],
      inventoryClasses: [declared],
    });
    let finish!: () => void;
    const gate = new Promise<void>((resolve) => {
      finish = resolve;
    });
    const adapter = {
      ...fake,
      async getInstalledPlugins(
        query: Parameters<NonNullable<typeof fake.getInstalledPlugins>>[0],
      ) {
        if (query.artifactId !== undefined) await gate;
        return fake.getInstalledPlugins!(query);
      },
    };
    const user = userEvent.setup();
    render(<InstalledPluginsPanel adapter={adapter} />);
    expect(await screen.findByText("Synthetic 007")).toBeTruthy();

    await user.click(
      screen.getByRole("button", { name: "Show declared classes" }),
    );
    const loadingStatus = await screen.findByText(
      "Loading declared classes...",
    );
    await act(async () => {
      finish();
      await gate;
    });
    expect(await screen.findByText("Synthetic Class")).toBeTruthy();
    expect(document.contains(loadingStatus)).toBe(true);
    expect(loadingStatus.textContent).toBe("");
  });

  it("announces a declared-classes failure through the alert mounted before it settles", async () => {
    const item: InventoryArtifact = {
      ...artifact(7),
      classCount: 1,
    };
    const declared: InventoryClass = {
      id: "class_1",
      artifactId: item.id,
      format: "vst3",
      displayName: "Synthetic Class",
      vendor: null,
      version: null,
      category: "Audio Module Class",
      subCategories: [],
      kind: "effect",
      metadataSource: "resources",
      inventoryVersion: 1,
      normalizationVersion: 1,
      sharedVst3Class: false,
    };
    const fake = createFakeLibraryScanAdapter({
      inventoryArtifacts: [item],
      inventoryClasses: [declared],
    });
    let finish!: () => void;
    const gate = new Promise<void>((resolve) => {
      finish = resolve;
    });
    const adapter = {
      ...fake,
      async getInstalledPlugins(
        query: Parameters<NonNullable<typeof fake.getInstalledPlugins>>[0],
      ) {
        if (query.artifactId !== undefined) {
          await gate;
          throw new Error("C:\\private\\plugin.dll");
        }
        return fake.getInstalledPlugins!(query);
      },
    };
    const user = userEvent.setup();
    render(<InstalledPluginsPanel adapter={adapter} />);
    expect(await screen.findByText("Synthetic 007")).toBeTruthy();

    await user.click(
      screen.getByRole("button", { name: "Show declared classes" }),
    );
    const alert = await screen.findByRole("alert");
    expect(alert.textContent).toBe("");
    expect(alert.getAttribute("aria-atomic")).toBe("true");
    const loadingStatus = await screen.findByText(
      "Loading declared classes...",
    );
    await act(async () => {
      finish();
      await gate;
    });
    await waitFor(() =>
      expect(alert.textContent).toBe(
        "Declared classes could not be read. Close and reopen to try again.",
      ),
    );
    expect(screen.getByRole("alert")).toBe(alert);
    expect(document.contains(loadingStatus)).toBe(true);
    expect(loadingStatus.textContent).toBe("");
    expect(screen.queryByText("Synthetic Class")).toBeNull();
    expect(document.body.textContent).not.toContain("private");
  });

  it("announces a refresh through the status node mounted before it starts", async () => {
    const adapter = createFakeLibraryScanAdapter();
    const user = userEvent.setup();
    render(<InstalledPluginsPanel adapter={adapter} />);
    expect(await screen.findByText("Never refreshed")).toBeTruthy();

    const mountedStatuses = new Set(screen.getAllByRole("status"));
    await user.click(screen.getByRole("button", { name: "Refresh inventory" }));
    const refreshing = await screen.findByText("Refreshing inventory...");
    expect(mountedStatuses.has(refreshing)).toBe(true);
    await user.click(screen.getByRole("button", { name: "Cancel refresh" }));
    await waitFor(() => expect(adapter.calls.inventoryCancels).toHaveLength(1));
    await waitFor(() =>
      expect(screen.getByText("Cancelling refresh...")).toBe(refreshing),
    );
  });

  it("ignores a late filter reply after a newer filter has loaded", async () => {
    const fake = createFakeLibraryScanAdapter({
      inventoryArtifacts: [artifact(0)],
    });
    let finish!: () => void;
    const gate = new Promise<void>((resolve) => {
      finish = resolve;
    });
    const adapter = {
      ...fake,
      async getInstalledPlugins(
        query: Parameters<NonNullable<typeof fake.getInstalledPlugins>>[0],
      ) {
        const result = await fake.getInstalledPlugins!(query);
        if (query.format === "vst3" && query.presence === undefined) await gate;
        return result;
      },
    };
    const user = userEvent.setup();
    render(<InstalledPluginsPanel adapter={adapter} />);
    await screen.findByText("Synthetic 000");
    await chooseOption(user, screen.getByLabelText("Format"), "vst3");
    await chooseOption(user, screen.getByLabelText("Presence"), "missing");
    await waitFor(() =>
      expect(fake.calls.inventoryGets.at(-1)).toEqual({
        format: "vst3",
        presence: "missing",
      }),
    );
    await act(async () => {
      finish();
      await gate;
    });
    expect(screen.queryByText("Synthetic 000")).toBeNull();
    expect(screen.getByLabelText("Presence")).toHaveProperty(
      "value",
      "missing",
    );
  });

  it("does not restore a late page after inventory is cleared", async () => {
    const fake = createFakeLibraryScanAdapter({
      inventoryArtifacts: Array.from({ length: 101 }, (_, index) =>
        artifact(index),
      ),
    });
    let release!: () => void;
    const gate = new Promise<void>((resolve) => {
      release = resolve;
    });
    const adapter = {
      ...fake,
      async getInstalledPlugins(
        query: Parameters<NonNullable<typeof fake.getInstalledPlugins>>[0],
      ) {
        const result = await fake.getInstalledPlugins!(query);
        if (query.cursor !== undefined) await gate;
        return result;
      },
    };
    const user = userEvent.setup();
    render(<InstalledPluginsPanel adapter={adapter} />);
    await screen.findByText("Synthetic 000");
    for (let index = 0; index < 5; index += 1)
      await user.click(
        screen.getByRole("button", { name: "Show more inventory items" }),
      );
    await user.click(screen.getByRole("button", { name: "Clear inventory" }));
    const confirmation = screen.getByText(
      /Clear inventory and refresh history/,
    ).parentElement!;
    await user.click(
      within(confirmation).getByRole("button", { name: "Clear inventory" }),
    );
    await screen.findByText("No inventory items in this view.");
    await act(async () => {
      release();
      await gate;
    });
    expect(screen.queryByText("Synthetic 100")).toBeNull();
    expect(screen.queryByText("Synthetic 000")).toBeNull();
  });

  it("reports a stale cancellation without exposing the rejected diagnostic", async () => {
    const fake = createFakeLibraryScanAdapter();
    const adapter = {
      ...fake,
      cancelInstalledPlugins() {
        return Promise.reject(new Error("C:\\private\\plugin.dll"));
      },
    };
    const user = userEvent.setup();
    render(<InstalledPluginsPanel adapter={adapter} />);
    await screen.findByText("Never refreshed");
    await user.click(screen.getByRole("button", { name: "Refresh inventory" }));
    await user.click(
      await screen.findByRole("button", { name: "Cancel refresh" }),
    );
    expect(
      await screen.findByText(/It may already have finished/),
    ).toBeTruthy();
    expect(screen.queryByText(/private/)).toBeNull();
  });

  it("follows an active refresh with read-only status checks", async () => {
    const adapter = createFakeLibraryScanAdapter();
    const user = userEvent.setup();
    render(<InstalledPluginsPanel adapter={adapter} />);
    await screen.findByText("Never refreshed");
    await user.click(screen.getByRole("button", { name: "Refresh inventory" }));
    await screen.findByRole("button", { name: "Cancel refresh" });
    act(() => adapter.completeInventoryRefresh());
    expect(
      await screen.findByText(/Last refresh:/, {}, { timeout: 3000 }),
    ).toBeTruthy();
    expect(adapter.calls.inventoryGets.length).toBeGreaterThan(1);
    expect(adapter.calls.inventoryRefreshes).toBe(1);
  });

  it("disables cancellation if the optional command is unavailable", async () => {
    const fake = createFakeLibraryScanAdapter();
    await fake.refreshInstalledPlugins!();
    const adapter = { ...fake };
    Reflect.deleteProperty(adapter, "cancelInstalledPlugins");
    render(<InstalledPluginsPanel adapter={adapter} />);
    expect(
      (
        await screen.findByRole("button", { name: "Cancel refresh" })
      ).hasAttribute("disabled"),
    ).toBe(true);
  });

  it("has no axe violations or incomplete results in the confirmation state", async () => {
    const adapter = createFakeLibraryScanAdapter();
    const user = userEvent.setup();
    const { container } = render(
      <main>
        <h1>Plugins</h1>
        <InstalledPluginsPanel adapter={adapter} />
      </main>,
    );
    await screen.findByText("Never refreshed");
    await user.click(screen.getByRole("button", { name: "Clear inventory" }));
    let results!: axe.AxeResults;
    await act(async () => {
      results = await axe.run(container, {
        rules: { "color-contrast": { enabled: false } },
      });
    });
    expect(results.violations).toEqual([]);
    expect(results.incomplete).toEqual([]);
  });
});
