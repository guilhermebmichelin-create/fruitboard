import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import axe from "axe-core";
import { MemoryRouter } from "react-router";
import { describe, expect, it, vi } from "vitest";
import { PluginExplorerPanel } from "./PluginExplorerPanel";
import { LibraryAdapterError } from "./contracts";
import { createFakeLibraryScanAdapter } from "./fake";
import { explorerFixture } from "./pluginExplorer.fixture";
import type { PluginExplorerResult } from "./pluginExplorer";
import { LibraryPage } from "./LibraryPage";
import { savedDetails } from "./projectDetails.fixture";

const props = {
  rootId: "root-test",
  rootLabel: "Projects",
  sourceSnapshotId: "snapshot-1",
};
const root = {
  id: props.rootId,
  displayName: "Projects",
  canonicalPath: "C:\\Synthetic\\Projects",
  mode: "localNtfs" as const,
  enabled: true,
  availability: "available" as const,
  lastErrorCode: null,
  mediaReadGranted: false,
  mediaReadGrantedAtMs: null,
};
const adapterWith = (read: () => Promise<PluginExplorerResult>) => ({
  ...createFakeLibraryScanAdapter(),
  getPluginExplorer: read,
});
async function open() {
  await userEvent.click(
    screen.getByRole("button", { name: "open plugin explorer" }),
  );
}
async function accessible(container: HTMLElement) {
  const result = await axe.run(container, {
    rules: { "color-contrast": { enabled: false } },
  });
  expect(
    result.violations.map((issue) => ({
      id: issue.id,
      nodes: issue.nodes.map((node) => node.target),
    })),
  ).toEqual([]);
  expect(
    result.incomplete.map((issue) => ({
      id: issue.id,
      nodes: issue.nodes.map((node) => node.target),
    })),
  ).toEqual([]);
}

