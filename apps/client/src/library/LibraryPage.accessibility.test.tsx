import { chooseOption } from "../test/chooseOption";
import { MemoryRouter } from "react-router";
import { act, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import axe from "axe-core";
import { describe, expect, it, vi } from "vitest";
import type { ScanRoot } from "../platform/contracts";
import { createFakeBoardAdapter } from "../board/fake";
import { createFakeLibraryScanAdapter } from "./fake";
import { LibraryPage } from "./LibraryPage";
import { LibraryAdapterError } from "./contracts";
import type { PublishedFileLocation } from "./contracts";

const root: ScanRoot = {
  id: "root-a11y",
  displayName: "Accessible Projects",
  canonicalPath: "C:\\Synthetic\\Accessible",
  mode: "localNtfs",
  enabled: true,
  availability: "available",
  lastErrorCode: null,
  mediaReadGranted: false,
  mediaReadGrantedAtMs: null,
};

const sibling: ScanRoot = {
  id: "root-a11y-sibling",
  displayName: "Accessible Projects",
  canonicalPath: "D:\\Synthetic\\Accessible",
  mode: "localNtfs",
  enabled: true,
  availability: "available",
  lastErrorCode: null,
  mediaReadGranted: false,
  mediaReadGrantedAtMs: null,
};

const record: PublishedFileLocation = {
  locationId: "location-a11y",
  rootId: root.id,
  rootDisplayName: root.displayName,
  rootCanonicalPath: root.canonicalPath,
  fileName: "Accessible.flp",
  relativePath: "Nested\\Accessible.flp",
  byteSize: "2048",
  modifiedAt: "2026-02-03T04:05:06.123456789Z",
  presence: "present",
};

function renderLibrary(
  adapter: ReturnType<typeof createFakeLibraryScanAdapter>,
) {
  return render(
    <MemoryRouter>
      <LibraryPage adapter={adapter} />
    </MemoryRouter>,
  );
}

async function auditStableDom(container: HTMLElement): Promise<axe.AxeResults> {
  // act can flush a queued refresh before it returns. Discard an audit only
  // when its DOM changed; never retry a violation from an unchanged view.
  for (let attempt = 0; attempt < 3; attempt += 1) {
    let changed = false;
    const observer = new MutationObserver(() => {
      changed = true;
    });
    observer.observe(container, {
      subtree: true,
      childList: true,
      characterData: true,
      attributes: true,
    });
    try {
      let results!: axe.AxeResults;
      await act(async () => {
        results = await axe.run(container, {
          rules: { "color-contrast": { enabled: false } },
        });
      });
      if (!changed && observer.takeRecords().length === 0) return results;
    } finally {
      observer.disconnect();
    }
  }
  throw new Error("The accessibility audit never reached an unchanged DOM.");
}

async function expectNoViolations(container: HTMLElement) {
  const results = await auditStableDom(container);
  expect(
    results.violations.map(({ id, nodes }) => ({
      id,
      targets: nodes.map((node) => node.target),
    })),
  ).toEqual([]);
  // "Needs review" (`incomplete`) results can hide real defects — for
  // example `aria-prohibited-attr` when the element has descendant text —
  // so they are triaged here instead of silently ignored.
  expect(
    results.incomplete.map(({ id, nodes }) => ({
      id,
      targets: nodes.map((node) => node.target),
    })),
  ).toEqual([]);
}

describe("Librarypage accessibility", () => {
  it("announces scan transitions by root without announcing counter updates and clears on root switch", async () => {
    const adapter = createFakeLibraryScanAdapter({
      roots: [root, sibling],
      files: [record],
      progressAfterMs: null,
    });
    const user = userEvent.setup();
    const view = renderLibrary(adapter);
    await screen.findByRole("heading", { name: "Accessible.flp" });
    const polite = view.container.querySelector<HTMLElement>(
      ".library-scan-announcement",
    )!;
    const urgent = view.container.querySelector<HTMLElement>(
      ".library-scan-alert",
    )!;
    expect(polite.textContent).toBe("");
    expect(urgent.textContent).toBe("");
    await user.click(
      screen.getByRole("button", { name: /scan now Accessible Projects.*C:/ }),
    );
    await waitFor(() => expect(polite.textContent).toContain("queued"));
    expect(polite.textContent).toContain(root.canonicalPath);
    act(() => adapter.advanceRun(root.id));
    await waitFor(() => expect(polite.textContent).toContain("running"));
    const running = polite.textContent;
    act(() =>
      adapter.updateProgress(root.id, {
        filesObserved: 23,
        directoriesVisited: 2,
        totalFiles: 42,
      }),
    );
    await waitFor(() =>
      expect(
        screen.getByRole("img", { name: "scan progress 23 of 42 files" }),
      ).toBeTruthy(),
    );
    expect(polite.textContent).toBe(running);
    act(() => adapter.failScan(root.id, "access_denied"));
    await waitFor(() => expect(urgent.textContent).toContain("failed"));
    expect(urgent.textContent).toContain(root.canonicalPath);
    await user.click(
      screen.getByRole("button", {
        name: /retry scan Accessible Projects.*C:/,
      }),
    );
    await waitFor(() => expect(polite.textContent).toContain("queued"));
    act(() => adapter.interruptScan(root.id));
    await waitFor(() => expect(urgent.textContent).toContain("interrupted"));
    await chooseOption(user, screen.getByLabelText("scan root"), sibling.id);
    await waitFor(() => expect(urgent.textContent).toBe(""));
    expect(polite.textContent).toBe("");
    await user.click(
      screen.getByRole("button", { name: /scan now Accessible Projects.*D:/ }),
    );
    await waitFor(() =>
      expect(polite.textContent).toContain(sibling.canonicalPath),
    );
    act(() => adapter.completeScan(sibling.id));
    await waitFor(() => expect(polite.textContent).toContain("completed"));
    await user.click(
      screen.getByRole("button", { name: /scan now Accessible Projects.*D:/ }),
    );
    await waitFor(() => expect(polite.textContent).toContain("queued"));
    await user.click(
      screen.getByRole("button", {
        name: /cancel scan Accessible Projects.*D:/,
      }),
    );
    await waitFor(() => expect(polite.textContent).toContain("cancelled"));
  });

  it("announces a stopped worker and associates the disabled scan reason", async () => {
    const fake = createFakeLibraryScanAdapter({
      roots: [root],
      files: [record],
    });
    const adapter = {
      ...fake,
      getConsoleState: () =>
        Promise.resolve({ enabled: true, runtimeAvailable: false }),
    };
    const view = renderLibrary(adapter);
    const scan = await screen.findByRole("button", {
      name: "scan now Accessible Projects",
    });
    await waitFor(() =>
      expect((scan as HTMLButtonElement).disabled).toBe(true),
    );
    expect(
      document.getElementById(scan.getAttribute("aria-describedby")!)
        ?.textContent,
    ).toContain("restart Fruitboard");
    expect(
      view.container.querySelector(".library-scan-status-alert")?.textContent,
    ).toContain("scanning has stopped");
  });

  it("announces a status read error in the persistent alert", async () => {
    const fake = createFakeLibraryScanAdapter({
      roots: [root],
      files: [record],
    });
    const adapter = {
      ...fake,
      listScanStatuses: () => Promise.reject(new Error("offline")),
    };
    const view = renderLibrary(adapter);
    await screen.findByRole("button", { name: "retry status" });
    expect(
      view.container.querySelector(".library-scan-status-alert")?.textContent,
    ).toContain("scan status is unavailable");
  });

  it("connects each disabled scan control to its own visible explanation", async () => {
    const disabled = { ...root, enabled: false };
    const disabledSibling = { ...sibling, enabled: false };
    const adapter = createFakeLibraryScanAdapter({
      roots: [disabled, disabledSibling],
      files: [record],
    });
    renderLibrary(adapter);
    const selected = await screen.findByRole("button", {
      name: /scan now Accessible Projects.*C:/,
    });
    const other = screen.getByRole("button", {
      name: /scan now Accessible Projects.*D:/,
    });
    const firstId = selected.getAttribute("aria-describedby");
    const secondId = other.getAttribute("aria-describedby");
    expect(firstId).toBeTruthy();
    expect(secondId).toBeTruthy();
    expect(firstId).not.toBe(secondId);
    for (const id of [firstId, secondId]) {
      expect(document.getElementById(id!)?.textContent).toContain(
        "enable this root in preferences",
      );
    }
    expect((selected as HTMLButtonElement).disabled).toBe(true);
    expect((other as HTMLButtonElement).disabled).toBe(true);
  });

  it("keeps the device inventory and its inline clear confirmation accessible without a project root", async () => {
    const adapter = createFakeLibraryScanAdapter({ roots: [], files: [] });
    const view = render(
      <MemoryRouter initialEntries={["/library?view=plugins"]}>
        <LibraryPage adapter={adapter} />
      </MemoryRouter>,
    );
    await screen.findByRole("heading", { name: "On this device" });
    const clear = await screen.findByRole("button", {
      name: "Clear inventory",
    });
    await waitFor(() =>
      expect((clear as HTMLButtonElement).disabled).toBe(false),
    );
    await expectNoViolations(view.container);

    clear.focus();
    expect(document.activeElement).toBe(clear);
    await userEvent.keyboard("{Enter}");
    const confirmation =
      "Clear inventory and refresh history? Your search folders, plugin files and saved references will stay.";
    expect(screen.getByText(confirmation)).toBeTruthy();
    const cancel = screen.getByRole("button", { name: "Cancel" });
    await waitFor(() => expect(document.activeElement).toBe(cancel));
    await expectNoViolations(view.container);

    await userEvent.keyboard("{Escape}");
    await waitFor(() => expect(document.activeElement).toBe(clear));
    expect(screen.queryByText(confirmation)).toBeNull();
    expect(adapter.calls.inventoryClears).toBe(0);
    expect(adapter.calls.inventoryRefreshes).toBe(0);
  });

  it("rechecks an audit crossed by a DOM transition", async () => {
    const view = render(
      <section>
        <h1>Library audit control</h1>
        <h3>Transitioning heading</h3>
      </section>,
    );
    const run = vi.spyOn(axe, "run");
    try {
      const audit = expectNoViolations(view.container);
      queueMicrotask(() => {
        const heading = document.createElement("h2");
        heading.textContent = "Settled heading";
        view.container.querySelector("h3")!.replaceWith(heading);
      });
      await audit;
      expect(run).toHaveBeenCalledTimes(2);
    } finally {
      run.mockRestore();
    }
  });

  it("rejects a stable heading-order violation without retrying it", async () => {
    const view = render(
      <section>
        <h1>Library audit control</h1>
        <h3>Skipped heading level</h3>
      </section>,
    );
    const run = vi.spyOn(axe, "run");
    try {
      await expect(expectNoViolations(view.container)).rejects.toThrow(
        /heading-order/,
      );
      expect(run).toHaveBeenCalledTimes(1);
    } finally {
      run.mockRestore();
    }
  });

  it("exposes recovery history without taking focus from current scan controls", async () => {
    const adapter = createFakeLibraryScanAdapter({
      roots: [root],
      files: [record],
    });
    const view = renderLibrary(adapter);
    await screen.findByRole("heading", { name: "Accessible.flp" });
    await adapter.scanNow(root.id);
    adapter.advanceRun(root.id);
    adapter.interruptScan(root.id);
    await screen.findByText("interrupted");
    await adapter.scanNow(root.id);
    await screen.findByText("queued");
    const cancel = screen.getByRole("button", {
      name: "cancel scan Accessible Projects",
    });
    cancel.focus();
    await expectNoViolations(view.container);
    adapter.advanceRun(root.id);
    await screen.findByText("running");
    expect(document.activeElement).toBe(cancel);
    expect(screen.getByText("last finished attempt")).toBeTruthy();
    await expectNoViolations(view.container);
  });

  it("has no automated violations in queued, running, cancelled, retry, and unavailable states", async () => {
    const user = userEvent.setup();
    const adapter = createFakeLibraryScanAdapter({
      roots: [root],
      files: [record],
    });
    const view = renderLibrary(adapter);
    await screen.findByRole("heading", { name: "Accessible.flp" });
    await expectNoViolations(view.container);

    await user.click(
      screen.getByRole("button", { name: "scan now Accessible Projects" }),
    );
    await screen.findByText("queued");
    await expectNoViolations(view.container);
    await screen.findByRole("button", {
      name: "cancel scan Accessible Projects",
    });
    adapter.advanceRun(root.id);
    await screen.findByText("running");
    await expectNoViolations(view.container);

    await user.click(
      screen.getByRole("button", { name: "cancel scan Accessible Projects" }),
    );
    await screen.findByText("cancelled");
    await expectNoViolations(view.container);
    await user.click(
      screen.getByRole("button", { name: "scan now Accessible Projects" }),
    );
    await screen.findByText("queued");
    await expectNoViolations(view.container);
    view.unmount();

    const unavailable = createFakeLibraryScanAdapter({
      roots: [{ ...root, availability: "unavailable" }],
    });
    const unavailableView = renderLibrary(unavailable);
    await screen.findByRole("heading", { name: "a scan root is unavailable" });
    await expectNoViolations(unavailableView.container);
    unavailableView.unmount();
  });

  it("keeps keyboard activation and focus through queue, cancel, and retry", async () => {
    const user = userEvent.setup();
    const adapter = createFakeLibraryScanAdapter({
      roots: [root],
      files: [record],
    });
    renderLibrary(adapter);
    await screen.findByRole("heading", { name: "Accessible.flp" });

    const scan = screen.getByRole("button", {
      name: "scan now Accessible Projects",
    });
    scan.focus();
    await user.keyboard("{Enter}");
    await screen.findByText("queued");
    const cancel = screen.getByRole("button", {
      name: "cancel scan Accessible Projects",
    });
    await waitFor(() => expect(document.activeElement).toBe(cancel));

    await user.keyboard("{Enter}");
    await screen.findByText("cancelled");
    const scanAgain = screen.getByRole("button", {
      name: "scan now Accessible Projects",
    });
    await waitFor(() => expect(document.activeElement).toBe(scanAgain));

    await user.keyboard("{Enter}");
    await screen.findByText("queued");
    await waitFor(() =>
      expect(document.activeElement).toBe(
        screen.getByRole("button", {
          name: "cancel scan Accessible Projects",
        }),
      ),
    );
  });

  it("keeps the per-root selector keyboard operable and disambiguates duplicates", async () => {
    const user = userEvent.setup();
    const siblingRecord: PublishedFileLocation = {
      ...record,
      locationId: "location-a11y-sibling",
      rootId: sibling.id,
      rootDisplayName: sibling.displayName,
      rootCanonicalPath: sibling.canonicalPath,
      fileName: "Sibling.flp",
      relativePath: "Sibling.flp",
    };
    const adapter = createFakeLibraryScanAdapter({
      roots: [root, sibling],
      files: [record, siblingRecord],
    });
    const view = renderLibrary(adapter);
    await screen.findByRole("heading", { name: "Accessible.flp" });
    await expectNoViolations(view.container);

    const selector = screen.getByLabelText("scan root");
    await userEvent.click(selector);
    const options = screen.getAllByRole("option");
    expect(options.map((option) => option.textContent)).toEqual([
      "Accessible Projects (C:\\Synthetic\\Accessible)",
      "Accessible Projects (D:\\Synthetic\\Accessible)",
    ]);

    selector.focus();
    await chooseOption(user, selector, sibling.id);
    await screen.findByRole("heading", { name: "Sibling.flp" });
    expect(
      screen.queryByRole("heading", { name: "Accessible.flp" }),
    ).toBeNull();
    await expectNoViolations(view.container);
    expect(document.activeElement).toBe(selector);
  });

  it("keeps refreshed per-root pagination accessible after a snapshot restart", async () => {
    const secondRecord = {
      ...record,
      locationId: "location-a11y-second",
      fileName: "Second accessible.flp",
      relativePath: "Second accessible.flp",
    };
    const thirdRecord = {
      ...record,
      locationId: "location-a11y-third",
      fileName: "Third accessible.flp",
      relativePath: "Third accessible.flp",
    };
    const adapter = createFakeLibraryScanAdapter({
      roots: [root],
      files: [record, secondRecord, thirdRecord],
      pageLimit: 1,
    });
    const user = userEvent.setup();
    const view = renderLibrary(adapter);
    await screen.findByRole("heading", { name: "Accessible.flp" });
    const originalStatuses = Array.from(
      view.container.querySelectorAll('[role="status"][aria-atomic="true"]'),
    );
    await expectNoViolations(view.container);

    await user.click(screen.getByRole("button", { name: "next library page" }));
    await screen.findByRole("heading", { name: "Second accessible.flp" });
    await expectNoViolations(view.container);

    adapter.completeScan(root.id);
    await screen.findByRole("heading", { name: "Accessible.flp" });
    const notice = await screen.findByText(
      "the library results changed. pagination restarted at page 1.",
    );
    expect(originalStatuses).toContain(notice);
    // The scan refresh also restores keyboard focus asynchronously. Audit the
    // completed transition rather than a document still being replaced.
    await waitFor(() =>
      expect(document.activeElement).toBe(
        screen.getByRole("heading", { name: "project files" }),
      ),
    );
    await expectNoViolations(view.container);
    // The audit can release a queued follow-up read. Check its final ready view too.
    await screen.findByRole("heading", { name: "Accessible.flp" });
    await expectNoViolations(view.container);
  });

  it("announces an initial status failure once through the persistent panel alert", async () => {
    const adapter = createFakeLibraryScanAdapter({
      roots: [root],
      files: [record],
    });
    adapter.setStatusError("unavailable");
    const view = renderLibrary(adapter);
    await screen.findByRole("button", { name: "retry status" });

    const sentence =
      "scan status is unavailable. committed library results are unchanged.";
    const statusAlert = view.container.querySelector(
      ".library-scan-status-alert",
    );
    expect(statusAlert?.textContent).toContain(sentence);
    expect(screen.getAllByText(sentence)).toHaveLength(1);
    expect(
      view.container.querySelector(".library-scan-alert")?.textContent,
    ).toBe("");
  });

  it("announces a status refresh failure once and clears the same region on recovery", async () => {
    const adapter = createFakeLibraryScanAdapter({
      roots: [root],
      files: [record],
    });
    const view = renderLibrary(adapter);
    await screen.findByRole("heading", { name: "Accessible.flp" });
    const statusAlert = view.container.querySelector(
      ".library-scan-status-alert",
    );
    expect(statusAlert).not.toBeNull();

    adapter.setStatusError("unavailable");
    act(() => adapter.setRootAvailability(root.id, "available"));
    const sentence =
      "scan status could not be refreshed. the last known status is shown.";
    await waitFor(() => expect(screen.getAllByText(sentence)).toHaveLength(1));
    expect(view.container.querySelector(".library-scan-status-alert")).toBe(
      statusAlert,
    );
    expect(statusAlert?.textContent).toContain(sentence);
    expect(
      view.container.querySelector(".library-scan-alert")?.textContent,
    ).toBe("");

    adapter.setStatusError(null);
    act(() => adapter.setRootAvailability(root.id, "available"));
    await waitFor(() => expect(statusAlert?.textContent).toBe(""));
  });

  it("announces a page refresh failure once through its persistent inline region", async () => {
    const user = userEvent.setup();
    const adapter = createFakeLibraryScanAdapter({
      roots: [root],
      files: [record],
    });
    const view = renderLibrary(adapter);
    await screen.findByRole("heading", { name: "Accessible.flp" });

    await user.click(
      screen.getByRole("button", { name: "scan now Accessible Projects" }),
    );
    adapter.advanceRun(root.id);
    adapter.setPageError("unavailable");
    adapter.completeScan(root.id);

    const sentence =
      "the latest committed page could not be refreshed. previous results remain unchanged.";
    await waitFor(() => expect(screen.getAllByText(sentence)).toHaveLength(1));
    expect(
      view.container.querySelector(".library-scan-alert")?.textContent,
    ).not.toContain(sentence);
  });

  it("announces a stopped worker once", async () => {
    const fake = createFakeLibraryScanAdapter({
      roots: [root],
      files: [record],
    });
    const adapter = {
      ...fake,
      getConsoleState: () =>
        Promise.resolve({ enabled: true, runtimeAvailable: false }),
    };
    renderLibrary(adapter);
    const scan = await screen.findByRole("button", {
      name: "scan now Accessible Projects",
    });
    await waitFor(() =>
      expect((scan as HTMLButtonElement).disabled).toBe(true),
    );
    const sentence =
      "scanning has stopped in this session. restart Fruitboard to continue. your saved library results are still available.";
    await waitFor(() => expect(screen.getAllByText(sentence)).toHaveLength(1));
  });

  it("announces an archive failure once through its persistent alert", async () => {
    const user = userEvent.setup();
    const adapter = createFakeLibraryScanAdapter({
      roots: [root],
      files: [{ ...record, projectFileId: "project-a11y" }],
    });
    const boardAdapter = {
      ...createFakeBoardAdapter(),
      setProjectArchived: () => Promise.reject(new Error("archive failed")),
    };
    render(
      <MemoryRouter>
        <LibraryPage adapter={adapter} boardAdapter={boardAdapter} />
      </MemoryRouter>,
    );
    await screen.findByRole("heading", { name: "Accessible.flp" });
    await user.click(
      screen.getByRole("button", { name: "Archive project Accessible.flp" }),
    );
    const sentence = "Could not archive the project. Try again.";
    expect(await screen.findAllByText(sentence)).toHaveLength(1);
  });

  it("does not compose the stale-results banner into a status region", async () => {
    const user = userEvent.setup();
    const adapter = createFakeLibraryScanAdapter({
      roots: [root],
      files: [record],
    });
    renderLibrary(adapter);
    await screen.findByRole("heading", { name: "Accessible.flp" });
    await user.click(
      screen.getByRole("button", { name: "scan now Accessible Projects" }),
    );
    adapter.advanceRun(root.id);
    await user.click(
      screen.getByRole("button", { name: "cancel scan Accessible Projects" }),
    );
    expect(
      await screen.findByText("showing previous committed results"),
    ).toBeTruthy();
    for (const region of screen.getAllByRole("status")) {
      expect(region.textContent).not.toContain(
        "the current scan is not authoritative yet",
      );
    }
    expect(
      screen.getAllByText(/the current scan is not authoritative yet/),
    ).toHaveLength(1);
  });

  it("announces scan action progress and failure once through the panel regions", async () => {
    const fake = createFakeLibraryScanAdapter({
      roots: [root],
      files: [record],
    });
    let rejectScan!: (error: Error) => void;
    const gate = new Promise<never>((_resolve, reject) => {
      rejectScan = reject;
    });
    const adapter = { ...fake, scanNow: () => gate };
    const view = renderLibrary(adapter);
    await screen.findByRole("heading", { name: "Accessible.flp" });
    const user = userEvent.setup();
    await user.click(
      screen.getByRole("button", { name: "scan now Accessible Projects" }),
    );
    const working = "queueing a scan for Accessible Projects…";
    await waitFor(() => expect(screen.getAllByText(working)).toHaveLength(1));
    expect(
      view.container.querySelector(".library-scan-announcement")?.textContent,
    ).toBe("");

    await act(async () => {
      rejectScan(new LibraryAdapterError("access_denied"));
      await Promise.resolve();
    });
    const sentence =
      "the folder could not be read. previous committed results were kept.";
    expect(await screen.findAllByText(sentence)).toHaveLength(1);
    const actionAlert = view.container.querySelector(
      ".library-scan-action-alert",
    );
    expect(actionAlert?.textContent).toContain(sentence);
    expect(
      view.container.querySelector(".library-scan-alert")?.textContent,
    ).toBe("");
  });
});
