import { act, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import axe from "axe-core";
import { describe, it, expect, vi } from "vitest";
import { ProjectSamples } from "./ProjectSamples";
import { SamplePresenceControls } from "./SamplePresenceControls";
import { createFakeLibraryScanAdapter } from "./fake";
import type { PublishedFileLocation } from "./contracts";
import type { ProjectSampleReference } from "./sampleReferences";
import type { SampleCheckResult, SampleCheckRequest } from "./samplePresence";

const samples: readonly ProjectSampleReference[] = [
  { position: 1, status: "extracted", value: "C:\\Private\\one.wav" },
  { position: 2, status: "extracted", value: "relative.wav" },
  { position: 3, status: "unavailable", value: null },
];
const record: PublishedFileLocation = {
  rootId: "root",
  locationId: "location",
  rootDisplayName: "Selected projects",
  rootCanonicalPath: "C:\\Private",
  fileName: "Example.flp",
  relativePath: "Example.flp",
  byteSize: "123",
  modifiedAt: "2026-01-02T00:00:00Z",
  presence: "present",
};
const complete: SampleCheckResult = {
  state: "complete",
  report: {
    checkedAt: 1791234567890,
    channels: [
      { position: 1, status: "present" },
      { position: 2, status: "not_found" },
      { position: 3, status: "no_saved_reference" },
    ],
  },
};
function setup(
  check = vi
    .fn<
      (
        request: SampleCheckRequest,
        samples: readonly ProjectSampleReference[],
      ) => Promise<SampleCheckResult>
    >()
    .mockResolvedValue(complete),
) {
  const adapter = {
    ...createFakeLibraryScanAdapter(),
    checkSavedSamples: check,
    cancelSampleCheck: vi.fn().mockResolvedValue({ state: "cancelled" }),
  };
  return { adapter, view: { adapter, record, snapshotId: "snapshot" } };
}
describe("explicit sample check controls", () => {
  it("opening references performs no probes; keyboard action shows time-of-check results and fixed unchecked copy", async () => {
    const { adapter, view } = setup();
    const user = userEvent.setup();
    const rendered = render(
      <ProjectSamples samples={samples} checkView={view} />,
    );
    expect(adapter.checkSavedSamples).not.toHaveBeenCalled();
    expect(screen.getByText("Selected projects")).toBeTruthy();
    const scope = screen.getByText(/absolute paths are checked as saved/);
    expect(scope.textContent).toContain(
      "relative references start in the folder containing this project file",
    );
    expect(scope.textContent).toContain(
      "which may differ from the selected folder",
    );
    expect(scope.textContent).toContain(
      "checks stay inside the selected folder: Selected projects.",
    );
    const interpretation = screen.getByText(/Fruitboard reads/);
    const compactInterpretation = interpretation.textContent?.replace(
      /\s+/g,
      " ",
    );
    expect(compactInterpretation).toContain(
      "a folder step cancelled by .. is not checked on disk.",
    );
    expect(compactInterpretation).toContain(
      "Missing\\..\\Kick.wav checks Kick.wav beside this project file",
    );
    expect(compactInterpretation).toContain(
      "without checking whether Missing exists.",
    );
    const button = screen.getByRole("button", { name: "check saved samples" });
    button.focus();
    await user.keyboard("{Enter}");
    expect(await screen.findByText(/present when checked/)).toBeTruthy();
    expect(screen.getByText(/not found at checked candidate/)).toBeTruthy();
    const checkTime = screen.getByText(/checked 3 channel references at/);
    expect(checkTime.textContent).toContain(
      new Date(complete.report.checkedAt).toLocaleString(),
    );
    expect(checkTime.textContent).toContain(
      "results describe when this check ran.",
    );
    expect(screen.getByText("C:\\Private\\one.wav")).toBeTruthy();
    expect(screen.getByText("relative.wav")).toBeTruthy();
    expect(screen.queryByRole("link")).toBeNull();
    expect(screen.queryByRole("button", { name: /open|play/i })).toBeNull();
    expect(rendered.container.querySelector("audio,video,iframe")).toBeNull();
    expect(
      screen.queryByText(/FL Studio's resolver|FL Studio will load/i),
    ).toBeNull();
    expect(
      (
        await axe.run(rendered.container, {
          rules: { "color-contrast": { enabled: false } },
        })
      ).violations,
    ).toEqual([]);
    expect(adapter.checkSavedSamples.mock.calls[0]?.[0]).not.toHaveProperty(
      "path",
    );
    await user.click(
      screen.getByRole("button", { name: "check saved samples again" }),
    );
    expect(adapter.checkSavedSamples).toHaveBeenCalledTimes(2);
    expect(adapter.checkSavedSamples.mock.calls[0]?.[0].requestId).not.toBe(
      adapter.checkSavedSamples.mock.calls[1]?.[0].requestId,
    );
  });
  it("uses candidate-safe absence wording for absolute and relative saved text", async () => {
    const absoluteReference = "C:\\Private\\missing.wav";
    const relativeReference = "Missing\\..\\Kick.wav";
    const savedSamples: readonly ProjectSampleReference[] = [
      { position: 1, status: "extracted", value: absoluteReference },
      { position: 2, status: "extracted", value: relativeReference },
    ];
    const absent: SampleCheckResult = {
      state: "complete",
      report: {
        checkedAt: 1791234567890,
        channels: [
          { position: 1, status: "not_found" },
          { position: 2, status: "not_found" },
        ],
      },
    };
    const check = vi
      .fn<
        (
          r: SampleCheckRequest,
          s: readonly ProjectSampleReference[],
        ) => Promise<SampleCheckResult>
      >()
      .mockResolvedValue(absent);
    const { view } = setup(check);
    const user = userEvent.setup();
    const rendered = render(
      <ProjectSamples samples={savedSamples} checkView={view} />,
    );
    expect(check).not.toHaveBeenCalled();
    await user.click(
      screen.getByRole("button", { name: "check saved samples" }),
    );
    expect(
      await screen.findAllByText(/not found at checked candidate/),
    ).toHaveLength(2);
    const items = screen.getAllByRole("listitem");
    expect(items).toHaveLength(2);
    expect(
      items.map(
        (item) =>
          item.querySelector(".project-samples__reference")?.textContent,
      ),
    ).toEqual([absoluteReference, relativeReference]);
    const checkTime = screen.getByText(/checked 2 channel references at/);
    expect(checkTime.textContent).toContain(
      new Date(absent.report.checkedAt).toLocaleString(),
    );
    expect(screen.queryByRole("link")).toBeNull();
    expect(screen.queryByRole("button", { name: /open|play/i })).toBeNull();
    expect(rendered.container.querySelector("audio,video,iframe")).toBeNull();
    expect(
      (
        await axe.run(rendered.container, {
          rules: { "color-contrast": { enabled: false } },
        })
      ).violations,
    ).toEqual([]);
  });
  it("cancel fences late replies and clears prior results before check-again", async () => {
    let resolve!: (result: SampleCheckResult) => void;
    const check = vi
      .fn<
        (
          r: SampleCheckRequest,
          s: readonly ProjectSampleReference[],
        ) => Promise<SampleCheckResult>
      >()
      .mockImplementationOnce(
        () =>
          new Promise((r) => {
            resolve = r;
          }),
      )
      .mockResolvedValueOnce(complete);
    const { adapter, view } = setup(check);
    const user = userEvent.setup();
    const rendered = render(
      <ProjectSamples samples={samples} checkView={view} />,
    );
    await user.click(
      screen.getByRole("button", { name: "check saved samples" }),
    );
    expect(screen.getByText(/checking saved samples/)).toBeTruthy();
    const cancel = screen.getByRole("button", { name: "cancel sample check" });
    cancel.focus();
    await user.keyboard("{Enter}");
    expect(adapter.cancelSampleCheck).toHaveBeenCalledTimes(1);
    expect(document.activeElement).toBe(
      screen.getByRole("button", { name: "check saved samples" }),
    );
    expect(screen.getByText(/sample check cancelled/)).toBeTruthy();
    await act(async () => {
      resolve(complete);
      await Promise.resolve();
    });
    expect(screen.queryByText(/present when checked/)).toBeNull();
    expect(
      (
        await axe.run(rendered.container, {
          rules: { "color-contrast": { enabled: false } },
        })
      ).violations,
    ).toEqual([]);
    await user.click(
      screen.getByRole("button", { name: "check saved samples" }),
    );
    expect(await screen.findByText(/present when checked/)).toBeTruthy();
  });
  it("navigation/snapshot/fingerprint changes cancel pending work and discard its report", async () => {
    for (const change of ["root", "snapshot", "fingerprint"]) {
      let resolve!: (result: SampleCheckResult) => void;
      const check = vi
        .fn<
          (
            r: SampleCheckRequest,
            s: readonly ProjectSampleReference[],
          ) => Promise<SampleCheckResult>
        >()
        .mockImplementation(
          () =>
            new Promise((r) => {
              resolve = r;
            }),
        );
      const { adapter, view } = setup(check);
      const user = userEvent.setup();
      const rendered = render(
        <ProjectSamples samples={samples} checkView={view} />,
      );
      await user.click(
        screen.getByRole("button", { name: "check saved samples" }),
      );
      const next = {
        ...view,
        snapshotId: change === "snapshot" ? "new-snapshot" : view.snapshotId,
        record: {
          ...record,
          rootId: change === "root" ? "other-root" : record.rootId,
          byteSize: change === "fingerprint" ? "124" : record.byteSize,
        },
      };
      rendered.rerender(<ProjectSamples samples={samples} checkView={next} />);
      await act(async () => {
        resolve(complete);
        await Promise.resolve();
      });
      expect(adapter.cancelSampleCheck).toHaveBeenCalledTimes(1);
      expect(screen.queryByText(/present when checked/)).toBeNull();
      rendered.unmount();
    }
  });
  it("successful report also disappears when its source context changes", async () => {
    const { view } = setup();
    const user = userEvent.setup();
    const rendered = render(
      <ProjectSamples samples={samples} checkView={view} />,
    );
    await user.click(
      screen.getByRole("button", { name: "check saved samples" }),
    );
    await screen.findByText(/present when checked/);
    rendered.rerender(
      <ProjectSamples
        samples={samples}
        checkView={{ ...view, snapshotId: "new-snapshot" }}
      />,
    );
    expect(screen.queryByText(/present when checked/)).toBeNull();
  });
  it.each(["busy", "stale", "deadline", "disabled"] as const)(
    "shows a fixed %s state with no absence claim",
    async (state) => {
      const check = vi
        .fn<
          (
            r: SampleCheckRequest,
            s: readonly ProjectSampleReference[],
          ) => Promise<SampleCheckResult>
        >()
        .mockResolvedValue({ state });
      const { view } = setup(check);
      const user = userEvent.setup();
      const rendered = render(
        <ProjectSamples samples={samples} checkView={view} />,
      );
      await user.click(
        screen.getByRole("button", { name: "check saved samples" }),
      );
      await waitFor(() => expect(check).toHaveBeenCalled());
      expect(screen.queryByText(/not found at checked candidate/)).toBeNull();
      expect(
        (
          await axe.run(rendered.container, {
            rules: { "color-contrast": { enabled: false } },
          })
        ).violations,
      ).toEqual([]);
    },
  );
  it("errors never display private transport diagnostics", async () => {
    const check = vi
      .fn<
        (
          r: SampleCheckRequest,
          s: readonly ProjectSampleReference[],
        ) => Promise<SampleCheckResult>
      >()
      .mockRejectedValue(new Error("private OS diagnostic"));
    const { view } = setup(check);
    const user = userEvent.setup();
    render(<ProjectSamples samples={samples} checkView={view} />);
    await user.click(
      screen.getByRole("button", { name: "check saved samples" }),
    );
    await waitFor(() =>
      expect(screen.getByRole("alert")).toHaveProperty(
        "textContent",
        "samples could not be checked safely. try again.",
      ),
    );
    expect(screen.queryByText(/private OS diagnostic/)).toBeNull();
  });
  it("keeps separate live regions and focus through delayed failure, retry and success", async () => {
    let reject!: (error: Error) => void;
    let resolve!: (result: SampleCheckResult) => void;
    const check = vi
      .fn<
        (
          request: SampleCheckRequest,
          references: readonly ProjectSampleReference[],
        ) => Promise<SampleCheckResult>
      >()
      .mockImplementationOnce(
        () =>
          new Promise((_, fail) => {
            reject = fail;
          }),
      )
      .mockImplementationOnce(
        () =>
          new Promise((done) => {
            resolve = done;
          }),
      );
    const { view } = setup(check);
    const user = userEvent.setup();
    const rendered = render(
      <ProjectSamples samples={samples} checkView={view} />,
    );
    const controls = rendered.container.querySelector(".sample-presence")!;
    const status = controls.querySelector('[role="status"]')!;
    const alert = controls.querySelector('[role="alert"]')!;
    const button = screen.getByRole("button", { name: "check saved samples" });
    expect(status.textContent).toBe("");
    expect(alert.textContent).toBe("");
    await user.click(button);
    expect(document.activeElement).toBe(button);
    expect(button.getAttribute("aria-disabled")).toBe("true");
    await user.click(button);
    expect(check).toHaveBeenCalledTimes(1);
    expect(status.textContent).toContain("checking saved samples");
    await act(async () => {
      reject(new Error("private"));
      await Promise.resolve();
    });
    expect(document.activeElement).toBe(button);
    expect(status.textContent).toBe("");
    expect(alert.textContent).toContain("could not be checked safely");
    await user.click(button);
    expect(alert.textContent).toBe("");
    const cancel = screen.getByRole("button", { name: "cancel sample check" });
    cancel.focus();
    await act(async () => {
      resolve(complete);
      await Promise.resolve();
    });
    expect(document.activeElement).toBe(button);
    expect(status.textContent).toContain("checked 3 channel references");
    expect(controls.querySelector('[role="status"]')).toBe(status);
    expect(controls.querySelector('[role="alert"]')).toBe(alert);
  });
  it("does not steal focus after leaving a pending sample check", async () => {
    let resolve!: (result: SampleCheckResult) => void;
    const check = vi
      .fn<
        (
          request: SampleCheckRequest,
          references: readonly ProjectSampleReference[],
        ) => Promise<SampleCheckResult>
      >()
      .mockImplementation(
        () =>
          new Promise((done) => {
            resolve = done;
          }),
      );
    const { view } = setup(check);
    const user = userEvent.setup();
    render(
      <>
        <ProjectSamples samples={samples} checkView={view} />
        <button>elsewhere</button>
      </>,
    );
    await user.click(
      screen.getByRole("button", { name: "check saved samples" }),
    );
    screen.getByRole("button", { name: "cancel sample check" }).focus();
    await user.tab();
    const elsewhere = screen.getByRole("button", { name: "elsewhere" });
    expect(document.activeElement).toBe(elsewhere);
    await act(async () => {
      resolve(complete);
      await Promise.resolve();
    });
    expect(document.activeElement).toBe(elsewhere);
  });
  it("associates unique visible reasons with unavailable instances", () => {
    const props = {
      state: { state: "idle" as const },
      canCheck: false,
      available: true,
      folder: "Projects",
      onCheck: vi.fn(),
      onCancel: vi.fn(),
    };
    render(
      <>
        <SamplePresenceControls {...props} />
        <SamplePresenceControls {...props} available={false} />
      </>,
    );
    const buttons = screen.getAllByRole("button", {
      name: "check saved samples",
    });
    const first = buttons[0]!.getAttribute("aria-describedby")!;
    const second = buttons[1]!.getAttribute("aria-describedby")!;
    expect(first).not.toBe(second);
    expect(document.getElementById(first)?.textContent).toContain(
      "present project and at least one saved sample reference",
    );
    expect(document.getElementById(second)?.textContent).toContain(
      "unavailable in this version",
    );
  });
});
