import { MemoryRouter } from "react-router";
import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import axe from "axe-core";
import { describe, expect, it, vi } from "vitest";
import type { ScanRoot } from "../platform/contracts";
import { LibraryAdapterError, type PublishedFileLocation } from "./contracts";
import { createFakeLibraryScanAdapter } from "./fake";
import { LibraryPage } from "./LibraryPage";
import { identity, savedDetails } from "./projectDetails.fixture";
import type { ProjectDetails } from "./projectDetails";
import { ProjectsView } from "./ProjectsView";

const record: PublishedFileLocation = {
  ...identity,
  rootDisplayName: "Projects",
  rootCanonicalPath: "C:\\Synthetic",
  fileName: "Glass take 7.flp",
  relativePath: "Unreleased\\2026\\Glass take 7.flp",
  byteSize: "1024",
  modifiedAt: "2026-01-02T00:00:00Z",
  presence: "present",
};

function renderProjects(
  adapter: Parameters<typeof ProjectsView>[0]["adapter"],
  options: Partial<Omit<Parameters<typeof ProjectsView>[0], "adapter">> = {},
) {
  return render(
    <MemoryRouter>
      <ProjectsView adapter={adapter} record={record} {...options} />
    </MemoryRouter>,
  );
}

const noCurrent = {
  ...identity,
  state: "no_current",
  analysis: { state: "not_current", attempts: null, reason: null },
} satisfies ProjectDetails;

