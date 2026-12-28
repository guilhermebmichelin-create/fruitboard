import { chooseOption } from "../test/chooseOption";
import { MemoryRouter } from "react-router";
import {
  act,
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { ScanRoot } from "../platform/contracts";
import {
  createFakeBoardAdapter,
  createFakeProjectArchive,
  makeBoardProject,
} from "../board/fake";
import { createFakeProjectNoteSearch } from "../board/fakeNoteSearch";
import { LibraryAdapterError } from "./contracts";
import { createFakeLibraryScanAdapter } from "./fake";
import {
  createNativeLibraryScanAdapter,
  GET_LIBRARY_PAGE_COMMAND,
  GET_SCAN_CONSOLE_STATE_COMMAND,
  LIST_SCAN_STATUSES_COMMAND,
  type NativeLibraryTransport,
} from "./native";
import { LibraryPage } from "./LibraryPage";
import { explorerFixture } from "./pluginExplorer.fixture";
import type {
  LibraryPage as LibraryPageData,
  LibraryPageRequest,
  LibraryRenderContext,
  LibraryScanAdapter,
  PublishedFileLocation,
  ScanStatus,
} from "./contracts";

afterEach(() => {
  vi.useRealTimers();
});

const rootA: ScanRoot = {
  id: "root-a",
  displayName: "Projects",
  canonicalPath: "C:\\Synthetic\\Music\\Projects",
  mode: "localNtfs",
  enabled: true,
  availability: "available",
  lastErrorCode: null,
  mediaReadGranted: false,
  mediaReadGrantedAtMs: null,
};

const rootB: ScanRoot = {
  id: "root-b",
  displayName: "Projects",
  canonicalPath: "D:\\Synthetic\\Archive\\Projects",
  mode: "localNtfs",
  enabled: true,
  availability: "available",
  lastErrorCode: null,
  mediaReadGranted: false,
  mediaReadGrantedAtMs: null,
};

const makeRecord = (
  root: ScanRoot,
  locationId: string,
  fileName: string,
  relativePath: string,
  presence: PublishedFileLocation["presence"] = "present",
  byteSize = "1024",
): PublishedFileLocation => ({
  locationId,
  rootId: root.id,
  rootDisplayName: root.displayName,
  rootCanonicalPath: root.canonicalPath,
  fileName,
  relativePath,
  byteSize,
  modifiedAt: "2026-01-02T03:04:05.123456789Z",
  presence,
});

/** The record facts render as a `dt`/`dd` definition list; the root fact is
 * located by its visible definition text (the `dt` "Root" names the pair). */
const recordRootFact = (label: string) =>
  screen.getByText(
    (_content, element) =>
      element?.tagName === "DD" && element.textContent === label,
  );

function renderLibrary(
  adapter: LibraryScanAdapter,
  renderContext: LibraryRenderContext = "native",
) {
  return render(
    <MemoryRouter>
      <LibraryPage adapter={adapter} renderContext={renderContext} />
    </MemoryRouter>,
  );
}

it("filters current notes before pagination and restarts when a note changes", async () => {
  const projectNoteSearch = createFakeProjectNoteSearch();
  const board = createFakeBoardAdapter({
    projectNoteSearch,
    projects: ["first", "second", "third"].map((projectFileId) =>
      makeBoardProject({ projectFileId, locationId: projectFileId }),
    ),
    notes: {
      first: { title: "Draft", body: "Other" },
      second: { title: "Café", body: "## Mix" },
      third: { title: "Mix", body: "**café**" },
    },
  });
  const adapter = createFakeLibraryScanAdapter({
    projectNoteSearch,
    roots: [rootA],
    pageLimit: 1,
    files: ["first", "second", "third"].map((projectFileId) => ({
      ...makeRecord(
        rootA,
        projectFileId,
        `${projectFileId}.flp`,
        `${projectFileId}.flp`,
      ),
      projectFileId,
    })),
  });
  renderLibrary(adapter);
  await screen.findByRole("heading", { name: "first.flp" });
  fireEvent.change(screen.getByRole("searchbox", { name: "Search notes" }), {
    target: { value: "mix cafe" },
  });
  await screen.findByRole("heading", { name: "second.flp" });
  const firstMatchRequest = adapter.calls.pageRequests.at(-1);
  expect(firstMatchRequest?.cursor).toBeNull();
  await userEvent.click(
    screen.getByRole("button", { name: "next library page" }),
  );
  await screen.findByRole("heading", { name: "third.flp" });
  const secondPageRequest = adapter.calls.pageRequests.at(-1);
  if (secondPageRequest === undefined) throw new Error("missing page request");
  await act(async () => {
    await board.setProjectNote("second", "Changed", "", 1);
  });
  await screen.findByText("1 match on page 1.");
  expect(screen.queryByRole("heading", { name: "second.flp" })).toBeNull();
  await expect(adapter.getLibraryPage(secondPageRequest)).rejects.toMatchObject(
    {
      code: "stale_cursor",
    },
  );
  expect(firstMatchRequest?.view?.filters?.noteSearch).toBe("mix cafe");
});

it("ignores an active note search response arriving after switching to Archive", async () => {
  const projectArchive = createFakeProjectArchive();
  const projectNoteSearch = createFakeProjectNoteSearch();
  const board = createFakeBoardAdapter({
    projectArchive,
    projectNoteSearch,
    projects: ["active", "archived"].map((projectFileId) =>
      makeBoardProject({ projectFileId, locationId: projectFileId }),
    ),
    notes: {
      active: { title: "Mix", body: "" },
      archived: { title: "Mix", body: "" },
    },
  });
  await board.setProjectArchived("archived", true);
  const base = createFakeLibraryScanAdapter({
    projectArchive,
    projectNoteSearch,
    roots: [rootA],
    files: ["active", "archived"].map((projectFileId) => ({
      ...makeRecord(
        rootA,
        projectFileId,
        `${projectFileId}.flp`,
        `${projectFileId}.flp`,
      ),
      projectFileId,
    })),
  });
  const delayed = deferred<void>();
  const activeStarted = vi.fn();
  const adapter: LibraryScanAdapter = {
    ...base,
    async getLibraryPage(request) {
      const page = await base.getLibraryPage(request);
      if (
        request.view?.filters?.noteSearch &&
        request.view.archiveScope !== "archived"
      ) {
        activeStarted();
        await delayed.promise;
      }
      return page;
    },
  };
  renderLibrary(adapter);
  await screen.findByRole("heading", { name: "active.flp" });
  fireEvent.change(screen.getByRole("searchbox", { name: "Search notes" }), {
    target: { value: "mix" },
  });
  await waitFor(() => expect(activeStarted).toHaveBeenCalledOnce());
  await userEvent.click(screen.getByRole("button", { name: "Archive" }));
  await screen.findByRole("heading", { name: "archived.flp" });
  await act(async () => {
    delayed.resolve();
    await delayed.promise;
  });
  expect(screen.queryByRole("heading", { name: "active.flp" })).toBeNull();
  expect(screen.getByRole("heading", { name: "archived.flp" })).toBeTruthy();
  fireEvent.change(screen.getByRole("searchbox", { name: "Search notes" }), {
    target: { value: "unmatched" },
  });
  fireEvent.click(screen.getByRole("button", { name: "Archive" }));
  await screen.findByText("No matching projects.", {
    selector: '[role="status"]',
  });
  expect(base.calls.pageRequests.at(-1)?.view?.filters?.noteSearch).toBe(
    "unmatched",
  );
});

it("shows the note search limit beside the field and keeps an overlong paste out of Library requests", async () => {
  const adapter = createFakeLibraryScanAdapter({
    roots: [rootA],
    files: [makeRecord(rootA, "demo", "Demo.flp", "Demo.flp")],
  });
  renderLibrary(adapter);
  await screen.findByRole("heading", { name: "Demo.flp" });
  const input = screen.getByRole("searchbox", { name: "Search notes" });
  expect(screen.getByText("160 character limit.")).toBeTruthy();
  const initialRequests = adapter.calls.pageRequests.length;

  vi.useFakeTimers();
  const character = "\u{10400}";
  fireEvent.change(input, { target: { value: character.repeat(161) } });
  await act(async () => {
    await vi.advanceTimersByTimeAsync(200);
  });
  expect(input.getAttribute("aria-invalid")).toBe("true");
  expect(screen.getByText("Use 160 characters or fewer.")).toBeTruthy();
  expect(adapter.calls.pageRequests).toHaveLength(initialRequests);
  expect(screen.getByRole("heading", { name: "Demo.flp" })).toBeTruthy();

  vi.useRealTimers();
  const corrected = character.repeat(160);
  fireEvent.change(input, { target: { value: corrected } });
  expect(input.hasAttribute("aria-invalid")).toBe(false);
  expect(screen.getByText("160 character limit.")).toBeTruthy();
  await waitFor(() =>
    expect(adapter.calls.pageRequests.at(-1)?.view?.filters?.noteSearch).toBe(
      corrected,
    ),
  );
});

it("shows Board archives in the Library and restores them to both active views", async () => {
  const projectFileId = "project-demo";
  const projectArchive = createFakeProjectArchive();
  const boardAdapter = createFakeBoardAdapter({
    projectArchive,
    projects: [makeBoardProject({ projectFileId })],
  });
  const adapter = createFakeLibraryScanAdapter({
    projectArchive,
    roots: [rootA],
    files: [
      { ...makeRecord(rootA, "demo", "Demo.flp", "Demo.flp"), projectFileId },
    ],
  });
  await boardAdapter.setProjectArchived(projectFileId, true);
  const user = userEvent.setup();
  render(
    <MemoryRouter>
      <LibraryPage adapter={adapter} boardAdapter={boardAdapter} />
    </MemoryRouter>,
  );
  await screen.findByRole("heading", { name: "No active projects" });
  expect(screen.getByText(/restore them from the Archive view/i)).toBeTruthy();
  expect(screen.queryByText(/add and scan a root/i)).toBeNull();
  const scope = screen.getByRole("button", { name: "Archive" });
  await user.click(scope);
  await user.click(
    await screen.findByRole("button", { name: "Restore project Demo.flp" }),
  );
  await screen.findByRole("heading", { name: "No archived projects" });
  expect(document.activeElement).toBe(scope);
  expect((await boardAdapter.getBoard()).totalProjects).toBe(1);

  await user.click(scope);
  await user.click(
    await screen.findByRole("button", { name: "Archive project Demo.flp" }),
  );
  await screen.findByRole("heading", { name: "No active projects" });
  expect(screen.getByText(/restore them from the Archive view/i)).toBeTruthy();
  expect((await boardAdapter.getBoard()).totalProjects).toBe(0);
});

type Deferred<T> = {
  readonly promise: Promise<T>;
  readonly resolve: (value: T) => void;
  readonly reject: (error: unknown) => void;
};

function deferred<T>(): Deferred<T> {
  let resolve!: (value: T) => void;
  let reject!: (error: unknown) => void;
  const promise = new Promise<T>((nextResolve, nextReject) => {
    resolve = nextResolve;
    reject = nextReject;
  });
  return { promise, resolve, reject };
}

type DeferredPageRequest = {
  readonly request: LibraryPageRequest;
  readonly deferred: Deferred<LibraryPageData>;
};

type DeferredStatusRequest = Deferred<readonly ScanStatus[]>;

function makeStatus(
  root: ScanRoot,
  state: ScanStatus["state"] = "idle",
  jobId: string | null = null,
  runId: string | null = null,
  retryAvailable = state === "failed" && root.enabled,
): ScanStatus {
  return {
    root,
    state,
    jobId,
    runId,
    cancellationRequested: false,
    retryAvailable,
    counters: {
      filesObserved: 0,
      directoriesVisited: 0,
      totalFiles: null,
    },
    lastSuccessfulScanAt: null,
    lastOutcomeAt: null,
    errorCode: null,
  };
}

function makeDeferredAdapter(roots: readonly ScanRoot[]) {
  const primary = roots[0] ?? rootA;
  const pageRequests: DeferredPageRequest[] = [];
  const statusRequests: DeferredStatusRequest[] = [];
  const listeners = new Set<() => void>();
  const adapter: LibraryScanAdapter = {
    getConsoleState: () =>
      Promise.resolve({ enabled: true, runtimeAvailable: true }),
    getLibraryPage(request) {
      const entry = deferred<LibraryPageData>();
      pageRequests.push({ request: { ...request }, deferred: entry });
      return entry.promise;
    },
    listScanStatuses() {
      const entry = deferred<readonly ScanStatus[]>();
      statusRequests.push(entry);
      return entry.promise;
    },
    scanNow: (rootId) =>
      Promise.resolve({
        rootId,
        jobId: "deferred-job",
        runId: null,
        outcome: "queued" as const,
      }),
    cancelScan: (jobId) =>
      Promise.resolve({
        rootId: primary.id,
        jobId,
        runId: null,
        outcome: "cancelled" as const,
      }),
    retryScan: (jobId) =>
      Promise.resolve({
        rootId: primary.id,
        jobId,
        runId: null,
        outcome: "queued" as const,
      }),
    subscribe(listener, onStateChange) {
      listeners.add(listener);
      onStateChange?.("attached");
      return () => listeners.delete(listener);
    },
  };
  return {
    adapter,
    pageRequests,
    statusRequests,
    emit() {
      for (const listener of listeners) listener();
    },
  };
}

async function settle<T>(entry: Deferred<T>, value: T) {
  await act(async () => {
    entry.resolve(value);
    await Promise.resolve();
  });
}

async function drainFakeTimerTurns() {
  // A health response can commit after one act, and that commit mounts effects
  // which schedule their own zero-delay reads. Advance by a bounded positive
  // step because the fake clock may schedule a new zero-delay timer at +1 ms.
  for (let pass = 0; pass < 3; pass += 1) {
    await act(async () => {
      await vi.advanceTimersByTimeAsync(1);
      await Promise.resolve();
    });
  }
}

function page(
  rootId: string,
  snapshotId: string,
  records: readonly PublishedFileLocation[],
  nextCursor: string | null = null,
): LibraryPageData {
  return { rootId, snapshotId, records, nextCursor };
}

describe("LibraryPage", () => {
  it("keeps saved references and device inventory independent on the Plugins route", async () => {
    const base = createFakeLibraryScanAdapter({
      roots: [rootA],
      files: [makeRecord(rootA, "location-a", "First.flp", "First.flp")],
    });
    const readSaved = vi.fn(() => Promise.resolve(explorerFixture(rootA.id)));
    const discover = vi.fn(() =>
      Promise.reject(new Error("Inventory discovery must be explicit")),
    );
    const adapter: LibraryScanAdapter = {
      ...base,
      getPluginExplorer: readSaved,
      refreshInstalledPlugins: discover,
    };
    render(
      <MemoryRouter initialEntries={["/library?view=plugins"]}>
        <LibraryPage adapter={adapter} />
      </MemoryRouter>,
    );

    expect(
      await screen.findByRole("heading", { name: "Saved references" }),
    ).toBeTruthy();
    expect(
      screen.getByRole("heading", { name: "On this device" }),
    ).toBeTruthy();
    expect(
      screen.getByText(
        "These lists are independent. Fruitboard does not match files to saved references.",
      ),
    ).toBeTruthy();
    await screen.findByText(/5 exact saved plugin groups across/);
    expect(discover).not.toHaveBeenCalled();
    expect(readSaved).toHaveBeenCalledWith(rootA.id);

    await userEvent.click(
      screen.getByRole("button", { name: "refresh plugin explorer" }),
    );
    await waitFor(() => expect(readSaved).toHaveBeenCalledTimes(2));
    await screen.findByText(/5 exact saved plugin groups across/);
    expect(discover).not.toHaveBeenCalled();
  });

  it("offers device inventory even when no saved-reference root exists", async () => {
    const base = createFakeLibraryScanAdapter({ roots: [], files: [] });
    const discover = vi.fn(() =>
      Promise.reject(new Error("Inventory discovery must be explicit")),
    );
    render(
      <MemoryRouter initialEntries={["/library?view=plugins"]}>
        <LibraryPage adapter={{ ...base, refreshInstalledPlugins: discover }} />
      </MemoryRouter>,
    );
    expect(
      await screen.findByRole("heading", { name: "On this device" }),
    ).toBeTruthy();
    expect(await screen.findByText(/no scan root is selected/)).toBeTruthy();
    expect(discover).not.toHaveBeenCalled();
  });

  it("keeps saved references readable when device inventory is unavailable", async () => {
    const base = createFakeLibraryScanAdapter({
      roots: [rootA],
      files: [makeRecord(rootA, "location-a", "First.flp", "First.flp")],
    });
    const readSaved = vi.fn(() => Promise.resolve(explorerFixture(rootA.id)));
    const adapter: LibraryScanAdapter = {
      ...base,
      getPluginExplorer: readSaved,
      getInstalledPlugins: () =>
        Promise.reject(new LibraryAdapterError("unavailable")),
    };
    render(
      <MemoryRouter initialEntries={["/library?view=plugins"]}>
        <LibraryPage adapter={adapter} />
      </MemoryRouter>,
    );
    await screen.findByText(/5 exact saved plugin groups across/);
    expect(
      screen.getByRole("heading", { name: "On this device" }),
    ).toBeTruthy();
    expect(readSaved).toHaveBeenCalledWith(rootA.id);
  });

  it("keeps harness labeling out of the native product rendering", async () => {
    const adapter = createFakeLibraryScanAdapter({
      roots: [rootA],
      files: [makeRecord(rootA, "location-a", "Native.flp", "Native.flp")],
    });
    const nativeView = renderLibrary(adapter);

    await screen.findByRole("heading", { name: "Native.flp" });
    expect(
      nativeView.container.querySelector('[data-review-adapter="native"]'),
    ).toBeTruthy();
    expect(screen.queryByText("review harness · fake adapter")).toBeNull();
    nativeView.unmount();

    const harnessView = renderLibrary(adapter, "review-harness");
    await screen.findByRole("heading", { name: "Native.flp" });
    expect(
      harnessView.container.querySelector(
        '[data-review-adapter="fake-or-proposed"]',
      ),
    ).toBeTruthy();
    expect(screen.getByText("review harness · fake adapter")).toBeTruthy();
  });

  it("renders the initial loading state before an empty committed dataset", async () => {
    const adapter = createFakeLibraryScanAdapter();
    const view = renderLibrary(adapter);

    expect(
      view.container.querySelector('[data-library-state="loading"]'),
    ).toBeTruthy();
    expect(
      screen.getByRole("heading", { name: "loading your library" }),
    ).toBeTruthy();
    expect(
      await screen.findByRole("heading", { name: "no committed files yet" }),
    ).toBeTruthy();
    expect(
      view.container.querySelector('[data-library-state="empty"]'),
    ).toBeTruthy();
    expect(screen.getByText(/no scan roots are configured/)).toBeTruthy();
  });

  it("shows the honest disabled panel when this build has no scanning", async () => {
    const adapter = createFakeLibraryScanAdapter({
      roots: [rootA],
      consoleEnabled: false,
    });
    const view = renderLibrary(adapter);

    expect(
      await screen.findByRole("heading", {
        name: "library scanning is not enabled in this build",
      }),
    ).toBeTruthy();
    expect(
      view.container.querySelector('[data-library-state="disabled"]'),
    ).toBeTruthy();
    expect(
      screen.getByText(
        "the library list and scan controls are unavailable here.",
      ),
    ).toBeTruthy();
    expect(screen.queryByRole("button", { name: /scan now/i })).toBeNull();
    expect(
      view.container.querySelector('[data-library-state="error"]'),
    ).toBeNull();
    expect(screen.queryByText(/try again/)).toBeNull();
  });

  it("polls without a listener, refreshes stopped health, and reconciles on focus", async () => {
    vi.useFakeTimers();
    const idleRoot: ScanRoot = {
      ...rootB,
      id: "root-idle",
      displayName: "Archive",
      canonicalPath: "D:\\Synthetic\\Archive",
    };
    let execution: ScanStatus["state"] = "running";
    let runtimeAvailable = true;
    let records: readonly PublishedFileLocation[] = [
      makeRecord(rootA, "saved-location", "Saved.flp", "Saved.flp"),
    ];
    const calls: string[] = [];
    const transport: NativeLibraryTransport = {
      invoke: (command) => {
        calls.push(command);
        const data =
          command === GET_SCAN_CONSOLE_STATE_COMMAND
            ? { enabled: true, runtimeAvailable }
            : command === LIST_SCAN_STATUSES_COMMAND
              ? [
                  {
                    ...makeStatus(
                      rootA,
                      execution,
                      "native-job",
                      execution === "idle" ? null : "native-run",
                    ),
                    lastOutcomeAt:
                      execution === "completed" ? "2026-09-29T00:00:00Z" : null,
                    lastSuccessfulScanAt:
                      execution === "completed" ? "2026-09-29T00:00:00Z" : null,
                  },
                  makeStatus(rootB, "failed", "retry-job", null),
                  makeStatus(idleRoot),
                ]
              : {
                  rootId: rootA.id,
                  snapshotId:
                    execution === "completed" ? "snapshot-2" : "snapshot-1",
                  records,
                  nextCursor: null,
                };
        return Promise.resolve({
          status: "ok",
          schemaVersion: 1,
          correlationId: "correlation_00000000000000000000000000000001",
          data,
        });
      },
      listen: () => Promise.reject(new Error("synthetic listener failure")),
    };
    const view = renderLibrary(createNativeLibraryScanAdapter(transport));
    try {
      await act(async () => {
        await vi.advanceTimersByTimeAsync(250);
      });
      await act(async () => {
        await vi.advanceTimersByTimeAsync(0);
      });
      await act(async () => {
        await vi.advanceTimersByTimeAsync(250);
      });
      await drainFakeTimerTurns();
      expect(
        screen.getByRole("button", { name: /cancel scan Projects/ }),
      ).toBeTruthy();
      expect(
        screen.getByText(/live scan updates are not connected/),
      ).toBeTruthy();

      runtimeAvailable = false;
      await act(async () => {
        await vi.advanceTimersByTimeAsync(5_000);
      });
      expect(
        screen
          .getAllByRole("alert")
          .some((alert) => /restart Fruitboard/.test(alert.textContent)),
      ).toBe(true);
      expect(
        screen.getByRole("button", { name: /cancel scan Projects/ }),
      ).toHaveProperty("disabled", true);
      expect(
        screen.getByRole("button", { name: /retry scan Projects/ }),
      ).toHaveProperty("disabled", true);
      expect(
        screen.getByRole("button", { name: "scan now Archive" }),
      ).toHaveProperty("disabled", true);
      expect(screen.getByRole("heading", { name: "Saved.flp" })).toBeTruthy();

      execution = "completed";
      records = [
        makeRecord(rootA, "native-location", "Published.flp", "Published.flp"),
      ];
      fireEvent.focus(window);
      await act(async () => {
        await vi.advanceTimersByTimeAsync(100);
      });
      await drainFakeTimerTurns();

      expect(
        screen.queryByRole("button", { name: /cancel scan Projects/ }),
      ).toBeNull();
      expect(screen.getByText("completed")).toBeTruthy();
      expect(
        screen.getByRole("heading", { name: "Published.flp" }),
      ).toBeTruthy();
      expect(
        calls.filter((command) => command === LIST_SCAN_STATUSES_COMMAND)
          .length,
      ).toBeLessThanOrEqual(4);
      expect(
        calls.filter((command) => command === GET_LIBRARY_PAGE_COMMAND).length,
      ).toBeLessThanOrEqual(4);
    } finally {
      view.unmount();
      vi.useRealTimers();
    }
  });

  it("reconciles after listener attachment and on focus, then cleans up", async () => {
    vi.useFakeTimers();
    let execution: ScanStatus["state"] = "idle";
    let records: readonly PublishedFileLocation[] = [];
    let resolveListen!: (unlisten: () => void) => void;
    const eventHandler: { current: (() => void) | null } = { current: null };
    const unlisten = vi.fn();
    const calls: string[] = [];
    const transport: NativeLibraryTransport = {
      invoke: (command) => {
        calls.push(command);
        const data =
          command === GET_SCAN_CONSOLE_STATE_COMMAND
            ? { enabled: true, runtimeAvailable: true }
            : command === LIST_SCAN_STATUSES_COMMAND
              ? [
                  {
                    ...makeStatus(
                      rootA,
                      execution,
                      execution === "idle" ? null : "gap-job",
                      execution === "running" || execution === "completed"
                        ? "gap-run"
                        : null,
                    ),
                    lastOutcomeAt:
                      execution === "completed" ? "2026-09-29T00:00:00Z" : null,
                    lastSuccessfulScanAt:
                      execution === "completed" ? "2026-09-29T00:00:00Z" : null,
                  },
                ]
              : {
                  rootId: rootA.id,
                  snapshotId:
                    execution === "completed"
                      ? "gap-snapshot-2"
                      : "gap-snapshot-1",
                  records,
                  nextCursor: null,
                };
        return Promise.resolve({
          status: "ok",
          schemaVersion: 1,
          correlationId: "correlation_00000000000000000000000000000001",
          data,
        });
      },
      listen: (_event, handler) => {
        eventHandler.current = handler;
        return new Promise((resolve) => {
          resolveListen = resolve;
        });
      },
    };
    const view = renderLibrary(createNativeLibraryScanAdapter(transport));
    try {
      await act(async () => {
        await vi.advanceTimersByTimeAsync(150);
      });
      await act(async () => {
        await vi.advanceTimersByTimeAsync(0);
      });
      await drainFakeTimerTurns();
      expect(screen.getByText("not scanned yet")).toBeTruthy();

      // Work changes after the initial status snapshot but before the async
      // event registration resolves, so no event can report this transition.
      execution = "running";
      await act(async () => {
        resolveListen(unlisten);
        await Promise.resolve();
        await vi.advanceTimersByTimeAsync(100);
      });
      expect(
        screen.getByRole("button", { name: /cancel scan Projects/ }),
      ).toBeTruthy();

      // The window-focus reconciliation catches a completion that happened
      // while this page was away, then refreshes only the selected root page.
      execution = "completed";
      records = [
        makeRecord(rootA, "gap-location", "AfterFocus.flp", "AfterFocus.flp"),
      ];
      fireEvent.focus(window);
      await act(async () => {
        await vi.advanceTimersByTimeAsync(100);
      });
      await drainFakeTimerTurns();
      expect(screen.getByText("completed")).toBeTruthy();
      expect(
        screen.getByRole("heading", { name: "AfterFocus.flp" }),
      ).toBeTruthy();

      const statusReadsBeforeUnmount = calls.filter(
        (command) => command === LIST_SCAN_STATUSES_COMMAND,
      ).length;
      view.unmount();
      expect(unlisten).toHaveBeenCalledOnce();
      eventHandler.current?.();
      await act(async () => {
        await vi.advanceTimersByTimeAsync(100);
      });
      expect(
        calls.filter((command) => command === LIST_SCAN_STATUSES_COMMAND),
      ).toHaveLength(statusReadsBeforeUnmount);
    } finally {
      view.unmount();
      vi.useRealTimers();
    }
  });

  it("falls back to the normal surfaces when the console probe fails", async () => {
    const adapter = createFakeLibraryScanAdapter({
      roots: [rootA],
      files: [makeRecord(rootA, "location-a", "Native.flp", "Native.flp")],
      consoleProbeFails: true,
    });
    renderLibrary(adapter);

    expect(
      await screen.findByRole("heading", { name: "Native.flp" }),
    ).toBeTruthy();
    expect(
      screen.queryByRole("heading", {
        name: "library scanning is not enabled in this build",
      }),
    ).toBeNull();
  });

  it("loads a bounded per-root page and never mixes roots", async () => {
    const adapter = createFakeLibraryScanAdapter({
      roots: [rootA, rootB],
      pageLimit: 2,
      files: [
        makeRecord(rootA, "location-a", "First.flp", "First.flp"),
        makeRecord(rootB, "location-b", "Second.flp", "Second.flp"),
        makeRecord(rootB, "location-c", "Third.flp", "Third.flp", "missing"),
      ],
    });
    renderLibrary(adapter);

    expect(
      await screen.findByRole("heading", { name: "project index" }),
    ).toBeTruthy();
    expect(
      await screen.findByRole("heading", { name: "First.flp" }),
    ).toBeTruthy();
    expect(screen.queryByRole("heading", { name: "Second.flp" })).toBeNull();
    expect(screen.getByText("present")).toBeTruthy();
    expect(screen.getByText("1,024 bytes")).toBeTruthy();
    expect(screen.getAllByText(/Jan 2, 2026/)).not.toHaveLength(0);
    expect(
      recordRootFact("Projects (C:\\Synthetic\\Music\\Projects)"),
    ).toBeTruthy();
    expect(adapter.calls.pages.every((limit) => limit <= 200)).toBe(true);
    expect(
      adapter.calls.pageRequests.every(
        (request) => request.rootId === rootA.id && request.cursor === null,
      ),
    ).toBe(true);

    const selector = screen.getByLabelText("scan root");
    await userEvent.click(selector);
    const options = screen.getAllByRole("option");
    expect(options.map((option) => option.textContent)).toEqual([
      "Projects (C:\\Synthetic\\Music\\Projects)",
      "Projects (D:\\Synthetic\\Archive\\Projects)",
    ]);

    await chooseOption(userEvent.setup(), selector, rootB.id);
    expect(
      await screen.findByRole("heading", { name: "Second.flp" }),
    ).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Third.flp" })).toBeTruthy();
    expect(screen.queryByRole("heading", { name: "First.flp" })).toBeNull();
    expect(screen.getByText("missing")).toBeTruthy();
    expect(
      adapter.calls.pageRequests[adapter.calls.pageRequests.length - 1],
    ).toEqual({ rootId: rootB.id, limit: 4, cursor: null });
  });

  it("finds projects beyond the current page, composes filters and resets pagination", async () => {
    const user = userEvent.setup();
    const adapter = createFakeLibraryScanAdapter({
      roots: [rootA],
      pageLimit: 1,
      files: [
        makeRecord(rootA, "s1", "Zulu.flp", "A/Zulu.flp", "present", "12"),
        makeRecord(rootA, "s2", "Alpha.flp", "B/Alpha.flp", "missing", "120"),
        makeRecord(rootA, "s3", "Pulse.flp", "C/Pulse.flp", "present", "350"),
      ],
    });
    renderLibrary(adapter);
    await screen.findByRole("heading", { name: "Zulu.flp" });
    await user.click(screen.getByRole("button", { name: "next library page" }));
    await screen.findByRole("heading", { name: "Alpha.flp" });
    await chooseOption(user, screen.getByLabelText("sort by"), "largest");
    await screen.findByRole("heading", { name: "Pulse.flp" });
    expect(
      screen
        .getByRole("button", { name: "previous library page" })
        .hasAttribute("disabled"),
    ).toBe(true);
    await chooseOption(user, screen.getByLabelText("file status"), "missing");
    await screen.findByRole("heading", { name: "Alpha.flp" });
    const input = screen.getByRole("searchbox", { name: "find a project" });
    await user.type(input, "Pulse");
    await screen.findByRole("heading", { name: "no matching projects" });
    await chooseOption(user, screen.getByLabelText("file status"), "");
    await screen.findByRole("heading", { name: "Pulse.flp" });
    await user.type(input, "xxx");
    await user.click(
      await screen.findByRole("button", { name: "clear filters" }),
    );
    await screen.findByRole("heading", { name: "Pulse.flp" });
    expect(document.activeElement).toBe(input);
  });

  it("loads stage names on demand and clears a selected stage without losing focus", async () => {
    const user = userEvent.setup();
    const adapter = createFakeLibraryScanAdapter({
      roots: [rootA],
      files: [makeRecord(rootA, "s1", "Alpha.flp", "A/Alpha.flp")],
    });
    const boardAdapter = createFakeBoardAdapter();
    const readBoard = vi.spyOn(boardAdapter, "getBoard");
    render(
      <MemoryRouter>
        <LibraryPage adapter={adapter} boardAdapter={boardAdapter} />
      </MemoryRouter>,
    );
    const summary = await screen.findByText("Filters");
    expect(readBoard).not.toHaveBeenCalled();
    await user.click(summary);
    const stage = screen.getByLabelText("stage");
    await waitFor(() => expect(stage).toHaveProperty("disabled", false));
    await user.click(stage);
    await screen.findByRole("option", { name: "Mix" });
    await chooseOption(user, stage, "ws_mix");
    await waitFor(() =>
      expect(adapter.calls.pageRequests.at(-1)?.view?.filters?.stageId).toBe(
        "ws_mix",
      ),
    );
    expect(summary.textContent).toContain("1 active");
    await user.click(screen.getByRole("button", { name: "Reset filters" }));
    await waitFor(() => expect(stage).toHaveProperty("value", ""));
    expect(document.activeElement?.id).toBe("library-search");
    expect(summary.textContent).toBe("Filters");
  });

  it("applies the advanced Library filter controls and clears them", async () => {
    const user = userEvent.setup();
    const adapter = createFakeLibraryScanAdapter({
      roots: [rootA],
      files: [
        makeRecord(rootA, "s1", "Alpha.flp", "A/Alpha.flp"),
        makeRecord(rootA, "s2", "Beta.flp", "B/Beta.flp"),
      ],
    });
    const latestView = () =>
      adapter.calls.pageRequests[adapter.calls.pageRequests.length - 1]?.view;
    renderLibrary(adapter);
    await screen.findByRole("heading", { name: "Alpha.flp" });
    expect(screen.getByRole("heading", { name: "Beta.flp" })).toBeTruthy();

    const query = screen.getByLabelText("query");
    fireEvent.change(query, { target: { value: "name:alpha" } });
    await waitFor(() => {
      expect(screen.getByRole("heading", { name: "Alpha.flp" })).toBeTruthy();
      expect(screen.queryByRole("heading", { name: "Beta.flp" })).toBeNull();
    });
    expect(latestView()?.filters?.query).toBe("name:alpha");

    const stageId = screen.getByLabelText("stage ID");
    fireEvent.change(stageId, { target: { value: "ws_idea" } });
    await waitFor(() => expect(latestView()?.filters?.stageId).toBe("ws_idea"));
    await screen.findByRole("heading", { name: "Alpha.flp" });
    fireEvent.change(stageId, { target: { value: "ws_missing" } });
    expect(await screen.findByText("no matching projects")).toBeTruthy();
    await user.click(screen.getByRole("button", { name: "clear filters" }));
    await screen.findByRole("heading", { name: "Beta.flp" });
    expect(query).toHaveProperty("value", "");

    await user.click(screen.getByLabelText("favorites only"));
    expect(await screen.findByText("no matching projects")).toBeTruthy();
    await user.click(screen.getByRole("button", { name: "clear filters" }));
    await screen.findByRole("heading", { name: "Beta.flp" });

    const tags = screen.getByLabelText("tags");
    fireEvent.change(tags, { target: { value: "demo, live" } });
    fireEvent.blur(tags);
    expect(await screen.findByText("no matching projects")).toBeTruthy();
    await waitFor(() =>
      expect(latestView()?.filters?.tags).toEqual(["demo", "live"]),
    );
    await user.click(screen.getByRole("button", { name: "clear filters" }));
    await screen.findByRole("heading", { name: "Beta.flp" });

    await chooseOption(user, screen.getByLabelText("rating"), "4");
    expect(await screen.findByText("no matching projects")).toBeTruthy();
    expect(await waitFor(() => latestView()?.filters?.rating)).toBe(4);
    await user.click(screen.getByRole("button", { name: "clear filters" }));
    await screen.findByRole("heading", { name: "Beta.flp" });

    await chooseOption(user, screen.getByLabelText("priority"), "high");
    expect(await screen.findByText("no matching projects")).toBeTruthy();
    await chooseOption(user, screen.getByLabelText("priority"), "none");
    await screen.findByRole("heading", { name: "Beta.flp" });
    await chooseOption(user, screen.getByLabelText("disposition"), "abandoned");
    expect(await screen.findByText("no matching projects")).toBeTruthy();
    await chooseOption(user, screen.getByLabelText("disposition"), "normal");
    await screen.findByRole("heading", { name: "Beta.flp" });

    expect(screen.getByLabelText("albums")).toHaveProperty("disabled", true);
    expect(screen.getByLabelText("genres")).toHaveProperty("disabled", true);
    await chooseOption(user, screen.getByLabelText("tags matching"), "or");
    expect(await waitFor(() => latestView()?.filters?.tagMode)).toBe("or");
  });

  it("navigates per-root pages back without losing focus", async () => {
    const adapter = createFakeLibraryScanAdapter({
      roots: [rootA],
      pageLimit: 2,
      files: [
        makeRecord(rootA, "location-a", "First.flp", "First.flp"),
        makeRecord(rootA, "location-b", "Second.flp", "Second.flp"),
        makeRecord(rootA, "location-c", "Third.flp", "Third.flp", "missing"),
      ],
    });
    renderLibrary(adapter);

    expect(
      await screen.findByRole("heading", { name: "First.flp" }),
    ).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Second.flp" })).toBeTruthy();
    expect(screen.queryByText("missing")).toBeNull();

    const next = screen.getByRole("button", { name: "next library page" });
    await userEvent.setup().click(next);
    expect(
      await screen.findByRole("heading", { name: "Third.flp" }),
    ).toBeTruthy();
    expect(screen.getByText("missing")).toBeTruthy();
    await waitFor(() => {
      expect(document.activeElement).toBe(
        screen.getByRole("heading", { name: "project files" }),
      );
    });

    await userEvent
      .setup()
      .click(screen.getByRole("button", { name: "previous library page" }));
    expect(
      await screen.findByRole("heading", { name: "First.flp" }),
    ).toBeTruthy();
    expect(screen.queryByRole("heading", { name: "Third.flp" })).toBeNull();
    await waitFor(() => {
      expect(document.activeElement).toBe(
        screen.getByRole("heading", { name: "project files" }),
      );
    });
  });

  it("keeps focus on the root selector if the user moves there while a page loads", async () => {
    const fake = createFakeLibraryScanAdapter({
      roots: [rootA],
      pageLimit: 1,
      files: [
        makeRecord(rootA, "location-a", "First.flp", "First.flp"),
        makeRecord(rootA, "location-b", "Second.flp", "Second.flp"),
      ],
    });
    const nextPage = deferred<LibraryPageData>();
    let pendingRequest: LibraryPageRequest | undefined;
    const adapter: LibraryScanAdapter = {
      ...fake,
      getLibraryPage(request) {
        if (request.cursor === null) return fake.getLibraryPage(request);
        pendingRequest = request;
        return nextPage.promise;
      },
    };
    renderLibrary(adapter);
    await screen.findByRole("heading", { name: "First.flp" });
    await userEvent
      .setup()
      .click(screen.getByRole("button", { name: "next library page" }));
    const selector = screen.getByRole("combobox", { name: "scan root" });
    selector.focus();
    expect(pendingRequest).toBeDefined();
    await settle(nextPage, await fake.getLibraryPage(pendingRequest!));
    await screen.findByRole("heading", { name: "Second.flp" });
    expect(document.activeElement).toBe(selector);
  });

  it("focuses an empty next page and does not move focus on a later refresh", async () => {
    const harness = makeDeferredAdapter([rootA]);
    renderLibrary(harness.adapter);
    await waitFor(() => expect(harness.statusRequests).toHaveLength(1));
    await settle(harness.statusRequests[0]!, [makeStatus(rootA)]);
    await waitFor(() => expect(harness.pageRequests).toHaveLength(1));
    await settle(
      harness.pageRequests[0]!.deferred,
      page(
        rootA.id,
        "snapshot",
        [makeRecord(rootA, "a", "First.flp", "First.flp")],
        "next",
      ),
    );
    await screen.findByRole("heading", { name: "First.flp" });
    const user = userEvent.setup();
    const next = screen.getByRole("button", { name: "next library page" });
    next.focus();
    await user.keyboard("{Enter}");
    await waitFor(() => expect(harness.pageRequests).toHaveLength(2));
    await settle(
      harness.pageRequests[1]!.deferred,
      page(rootA.id, "snapshot", []),
    );
    const empty = await screen.findByRole("heading", {
      name: "no committed files yet",
    });
    await waitFor(() => expect(document.activeElement).toBe(empty));
    await screen.findByText("no projects to show on page 2.");

    const selector = screen.getByRole("combobox", { name: "scan root" });
    selector.focus();
    act(() => harness.emit());
    await waitFor(() =>
      expect(harness.pageRequests.length).toBeGreaterThanOrEqual(3),
    );
    await settle(
      harness.pageRequests[2]!.deferred,
      page(rootA.id, "snapshot", [
        makeRecord(rootA, "b", "Later.flp", "Later.flp"),
      ]),
    );
    await screen.findByRole("heading", { name: "Later.flp" });
    expect(document.activeElement).toBe(selector);
  });

  it("focuses the error heading when a requested page fails", async () => {
    const harness = makeDeferredAdapter([rootA]);
    renderLibrary(harness.adapter);
    await waitFor(() => expect(harness.statusRequests).toHaveLength(1));
    await settle(harness.statusRequests[0]!, [makeStatus(rootA)]);
    await waitFor(() => expect(harness.pageRequests).toHaveLength(1));
    await settle(
      harness.pageRequests[0]!.deferred,
      page(
        rootA.id,
        "snapshot",
        [makeRecord(rootA, "a", "First.flp", "First.flp")],
        "next",
      ),
    );
    await screen.findByRole("heading", { name: "First.flp" });
    await userEvent
      .setup()
      .click(screen.getByRole("button", { name: "next library page" }));
    await waitFor(() => expect(harness.pageRequests).toHaveLength(2));
    await act(async () => {
      harness.pageRequests[1]!.deferred.reject(new Error("unavailable"));
      await Promise.resolve();
    });
    const heading = await screen.findByRole("heading", {
      name: "library results unavailable",
    });
    await waitFor(() => expect(document.activeElement).toBe(heading));
  });

  it("focuses the no-match heading when a filtered next page is empty", async () => {
    const harness = makeDeferredAdapter([rootA]);
    renderLibrary(harness.adapter);
    await waitFor(() => expect(harness.statusRequests).toHaveLength(1));
    await settle(harness.statusRequests[0]!, [makeStatus(rootA)]);
    await waitFor(() => expect(harness.pageRequests).toHaveLength(1));
    await settle(
      harness.pageRequests[0]!.deferred,
      page(
        rootA.id,
        "snapshot",
        [makeRecord(rootA, "a", "First.flp", "First.flp")],
        "next",
      ),
    );
    await screen.findByRole("heading", { name: "First.flp" });

    // Apply a search filter so the view is filtered, then paginate within
    // the filtered results: page 1 is populated, page 2 comes back empty.
    const user = userEvent.setup();
    fireEvent.change(
      screen.getByRole("searchbox", { name: "find a project" }),
      {
        target: { value: "Match" },
      },
    );
    await waitFor(() => expect(harness.pageRequests).toHaveLength(2));
    expect(harness.pageRequests[1]!.request.view?.search).toBe("Match");
    await settle(
      harness.pageRequests[1]!.deferred,
      page(
        rootA.id,
        "snapshot",
        [makeRecord(rootA, "b", "Match.flp", "Match.flp")],
        "next",
      ),
    );
    await screen.findByRole("heading", { name: "Match.flp" });

    await user.click(screen.getByRole("button", { name: "next library page" }));
    await waitFor(() => expect(harness.pageRequests).toHaveLength(3));
    await settle(
      harness.pageRequests[2]!.deferred,
      page(rootA.id, "snapshot", []),
    );

    const heading = await screen.findByRole("heading", {
      name: "no matching projects",
    });
    await waitFor(() => expect(document.activeElement).toBe(heading));

    // The pending intent was consumed by the no-match resolution: a later
    // refresh must not steal focus back to the heading.
    const selector = screen.getByRole("combobox", { name: "scan root" });
    selector.focus();
    act(() => harness.emit());
    await waitFor(() =>
      expect(harness.pageRequests.length).toBeGreaterThanOrEqual(4),
    );
    await settle(
      harness.pageRequests[3]!.deferred,
      page(rootA.id, "snapshot", [
        makeRecord(rootA, "c", "Later.flp", "Later.flp"),
      ]),
    );
    await screen.findByRole("heading", { name: "Later.flp" });
    expect(document.activeElement).toBe(selector);
  });

  it("focuses the empty heading when the previous page comes back empty", async () => {
    const harness = makeDeferredAdapter([rootA]);
    renderLibrary(harness.adapter);
    await waitFor(() => expect(harness.statusRequests).toHaveLength(1));
    await settle(harness.statusRequests[0]!, [makeStatus(rootA)]);
    await waitFor(() => expect(harness.pageRequests).toHaveLength(1));
    await settle(
      harness.pageRequests[0]!.deferred,
      page(
        rootA.id,
        "snapshot",
        [makeRecord(rootA, "a", "First.flp", "First.flp")],
        "next",
      ),
    );
    await screen.findByRole("heading", { name: "First.flp" });

    const user = userEvent.setup();
    await user.click(screen.getByRole("button", { name: "next library page" }));
    await waitFor(() => expect(harness.pageRequests).toHaveLength(2));
    await settle(
      harness.pageRequests[1]!.deferred,
      page(rootA.id, "snapshot", [
        makeRecord(rootA, "b", "Second.flp", "Second.flp"),
      ]),
    );
    await screen.findByRole("heading", { name: "Second.flp" });

    await user.click(
      screen.getByRole("button", { name: "previous library page" }),
    );
    await waitFor(() => expect(harness.pageRequests).toHaveLength(3));
    await settle(
      harness.pageRequests[2]!.deferred,
      page(rootA.id, "snapshot", []),
    );

    const heading = await screen.findByRole("heading", {
      name: "no committed files yet",
    });
    await waitFor(() => expect(document.activeElement).toBe(heading));
  });

  it("discards a stale response when switching roots while a request is pending", async () => {
    const harness = makeDeferredAdapter([rootA, rootB]);
    renderLibrary(harness.adapter);
    await waitFor(() => {
      expect(harness.pageRequests).toHaveLength(0);
      expect(harness.statusRequests).toHaveLength(1);
    });
    await settle(harness.statusRequests[0]!, [
      makeStatus(rootA),
      makeStatus(rootB),
    ]);
    await waitFor(() => expect(harness.pageRequests).toHaveLength(1));
    expect(harness.pageRequests[0]!.request.rootId).toBe(rootA.id);
    await settle(
      harness.pageRequests[0]!.deferred,
      page(rootA.id, "snapshot-a", [
        makeRecord(rootA, "a", "RootA.flp", "RootA.flp"),
      ]),
    );
    await screen.findByRole("heading", { name: "RootA.flp" });

    harness.emit();
    await waitFor(() => expect(harness.pageRequests).toHaveLength(2));

    await chooseOption(
      userEvent.setup(),
      screen.getByLabelText("scan root"),
      rootB.id,
    );
    await waitFor(() => expect(harness.pageRequests).toHaveLength(3));
    expect(harness.pageRequests[2]!.request).toEqual({
      rootId: rootB.id,
      limit: 4,
      cursor: null,
    });

    await settle(
      harness.pageRequests[1]!.deferred,
      page(rootA.id, "snapshot-a", [
        makeRecord(rootA, "late", "LateRootA.flp", "LateRootA.flp"),
      ]),
    );
    await settle(
      harness.pageRequests[2]!.deferred,
      page(rootB.id, "snapshot-b", [
        makeRecord(rootB, "b", "RootB.flp", "RootB.flp"),
      ]),
    );

    expect(screen.getByRole("heading", { name: "RootB.flp" })).toBeTruthy();
    expect(screen.queryByRole("heading", { name: "LateRootA.flp" })).toBeNull();
    expect(screen.queryByRole("heading", { name: "RootA.flp" })).toBeNull();
  });

  it("gives only the selected root primary scan or retry priority", async () => {
    const user = userEvent.setup();
    const archive = { ...rootB, displayName: "Archive" };
    const extra = { ...rootB, id: "root-c", displayName: "Extra" };
    const adapter = createFakeLibraryScanAdapter({
      roots: [rootA, archive, extra],
      initialStatuses: [
        makeStatus(rootA, "failed", "job-a", "run-a", true),
        makeStatus(archive),
        makeStatus(extra, "failed", "job-c", "run-c", true),
      ],
    });
    renderLibrary(adapter);
    const selectedRetry = await screen.findByRole("button", {
      name: "retry scan Projects",
    });
    expect(selectedRetry.classList.contains("library-button--primary")).toBe(
      true,
    );
    expect(
      screen
        .getByRole("button", { name: "scan now Archive" })
        .classList.contains("library-button--secondary"),
    ).toBe(true);
    expect(
      screen
        .getByRole("button", { name: "retry scan Extra" })
        .classList.contains("library-button--secondary"),
    ).toBe(true);

    await chooseOption(user, screen.getByLabelText("scan root"), archive.id);
    await waitFor(() => {
      expect(
        screen
          .getByRole("button", { name: "scan now Archive" })
          .classList.contains("library-button--primary"),
      ).toBe(true);
      expect(
        screen
          .getByRole("button", { name: "retry scan Projects" })
          .classList.contains("library-button--secondary"),
      ).toBe(true);
    });
  });

  it("keeps committed results separate while a fake scan runs and cancels", async () => {
    const user = userEvent.setup();
    const adapter = createFakeLibraryScanAdapter({
      roots: [rootA],
      files: [
        makeRecord(rootA, "location-a", "Committed.flp", "Committed.flp"),
      ],
    });
    renderLibrary(adapter);
    await screen.findByRole("heading", { name: "Committed.flp" });

    await user.click(screen.getByRole("button", { name: "scan now Projects" }));
    expect(await screen.findByText("queued")).toBeTruthy();
    expect(screen.getByText("total work unknown")).toBeTruthy();
    expect(
      screen.getByText(
        "progress is shown as counters; no percentage is estimated.",
      ),
    ).toBeTruthy();
    expect(document.body.textContent).not.toMatch(/\d+%/);
    await waitFor(() => {
      expect(document.activeElement).toBe(
        screen.getByRole("button", { name: "cancel scan Projects" }),
      );
    });

    adapter.advanceRun(rootA.id);
    expect(await screen.findByText("running")).toBeTruthy();
    await user.click(
      screen.getByRole("button", { name: "cancel scan Projects" }),
    );

    expect(await screen.findByText("cancelled")).toBeTruthy();
    expect(screen.getByText("showing previous committed results")).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Committed.flp" })).toBeTruthy();
    expect(screen.getByText("present")).toBeTruthy();
    await waitFor(() => {
      expect(document.activeElement).toBe(
        screen.getByRole("button", { name: "scan now Projects" }),
      );
    });
    expect(
      screen.queryByRole("button", { name: "retry scan Projects" }),
    ).toBeNull();
    expect(adapter.calls.scanNow).toEqual([rootA.id]);
    expect(adapter.calls.cancelScan).toEqual(["fake-job-1"]);

    await user.click(screen.getByRole("button", { name: "scan now Projects" }));
    expect(await screen.findByText("queued")).toBeTruthy();
    expect(adapter.calls.scanNow).toEqual([rootA.id, rootA.id]);
  });

  it("labels failed and interrupted runs while retaining the old page", async () => {
    const user = userEvent.setup();
    const adapter = createFakeLibraryScanAdapter({
      roots: [rootA],
      files: [makeRecord(rootA, "location-a", "Kept.flp", "Kept.flp")],
    });
    renderLibrary(adapter);
    await screen.findByRole("heading", { name: "Kept.flp" });

    await user.click(screen.getByRole("button", { name: "scan now Projects" }));
    adapter.advanceRun(rootA.id);
    adapter.failScan(rootA.id, "access_denied");
    expect(await screen.findByText("failed")).toBeTruthy();
    expect(
      screen.getByText(
        "the folder could not be read. previous committed results were kept.",
      ),
    ).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Kept.flp" })).toBeTruthy();
    expect(screen.getByText("showing previous committed results")).toBeTruthy();

    await user.click(
      screen.getByRole("button", { name: "retry scan Projects" }),
    );
    expect(await screen.findByText("queued")).toBeTruthy();
    expect(
      screen.getByRole("button", { name: "cancel scan Projects" }),
    ).toBeTruthy();

    adapter.advanceRun(rootA.id);
    adapter.interruptScan(rootA.id);
    expect(await screen.findByText("interrupted")).toBeTruthy();
    expect(
      screen.getByText(/previous committed results were kept/i),
    ).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Kept.flp" })).toBeTruthy();
  });

  // The access_denied terminal copy is covered by the failed/interrupted
  // test above; the cancelled terminal copy by the two-phase cancel test
  // below. These rows cover every remaining failed error code.
  it.each([
    [
      "unavailable",
      "the folder is unavailable. previous committed results were kept.",
    ],
    [
      "unsupported",
      "this folder is not supported for scanning yet. previous committed results were kept.",
    ],
    [
      "resource_limit",
      "the scan reached a safe resource limit. previous committed results were kept.",
    ],
    ["conflict", "the scan state changed. refresh the status and try again."],
    [
      "not_found",
      "that folder is no longer tracked. refresh preferences to confirm.",
    ],
    [
      "internal",
      "the scan could not complete safely. previous committed results were kept.",
    ],
  ] as const)(
    "renders the %s failed outcome while retaining committed results",
    async (code, message) => {
      const user = userEvent.setup();
      const adapter = createFakeLibraryScanAdapter({
        roots: [rootA],
        files: [makeRecord(rootA, "location-a", "Kept.flp", "Kept.flp")],
      });
      renderLibrary(adapter);
      await screen.findByRole("heading", { name: "Kept.flp" });

      await user.click(
        screen.getByRole("button", { name: "scan now Projects" }),
      );
      adapter.advanceRun(rootA.id);
      adapter.failScan(rootA.id, code);

      expect(await screen.findByText(message)).toBeTruthy();
      expect(screen.getByText("failed")).toBeTruthy();
      expect(screen.getByRole("heading", { name: "Kept.flp" })).toBeTruthy();
      expect(
        screen.getByText("showing previous committed results"),
      ).toBeTruthy();
    },
  );

  it.each([
    [
      "access_denied",
      "the folder could not be read. previous committed results were kept.",
    ],
    [
      "unavailable",
      "scanning is unavailable. restart Fruitboard to continue; saved library results are still available.",
    ],
    [
      "unsupported",
      "this folder is not supported for scanning yet. previous committed results were kept.",
    ],
    [
      "resource_limit",
      "the scan reached a safe resource limit. previous committed results were kept.",
    ],
    ["conflict", "the scan state changed. refresh the status and try again."],
    [
      "not_found",
      "that folder is no longer tracked. refresh preferences to confirm.",
    ],
    ["cancelled", "the scan was cancelled. no new results were published."],
    [
      "internal",
      "the scan could not complete safely. previous committed results were kept.",
    ],
  ] as const)(
    "shows the %s scan action error and keeps committed results",
    async (code, message) => {
      const user = userEvent.setup();
      const fake = createFakeLibraryScanAdapter({
        roots: [rootA],
        files: [makeRecord(rootA, "location-a", "Kept.flp", "Kept.flp")],
      });
      const adapter: LibraryScanAdapter = {
        ...fake,
        scanNow: () => Promise.reject(new LibraryAdapterError(code)),
      };
      renderLibrary(adapter);
      await screen.findByRole("heading", { name: "Kept.flp" });

      await user.click(
        screen.getByRole("button", { name: "scan now Projects" }),
      );

      expect(await screen.findByText(message)).toBeTruthy();
      expect(screen.getByRole("heading", { name: "Kept.flp" })).toBeTruthy();
      expect(
        screen.getByRole("button", { name: "scan now Projects" }),
      ).toHaveProperty("disabled", false);
    },
  );

  it("shows the internal scan action error for untyped and stale-cursor failures", async () => {
    for (const failure of [
      new Error("offline"),
      new LibraryAdapterError("stale_cursor"),
    ]) {
      const user = userEvent.setup();
      const fake = createFakeLibraryScanAdapter({
        roots: [rootA],
        files: [makeRecord(rootA, "location-a", "Kept.flp", "Kept.flp")],
      });
      const adapter: LibraryScanAdapter = {
        ...fake,
        scanNow: () => Promise.reject(failure),
      };
      const view = renderLibrary(adapter);
      await screen.findByRole("heading", { name: "Kept.flp" });
      await user.click(
        screen.getByRole("button", { name: "scan now Projects" }),
      );
      expect(
        await screen.findByText(
          "the scan could not complete safely. previous committed results were kept.",
        ),
      ).toBeTruthy();
      view.unmount();
    }
  });

  it("shows a recoverable error when cancelling a scan fails", async () => {
    const user = userEvent.setup();
    const fake = createFakeLibraryScanAdapter({
      roots: [rootA],
      files: [makeRecord(rootA, "location-a", "Kept.flp", "Kept.flp")],
    });
    const adapter: LibraryScanAdapter = {
      ...fake,
      cancelScan: () => Promise.reject(new LibraryAdapterError("conflict")),
    };
    renderLibrary(adapter);
    await screen.findByRole("heading", { name: "Kept.flp" });

    await user.click(screen.getByRole("button", { name: "scan now Projects" }));
    await screen.findByText("queued");
    await user.click(
      screen.getByRole("button", { name: "cancel scan Projects" }),
    );

    expect(
      await screen.findByText(
        "the scan could not be cancelled safely. refresh and try again.",
      ),
    ).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Kept.flp" })).toBeTruthy();
    await waitFor(() =>
      expect(
        screen.getByRole("button", { name: "cancel scan Projects" }),
      ).toHaveProperty("disabled", false),
    );
    await waitFor(() =>
      expect(document.activeElement).toBe(
        screen.getByRole("button", { name: "cancel scan Projects" }),
      ),
    );
  });

  it("keeps a running scan running after cancellation is requested until the worker finishes it", async () => {
    const user = userEvent.setup();
    const adapter = createFakeLibraryScanAdapter({
      roots: [rootA],
      files: [makeRecord(rootA, "location-a", "Kept.flp", "Kept.flp")],
      twoPhaseCancel: true,
    });
    renderLibrary(adapter);
    await screen.findByRole("heading", { name: "Kept.flp" });

    await user.click(screen.getByRole("button", { name: "scan now Projects" }));
    adapter.advanceRun(rootA.id);
    expect(await screen.findByText("running")).toBeTruthy();
    await user.click(
      screen.getByRole("button", { name: "cancel scan Projects" }),
    );
    await waitFor(() =>
      expect(
        screen.getByRole("button", { name: "cancel scan Projects" }),
      ).toHaveProperty("disabled", false),
    );

    // Phase 1 only records the request: the scan is still running and no
    // terminal cancelled outcome has been published yet.
    expect(screen.getByText("running")).toBeTruthy();
    expect(await adapter.listScanStatuses()).toEqual([
      expect.objectContaining({
        state: "running",
        cancellationRequested: true,
      }),
    ]);
    expect(
      screen.queryByText(
        "the scan was cancelled. no new results were published.",
      ),
    ).toBeNull();

    // Phase 2: the worker finishes the cancelled run.
    act(() => adapter.finishCancelledScan(rootA.id));
    expect(
      await screen.findByText(
        "the scan was cancelled. no new results were published.",
      ),
    ).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Kept.flp" })).toBeTruthy();
    expect(adapter.calls.cancelScan).toEqual(["fake-job-1"]);
    await waitFor(() =>
      expect(document.activeElement).toBe(
        screen.getByRole("button", { name: "scan now Projects" }),
      ),
    );
  });

  it("keeps the last known scan status when a status refresh fails from ready", async () => {
    const adapter = createFakeLibraryScanAdapter({
      roots: [rootA],
      files: [makeRecord(rootA, "location-a", "Kept.flp", "Kept.flp")],
    });
    const view = renderLibrary(adapter);
    await screen.findByRole("heading", { name: "Kept.flp" });

    adapter.setStatusError("unavailable");
    act(() => adapter.setRootAvailability(rootA.id, "available"));

    expect(
      await screen.findAllByText(
        "scan status could not be refreshed. the last known status is shown.",
      ),
    ).not.toHaveLength(0);
    expect(screen.getByRole("heading", { name: "Kept.flp" })).toBeTruthy();
    expect(
      screen.getByRole("button", { name: "scan now Projects" }),
    ).toBeTruthy();

    adapter.setStatusError(null);
    act(() => adapter.setRootAvailability(rootA.id, "available"));
    await waitFor(() =>
      expect(
        view.container.querySelector(
          ".library-scan-panel .library-inline-error",
        ),
      ).toBeNull(),
    );
  });

  it("keeps the committed page when a page refresh fails from ready", async () => {
    const user = userEvent.setup();
    const adapter = createFakeLibraryScanAdapter({
      roots: [rootA],
      files: [makeRecord(rootA, "location-a", "Kept.flp", "Kept.flp")],
    });
    const view = renderLibrary(adapter);
    await screen.findByRole("heading", { name: "Kept.flp" });

    adapter.setPageError("unavailable");
    await user.click(screen.getByRole("button", { name: "scan now Projects" }));

    expect(
      await screen.findAllByText(
        "the latest committed page could not be refreshed. previous results remain unchanged.",
      ),
    ).not.toHaveLength(0);
    expect(screen.getByRole("heading", { name: "Kept.flp" })).toBeTruthy();

    adapter.setPageError(null);
    act(() => adapter.completeScan(rootA.id));
    await screen.findByText("completed");
    await waitFor(() =>
      expect(view.container.querySelector(".library-inline-error")).toBeNull(),
    );
    expect(screen.getByRole("heading", { name: "Kept.flp" })).toBeTruthy();
  });

  it("keeps the interrupted attempt visible while its successor queues and runs", async () => {
    const user = userEvent.setup();
    const adapter = createFakeLibraryScanAdapter({
      roots: [rootA],
      files: [makeRecord(rootA, "kept-recovery", "Kept.flp", "Kept.flp")],
    });
    renderLibrary(adapter);
    await screen.findByRole("heading", { name: "Kept.flp" });
    await user.click(screen.getByRole("button", { name: "scan now Projects" }));
    adapter.advanceRun(rootA.id);
    adapter.interruptScan(rootA.id);
    await screen.findByText("interrupted");
    const finished = (await adapter.listScanStatuses())[0]!.lastFinishedAttempt;
    await user.click(screen.getByRole("button", { name: "scan now Projects" }));
    await screen.findByText("queued");
    expect(
      screen.getByText(
        /last finished attempt was interrupted.*next scan is queued/i,
      ),
    ).toBeTruthy();
    expect((await adapter.listScanStatuses())[0]!.lastFinishedAttempt).toEqual(
      finished,
    );
    adapter.advanceRun(rootA.id);
    await screen.findByText("running");
    expect(
      screen.getByText(
        /last finished attempt was interrupted.*next scan is running/i,
      ),
    ).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Kept.flp" })).toBeTruthy();
    adapter.completeScan(rootA.id);
    await screen.findByText("completed");
    expect(
      screen.queryByText(/last finished attempt was interrupted/i),
    ).toBeNull();
  });

  it("starts a fresh scan for an exhausted failed chain and keeps its page", async () => {
    const user = userEvent.setup();
    const exhausted = makeStatus(
      rootA,
      "failed",
      "exhausted-job",
      "run-4",
      false,
    );
    const adapter = createFakeLibraryScanAdapter({
      roots: [rootA],
      files: [
        makeRecord(rootA, "location-a", "Exhausted.flp", "Exhausted.flp"),
      ],
      initialStatuses: [exhausted],
    });
    renderLibrary(adapter);

    await screen.findByRole("heading", { name: "Exhausted.flp" });
    expect(screen.getByText("failed")).toBeTruthy();
    expect(
      screen.queryByRole("button", { name: "retry scan Projects" }),
    ).toBeNull();
    const scan = screen.getByRole("button", { name: "scan now Projects" });
    expect(scan).toHaveProperty("disabled", false);

    await user.click(scan);
    expect(await screen.findByText("queued")).toBeTruthy();
    expect(adapter.calls.retryScan).toEqual([]);
    expect(adapter.calls.scanNow).toEqual([rootA.id]);
    expect(screen.getByRole("heading", { name: "Exhausted.flp" })).toBeTruthy();
  });

  it("converges a retry that races a terminal transition with a fresh scan", async () => {
    const user = userEvent.setup();
    const base = createFakeLibraryScanAdapter({
      roots: [rootA],
      files: [makeRecord(rootA, "location-a", "Raced.flp", "Raced.flp")],
      initialStatuses: [
        makeStatus(rootA, "failed", "raced-job", "raced-run", true),
      ],
    });
    const adapter: LibraryScanAdapter = {
      ...base,
      // The durable chain moved on between the status snapshot and the click:
      // the native retry cannot revive it and reports the typed conflict.
      retryScan: () => Promise.reject(new LibraryAdapterError("conflict")),
    };
    renderLibrary(adapter);

    await screen.findByRole("heading", { name: "Raced.flp" });
    await user.click(
      screen.getByRole("button", { name: "retry scan Projects" }),
    );

    // The Retry action still converges: the client falls back to a fresh
    // explicit scan instead of surfacing "The scan state changed".
    expect(await screen.findByText("queued")).toBeTruthy();
    expect(base.calls.scanNow).toEqual([rootA.id]);
    expect(screen.queryByText(/state changed/i)).toBeNull();
    expect(screen.getByRole("heading", { name: "Raced.flp" })).toBeTruthy();
  });

  it("shows an unavailable-root state without manufacturing missing files", async () => {
    const user = userEvent.setup();
    const unavailableRoot = { ...rootA, availability: "unavailable" as const };
    const adapter = createFakeLibraryScanAdapter({ roots: [unavailableRoot] });
    renderLibrary(adapter);

    expect(
      await screen.findByRole("heading", {
        name: "a scan root is unavailable",
      }),
    ).toBeTruthy();
    expect(screen.getAllByText("unavailable")).toHaveLength(2);
    expect(screen.queryByText("missing")).toBeNull();
    expect(
      screen.getByRole("button", { name: "scan root now Projects" }),
    ).toHaveProperty("disabled", false);
    const scan = screen.getByRole("button", { name: "scan now Projects" });
    expect(scan).toHaveProperty("disabled", false);
    await user.click(scan);
    expect(await screen.findByText("queued")).toBeTruthy();
    expect(adapter.calls.scanNow).toEqual([rootA.id]);
  });

  it("guards the unavailable-root action against double submit while retrying", async () => {
    const unavailableRoot = { ...rootA, availability: "unavailable" as const };
    const base = createFakeLibraryScanAdapter({
      roots: [unavailableRoot],
      initialStatuses: [
        makeStatus(unavailableRoot, "failed", "retry-job", "run-1", true),
      ],
    });
    let release!: () => void;
    const gate = new Promise<void>((resolve) => {
      release = resolve;
    });
    const retryScan = vi.fn(async (jobId: string) => {
      await gate;
      return base.retryScan(jobId);
    });
    const scanNow = vi.fn(async (rootId: string) => base.scanNow(rootId));
    const adapter = { ...base, retryScan, scanNow };
    renderLibrary(adapter);

    await screen.findByRole("heading", {
      name: "a scan root is unavailable",
    });
    const action = screen.getByRole("button", {
      name: "retry root Projects",
    });
    expect(action).toHaveProperty("disabled", false);
    expect(action.textContent).toContain("retry root");

    act(() => {
      action.click();
      action.click();
    });
    await waitFor(() => expect(retryScan).toHaveBeenCalledTimes(1));
    expect(action).toHaveProperty("disabled", true);
    const reason = document.getElementById(
      action.getAttribute("aria-describedby") ?? "",
    );
    expect(reason?.textContent).toBe(
      "a scan action is already in progress for this root.",
    );
    expect(scanNow).not.toHaveBeenCalled();

    await act(async () => {
      release();
      await Promise.resolve();
    });
    await screen.findByText("queued");
    expect(retryScan).toHaveBeenCalledTimes(1);
    expect(scanNow).not.toHaveBeenCalled();
    await waitFor(() =>
      expect(document.activeElement).toBe(
        screen.getByRole("button", { name: "cancel scan Projects" }),
      ),
    );
  });

  it("names a fresh unavailable-root action honestly and disables it during active work", async () => {
    const unavailableRoot = { ...rootA, availability: "unavailable" as const };
    const queued = createFakeLibraryScanAdapter({
      roots: [unavailableRoot],
      initialStatuses: [
        makeStatus(unavailableRoot, "queued", "queued-job", null, false),
      ],
    });
    const activeView = renderLibrary(queued);
    await screen.findByRole("heading", {
      name: "a scan root is unavailable",
    });
    const activeAction = screen.getByRole("button", {
      name: "scan root now Projects",
    });
    expect(activeAction).toHaveProperty("disabled", true);
    expect(activeAction.textContent).toContain("scan root now");
    expect(
      screen.getByText("a scan is already queued for this root."),
    ).toBeTruthy();
    expect(screen.queryByRole("button", { name: /retry root/ })).toBeNull();
    activeView.unmount();

    const base = createFakeLibraryScanAdapter({
      roots: [unavailableRoot],
      initialStatuses: [
        makeStatus(unavailableRoot, "failed", "failed-job", "run-1", false),
      ],
    });
    let release!: () => void;
    const gate = new Promise<void>((resolve) => {
      release = resolve;
    });
    const scanNow = vi.fn(async (rootId: string) => {
      await gate;
      return base.scanNow(rootId);
    });
    const freshAdapter = { ...base, scanNow };
    renderLibrary(freshAdapter);
    await screen.findByRole("heading", {
      name: "a scan root is unavailable",
    });
    const freshAction = screen.getByRole("button", {
      name: "scan root now Projects",
    });
    act(() => {
      freshAction.click();
      freshAction.click();
    });
    await waitFor(() => expect(scanNow).toHaveBeenCalledTimes(1));
    expect(freshAction).toHaveProperty("disabled", true);
    await act(async () => {
      release();
      await Promise.resolve();
    });
    await screen.findByText("queued");
    expect(scanNow).toHaveBeenCalledTimes(1);
  });

  it("keeps a sibling root's unavailable status out of the selected root's banners", async () => {
    const unavailableRoot = {
      ...rootB,
      availability: "unavailable" as const,
    };
    const adapter = createFakeLibraryScanAdapter({
      roots: [rootA, unavailableRoot],
      files: [makeRecord(rootA, "location-a", "Healthy.flp", "Healthy.flp")],
    });
    const user = userEvent.setup();
    const view = renderLibrary(adapter);

    await screen.findByRole("heading", { name: "Healthy.flp" });
    expect(
      view.container.querySelector('[data-library-state="populated"]'),
    ).toBeTruthy();
    expect(
      view.container.querySelector('[data-library-state="stale-results"]'),
    ).toBeNull();
    expect(screen.queryByText("showing previous committed results")).toBeNull();
    expect(
      screen.queryByRole("heading", { name: "a scan root is unavailable" }),
    ).toBeNull();

    await chooseOption(
      user,
      screen.getByLabelText("scan root"),
      unavailableRoot.id,
    );
    expect(
      await screen.findByRole("heading", {
        name: "a scan root is unavailable",
      }),
    ).toBeTruthy();
  });

  it("keeps a healthy empty selected root's panel when a sibling is unavailable", async () => {
    const unavailableRoot = {
      ...rootB,
      availability: "unavailable" as const,
    };
    const adapter = createFakeLibraryScanAdapter({
      roots: [rootA, unavailableRoot],
    });
    const view = renderLibrary(adapter);

    expect(
      await screen.findByRole("heading", { name: "no committed files yet" }),
    ).toBeTruthy();
    expect(
      screen.queryByRole("heading", { name: "a scan root is unavailable" }),
    ).toBeNull();
    expect(screen.queryByText("showing previous committed results")).toBeNull();
    expect(
      view.container.querySelector('[data-library-state="empty"]'),
    ).toBeTruthy();
  });

  it("does not expose a recovery action for a disabled exhausted root", async () => {
    const disabledRoot = { ...rootA, enabled: false };
    const adapter = createFakeLibraryScanAdapter({
      roots: [disabledRoot],
      files: [
        makeRecord(disabledRoot, "location-a", "Disabled.flp", "Disabled.flp"),
      ],
      initialStatuses: [
        makeStatus(
          disabledRoot,
          "failed",
          "disabled-job",
          "run-disabled",
          false,
        ),
      ],
    });
    renderLibrary(adapter);

    await screen.findByRole("heading", { name: "Disabled.flp" });
    expect(
      screen.queryByRole("button", { name: "retry scan Projects" }),
    ).toBeNull();
    expect(
      screen.getByRole("button", { name: "scan now Projects" }),
    ).toHaveProperty("disabled", true);
    expect(screen.getByText("enable this root in preferences.")).toBeTruthy();
    expect(adapter.calls.scanNow).toEqual([]);
    expect(adapter.calls.retryScan).toEqual([]);
  });

  it("recovers a page read error through the explicit retry action", async () => {
    const user = userEvent.setup();
    const adapter = createFakeLibraryScanAdapter({
      roots: [rootA],
      files: [
        makeRecord(rootA, "location-a", "Recovered.flp", "Recovered.flp"),
      ],
    });
    adapter.setPageError("unavailable");
    renderLibrary(adapter);

    expect(
      await screen.findByRole("heading", {
        name: "library results unavailable",
      }),
    ).toBeTruthy();
    expect(screen.getByText(/no files were marked missing/)).toBeTruthy();
    adapter.setPageError(null);
    await user.click(screen.getByRole("button", { name: "try again" }));
    expect(
      await screen.findByRole("heading", { name: "Recovered.flp" }),
    ).toBeTruthy();
  });

  it("cancels queued work by job ID and keeps the committed page", async () => {
    const user = userEvent.setup();
    const adapter = createFakeLibraryScanAdapter({
      roots: [rootA],
      files: [makeRecord(rootA, "location-a", "Queued.flp", "Queued.flp")],
    });
    renderLibrary(adapter);
    await screen.findByRole("heading", { name: "Queued.flp" });

    await user.click(screen.getByRole("button", { name: "scan now Projects" }));
    await screen.findByText("queued");
    await expect(adapter.listScanStatuses()).resolves.toEqual([
      expect.objectContaining({
        jobId: "fake-job-1",
        runId: null,
        state: "queued",
      }),
    ]);
    await user.click(
      screen.getByRole("button", { name: "cancel scan Projects" }),
    );

    await screen.findByText("cancelled");
    expect(screen.getByRole("heading", { name: "Queued.flp" })).toBeTruthy();
    expect(adapter.calls.cancelScan).toEqual(["fake-job-1"]);
  });

  it("returns cancellation focus when the worker finishes after acknowledging the request", async () => {
    const user = userEvent.setup();
    const fake = createFakeLibraryScanAdapter({ roots: [rootA] });
    const adapter: LibraryScanAdapter = {
      ...fake,
      cancelScan: (jobId) =>
        Promise.resolve({
          rootId: rootA.id,
          jobId,
          runId: "fake-run-1",
          outcome: "cancellation_requested" as const,
        }),
    };
    renderLibrary(adapter);
    await screen.findByRole("heading", { name: "no committed files yet" });
    await user.click(screen.getByRole("button", { name: "scan now Projects" }));
    act(() => fake.advanceRun(rootA.id));
    await screen.findByText("running");
    await user.click(
      screen.getByRole("button", { name: "cancel scan Projects" }),
    );
    // The acknowledgement refresh still reports Running. Completion arrives
    // in a later status event, after the old ten zero-delay focus retries.
    await waitFor(() =>
      expect(
        screen.getByRole("button", { name: "cancel scan Projects" }),
      ).toHaveProperty("disabled", false),
    );
    await new Promise((resolve) => setTimeout(resolve, 100));
    await act(async () => {
      await fake.cancelScan("fake-job-1");
    });
    await screen.findByText("cancelled");
    await waitFor(() =>
      expect(document.activeElement).toBe(
        screen.getByRole("button", { name: "scan now Projects" }),
      ),
    );
  });

  it("restores scan focus when its active status arrives after the acknowledgement refresh", async () => {
    const user = userEvent.setup();
    const fake = createFakeLibraryScanAdapter({ roots: [rootA] });
    const idleStatuses = await fake.listScanStatuses();
    let exposeActiveStatus = false;
    const adapter: LibraryScanAdapter = {
      ...fake,
      listScanStatuses: () =>
        exposeActiveStatus
          ? fake.listScanStatuses()
          : Promise.resolve(idleStatuses),
    };
    renderLibrary(adapter);
    await screen.findByRole("heading", { name: "no committed files yet" });
    await user.click(screen.getByRole("button", { name: "scan now Projects" }));
    await waitFor(() =>
      expect(
        screen.getByRole("button", { name: "scan now Projects" }),
      ).toHaveProperty("disabled", false),
    );
    // Status delivery can be much slower than the old ten zero-delay retries.
    await new Promise((resolve) => setTimeout(resolve, 100));
    exposeActiveStatus = true;
    act(() => fake.advanceRun(rootA.id));
    await screen.findByText("running");
    expect(document.activeElement).toBe(
      screen.getByRole("button", { name: "cancel scan Projects" }),
    );
  });

  it("keeps the user's new focus when cancellation finishes later", async () => {
    const user = userEvent.setup();
    const fake = createFakeLibraryScanAdapter({ roots: [rootA] });
    const adapter: LibraryScanAdapter = {
      ...fake,
      cancelScan: (jobId) =>
        Promise.resolve({
          rootId: rootA.id,
          jobId,
          runId: "fake-run-1",
          outcome: "cancellation_requested" as const,
        }),
    };
    renderLibrary(adapter);
    await screen.findByRole("heading", { name: "no committed files yet" });
    await user.click(screen.getByRole("button", { name: "scan now Projects" }));
    act(() => fake.advanceRun(rootA.id));
    await screen.findByText("running");
    await user.click(
      screen.getByRole("button", { name: "cancel scan Projects" }),
    );
    await waitFor(() =>
      expect(
        screen.getByRole("button", { name: "cancel scan Projects" }),
      ).toHaveProperty("disabled", false),
    );
    const selector = screen.getByRole("combobox", { name: "scan root" });
    selector.focus();
    await act(async () => {
      await fake.cancelScan("fake-job-1");
    });
    await screen.findByText("cancelled");
    expect(document.activeElement).toBe(selector);
  });

  it("allows unknown availability to recover without presenting it as a live check", async () => {
    const user = userEvent.setup();
    const adapter = createFakeLibraryScanAdapter({
      roots: [{ ...rootA, availability: "unknown" }],
    });
    renderLibrary(adapter);

    await screen.findByRole("heading", { name: "no committed files yet" });
    expect(
      screen.getByText(
        "reachability has not been checked recently; scan now will verify access.",
      ),
    ).toBeTruthy();
    const scan = screen.getByRole("button", { name: "scan now Projects" });
    expect(scan).toHaveProperty("disabled", false);

    adapter.setRootAvailability(rootA.id, "available");
    await user.click(screen.getByRole("button", { name: "scan now Projects" }));
    expect(await screen.findByText("queued")).toBeTruthy();
  });

  it("renders maximum decimal numerics without precision loss", async () => {
    const adapter = createFakeLibraryScanAdapter({
      roots: [rootA],
      files: [
        {
          ...makeRecord(rootA, "location-max", "Huge.flp", "Huge.flp"),
          byteSize: "18446744073709551615",
          modifiedAt: "2026-01-02T03:04:05.123456789Z",
        },
      ],
    });
    renderLibrary(adapter);

    expect(
      await screen.findByRole("heading", { name: "Huge.flp" }),
    ).toBeTruthy();
    expect(screen.getByText("18,446,744,073,709,551,615 bytes")).toBeTruthy();
    expect(screen.getAllByText(/Jan 2, 2026/)).not.toHaveLength(0);
  });

  it("coalesces a burst of subscription events into one page refresh", async () => {
    const harness = makeDeferredAdapter([rootA]);
    renderLibrary(harness.adapter);
    await waitFor(() => {
      expect(harness.statusRequests).toHaveLength(1);
    });
    await settle(harness.statusRequests[0]!, [makeStatus(rootA)]);
    await waitFor(() => expect(harness.pageRequests).toHaveLength(1));
    expect(harness.pageRequests[0]!.request).toEqual({
      rootId: rootA.id,
      limit: 4,
      cursor: null,
    });
    await settle(
      harness.pageRequests[0]!.deferred,
      page(rootA.id, "snapshot-1", [
        makeRecord(rootA, "base", "Base.flp", "Base.flp"),
      ]),
    );
    await screen.findByRole("heading", { name: "Base.flp" });

    harness.emit();
    harness.emit();
    await waitFor(() => {
      expect(harness.pageRequests).toHaveLength(2);
      expect(harness.statusRequests).toHaveLength(2);
    });
    await settle(
      harness.pageRequests[1]!.deferred,
      page(rootA.id, "snapshot-1", [
        makeRecord(rootA, "new", "Newest.flp", "Newest.flp"),
      ]),
    );
    await screen.findByRole("heading", { name: "Newest.flp" });
    expect(screen.getByRole("heading", { name: "Newest.flp" })).toBeTruthy();
    expect(screen.queryByRole("heading", { name: "Older.flp" })).toBeNull();
  });

  it("invalidates a page-one response as soon as the cursor changes", async () => {
    const harness = makeDeferredAdapter([rootA]);
    const user = userEvent.setup();
    renderLibrary(harness.adapter);
    await waitFor(() => expect(harness.statusRequests).toHaveLength(1));
    await settle(harness.statusRequests[0]!, [makeStatus(rootA)]);
    await waitFor(() => expect(harness.pageRequests).toHaveLength(1));
    await settle(
      harness.pageRequests[0]!.deferred,
      page(
        rootA.id,
        "snapshot-1",
        [makeRecord(rootA, "first", "First.flp", "First.flp")],
        "cursor-1",
      ),
    );
    await screen.findByRole("heading", { name: "First.flp" });

    harness.emit();
    await waitFor(() => {
      expect(harness.pageRequests).toHaveLength(2);
      expect(harness.statusRequests).toHaveLength(2);
    });
    // The coalesced event refresh must be in flight before pagination changes;
    // its older page-one response is intentionally settled after page two.
    expect(harness.pageRequests[1]!.request).toEqual({
      rootId: rootA.id,
      limit: 4,
      cursor: null,
    });
    await user.click(screen.getByRole("button", { name: "next library page" }));
    await waitFor(() => expect(harness.pageRequests).toHaveLength(3));
    expect(harness.pageRequests[2]!.request.cursor).toBe("cursor-1");
    expect(harness.pageRequests[2]!.request.rootId).toBe(rootA.id);
    await settle(
      harness.pageRequests[2]!.deferred,
      page(rootA.id, "snapshot-1", [
        makeRecord(rootA, "second", "Second.flp", "Second.flp"),
      ]),
    );
    await screen.findByRole("heading", { name: "Second.flp" });
    await settle(
      harness.pageRequests[1]!.deferred,
      page(
        rootA.id,
        "snapshot-1",
        [
          makeRecord(
            rootA,
            "late",
            "Late first page.flp",
            "Late first page.flp",
          ),
        ],
        "cursor-1",
      ),
    );
    await settle(harness.statusRequests[1]!, [makeStatus(rootA)]);

    expect(screen.getByRole("heading", { name: "Second.flp" })).toBeTruthy();
    expect(
      screen.queryByRole("heading", { name: "Late first page.flp" }),
    ).toBeNull();
  });

  it("retries an invalidated in-flight page when selection returns to its root", async () => {
    const harness = makeDeferredAdapter([rootA, rootB]);
    const user = userEvent.setup();
    renderLibrary(harness.adapter);
    await waitFor(() => expect(harness.statusRequests).toHaveLength(1));
    await settle(harness.statusRequests[0]!, [
      makeStatus(rootA),
      makeStatus(rootB),
    ]);
    await waitFor(() => expect(harness.pageRequests).toHaveLength(1));
    expect(harness.pageRequests[0]!.request.rootId).toBe(rootA.id);

    await chooseOption(user, screen.getByLabelText("scan root"), rootB.id);
    await waitFor(() => expect(harness.pageRequests).toHaveLength(2));
    await settle(
      harness.pageRequests[1]!.deferred,
      page(rootB.id, "snapshot-b", [
        makeRecord(rootB, "b", "Other root.flp", "Other root.flp"),
      ]),
    );
    await screen.findByRole("heading", { name: "Other root.flp" });

    await chooseOption(user, screen.getByLabelText("scan root"), rootA.id);
    expect(harness.pageRequests).toHaveLength(2);
    await settle(
      harness.pageRequests[0]!.deferred,
      page(rootA.id, "snapshot-old", [
        makeRecord(
          rootA,
          "old",
          "Stale first read.flp",
          "Stale first read.flp",
        ),
      ]),
    );
    await waitFor(() => expect(harness.pageRequests).toHaveLength(3));
    expect(harness.pageRequests[2]!.request.rootId).toBe(rootA.id);
    await settle(
      harness.pageRequests[2]!.deferred,
      page(rootA.id, "snapshot-fresh", [
        makeRecord(rootA, "fresh", "Fresh read.flp", "Fresh read.flp"),
      ]),
    );

    await screen.findByRole("heading", { name: "Fresh read.flp" });
    expect(
      screen.queryByRole("heading", { name: "Stale first read.flp" }),
    ).toBeNull();
  });

  it("fails terminally instead of looping when a page arrives for another root", async () => {
    const harness = makeDeferredAdapter([rootA]);
    const user = userEvent.setup();
    renderLibrary(harness.adapter);
    await waitFor(() => expect(harness.statusRequests).toHaveLength(1));
    await settle(harness.statusRequests[0]!, [makeStatus(rootA)]);
    await waitFor(() => expect(harness.pageRequests).toHaveLength(1));

    // A page whose rootId disagrees with the request is a contract violation.
    await settle(
      harness.pageRequests[0]!.deferred,
      page(rootB.id, "snapshot-1", [
        makeRecord(rootB, "wrong", "Wrong.flp", "Wrong.flp"),
      ]),
    );

    await screen.findByRole("heading", { name: /results unavailable/i });

    // The regression: this used to restart pagination, which re-allocated
    // `pagePosition` and re-fired the load effect forever (~4 requests/second).
    // Assert the request count stays put instead.
    await waitFor(() => expect(harness.pageRequests).toHaveLength(1));
    await new Promise((resolve) => setTimeout(resolve, 400));
    expect(harness.pageRequests).toHaveLength(1);
    expect(harness.pageRequests[0]!.request.rootId).toBe(rootA.id);
    expect(screen.queryByRole("heading", { name: "Wrong.flp" })).toBeNull();

    // Recovery still works, and only when the user asks for it.
    await user.click(screen.getByRole("button", { name: /try again/i }));
    await waitFor(() => expect(harness.pageRequests).toHaveLength(2));
    await settle(
      harness.pageRequests[1]!.deferred,
      page(rootA.id, "snapshot-2", [
        makeRecord(rootA, "recovered", "Recovered.flp", "Recovered.flp"),
      ]),
    );
    await screen.findByRole("heading", { name: "Recovered.flp" });
  });

  it("coalesces a burst of subscription events into one status refresh", async () => {
    const harness = makeDeferredAdapter([rootA]);
    renderLibrary(harness.adapter);
    await waitFor(() => {
      expect(harness.statusRequests).toHaveLength(1);
    });
    await settle(harness.statusRequests[0]!, [makeStatus(rootA)]);
    await waitFor(() => expect(harness.pageRequests).toHaveLength(1));
    await settle(
      harness.pageRequests[0]!.deferred,
      page(rootA.id, "snapshot-1", [
        makeRecord(rootA, "base", "Base.flp", "Base.flp"),
      ]),
    );
    await screen.findByRole("heading", { name: "Base.flp" });

    harness.emit();
    harness.emit();
    await waitFor(() => expect(harness.statusRequests).toHaveLength(2));
    await settle(harness.statusRequests[1]!, [
      makeStatus(rootA, "queued", "new-job", null),
    ]);
    await screen.findByText("queued");

    expect(screen.getByText("queued")).toBeTruthy();
    expect(screen.queryByText("not scanned yet")).toBeNull();
  });

  it("restarts per-root pagination when publication invalidates a cursor", async () => {
    const adapter = createFakeLibraryScanAdapter({
      roots: [rootA, rootB],
      pageLimit: 1,
      files: [
        makeRecord(rootA, "location-a", "First.flp", "First.flp"),
        makeRecord(rootA, "location-b", "Second.flp", "Second.flp"),
        makeRecord(rootA, "location-d", "Third.flp", "Third.flp"),
        makeRecord(rootB, "location-c", "Other.flp", "Other.flp"),
      ],
    });
    const user = userEvent.setup();
    renderLibrary(adapter);
    await screen.findByRole("heading", { name: "First.flp" });
    await user.click(screen.getByRole("button", { name: "next library page" }));
    await screen.findByRole("heading", { name: "Second.flp" });

    adapter.completeScan(rootA.id);

    await screen.findByRole("heading", { name: "First.flp" });
    expect(screen.getByText("page 1")).toBeTruthy();
    const lastRequest =
      adapter.calls.pageRequests[adapter.calls.pageRequests.length - 1];
    expect(lastRequest).toEqual({
      rootId: rootA.id,
      cursor: null,
      limit: 4,
    });
  });

  it("keeps a sibling root page valid when another root publishes", async () => {
    const adapter = createFakeLibraryScanAdapter({
      roots: [rootA, rootB],
      pageLimit: 1,
      files: [
        makeRecord(rootA, "location-a", "First.flp", "First.flp"),
        makeRecord(rootB, "location-b", "BFirst.flp", "BFirst.flp"),
        makeRecord(rootB, "location-c", "BSecond.flp", "BSecond.flp"),
        makeRecord(rootB, "location-d", "BThird.flp", "BThird.flp"),
      ],
    });
    const user = userEvent.setup();
    renderLibrary(adapter);
    await screen.findByRole("heading", { name: "First.flp" });

    await chooseOption(
      userEvent.setup(),
      screen.getByLabelText("scan root"),
      rootB.id,
    );
    await screen.findByRole("heading", { name: "BFirst.flp" });
    await user.click(screen.getByRole("button", { name: "next library page" }));
    await screen.findByRole("heading", { name: "BSecond.flp" });

    adapter.completeScan(rootA.id);

    expect(screen.getByRole("heading", { name: "BSecond.flp" })).toBeTruthy();
    expect(screen.queryByText(/snapshot changed/i)).toBeNull();
  });

  it("ignores deferred responses after the adapter changes or the page unmounts", async () => {
    const first = makeDeferredAdapter([rootA]);
    const secondRoot = { ...rootA, id: "root-b" };
    const second = makeDeferredAdapter([secondRoot]);
    const view = renderLibrary(first.adapter);
    await waitFor(() => {
      expect(first.statusRequests).toHaveLength(1);
    });
    await settle(first.statusRequests[0]!, [makeStatus(rootA)]);
    await waitFor(() => {
      expect(first.pageRequests).toHaveLength(1);
    });

    view.rerender(
      <MemoryRouter>
        <LibraryPage adapter={second.adapter} />
      </MemoryRouter>,
    );
    await waitFor(() => {
      expect(second.statusRequests).toHaveLength(1);
    });
    await settle(second.statusRequests[0]!, [makeStatus(secondRoot)]);
    await waitFor(() => {
      expect(second.pageRequests).toHaveLength(1);
    });
    await settle(
      second.pageRequests[0]!.deferred,
      page(secondRoot.id, "snapshot-second", [
        makeRecord(
          secondRoot,
          "second",
          "Second adapter.flp",
          "Second adapter.flp",
        ),
      ]),
    );
    await screen.findByRole("heading", { name: "Second adapter.flp" });

    await settle(
      first.pageRequests[0]!.deferred,
      page(rootA.id, "snapshot-first", [
        makeRecord(rootA, "first", "First adapter.flp", "First adapter.flp"),
      ]),
    );
    await settle(first.statusRequests[0]!, [makeStatus(rootA)]);
    expect(
      screen.getByRole("heading", { name: "Second adapter.flp" }),
    ).toBeTruthy();
    expect(
      screen.queryByRole("heading", { name: "First adapter.flp" }),
    ).toBeNull();

    second.emit();
    await waitFor(() => {
      expect(second.pageRequests).toHaveLength(2);
      expect(second.statusRequests).toHaveLength(2);
    });
    view.unmount();
    await settle(
      second.pageRequests[1]!.deferred,
      page(secondRoot.id, "snapshot-late", []),
    );
    await settle(second.statusRequests[1]!, [makeStatus(secondRoot)]);
  });

  it("surfaces a recoverable error when a queued status carries no job ID", async () => {
    const harness = makeDeferredAdapter([rootA]);
    renderLibrary(harness.adapter);
    await waitFor(() => {
      expect(harness.statusRequests).toHaveLength(1);
    });
    await settle(harness.statusRequests[0]!, [
      makeStatus(rootA, "queued", null, null),
    ]);
    const cancel = await screen.findByRole("button", {
      name: "cancel scan Projects",
    });
    await userEvent.setup().click(cancel);

    expect(
      await screen.findByText(
        "the scan could not be cancelled safely. refresh and try again.",
      ),
    ).toBeTruthy();
    expect(document.activeElement).toBe(cancel);
  });

  it("coalesces restarts during a rapid snapshot burst instead of looping", async () => {
    const adapter = createFakeLibraryScanAdapter({
      roots: [rootA],
      pageLimit: 1,
      files: [
        makeRecord(rootA, "location-a", "First.flp", "First.flp"),
        makeRecord(rootA, "location-b", "Second.flp", "Second.flp"),
        makeRecord(rootA, "location-c", "Third.flp", "Third.flp"),
      ],
    });
    renderLibrary(adapter);
    await screen.findByRole("heading", { name: "First.flp" });
    await userEvent
      .setup()
      .click(screen.getByRole("button", { name: "next library page" }));
    await screen.findByRole("heading", { name: "Second.flp" });

    act(() => {
      adapter.completeScan(rootA.id);
      adapter.completeScan(rootA.id);
      adapter.completeScan(rootA.id);
    });

    await screen.findByRole("heading", { name: "First.flp" });
    expect(screen.getByText("page 1")).toBeTruthy();
    expect(
      screen.getByText(
        "the library results changed. pagination restarted at page 1.",
      ),
    ).toBeTruthy();

    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 500));
    });
    const requestCountAfterFirstWindow = adapter.calls.pageRequests.length;
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 500));
    });
    const stableRequestCount = adapter.calls.pageRequests.length;
    // A status refresh can request one final page reconciliation after the
    // coalesced event refresh finishes. Allow that single follow-up, then
    // require the page to remain stable through another full window.
    expect(
      stableRequestCount - requestCountAfterFirstWindow,
    ).toBeLessThanOrEqual(1);
    expect(stableRequestCount).toBeLessThan(12);
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 500));
    });
    expect(adapter.calls.pageRequests.length).toBe(stableRequestCount);
    expect(screen.getByRole("heading", { name: "First.flp" })).toBeTruthy();
    expect(screen.getByText("page 1")).toBeTruthy();
  });

  it("emits exactly one open project link per row and keeps the initiating location", async () => {
    const statuses = [makeStatus(rootA)];
    const recordPage = page(rootA.id, "snapshot-project-links", [
      {
        ...makeRecord(rootA, "loc-a", "First.flp", "First.flp"),
        projectFileId: "file-a",
      },
      {
        ...makeRecord(rootA, "loc-b", "Second.flp", "Second.flp"),
        projectFileId: "file-b",
      },
      makeRecord(rootA, "loc-c", "NoProject.flp", "NoProject.flp"),
    ]);
    const adapter: LibraryScanAdapter = {
      getConsoleState: () =>
        Promise.resolve({ enabled: true, runtimeAvailable: true }),
      getLibraryPage: () => Promise.resolve(recordPage),
      listScanStatuses: () => Promise.resolve(statuses),
      scanNow: (rootId) =>
        Promise.resolve({
          rootId,
          jobId: "static-job",
          runId: null,
          outcome: "queued" as const,
        }),
      cancelScan: (jobId) =>
        Promise.resolve({
          rootId: rootA.id,
          jobId,
          runId: null,
          outcome: "cancelled" as const,
        }),
      retryScan: (jobId) =>
        Promise.resolve({
          rootId: rootA.id,
          jobId,
          runId: null,
          outcome: "queued" as const,
        }),
      subscribe: (_listener, onStateChange) => {
        onStateChange?.("attached");
        return () => {};
      },
    };
    renderLibrary(adapter);

    const firstLink = await screen.findByRole("link", {
      name: "open project First.flp",
    });
    expect(firstLink.textContent).toBe("open project");
    expect(firstLink.getAttribute("href")).toBe(
      "/project/file-a?location=loc-a",
    );
    expect(
      screen.getAllByRole("link", { name: "open project First.flp" }),
    ).toHaveLength(1);
    expect(
      screen.getAllByRole("link", { name: "open project Second.flp" }),
    ).toHaveLength(1);
    expect(
      screen.queryByRole("link", { name: "open project NoProject.flp" }),
    ).toBeNull();
    const firstRow = screen
      .getByRole("heading", { name: "First.flp" })
      .closest("article") as HTMLElement;
    expect(
      within(firstRow)
        .getAllByRole("link")
        .filter((link) => link.textContent === "open project"),
    ).toHaveLength(1);
  });

  it("disambiguates detached-history records that share an active root name", async () => {
    const statuses = [makeStatus(rootA)];
    const recordPage = page(rootA.id, "snapshot-union", [
      makeRecord(rootA, "location-active", "Active.flp", "Active.flp"),
      {
        ...makeRecord(
          rootA,
          "location-detached",
          "Detached.flp",
          "Detached.flp",
        ),
        rootId: "root-detached-history",
        rootDisplayName: rootA.displayName,
        rootCanonicalPath: "E:\\Removed\\Projects",
      },
    ]);
    const adapter: LibraryScanAdapter = {
      getConsoleState: () =>
        Promise.resolve({ enabled: true, runtimeAvailable: true }),
      getLibraryPage: () => Promise.resolve(recordPage),
      listScanStatuses: () => Promise.resolve(statuses),
      scanNow: (rootId) =>
        Promise.resolve({
          rootId,
          jobId: "static-job",
          runId: null,
          outcome: "queued" as const,
        }),
      cancelScan: (jobId) =>
        Promise.resolve({
          rootId: rootA.id,
          jobId,
          runId: null,
          outcome: "cancelled" as const,
        }),
      retryScan: (jobId) =>
        Promise.resolve({
          rootId: rootA.id,
          jobId,
          runId: null,
          outcome: "queued" as const,
        }),
      subscribe: (_listener, onStateChange) => {
        onStateChange?.("attached");
        return () => {};
      },
    };
    renderLibrary(adapter);

    await screen.findByRole("heading", { name: "Detached.flp" });
    expect(
      recordRootFact("Projects (C:\\Synthetic\\Music\\Projects)"),
    ).toBeTruthy();
    expect(recordRootFact("Projects (E:\\Removed\\Projects)")).toBeTruthy();
  });
});
