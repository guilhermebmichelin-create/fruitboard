import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import axe from "axe-core";
import { describe, expect, it, vi } from "vitest";
import { ProjectDetailsPanel } from "./ProjectDetailsPanel";
import { createFakeLibraryScanAdapter } from "./fake";
import { identity, savedDetails } from "./projectDetails.fixture";
import { sequenceDetails } from "./noteSequences.fixture";
import {
  LibraryAdapterError,
  type LibraryScanAdapter,
  type PublishedFileLocation,
} from "./contracts";
import type { ProjectDetails } from "./projectDetails";
import { MemoryRouter } from "react-router";
import { LibraryPage } from "./LibraryPage";
import type { ScanRoot } from "../platform/contracts";
import { ANALYSIS_LABELS, type ProjectAnalysis } from "./projectAnalysis";

const record: PublishedFileLocation = {
  ...identity,
  rootDisplayName: "Projects",
  rootCanonicalPath: "C:\\Synthetic",
  fileName: "Example.flp",
  relativePath: "Example.flp",
  byteSize: "1024",
  modifiedAt: "2026-01-02T00:00:00Z",
  presence: "present",
};

describe("project details panel", () => {
  it("renders saved facts without analysis support and keeps unsupported sections visible", async () => {
    const user = userEvent.setup();
    const details = {
      ...savedDetails(),
      facts: savedDetails().facts.map((fact) =>
        fact.key === "baseTempoBpm" ? { ...fact, value: "110" } : fact,
      ),
      patterns: { state: "unsupported" as const, reason: "not_saved" as const },
      mixerInserts: {
        state: "unsupported" as const,
        reason: "not_saved" as const,
      },
    };
    delete details.analysis;
    delete details.analysisRequest;
    const adapter = {
      ...createFakeLibraryScanAdapter(),
      getProjectDetails: vi.fn().mockResolvedValue(details),
    };

    render(<ProjectDetailsPanel record={record} adapter={adapter} />);
    await user.click(
      screen.getByRole("button", { name: "project details Example.flp" }),
    );

    await screen.findByText("110 BPM");
    expect(screen.getByText("Fixture Synth A")).toBeTruthy();
    expect(
      screen.getByText(
        "pattern details were not saved with this result. a new analysis is needed to add them.",
      ),
    ).toBeTruthy();
    expect(
      screen.getByText(
        "mixer details were not saved in this result. run a new analysis to read them.",
      ),
    ).toBeTruthy();
    expect(
      screen.queryByRole("group", { name: "last reported project analysis" }),
    ).toBeNull();
  });

  it("keeps two expanded records distinct in landmark and heading navigation", async () => {
    const user = userEvent.setup();
    const second = {
      ...record,
      locationId: "location-second",
      fileName: "Second.flp",
      relativePath: "Second.flp",
    };
    const adapter = {
      ...createFakeLibraryScanAdapter(),
      getProjectDetails: vi.fn(
        (requested: Pick<PublishedFileLocation, "rootId" | "locationId">) =>
          Promise.resolve({
            ...sequenceDetails(3),
            rootId: requested.rootId,
            locationId: requested.locationId,
          }),
      ),
    };
    render(
      <>
        <ProjectDetailsPanel record={record} adapter={adapter} />
        <ProjectDetailsPanel record={second} adapter={adapter} />
      </>,
    );
    await user.click(
      screen.getByRole("button", { name: "project details Example.flp" }),
    );
    await user.click(
      screen.getByRole("button", { name: "project details Second.flp" }),
    );
    const first = await screen.findByRole("region", {
      name: "saved project details Example.flp",
    });
    const other = await screen.findByRole("region", {
      name: "saved project details Second.flp",
    });
    await within(first).findByRole("heading", { name: "saved patterns" });
    await within(other).findByRole("heading", { name: "saved patterns" });
    for (const section of [first, other]) {
      await user.click(
        within(section).getByText("saved note sequence for pattern 1"),
      );
      expect(
        within(section).getByRole("heading", {
          name: "pattern 1, channel 1 - NoteOne note records",
        }),
      ).toBeTruthy();
      expect(within(section).queryAllByRole("region")).toHaveLength(0);
    }
    expect(screen.getAllByRole("region")).toHaveLength(2);
  });
  it("shows the detected unverified build and removes it while refreshing or losing source authority", async () => {
    const user = userEvent.setup();
    let finish!: (details: ProjectDetails) => void;
    const unsupported: ProjectDetails = {
      ...identity,
      state: "no_current",
      analysis: {
        state: "unsupported",
        attempts: 1,
        reason: "unsupported_version",
        savedVersion: "25.2.4.4960",
      },
    };
    const read = vi
      .fn()
      .mockResolvedValueOnce(unsupported)
      .mockImplementationOnce(
        () =>
          new Promise<ProjectDetails>((resolve) => {
            finish = resolve;
          }),
      );
    const adapter = {
      ...createFakeLibraryScanAdapter(),
      getProjectDetails: read,
      requestProjectAnalysis: vi.fn(),
    };
    const { rerender } = render(
      <ProjectDetailsPanel record={record} adapter={adapter} />,
    );
    await user.click(
      screen.getByRole("button", { name: "project details Example.flp" }),
    );
    await screen.findByText("25.2.4.4960");
    expect(screen.getByText(/does not establish/).textContent).toContain(
      "damaged",
    );
    expect((await axe.run(document.body)).violations).toEqual([]);
    await user.click(
      screen.getByRole("button", { name: "refresh details Example.flp" }),
    );
    expect(screen.queryByText("25.2.4.4960")).toBeNull();
    await act(async () => {
      finish(unsupported);
      await Promise.resolve();
    });
    await screen.findByText("25.2.4.4960");
    rerender(
      <ProjectDetailsPanel
        record={record}
        adapter={adapter}
        sourceEligible={false}
      />,
    );
    await waitFor(() => expect(screen.queryByText("25.2.4.4960")).toBeNull());
    expect(adapter.requestProjectAnalysis).not.toHaveBeenCalled();
  });
  it("marks promoted unverified partials with a warning and per-field badges", async () => {
    const user = userEvent.setup();
    const base = savedDetails();
    const promoted: ProjectDetails = {
      ...base,
      outcome: "partial",
      warnings: ["unverified_build"],
      provenance: {
        state: "unverified-partial",
        savedEra: "FL2026",
        warning: "UNVERIFIED_SAVED_BUILD",
        profileBuild: "26.1.0.5530",
      },
      facts: base.facts.map((fact) => ({
        ...fact,
        value: fact.key === "savedVersion" ? "26.1.1.5547" : fact.value,
        provenance: "partial" as const,
      })),
      channels: base.channels.map((channel) => ({
        ...channel,
        name: { ...channel.name, provenance: "partial" as const },
        instrument: {
          ...channel.instrument,
          provenance:
            channel.instrument.value === null ? "unverified" : "partial",
        },
      })),
    };
    const adapter = {
      ...createFakeLibraryScanAdapter(),
      getProjectDetails: vi.fn().mockResolvedValue(promoted),
      requestProjectAnalysis: vi.fn(),
    };
    render(<ProjectDetailsPanel record={record} adapter={adapter} />);
    await user.click(
      screen.getByRole("button", { name: "project details Example.flp" }),
    );
    await screen.findByText(/unverified FL Studio build/);
    await screen.findByText(/era FL2026/);
    expect(screen.getAllByText("partial").length).toBeGreaterThan(0);
    expect(screen.getAllByText("unverified").length).toBeGreaterThan(0);
    expect((await axe.run(document.body)).violations).toEqual([]);
  });
  it("clears saved patterns while refreshing and never queues analysis through refresh details", async () => {
    const diagnostics = vi.spyOn(console, "error").mockImplementation(() => {});
    const user = userEvent.setup();
    const available = {
      ...savedDetails(),
      patternNoteCounts: {
        state: "available" as const,
        items: [
          {
            patternId: 200,
            noteCount: { status: "extracted" as const, value: 314 },
          },
        ],
      },
      patterns: {
        state: "available" as const,
        count: 1,
        items: [
          {
            patternId: 200,
            name: { status: "extracted" as const, value: "Fixture Pattern" },
          },
        ],
      },
    };
    let finish!: (details: ProjectDetails) => void;
    const read = vi
      .fn()
      .mockResolvedValueOnce(available)
      .mockImplementationOnce(
        () =>
          new Promise<ProjectDetails>((resolve) => {
            finish = resolve;
          }),
      );
    const adapter = {
      ...createFakeLibraryScanAdapter(),
      getProjectDetails: read,
      requestProjectAnalysis: vi.fn(),
    };
    render(<ProjectDetailsPanel record={record} adapter={adapter} />);
    await user.click(
      screen.getByRole("button", { name: "project details Example.flp" }),
    );
    await screen.findByText("Fixture Pattern");
    expect(screen.getByText("314")).toBeTruthy();
    await user.click(
      screen.getByRole("button", {
        name: "refresh details Example.flp",
      }),
    );
    expect(screen.queryByText("Fixture Pattern")).toBeNull();
    expect(screen.queryByText("314")).toBeNull();
    await act(async () => {
      finish({ ...identity, state: "no_current" });
      await Promise.resolve();
    });
    await screen.findByText(/no current saved project details/);
    expect(
      screen.queryByRole("heading", { name: "saved patterns" }),
    ).toBeNull();
    expect(adapter.requestProjectAnalysis).not.toHaveBeenCalled();
    expect(diagnostics).not.toHaveBeenCalled();
    diagnostics.mockRestore();
  });
  it.each([
    "not_reported",
    "not_current",
    "queued",
    "running",
    "complete",
    "unsupported",
    "failed",
    "cancelled",
    "stale",
  ] as const)(
    "explains the recorded %s state without inventing facts",
    async (state) => {
      const user = userEvent.setup();
      const analysis: ProjectAnalysis = {
        state,
        attempts:
          state === "not_reported" || state === "not_current" ? null : 1,
        reason: null,
      };
      render(
        <ProjectDetailsPanel
          record={record}
          adapter={{
            ...createFakeLibraryScanAdapter(),
            getProjectDetails: () =>
              Promise.resolve({ ...identity, state: "no_current", analysis }),
          }}
        />,
      );
      await user.click(
        screen.getByRole("button", { name: "project details Example.flp" }),
      );
      await screen.findByText(ANALYSIS_LABELS[state]);
      expect(screen.queryByText("120 BPM")).toBeNull();
      expect(
        screen.getByText(/does not start another analysis attempt/),
      ).toBeTruthy();
      if (analysis.attempts === null)
        expect(screen.queryByText(/attempts started/)).toBeNull();
      else expect(screen.getByText("attempts started: 1 of 3.")).toBeTruthy();
    },
  );
  it("refreshes waiting status into a result and keeps valid facts alongside a later problem", async () => {
    const user = userEvent.setup();
    const read = vi
      .fn()
      .mockResolvedValueOnce({
        ...identity,
        state: "no_current",
        analysis: { state: "queued", attempts: 0, reason: null },
      })
      .mockResolvedValueOnce(savedDetails())
      .mockResolvedValueOnce({
        ...savedDetails(),
        analysis: {
          state: "failed",
          attempts: 3,
          reason: "parser_unavailable",
        },
      });
    render(
      <ProjectDetailsPanel
        record={record}
        adapter={{ ...createFakeLibraryScanAdapter(), getProjectDetails: read }}
      />,
    );
    await user.click(
      screen.getByRole("button", { name: "project details Example.flp" }),
    );
    await screen.findByText("waiting for analysis");
    const refresh = screen.getByRole("button", {
      name: "refresh details Example.flp",
    });
    await user.click(refresh);
    await screen.findByText("analysis finished");
    await screen.findByText("120 BPM");
    expect(
      screen.getByText(/some saved events are not understood/),
    ).toBeTruthy();
    await user.click(refresh);
    await screen.findByText("analysis failed");
    expect(screen.getByText("120 BPM")).toBeTruthy();
    expect(
      screen.getByText(/separate from this recorded attempt/),
    ).toBeTruthy();
    expect(screen.getByText(/could not complete its response/)).toBeTruthy();
    expect(read).toHaveBeenCalledTimes(3);
  });
  it("clears details on a new scan snapshot even when displayed file attributes are identical", async () => {
    const user = userEvent.setup();
    const root: ScanRoot = {
      id: identity.rootId,
      displayName: "Projects",
      canonicalPath: record.rootCanonicalPath,
      mode: "localNtfs",
      enabled: true,
      availability: "available",
      lastErrorCode: null,
      mediaReadGranted: false,
      mediaReadGrantedAtMs: null,
    };
    let generation = 1;
    let finish!: (details: ProjectDetails) => void;
    const read = vi
      .fn()
      .mockResolvedValueOnce(savedDetails())
      .mockImplementationOnce(
        () =>
          new Promise<ProjectDetails>((resolve) => {
            finish = resolve;
          }),
      );
    const adapter = {
      ...createFakeLibraryScanAdapter({ roots: [root], files: [record] }),
      getLibraryPage: () =>
        Promise.resolve({
          rootId: identity.rootId,
          snapshotId: `snapshot-${generation}`,
          records: [record],
          nextCursor: null,
        }),
      getProjectDetails: read,
    };
    render(
      <MemoryRouter>
        <LibraryPage adapter={adapter} />
      </MemoryRouter>,
    );
    await user.click(
      await screen.findByRole("button", {
        name: "project details Example.flp",
      }),
    );
    await screen.findByText("120 BPM");
    await user.click(
      screen.getByRole("button", {
        name: "refresh details Example.flp",
      }),
    );
    await screen.findByText("loading saved project details...");
    generation = 2;
    act(() => {
      window.dispatchEvent(new Event("focus"));
    });
    await waitFor(() =>
      expect(
        screen
          .getByRole("button", { name: "project details Example.flp" })
          .getAttribute("aria-expanded"),
      ).toBe("false"),
    );
    await act(async () => {
      finish(savedDetails());
      await Promise.resolve();
    });
    expect(screen.queryByText("120 BPM")).toBeNull();
    expect(screen.queryByText("Fixture Synth A")).toBeNull();
    expect(screen.queryByText("analysis finished")).toBeNull();
  });
  it("clears displayed facts when the selected root becomes disabled", async () => {
    const user = userEvent.setup();
    const root: ScanRoot = {
      id: identity.rootId,
      displayName: "Projects",
      canonicalPath: record.rootCanonicalPath,
      mode: "localNtfs",
      enabled: true,
      availability: "available",
      lastErrorCode: null,
      mediaReadGranted: false,
      mediaReadGrantedAtMs: null,
    };
    const fake = createFakeLibraryScanAdapter({
      roots: [root],
      files: [record],
      projectDetails: { [record.locationId]: savedDetails() },
    });
    let enabled = true;
    const adapter = {
      ...fake,
      listScanStatuses: () =>
        fake.listScanStatuses().then((statuses) =>
          statuses.map((status) => ({
            ...status,
            root: { ...status.root, enabled },
          })),
        ),
    };
    render(
      <MemoryRouter>
        <LibraryPage adapter={adapter} />
      </MemoryRouter>,
    );
    await user.click(
      await screen.findByRole("button", {
        name: "project details Example.flp",
      }),
    );
    await screen.findByText("120 BPM");
    enabled = false;
    act(() => {
      window.dispatchEvent(new Event("focus"));
    });
    await waitFor(() => expect(screen.queryByText("120 BPM")).toBeNull());
    expect(screen.queryByText("analysis finished")).toBeNull();
    expect(
      screen
        .getByRole("button", { name: "project details Example.flp" })
        .getAttribute("aria-expanded"),
    ).toBe("false");
  });
  it("keeps unique disclosure targets and refresh focus without stealing it", async () => {
    const user = userEvent.setup();
    let finish!: (details: ProjectDetails) => void;
    const read = vi
      .fn()
      .mockResolvedValueOnce(savedDetails())
      .mockImplementationOnce(
        () =>
          new Promise<ProjectDetails>((resolve) => {
            finish = resolve;
          }),
      )
      .mockResolvedValue(savedDetails());
    render(
      <>
        <ProjectDetailsPanel
          adapter={{
            ...createFakeLibraryScanAdapter(),
            getProjectDetails: read,
          }}
          record={record}
        />
        <ProjectDetailsPanel
          adapter={createFakeLibraryScanAdapter()}
          record={record}
        />
        <button type="button">elsewhere</button>
      </>,
    );
    const toggles = screen.getAllByRole("button", {
      name: "project details Example.flp",
    });
    const targets = toggles.map((toggle) =>
      toggle.getAttribute("aria-controls"),
    );
    expect(targets[0]).not.toBe(targets[1]);
    for (const id of targets)
      expect(document.getElementById(id!)).toHaveProperty("hidden", true);
    expect(read).not.toHaveBeenCalled();
    await user.click(toggles[0]!);
    await screen.findByText("120 BPM");
    const refresh = screen.getByRole("button", {
      name: "refresh details Example.flp",
    });
    await user.click(refresh);
    expect(document.activeElement).toBe(refresh);
    expect(refresh.getAttribute("aria-disabled")).toBe("true");
    await user.click(refresh);
    expect(read).toHaveBeenCalledTimes(2);
    await user.click(screen.getByRole("button", { name: "elsewhere" }));
    await act(async () => {
      finish(savedDetails());
      await Promise.resolve();
    });
    expect(document.activeElement).toBe(
      screen.getByRole("button", { name: "elsewhere" }),
    );
    await user.click(toggles[0]!);
    expect(document.getElementById(targets[0]!)).toHaveProperty("hidden", true);
    await user.click(toggles[0]!);
    await waitFor(() => expect(read).toHaveBeenCalledTimes(3));
    expect(toggles[0]?.getAttribute("aria-controls")).toBe(targets[0]);
  });

  it("reads on expansion, labels estimates and preserves keyboard focus", async () => {
    const user = userEvent.setup();
    const read = vi.fn().mockResolvedValue(savedDetails());
    const adapter = {
      ...createFakeLibraryScanAdapter(),
      getProjectDetails: read,
    };
    const view = render(
      <ProjectDetailsPanel adapter={adapter} record={record} />,
    );
    const toggle = screen.getByRole("button", {
      name: "project details Example.flp",
    });
    expect(read).not.toHaveBeenCalled();
    toggle.focus();
    await user.keyboard("{Enter}");
    await screen.findByText("120 BPM");
    expect(document.activeElement).toBe(toggle);
    expect(toggle.getAttribute("aria-expanded")).toBe("true");
    expect(toggle.getAttribute("aria-label")).toBe(
      "hide project details Example.flp",
    );
    expect(screen.getAllByText("inferred")).toHaveLength(5);
    expect(screen.getByText("Fixture Synth A")).toBeTruthy();
    expect(screen.getByText("3x Osc")).toBeTruthy();
    expect(screen.getByText("analysis finished")).toBeTruthy();
    expect(screen.getByText(/not the finished song/)).toBeTruthy();
    expect(screen.getByText(/has not measured your work time/)).toBeTruthy();
    const accessibility = await axe.run(view.container, {
      rules: { "color-contrast": { enabled: false } },
    });
    expect(accessibility.violations).toEqual([]);
    expect(accessibility.incomplete).toEqual([]);
    await user.keyboard("{Enter}");
    expect(screen.queryByText("120 BPM")).toBeNull();
    expect(document.activeElement).toBe(toggle);
    expect(toggle.getAttribute("aria-label")).toBe(
      "project details Example.flp",
    );
  });

  it.each(["disabled", "no_current"] as const)(
    "explains %s without invented values",
    async (state) => {
      const user = userEvent.setup();
      const adapter = {
        ...createFakeLibraryScanAdapter(),
        getProjectDetails: () =>
          Promise.resolve<ProjectDetails>({ ...identity, state }),
      };
      render(<ProjectDetailsPanel adapter={adapter} record={record} />);
      await user.click(
        screen.getByRole("button", { name: "project details Example.flp" }),
      );
      await screen.findByText(
        state === "disabled"
          ? /unavailable in this version/
          : /no current saved project details/,
      );
      expect(screen.queryByText("120 BPM")).toBeNull();
      const status = document.querySelector(
        '.project-details__status[role="status"]',
      );
      expect(status).toBeTruthy();
      expect(status?.textContent).not.toContain("updated");
    },
  );

  it("does not re-announce updated when refresh or reopen returns unchanged details", async () => {
    const user = userEvent.setup();
    const details = savedDetails();
    const read = vi.fn().mockResolvedValue(details);
    const view = render(
      <ProjectDetailsPanel
        adapter={{ ...createFakeLibraryScanAdapter(), getProjectDetails: read }}
        record={record}
      />,
    );
    const status = view.container.querySelector(
      '.project-details__status[role="status"]',
    );
    expect(status).toBeTruthy();
    await user.click(
      screen.getByRole("button", { name: "project details Example.flp" }),
    );
    await screen.findByText("120 BPM");
    expect(status?.textContent).toBe("saved project details updated.");
    await user.click(
      screen.getByRole("button", { name: "refresh details Example.flp" }),
    );
    await waitFor(() => expect(status?.textContent).toBe(""));
    await user.click(
      screen.getByRole("button", { name: "hide project details Example.flp" }),
    );
    await user.click(
      screen.getByRole("button", { name: "project details Example.flp" }),
    );
    await screen.findByText("120 BPM");
    expect(status?.textContent).toBe("");
    read.mockResolvedValue({
      ...details,
      snapshotId: "12345678-1234-1234-1234-123456789abd",
    });
    await user.click(
      screen.getByRole("button", { name: "refresh details Example.flp" }),
    );
    await waitFor(() =>
      expect(status?.textContent).toBe("saved project details updated."),
    );
  });

  it("contains failed reads, refreshes safely and ignores a late closed response", async () => {
    const user = userEvent.setup();
    let finish!: (v: ProjectDetails) => void;
    const read = vi
      .fn()
      .mockRejectedValueOnce(new Error("private path"))
      .mockImplementationOnce(
        () =>
          new Promise<ProjectDetails>((resolve) => {
            finish = resolve;
          }),
      )
      .mockResolvedValue(savedDetails());
    render(
      <ProjectDetailsPanel
        adapter={{ ...createFakeLibraryScanAdapter(), getProjectDetails: read }}
        record={record}
      />,
    );
    const toggle = screen.getByRole("button", {
      name: "project details Example.flp",
    });
    await user.click(toggle);
    await screen.findByText(/project details could not be read safely/);
    expect(screen.queryByText("private path")).toBeNull();
    await user.click(
      screen.getByRole("button", {
        name: "refresh details Example.flp",
      }),
    );
    await screen.findByText("loading saved project details...");
    await user.click(toggle);
    await act(async () => {
      finish(savedDetails());
      await Promise.resolve();
    });
    expect(screen.queryByText("120 BPM")).toBeNull();
    await user.click(toggle);
    await screen.findByText("120 BPM");
    expect(read).toHaveBeenCalledTimes(3);
  });

  it("does not request metadata for missing files", async () => {
    const user = userEvent.setup();
    const read = vi.fn().mockResolvedValue(savedDetails());
    const adapter = {
      ...createFakeLibraryScanAdapter(),
      getProjectDetails: read,
    };
    render(
      <ProjectDetailsPanel
        adapter={adapter}
        record={{ ...record, presence: "missing" }}
      />,
    );
    await user.click(
      screen.getByRole("button", { name: "project details Example.flp" }),
    );
    await screen.findByText(/no current saved/);
    expect(read).not.toHaveBeenCalled();
  });

  it("clears a changed Library row and ignores a pending reply for its earlier version", async () => {
    const user = userEvent.setup();
    const root: ScanRoot = {
      id: identity.rootId,
      displayName: "Projects",
      canonicalPath: record.rootCanonicalPath,
      mode: "localNtfs",
      enabled: true,
      availability: "available",
      lastErrorCode: null,
      mediaReadGranted: false,
      mediaReadGrantedAtMs: null,
    };
    let currentRecord = record;
    let finish!: (details: ProjectDetails) => void;
    const read = vi
      .fn()
      .mockResolvedValueOnce(savedDetails())
      .mockImplementationOnce(
        () =>
          new Promise<ProjectDetails>((resolve) => {
            finish = resolve;
          }),
      )
      .mockResolvedValue({ ...identity, state: "no_current" });
    const adapter = {
      ...createFakeLibraryScanAdapter({ roots: [root], files: [record] }),
      getLibraryPage: () =>
        Promise.resolve({
          rootId: identity.rootId,
          snapshotId: `snapshot-${currentRecord.byteSize}`,
          records: [currentRecord],
          nextCursor: null,
        }),
      getProjectDetails: read,
    };
    render(
      <MemoryRouter>
        <LibraryPage adapter={adapter} />
      </MemoryRouter>,
    );
    await user.click(
      await screen.findByRole("button", {
        name: "project details Example.flp",
      }),
    );
    await screen.findByText("120 BPM");
    await user.click(
      screen.getByRole("button", {
        name: "refresh details Example.flp",
      }),
    );
    await screen.findByText("loading saved project details...");
    currentRecord = { ...record, byteSize: "2048" };
    act(() => {
      window.dispatchEvent(new Event("focus"));
    });
    await screen.findByText("2,048 bytes");
    await act(async () => {
      finish(savedDetails());
      await Promise.resolve();
    });
    await waitFor(() => expect(screen.queryByText("120 BPM")).toBeNull());
    expect(
      screen
        .getByRole("button", { name: "project details Example.flp" })
        .getAttribute("aria-expanded"),
    ).toBe("false");
    await user.click(
      screen.getByRole("button", { name: "project details Example.flp" }),
    );
    await screen.findByText(/no current saved/);
    expect(read).toHaveBeenLastCalledWith({
      ...identity,
      byteSize: "2048",
      modifiedAt: record.modifiedAt,
    });
  });

  it("opens in FL Studio and the containing folder by identity only", async () => {
    const user = userEvent.setup();
    const openInFlStudio = vi.fn().mockResolvedValue({ action: "flStudio" });
    const openContainingFolder = vi
      .fn()
      .mockResolvedValue({ action: "containingFolder" });
    const adapter = {
      ...createFakeLibraryScanAdapter(),
      getProjectDetails: vi.fn().mockResolvedValue(savedDetails()),
      openInFlStudio,
      openContainingFolder,
    };
    const view = render(
      <ProjectDetailsPanel record={record} adapter={adapter} />,
    );
    await user.click(
      screen.getByRole("button", { name: "project details Example.flp" }),
    );
    await screen.findByText("120 BPM");
    await user.click(
      screen.getByRole("button", { name: "open in FL Studio Example.flp" }),
    );
    await screen.findByText("FL Studio is opening the project.");
    expect(openInFlStudio).toHaveBeenCalledTimes(1);
    expect(openInFlStudio).toHaveBeenCalledWith({
      rootId: record.rootId,
      locationId: record.locationId,
      byteSize: record.byteSize,
      modifiedAt: record.modifiedAt,
    });
    await user.click(
      screen.getByRole("button", { name: "open folder Example.flp" }),
    );
    await screen.findByText("opening the containing folder in Explorer.");
    expect(openContainingFolder).toHaveBeenCalledWith({
      rootId: record.rootId,
      locationId: record.locationId,
      byteSize: record.byteSize,
      modifiedAt: record.modifiedAt,
    });
    expect((await axe.run(view.container)).violations).toEqual([]);
  });

  it("lets the user choose an installed FL Studio version and remembers the prior choice", async () => {
    const user = userEvent.setup();
    const versions = {
      versions: [
        { id: "fls-0000000000000001", name: "FL Studio 2026" },
        { id: "fls-0000000000000002", name: "FL Studio 2025" },
      ],
      lastSelectedVersionId: "fls-0000000000000002",
    };
    const openInFlStudio = vi.fn();
    const openInFlStudioVersion = vi
      .fn()
      .mockResolvedValue({ action: "flStudio" as const });
    const adapter = {
      ...createFakeLibraryScanAdapter(),
      getProjectDetails: vi.fn().mockResolvedValue(savedDetails()),
      getFlStudioVersions: vi.fn().mockResolvedValue(versions),
      openInFlStudio,
      openInFlStudioVersion,
      openContainingFolder: vi.fn(),
    };
    render(<ProjectDetailsPanel record={record} adapter={adapter} />);
    await user.click(
      screen.getByRole("button", { name: "project details Example.flp" }),
    );
    await screen.findByText("120 BPM");
    await user.click(
      screen.getByRole("button", { name: "open in FL Studio Example.flp" }),
    );
    const dialog = await screen.findByRole("dialog", {
      name: "Choose FL Studio version",
    });
    expect(
      screen.getByRole("radio", { name: "FL Studio 2025" }),
    ).toHaveProperty("checked", true);
    await user.click(screen.getByRole("button", { name: "Cancel" }));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(openInFlStudioVersion).not.toHaveBeenCalled();

    await user.click(
      screen.getByRole("button", { name: "open in FL Studio Example.flp" }),
    );
    await screen.findByRole("dialog", { name: "Choose FL Studio version" });
    await user.click(screen.getByRole("radio", { name: "FL Studio 2026" }));
    await user.click(screen.getByRole("button", { name: "Open project" }));
    await screen.findByText("FL Studio is opening the project.");
    expect(openInFlStudioVersion).toHaveBeenCalledWith(
      {
        rootId: record.rootId,
        locationId: record.locationId,
        byteSize: record.byteSize,
        modifiedAt: record.modifiedAt,
      },
      "fls-0000000000000001",
    );
    expect(openInFlStudio).not.toHaveBeenCalled();
    expect(dialog.getAttribute("aria-modal")).toBe("true");
  });

  it("opens the only detected version without showing a selector", async () => {
    const user = userEvent.setup();
    const openInFlStudio = vi.fn();
    const openInFlStudioVersion = vi
      .fn()
      .mockResolvedValue({ action: "flStudio" as const });
    const adapter = {
      ...createFakeLibraryScanAdapter(),
      getProjectDetails: vi.fn().mockResolvedValue(savedDetails()),
      getFlStudioVersions: vi.fn().mockResolvedValue({
        versions: [{ id: "fls-0000000000000001", name: "FL Studio 2026" }],
        lastSelectedVersionId: null,
      }),
      openInFlStudio,
      openInFlStudioVersion,
      openContainingFolder: vi.fn(),
    };
    render(<ProjectDetailsPanel record={record} adapter={adapter} />);
    await user.click(
      screen.getByRole("button", { name: "project details Example.flp" }),
    );
    await screen.findByText("120 BPM");
    await user.click(
      screen.getByRole("button", { name: "open in FL Studio Example.flp" }),
    );
    await screen.findByText("FL Studio is opening the project.");
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(openInFlStudioVersion).toHaveBeenCalledWith(
      {
        rootId: record.rootId,
        locationId: record.locationId,
        byteSize: record.byteSize,
        modifiedAt: record.modifiedAt,
      },
      "fls-0000000000000001",
    );
    expect(openInFlStudio).not.toHaveBeenCalled();
  });

  it("falls back to the .flp association when no versions are detected", async () => {
    const user = userEvent.setup();
    const openInFlStudio = vi
      .fn()
      .mockResolvedValue({ action: "flStudio" as const });
    const adapter = {
      ...createFakeLibraryScanAdapter(),
      getProjectDetails: vi.fn().mockResolvedValue(savedDetails()),
      getFlStudioVersions: vi.fn().mockResolvedValue({
        versions: [],
        lastSelectedVersionId: null,
      }),
      openInFlStudio,
      openInFlStudioVersion: vi.fn(),
      openContainingFolder: vi.fn(),
    };
    render(<ProjectDetailsPanel record={record} adapter={adapter} />);
    await user.click(
      screen.getByRole("button", { name: "project details Example.flp" }),
    );
    await screen.findByText("120 BPM");
    await user.click(
      screen.getByRole("button", { name: "open in FL Studio Example.flp" }),
    );
    await screen.findByText("FL Studio is opening the project.");
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(openInFlStudio).toHaveBeenCalledTimes(1);
  });

  it("preserves an in-flight open action across closing and reopening Details", async () => {
    const user = userEvent.setup();
    let finish!: (value: { action: "flStudio" }) => void;
    const openInFlStudio = vi.fn(
      () =>
        new Promise<{ action: "flStudio" }>((resolve) => {
          finish = resolve;
        }),
    );
    const openContainingFolder = vi
      .fn()
      .mockResolvedValue({ action: "containingFolder" as const });
    const adapter = {
      ...createFakeLibraryScanAdapter(),
      getProjectDetails: vi.fn().mockResolvedValue(savedDetails()),
      openInFlStudio,
      openContainingFolder,
    };
    render(<ProjectDetailsPanel record={record} adapter={adapter} />);

    await user.click(
      screen.getByRole("button", { name: "project details Example.flp" }),
    );
    await screen.findByText("120 BPM");
    await user.click(
      screen.getByRole("button", { name: "open in FL Studio Example.flp" }),
    );
    await screen.findByText("opening...");
    expect(openInFlStudio).toHaveBeenCalledTimes(1);

    await user.click(
      screen.getByRole("button", { name: "hide project details Example.flp" }),
    );
    await user.click(
      screen.getByRole("button", { name: "project details Example.flp" }),
    );
    await screen.findByText("opening...");
    expect(openInFlStudio).toHaveBeenCalledTimes(1);
    expect(
      screen
        .getByRole("button", { name: "open in FL Studio Example.flp" })
        .getAttribute("aria-disabled"),
    ).toBe("true");
    expect(openContainingFolder).not.toHaveBeenCalled();

    await act(async () => {
      finish({ action: "flStudio" });
      await Promise.resolve();
    });
    expect(
      await screen.findByText("FL Studio is opening the project."),
    ).toBeTruthy();
    expect(openInFlStudio).toHaveBeenCalledTimes(1);
  });

  it("disables open actions with an explanation when the file is missing or ineligible", async () => {
    const user = userEvent.setup();
    const openInFlStudio = vi.fn();
    const adapter = {
      ...createFakeLibraryScanAdapter(),
      openInFlStudio,
      openContainingFolder: vi.fn(),
    };
    const { rerender } = render(
      <ProjectDetailsPanel
        adapter={adapter}
        record={{ ...record, presence: "missing" }}
      />,
    );
    await user.click(
      screen.getByRole("button", { name: "project details Example.flp" }),
    );
    const missingReason = await screen.findByText(
      /the project file is missing/,
    );
    expect(screen.getByText(/library record is kept/)).toBeTruthy();
    for (const name of [
      "open in FL Studio Example.flp",
      "open folder Example.flp",
    ]) {
      const button = screen.getByRole("button", { name });
      expect(button).toHaveProperty("disabled", true);
      expect(button.getAttribute("aria-describedby")).toBe(missingReason.id);
      expect(
        document.getElementById(button.getAttribute("aria-describedby") ?? "")
          ?.textContent,
      ).toContain("the project file is missing");
    }
    rerender(
      <ProjectDetailsPanel
        adapter={adapter}
        record={record}
        sourceEligible={false}
      />,
    );
    const ineligibleReason = await screen.findByText(/enabled scan root/);
    const ineligibleButton = screen.getByRole("button", {
      name: "open in FL Studio Example.flp",
    });
    expect(ineligibleButton).toHaveProperty("disabled", true);
    expect(ineligibleButton.getAttribute("aria-describedby")).toBe(
      ineligibleReason.id,
    );
    expect(openInFlStudio).not.toHaveBeenCalled();
  });

  it("explains unavailable open actions on older adapters", async () => {
    const user = userEvent.setup();
    const adapter: LibraryScanAdapter = {
      ...createFakeLibraryScanAdapter(),
    };
    delete adapter.openInFlStudio;
    delete adapter.openContainingFolder;
    render(<ProjectDetailsPanel record={record} adapter={adapter} />);
    await user.click(
      screen.getByRole("button", { name: "project details Example.flp" }),
    );
    await screen.findByText(/open actions are unavailable in this version/);
    expect(
      screen.getByRole("button", { name: "open folder Example.flp" }),
    ).toHaveProperty("disabled", true);
  });

  it("shows typed open-action errors and re-enables the buttons", async () => {
    const user = userEvent.setup();
    const adapter = {
      ...createFakeLibraryScanAdapter(),
      getProjectDetails: vi.fn().mockResolvedValue(savedDetails()),
      openInFlStudio: vi
        .fn()
        .mockRejectedValue(new LibraryAdapterError("unsupported")),
      openContainingFolder: vi
        .fn()
        .mockRejectedValue(new LibraryAdapterError("not_found")),
    };
    render(<ProjectDetailsPanel record={record} adapter={adapter} />);
    await user.click(
      screen.getByRole("button", { name: "project details Example.flp" }),
    );
    await screen.findByText("120 BPM");
    await user.click(
      screen.getByRole("button", { name: "open in FL Studio Example.flp" }),
    );
    expect(
      (await screen.findByText(/associate .flp files with FL Studio/))
        .textContent,
    ).toContain("Windows Settings");
    expect(
      screen.getByRole("button", { name: "open in FL Studio Example.flp" }),
    ).toHaveProperty("disabled", false);
    await user.click(
      screen.getByRole("button", { name: "open folder Example.flp" }),
    );
    const alert = await screen.findByText(/was not found/);
    expect(alert.textContent).toContain("nothing was deleted");
    expect(screen.queryByText(/private/i)).toBeNull();
  });
});