describe("ProjectsView", () => {
  it("renders the busy loading state, populated detail, and accessible summary wording", async () => {
    let finish!: (details: ProjectDetails) => void;
    const read = vi.fn(
      () =>
        new Promise<ProjectDetails>((resolve) => {
          finish = resolve;
        }),
    );
    const adapter = {
      ...createFakeLibraryScanAdapter(),
      getProjectDetails: read,
    };
    const view = renderProjects(adapter, {
      stage: { builtInKey: "arrangement" },
    });

    expect(
      view.container.querySelector('[data-projects-state="loading"]'),
    ).toBeTruthy();
    expect(
      screen.getByRole("heading", { name: "loading project details" }),
    ).toBeTruthy();
    expect(screen.getByText("reading saved project details…")).toBeTruthy();
    expect(view.container.querySelector('[aria-busy="true"]')).toBeTruthy();
    expect(view.container.querySelector(".projects-stage")?.textContent).toBe(
      "stage: Arrangement",
    );
    expect(
      screen.getByRole("button", {
        name: "open in FL Studio Glass take 7.flp",
      }),
    ).toHaveProperty("disabled", true);
    expect(screen.getByText("Glass take 7.flp")).toBeTruthy();
    expect(screen.queryByText("120 BPM")).toBeNull();
    await waitFor(() => expect(read).toHaveBeenCalledTimes(1));

    await act(async () => {
      finish(savedDetails());
      await Promise.resolve();
    });
    await screen.findAllByText("120 BPM");
    expect(
      view.container.querySelector('[data-projects-state="populated"]'),
    ).toBeTruthy();
    expect(screen.getByText("present")).toBeTruthy();
    expect(screen.getAllByText("base tempo").length).toBeGreaterThan(0);
    expect(
      screen.getAllByText("saved FL Studio version").length,
    ).toBeGreaterThan(0);
    expect(screen.getAllByText("channels").length).toBeGreaterThan(0);
    expect(screen.getAllByText("26.1.0.5530").length).toBeGreaterThan(0);
    expect(screen.getByText("partial coverage")).toBeTruthy();
    expect(screen.getByText(/matched the scanned file/)).toBeTruthy();
    expect(
      screen.getByRole("button", {
        name: "open in FL Studio Glass take 7.flp",
      }),
    ).toHaveProperty("disabled", false);
    for (const label of [
      "versions",
      "dependencies",
      "tasks",
      "timeline entries",
      "notes",
      "artwork",
    ]) {
      expect(screen.getByText(label)).toBeTruthy();
    }
    expect(screen.getAllByText("nothing here yet").length).toBeGreaterThan(0);
    expect(screen.getByText("analysis finished")).toBeTruthy();
    expect((await axe.run(view.container)).violations).toEqual([]);
  });

  it.each([
    ["idea", "Idea"],
    ["sketch", "Sketch"],
    ["arrangement", "Arrangement"],
    ["mix", "Mix"],
    ["finished", "Finalized"],
  ] as const)(
    "renders the %s stage variant as stage: %s",
    async (builtInKey, label) => {
      const adapter = createFakeLibraryScanAdapter({
        projectDetails: { [record.locationId]: savedDetails() },
      });
      const view = renderProjects(adapter, { stage: { builtInKey } });
      await screen.findAllByText("120 BPM");
      const stage = view.container.querySelector(".projects-stage");
      expect(stage?.getAttribute("data-stage")).toBe(builtInKey);
      expect(stage?.textContent).toBe(`stage: ${label}`);
      view.unmount();
    },
  );

  it("falls back cleanly for prototype stage keys and empty display names", async () => {
    const adapter = createFakeLibraryScanAdapter({
      projectDetails: { [record.locationId]: savedDetails() },
    });
    const prototypeKey = renderProjects(adapter, {
      stage: { builtInKey: "toString", name: "Custom stage" },
    });
    await screen.findAllByText("120 BPM");
    expect(
      prototypeKey.container.querySelector(".projects-stage")?.textContent,
    ).toBe("stage: Custom stage");
    expect(
      prototypeKey.container
        .querySelector(".projects-stage")
        ?.getAttribute("data-stage"),
    ).toBeNull();
    prototypeKey.unmount();

    const renamed = renderProjects(adapter, {
      stage: { builtInKey: "idea", displayName: "", name: "Ignored rename" },
    });
    await screen.findAllByText("120 BPM");
    expect(
      renamed.container.querySelector(".projects-stage")?.textContent,
    ).toBe("stage: Ignored rename");
    renamed.unmount();

    const customEmptyDisplayName = renderProjects(adapter, {
      stage: { builtInKey: null, displayName: "", name: "Custom" },
    });
    await screen.findAllByText("120 BPM");
    expect(
      customEmptyDisplayName.container.querySelector(".projects-stage")
        ?.textContent,
    ).toBe("stage: Custom");
    customEmptyDisplayName.unmount();

    const unset = renderProjects(adapter);
    await screen.findAllByText("120 BPM");
    expect(unset.container.querySelector(".projects-stage")?.textContent).toBe(
      "stage: not set",
    );
    unset.unmount();
  });

  it("renders the empty state with placeholders and a path back to the Library", async () => {
    const adapter = {
      ...createFakeLibraryScanAdapter(),
      getProjectDetails: vi.fn().mockResolvedValue(noCurrent),
    };
    const view = renderProjects(adapter);

    await screen.findByRole("heading", {
      name: "no current saved project details",
    });
    expect(
      view.container.querySelector('[data-projects-state="empty"]'),
    ).toBeTruthy();
    expect(
      screen.getByText(
        "the file may be missing, changed, not yet analyzed, or unsupported.",
      ),
    ).toBeTruthy();
    expect(
      screen
        .getByRole("link", { name: "open library record" })
        .getAttribute("href"),
    ).toBe("/library");
    expect(screen.queryByText("120 BPM")).toBeNull();
    expect(screen.getAllByText("nothing here yet")).toHaveLength(6);
    expect(screen.getByText("no status for this scanned file")).toBeTruthy();
  });

  it("recovers from a failed initial details read without stealing focus", async () => {
    const user = userEvent.setup();
    const read = vi
      .fn()
      .mockRejectedValueOnce(new Error("C:\\Private\\secret.flp"))
      .mockResolvedValue(savedDetails());
    const view = renderProjects({
      ...createFakeLibraryScanAdapter(),
      getProjectDetails: read,
    });

    await screen.findByRole("heading", {
      name: "project details could not be read safely",
    });
    expect(screen.getByText("refresh details to try again.")).toBeTruthy();
    expect(screen.queryByText(/secret/)).toBeNull();
    expect(
      view.container.querySelector('[data-projects-state="error"]'),
    ).toBeTruthy();
    const refresh = screen.getByRole("button", {
      name: "refresh details Glass take 7.flp",
    });
    // The load-error alert announces in place; loading must not steal
    // focus to the retry control.
    expect(document.activeElement).toBe(document.body);
    expect(document.activeElement).not.toBe(refresh);
    const loadAlert = view.container.querySelector('section[role="alert"]');
    expect(loadAlert).not.toBeNull();
    expect(
      screen.getByRole("alert", {
        name: "project details could not be read safely",
      }),
    ).toBe(loadAlert);
    expect(
      screen.getAllByRole("alert").filter((el) => el.textContent !== ""),
    ).toHaveLength(1);
    expect(screen.getAllByText("refresh details to try again.")).toHaveLength(
      1,
    );
    await user.click(refresh);
    await screen.findAllByText("120 BPM");
    expect(
      view.container.querySelector('[data-projects-state="populated"]'),
    ).toBeTruthy();
  });

  it("keeps the load-error alert mounted before the message appears and announces once", async () => {
    const user = userEvent.setup();
    let failRead!: (error: Error) => void;
    const read = vi
      .fn()
      .mockImplementationOnce(
        () =>
          new Promise<ProjectDetails>((_resolve, reject) => {
            failRead = reject;
          }),
      )
      .mockResolvedValue(savedDetails());
    const view = renderProjects({
      ...createFakeLibraryScanAdapter(),
      getProjectDetails: read,
    });

    const loadAlert = () =>
      view.container.querySelector('section[role="alert"]');
    const alert = loadAlert();
    expect(alert).not.toBeNull();
    expect(alert?.textContent).toBe("");

    await waitFor(() => expect(read).toHaveBeenCalledTimes(1));
    await act(async () => {
      failRead(new Error("C:\\Private\\secret.flp"));
      await Promise.resolve();
    });
    await screen.findByRole("heading", {
      name: "project details could not be read safely",
    });
    expect(loadAlert()).toBe(alert);
    expect(
      screen.getByRole("alert", {
        name: "project details could not be read safely",
      }),
    ).toBe(alert);
    expect(
      screen.getAllByRole("alert").filter((el) => el.textContent !== ""),
    ).toHaveLength(1);
    expect(alert?.textContent).toContain(
      "project details could not be read safely",
    );
    expect(alert?.textContent).toContain("refresh details to try again.");
    expect(screen.getAllByText("refresh details to try again.")).toHaveLength(
      1,
    );
    expect(screen.queryByText(/secret/)).toBeNull();
    expect(document.activeElement).toBe(document.body);

    await user.click(
      screen.getByRole("button", {
        name: "refresh details Glass take 7.flp",
      }),
    );
    await screen.findAllByText("120 BPM");
    expect(loadAlert()).toBe(alert);
    expect(alert?.textContent).toBe("");
    expect(
      view.container.querySelector('[data-projects-state="populated"]'),
    ).toBeTruthy();
  });

  it("retains saved facts when refresh fails and recovers on the next refresh", async () => {
    const user = userEvent.setup();
    const read = vi
      .fn()
      .mockResolvedValueOnce(savedDetails())
      .mockRejectedValueOnce(new Error("C:\\Private\\secret.flp"))
      .mockResolvedValueOnce(savedDetails());
    const view = renderProjects({
      ...createFakeLibraryScanAdapter(),
      getProjectDetails: read,
    });
    await screen.findAllByText("120 BPM");
    const refresh = screen.getByRole("button", {
      name: "refresh details Glass take 7.flp",
    });
    await user.click(refresh);
    await screen.findByRole("heading", {
      name: "project details could not be read safely",
    });
    expect(screen.queryByText(/secret/)).toBeNull();
    expect(screen.getAllByText("120 BPM").length).toBeGreaterThan(0);
    expect(screen.getAllByText("base tempo").length).toBeGreaterThan(0);
    expect(
      view.container.querySelector('[data-projects-state="error"]'),
    ).toBeTruthy();
    await user.click(refresh);
    await waitFor(() =>
      expect(
        view.container.querySelector('[data-projects-state="populated"]'),
      ).toBeTruthy(),
    );
    expect(screen.getAllByText("120 BPM").length).toBeGreaterThan(0);
  });

  it("retains saved read-only facts for a missing file with disabled open actions", async () => {
    const adapter = createFakeLibraryScanAdapter({
      projectDetails: { [record.locationId]: savedDetails() },
    });
    const view = renderProjects(adapter, {
      record: { ...record, presence: "missing" },
    });

    await waitFor(() =>
      expect(
        view.container.querySelector('[data-projects-state="offline"]'),
      ).toBeTruthy(),
    );
    expect(screen.getAllByText("missing").length).toBeGreaterThan(0);
    expect(
      screen.getByText(
        "the project file is missing, so it cannot be opened. the library record is kept until a later scan finds the file again.",
        { selector: "p:not(.library-visually-hidden)" },
      ),
    ).toBeTruthy();
    expect(screen.getAllByText("120 BPM").length).toBeGreaterThan(0);
    expect(
      screen.getByRole("button", {
        name: "open in FL Studio Glass take 7.flp",
      }),
    ).toHaveProperty("disabled", true);
    expect(
      screen.getByRole("button", { name: "open folder Glass take 7.flp" }),
    ).toHaveProperty("disabled", true);
  });

  it("retains saved facts when the record becomes missing or its root becomes ineligible", async () => {
    const adapter = {
      ...createFakeLibraryScanAdapter(),
      getProjectDetails: vi
        .fn()
        .mockResolvedValueOnce(savedDetails())
        .mockResolvedValue(noCurrent),
    };
    const view = renderProjects(adapter);
    await screen.findAllByText("120 BPM");

    view.rerender(
      <MemoryRouter>
        <ProjectsView
          adapter={adapter}
          record={{ ...record, presence: "missing" }}
        />
      </MemoryRouter>,
    );
    await screen.findByRole("heading", { name: "missing file" });
    expect(screen.getAllByText("120 BPM").length).toBeGreaterThan(0);

    view.rerender(
      <MemoryRouter>
        <ProjectsView
          adapter={adapter}
          record={record}
          sourceEligible={false}
        />
      </MemoryRouter>,
    );
    await screen.findByRole("heading", {
      name: "open actions are unavailable",
    });
    expect(
      screen.getByText(
        "open actions are available when this project comes from an enabled scan root.",
        { selector: "p:not(.library-visually-hidden)" },
      ),
    ).toBeTruthy();
    expect(screen.getAllByText("120 BPM").length).toBeGreaterThan(0);
    expect(
      screen.getByRole("button", {
        name: "open in FL Studio Glass take 7.flp",
      }),
    ).toHaveProperty("disabled", true);
  });

  it("keeps offline copy and open-action enablement consistent for older adapters", async () => {
    const detailsUnavailable = createFakeLibraryScanAdapter();
    delete detailsUnavailable.getProjectDetails;
    const detailsOnly = renderProjects(detailsUnavailable);
    await screen.findByRole("heading", {
      name: "project details are unavailable",
    });
    expect(
      screen.getByText(
        "project details are unavailable in this version of Fruitboard.",
      ),
    ).toBeTruthy();
    expect(
      screen.queryByText("open actions are unavailable", { exact: true }),
    ).toBeNull();
    expect(
      screen.getByRole("button", {
        name: "open in FL Studio Glass take 7.flp",
      }),
    ).toHaveProperty("disabled", false);
    detailsOnly.unmount();

    const olderAdapter = createFakeLibraryScanAdapter();
    delete olderAdapter.getProjectDetails;
    delete olderAdapter.openInFlStudio;
    delete olderAdapter.openContainingFolder;
    const older = renderProjects(olderAdapter);
    await waitFor(() =>
      expect(
        older.container.querySelector('[data-projects-state="offline"]'),
      ).toBeTruthy(),
    );
    expect(
      screen.getByRole("heading", {
        name: "project details and open actions are unavailable",
      }),
    ).toBeTruthy();
    expect(
      screen.getByText(
        "project details are unavailable in this version of Fruitboard. open actions are unavailable in this version of Fruitboard.",
      ),
    ).toBeTruthy();
    expect(
      screen.getByRole("button", {
        name: "open in FL Studio Glass take 7.flp",
      }),
    ).toHaveProperty("disabled", true);
  });

  it("implements the changed-file offline state with refresh guidance", async () => {
    const adapter = {
      ...createFakeLibraryScanAdapter(),
      getProjectDetails: vi
        .fn()
        .mockResolvedValueOnce(savedDetails())
        .mockResolvedValue(noCurrent),
    };
    const view = renderProjects(adapter);
    await screen.findAllByText("120 BPM");
    view.rerender(
      <MemoryRouter>
        <ProjectsView
          adapter={adapter}
          record={{ ...record, byteSize: "2048" }}
        />
      </MemoryRouter>,
    );
    await screen.findByRole("heading", { name: "file changed" });
    expect(
      screen.getByText(
        "the file changed since it was scanned. refresh details before trying again.",
      ),
    ).toBeTruthy();
    expect(
      view.container.querySelector('[data-projects-state="offline"]'),
    ).toBeTruthy();
    expect(screen.queryByText("120 BPM")).toBeNull();
  });

  it("shows the changed-file state while retaining facts for a stale analysis result", async () => {
    const stale: ProjectDetails = {
      ...savedDetails(),
      analysis: { state: "stale", attempts: 1, reason: "source_changed" },
    };
    const view = renderProjects({
      ...createFakeLibraryScanAdapter(),
      getProjectDetails: vi.fn().mockResolvedValue(stale),
    });
    await screen.findByRole("heading", { name: "file changed" });
    expect(
      screen.getByText(
        "the file changed since it was scanned. refresh details before trying again.",
      ),
    ).toBeTruthy();
    expect(screen.getAllByText("120 BPM").length).toBeGreaterThan(0);
    expect(
      view.container.querySelector('[data-projects-state="offline"]'),
    ).toBeTruthy();
  });

  it("uses the closed copy when an open action reports a changed file", async () => {
    const user = userEvent.setup();
    const adapter = {
      ...createFakeLibraryScanAdapter({
        projectDetails: { [record.locationId]: savedDetails() },
      }),
      openInFlStudio: vi
        .fn()
        .mockRejectedValue(new LibraryAdapterError("conflict")),
    };
    renderProjects(adapter);
    await screen.findAllByText("120 BPM");
    await user.click(
      screen.getByRole("button", {
        name: "open in FL Studio Glass take 7.flp",
      }),
    );
    expect(
      await screen.findByText(
        "the file changed since it was scanned. refresh details before trying again.",
      ),
    ).toHaveProperty("role", "alert");
  });

  it("refreshes details after an analysis request is queued", async () => {
    const user = userEvent.setup();
    const requestKey = "a".repeat(64);
    const withRequest: ProjectDetails = {
      ...savedDetails(),
      analysis: { state: "queued", attempts: 0, reason: null },
      analysisRequest: { state: "ready", requestKey },
    };
    const read = vi
      .fn()
      .mockResolvedValueOnce(withRequest)
      .mockResolvedValue({
        ...withRequest,
        analysis: { state: "queued", attempts: 0, reason: null },
      });
    const requestProjectAnalysis = vi.fn().mockResolvedValue({
      rootId: record.rootId,
      locationId: record.locationId,
      state: "queued",
      reason: null,
    });
    renderProjects({
      ...createFakeLibraryScanAdapter(),
      getProjectDetails: read,
      requestProjectAnalysis,
    });
    await screen.findAllByText("120 BPM");
    await user.click(
      screen.getByRole("button", { name: "analyze again Glass take 7.flp" }),
    );
    expect(
      await screen.findByText(
        "analysis requested. saved facts remain visible while another attempt runs.",
      ),
    ).toBeTruthy();
    expect(requestProjectAnalysis).toHaveBeenCalledExactlyOnceWith(
      {
        rootId: record.rootId,
        locationId: record.locationId,
        byteSize: record.byteSize,
        modifiedAt: record.modifiedAt,
      },
      requestKey,
    );
    await waitFor(() => expect(read).toHaveBeenCalledTimes(2));
  });

  it("renders the same saved facts and section labels as the Library details expansion", async () => {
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
    const adapter = createFakeLibraryScanAdapter({
      roots: [root],
      files: [record],
      projectDetails: { [record.locationId]: savedDetails() },
    });
    const library = render(
      <MemoryRouter>
        <LibraryPage adapter={adapter} />
      </MemoryRouter>,
    );
    await userEvent.setup().click(
      await screen.findByRole("button", {
        name: "project details Glass take 7.flp",
      }),
    );
    await screen.findByText("120 BPM");
    const libraryDetails = library.container.querySelector(
      ".project-details__body",
    );
    expect(libraryDetails).not.toBeNull();
    const libraryText = libraryDetails?.textContent ?? "";
    library.unmount();

    const projects = renderProjects(adapter);
    await screen.findAllByText("120 BPM");
    const projectsText = projects.container.textContent ?? "";
    for (const expected of [
      "saved FL Studio version",
      "base tempo",
      "channels",
      "26.1.0.5530",
      "120 BPM",
      "partial coverage",
      "matched the scanned file.",
      "project timeline",
      "channels and instruments",
      "patterns and notes",
      "automation",
      "mixer inserts",
      "samples and plugins",
    ]) {
      expect(libraryText).toContain(expected);
      expect(projectsText).toContain(expected);
    }
    expect(
      within(libraryDetails as HTMLElement).getByText("3x Osc"),
    ).toBeTruthy();
    expect(screen.getByText("3x Osc")).toBeTruthy();
  });

  it("shows the unverified build era and per-field trust markers", async () => {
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
    renderProjects({
      ...createFakeLibraryScanAdapter(),
      getProjectDetails: vi.fn().mockResolvedValue(promoted),
    });
    await screen.findByText(/unverified FL Studio build/);
    expect(screen.getByText(/era FL2026/)).toBeTruthy();
    expect(screen.getByText(/partial and unverified/)).toBeTruthy();
    expect(screen.getAllByText("partial").length).toBeGreaterThan(0);
    expect(screen.getAllByText("unverified").length).toBeGreaterThan(0);
  });

  it("keeps a long bidirectional filename complete in a bdi", async () => {
    const longName = "Session \u202Egnp.01\u202C با نام طولانی.flp";
    const adapter = createFakeLibraryScanAdapter({
      projectDetails: {
        [record.locationId]: { ...savedDetails(), ...identity },
      },
    });
    renderProjects(adapter, { record: { ...record, fileName: longName } });
    await screen.findAllByText("120 BPM");
    const heading = screen.getByRole("heading", { level: 2, name: longName });
    expect(heading.querySelector("bdi")?.textContent).toBe(longName);
  });
});