describe("saved plugin explorer", () => {
  it("loads on demand, searches without merging exact groups, and reveals matching file copies with the keyboard", async () => {
    const read = vi.fn(() => Promise.resolve(explorerFixture()));
    const view = render(
      <PluginExplorerPanel {...props} adapter={adapterWith(read)} />,
    );
    expect(read).not.toHaveBeenCalled();
    await open();
    await screen.findByText(
      /5 exact saved plugin groups across 2 of 5 library entries/,
    );
    expect(
      screen.getByText(/8 references, including 1 without a usable name/),
    ).toBeTruthy();
    expect(
      screen.getByText(/4 entries have missing or incomplete/),
    ).toBeTruthy();
    const user = userEvent.setup();
    await user.type(screen.getByRole("searchbox"), "3x osc");
    expect(screen.getByText("showing 2 of 2 matching groups.")).toBeTruthy();
    expect(screen.getByRole("heading", { name: "3x Osc" })).toBeTruthy();
    expect(screen.getByRole("heading", { name: "3X Osc" })).toBeTruthy();
    const reveal = screen.getByRole("button", {
      name: "show matching entries for 3x Osc",
    });
    reveal.focus();
    await user.keyboard("{Enter}");
    const matches = screen.getByRole("list", {
      name: "matching entries for 3x Osc",
    });
    expect(
      within(matches).getAllByRole("heading", { name: "First.flp" }),
    ).toHaveLength(2);
    expect(within(matches).getByText(/Beats\/First.flp/)).toBeTruthy();
    expect(within(matches).getByText(/Copies\/First.flp/)).toBeTruthy();
    expect(document.activeElement).toBe(reveal);
    await accessible(view.container);
    await user.clear(screen.getByRole("searchbox"));
    await user.type(screen.getByRole("searchbox"), "Other Vendor");
    expect(screen.getByText("showing 1 of 1 matching groups.")).toBeTruthy();
    await user.clear(screen.getByRole("searchbox"));
    await user.type(screen.getByRole("searchbox"), "No such plugin");
    expect(screen.getByText(/no saved plugin groups match/)).toBeTruthy();
  });

  it("scales usage by current entries, never references, and omits the bar at a zero denominator", async () => {
    const fixture = explorerFixture();
    const makeEntries = (metadataState: "current" | "older") =>
      Array.from({ length: 8 }, (_, index) => ({
        ...fixture.entries[0]!,
        locationId: `entry-${index}`,
        relativePath: `Song${index}.flp`,
        fileName: `Song${index}.flp`,
        metadataState,
        unnamedReferenceCount: 0,
      }));
    const group = {
      plugin: fixture.groups[0]!.plugin,
      referenceCount: 7,
      matches: [
        { locationId: "entry-0", referenceCount: 3 },
        { locationId: "entry-1", referenceCount: 4 },
      ],
    };
    const data: PluginExplorerResult = {
      rootId: props.rootId,
      state: "ready",
      entries: makeEntries("current"),
      groups: [group],
      referenceCount: 7,
      unnamedReferenceCount: 0,
    };
    const view = render(
      <PluginExplorerPanel
        {...props}
        adapter={adapterWith(() => Promise.resolve(data))}
      />,
    );
    await open();
    // Two matching entries with seven references among eight current
    // entries occupy 25%; references stay a separate count.
    const bar = await screen.findByRole("img", {
      name: "3x Osc: 2 of 8 current entries",
    });
    const fill = bar.querySelector<HTMLElement>(".plugin-usage-bar__fill");
    expect(fill?.style.inlineSize).toBe("25%");
    expect(screen.getByText("2 of 8 current entries")).toBeTruthy();
    expect(
      screen.getByText(/7 saved references · of 8 current entries/),
    ).toBeTruthy();
    const user = userEvent.setup();
    await user.type(screen.getByRole("searchbox"), "3x");
    expect(
      screen.getByRole("img", { name: "3x Osc: 2 of 8 current entries" }),
    ).toBeTruthy();
    expect(
      bar.querySelector<HTMLElement>(".plugin-usage-bar__fill")?.style
        .inlineSize,
    ).toBe("25%");
    view.unmount();

    const zero = render(
      <PluginExplorerPanel
        {...props}
        adapter={adapterWith(() =>
          Promise.resolve({
            ...data,
            entries: makeEntries("older"),
          } satisfies PluginExplorerResult),
        )}
      />,
    );
    await open();
    await screen.findByRole("heading", { name: "3x Osc" });
    expect(zero.container.querySelector(".plugin-usage-bar")).toBeNull();
    expect(screen.queryByText("2 of 0 current entries")).toBeNull();
  });

  it("keeps hostile saved text inert and escapes controls, with no links, images or plugin actions", async () => {
    const fixture = explorerFixture();
    const text =
      "<img src=x onerror=alert(1)> https://example.invalid/音\n\u202e";
    const group = fixture.groups[0]!;
    const data = {
      ...fixture,
      referenceCount: 3,
      unnamedReferenceCount: 0,
      entries: fixture.entries
        .slice(0, 2)
        .map((entry) => ({ ...entry, unnamedReferenceCount: 0 })),
      groups: [
        {
          ...group,
          plugin: {
            ...group.plugin,
            name: { status: "extracted" as const, value: text },
            className: { status: "extracted" as const, value: text },
          },
        },
      ],
    };
    const view = render(
      <PluginExplorerPanel
        {...props}
        adapter={adapterWith(() => Promise.resolve(data))}
      />,
    );
    await open();
    await screen.findByRole("heading", { name: /\\u000a\\u202e/ });
    expect(
      view.container.querySelector("img,a,iframe,object,audio"),
    ).toBeNull();
    expect(
      screen.getByText(
        /plugin installation and availability have not been checked/,
      ),
    ).toBeTruthy();
    await accessible(view.container);
  });

  it.each(["disabled", "unavailable", "limited"] as const)(
    "explains %s without showing partial totals",
    async (state) => {
      const view = render(
        <PluginExplorerPanel
          {...props}
          adapter={adapterWith(() =>
            Promise.resolve({ rootId: props.rootId, state }),
          )}
        />,
      );
      await open();
      await screen.findByText(
        state === "limited"
          ? /no partial totals/
          : /plugin explorer is unavailable/,
      );
      expect(screen.queryByRole("searchbox")).toBeNull();
      expect(screen.queryByText(/exact saved plugin groups across/)).toBeNull();
      await accessible(view.container);
    },
  );

  it("covers loading, retryable error, empty and unnamed-only saved coverage", async () => {
    let resolve!: (data: PluginExplorerResult) => void;
    const read = vi.fn(
      () =>
        new Promise<PluginExplorerResult>((done) => {
          resolve = done;
        }),
    );
    const view = render(
      <PluginExplorerPanel {...props} adapter={adapterWith(read)} />,
    );
    await open();
    await screen.findByText(/loading saved plugin references/);
    await accessible(view.container);
    const empty = {
      ...explorerFixture(),
      entries: [],
      groups: [],
      referenceCount: 0,
      unnamedReferenceCount: 0,
    };
    await act(() => Promise.resolve(resolve(empty)));
    expect(screen.getByText(/no committed library entries/)).toBeTruthy();
    await accessible(view.container);
    view.unmount();
    const failing = render(
      <PluginExplorerPanel
        {...props}
        adapter={adapterWith(() =>
          Promise.reject(new Error("C:\\Private\\plugin.dll")),
        )}
      />,
    );
    await open();
    await screen.findByRole("alert");
    expect(failing.container.textContent).not.toContain("Private");
    await accessible(failing.container);
    failing.unmount();
    const fixture = explorerFixture();
    render(
      <PluginExplorerPanel
        {...props}
        adapter={adapterWith(() =>
          Promise.resolve({
            ...fixture,
            entries: [fixture.entries[0]!],
            groups: [],
            referenceCount: 1,
            unnamedReferenceCount: 1,
          }),
        )}
      />,
    );
    await open();
    await screen.findByText(
      /no named plugin references in current saved results/,
    );
    expect(screen.getByText(/1 unnamed references/)).toBeTruthy();
  });

  it("discards late results after refresh, root switches and close, and clears obsolete saved details", async () => {
    const pending: ((result: PluginExplorerResult) => void)[] = [];
    const adapter = adapterWith(
      () =>
        new Promise<PluginExplorerResult>((resolve) => pending.push(resolve)),
    );
    const view = render(<PluginExplorerPanel {...props} adapter={adapter} />);
    await open();
    await screen.findByText(/loading saved plugin references/);
    await userEvent.click(
      screen.getByRole("button", { name: "refresh plugin explorer" }),
    );
    await act(() => Promise.resolve(pending[1]!(explorerFixture())));
    await screen.findByText(/5 exact saved plugin groups/);
    await act(() =>
      Promise.resolve(pending[0]!({ rootId: props.rootId, state: "limited" })),
    );
    expect(screen.queryByText(/no partial totals/)).toBeNull();
    view.rerender(
      <PluginExplorerPanel
        {...props}
        rootId="another-root"
        adapter={adapter}
      />,
    );
    await screen.findByText(/loading saved plugin references/);
    expect(screen.queryByRole("searchbox")).toBeNull();
    await userEvent.click(
      screen.getByRole("button", { name: "close plugin explorer" }),
    );
    await act(() =>
      Promise.resolve(pending[2]!(explorerFixture("another-root"))),
    );
    expect(screen.queryByRole("searchbox")).toBeNull();
  });

  it("integrates with the Library while keeping matching-entry detail IDs distinct from Library rows", async () => {
    const fixture = explorerFixture();
    const base = createFakeLibraryScanAdapter({
      roots: [root],
      files: fixture.entries,
      projectDetails: {
        "entry-a": {
          ...savedDetails(),
          rootId: props.rootId,
          locationId: "entry-a",
        },
      },
    });
    const readExplorer = vi.fn(() => Promise.resolve(fixture));
    const adapter = {
      ...base,
      getPluginExplorer: readExplorer,
    };
    const view = render(
      <MemoryRouter>
        <LibraryPage adapter={adapter} />
      </MemoryRouter>,
    );
    await screen.findByRole("heading", { name: "project files" });
    await open();
    await screen.findByText(/5 exact saved plugin groups/);
    const explorerSearch = screen.getByRole("searchbox", {
      name: "search saved plugin names, classes or vendors",
    });
    await userEvent.type(explorerSearch, "3x osc");
    await userEvent.selectOptions(screen.getByLabelText("sort by"), "name");
    await screen.findByRole("heading", { name: "project files" });
    expect(
      screen.getByRole<HTMLInputElement>("searchbox", {
        name: "search saved plugin names, classes or vendors",
      }).value,
    ).toBe("3x osc");
    expect(readExplorer).toHaveBeenCalledTimes(1);
    await userEvent.click(
      screen.getByRole("button", { name: "show matching entries for 3x Osc" }),
    );
    const details = screen.getAllByRole("button", {
      name: "project details First.flp",
    });
    const ids = details.map((button) => button.getAttribute("aria-controls"));
    expect(new Set(ids).size).toBe(ids.length);
    await userEvent.click(details[0]!);
    await screen.findByText(/matched the scanned file/);
    await accessible(view.container);
  });

  it("discards old plugin results when a stale Library page cannot reload", async () => {
    const fixture = explorerFixture();
    const base = createFakeLibraryScanAdapter({
      roots: [root],
      files: fixture.entries,
      pageLimit: 1,
    });
    let snapshotExpired = false;
    const readExplorer = vi
      .fn<() => Promise<PluginExplorerResult>>()
      .mockResolvedValueOnce(fixture)
      .mockRejectedValue(new Error("Explorer read failed"));
    const adapter = {
      ...base,
      getLibraryPage: async (
        request: Parameters<typeof base.getLibraryPage>[0],
      ) => {
        if (snapshotExpired) {
          throw new LibraryAdapterError(
            request.cursor ? "stale_cursor" : "internal",
          );
        }
        return base.getLibraryPage(request);
      },
      getPluginExplorer: readExplorer,
    };
    render(
      <MemoryRouter>
        <LibraryPage adapter={adapter} />
      </MemoryRouter>,
    );
    await screen.findByRole("heading", { name: "project files" });
    await open();
    await screen.findByText(/5 exact saved plugin groups/);

    snapshotExpired = true;
    await userEvent.click(
      screen.getByRole("button", { name: "next library page" }),
    );
    await screen.findByText(/the committed list could not be read/);
    await screen.findByText(/plugin explorer could not be read/);
    expect(screen.queryByText(/5 exact saved plugin groups/)).toBeNull();
    expect(readExplorer).toHaveBeenCalledTimes(2);
  });
});
