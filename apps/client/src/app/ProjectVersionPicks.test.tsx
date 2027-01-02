import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter } from "react-router";
import { describe, expect, it, vi } from "vitest";
import { createFakeBoardAdapter, makeBoardProject } from "../board/fake";
import { AlbumProvider } from "./Albums";
import { ReleasesPage } from "./ReleasesPage";
import type {
  Album,
  AlbumStore,
  ProjectVersionPicks,
  ReleaseAudioCandidate,
} from "./albumSession";

const track = {
  projectId: "song-middle",
  selected: "mix-file",
  versions: ["demo-file", "mix-file"],
  audio: "Suggested" as const,
  ready: true,
  reasons: [],
};
const tides: Album = {
  id: "tides",
  title: "Tides",
  kind: "album",
  notes: "",
  cover: null,
  archived: false,
  tracks: ["mix-file"],
  trackInfo: [track],
};
const lake: Album = {
  ...tides,
  id: "lake",
  title: "Lake",
  tracks: ["demo-file"],
  trackInfo: [{ ...track, selected: "demo-file" }],
};
const initial: ProjectVersionPicks = {
  projectId: "song-middle",
  currentProjectFileId: null,
  finalExportAssociationId: null,
  updatedAtMs: null,
};
function audio(
  associationId: string,
  overrides: Partial<ReleaseAudioCandidate> = {},
): ReleaseAudioCandidate {
  return {
    associationId,
    projectFileId: "mix-file",
    exportDisplayFilename: "Mix.wav",
    format: "wav",
    state: "confirmed",
    presence: "present",
    present: true,
    modifiedAtMs: 1_700_000_000_000,
    ...overrides,
  };
}
function setup(
  options: {
    album?: Album;
    picks?: ProjectVersionPicks;
    candidates?: ReleaseAudioCandidate[];
    supported?: boolean;
  } = {},
) {
  const album = options.album ?? tides;
  let picks = options.picks ?? initial;
  const get = vi.fn<NonNullable<AlbumStore["getProjectVersionPicks"]>>(() =>
    Promise.resolve(picks),
  );
  const set = vi.fn<NonNullable<AlbumStore["setProjectVersionPicks"]>>(
    (_album, expected, next) => {
      picks = { ...expected, ...next, updatedAtMs: 42 };
      return Promise.resolve(picks);
    },
  );
  const save = vi.fn<AlbumStore["save"]>(() =>
    Promise.reject(new Error("Unexpected album write")),
  );
  const select = vi.fn<NonNullable<AlbumStore["setReleaseTrackVersion"]>>(() =>
    Promise.reject(new Error("Unexpected album version write")),
  );
  const listAudio = vi.fn<NonNullable<AlbumStore["listReleaseTrackAudio"]>>(
    () =>
      Promise.resolve(
        options.candidates ?? [
          audio("assoc-mix"),
          audio("assoc-demo", {
            projectFileId: "demo-file",
            exportDisplayFilename: "Demo.mp3",
            format: "mp3",
            state: "suggested",
          }),
          audio("assoc-rejected", {
            exportDisplayFilename: "Rejected.wav",
            state: "rejected",
          }),
          audio("assoc-missing", {
            exportDisplayFilename: "Missing.wav",
            presence: "missing",
            present: false,
          }),
        ],
      ),
  );
  const list = vi.fn<AlbumStore["list"]>(() => Promise.resolve([album, lake]));
  const store: AlbumStore = {
    list,
    save,
    setReleaseTrackVersion: select,
    listReleaseTrackAudio: listAudio,
    ...(options.supported === false
      ? {}
      : {
          getProjectVersionPicks: get,
          setProjectVersionPicks: set,
        }),
  };
  const board = createFakeBoardAdapter({
    projects: [
      makeBoardProject({
        projectFileId: "mix-file",
        locationId: "mix-location",
        fileName: "Mix.flp",
        stageId: "ws_finished",
      }),
      makeBoardProject({
        projectFileId: "demo-file",
        locationId: "demo-location",
        fileName: "Demo.flp",
        stageId: "ws_finished",
      }),
    ],
  });
  render(
    <MemoryRouter
      initialEntries={[
        `/releases?album=tides${album.archived ? "&view=archive" : ""}`,
      ]}
    >
      <AlbumProvider store={store}>
        <ReleasesPage adapter={board} />
      </AlbumProvider>
    </MemoryRouter>,
  );
  return { user: userEvent.setup(), get, set, save, select, listAudio, list };
}

async function openExports(user: ReturnType<typeof userEvent.setup>) {
  await user.click(
    await screen.findByRole("button", { name: "View audio exports for Mix" }),
  );
  return screen.findByRole("dialog", { name: "Audio exports for Mix" });
}
async function choose(
  user: ReturnType<typeof userEvent.setup>,
  dialog: HTMLElement,
  field: string,
  option: string | RegExp,
) {
  await user.click(within(dialog).getByRole("combobox", { name: field }));
  await user.click(await within(dialog).findByRole("option", { name: option }));
}

describe("project-wide version choices in Releases", () => {
  it("saves current and final explicitly and clears either independently", async () => {
    const { user, get, set, save, select } = setup();
    const dialog = await openExports(user);
    await within(dialog).findByText("Project choices", { selector: "h3" });
    const edit = await within(dialog).findByRole("button", {
      name: "Edit project choices",
    });
    expect(get).toHaveBeenCalledWith("song-middle");
    expect(set).not.toHaveBeenCalled();
    await user.click(edit);
    expect(document.activeElement).toBe(
      within(dialog).getByRole("combobox", { name: "Current project file" }),
    );
    await choose(user, dialog, "Current project file", "Demo.flp");
    await choose(
      user,
      dialog,
      "Final audio export",
      /Mix.wav.*Confirmed.*Mix.flp/,
    );
    await user.click(
      within(dialog).getByRole("button", { name: "Save choices" }),
    );
    await within(dialog).findByText("Project choices saved.");
    expect(set).toHaveBeenLastCalledWith(tides, initial, {
      currentProjectFileId: "demo-file",
      finalExportAssociationId: "assoc-mix",
    });
    expect(document.activeElement).toBe(
      within(dialog).getByRole("button", { name: "Edit project choices" }),
    );
    await user.click(
      within(dialog).getByRole("button", { name: "Edit project choices" }),
    );
    await choose(user, dialog, "Current project file", "None selected");
    await user.click(
      within(dialog).getByRole("button", { name: "Save choices" }),
    );
    await waitFor(() => expect(set).toHaveBeenCalledTimes(2));
    expect(set.mock.calls[1]?.[2]).toEqual({
      currentProjectFileId: null,
      finalExportAssociationId: "assoc-mix",
    });
    await user.click(
      await within(dialog).findByRole("button", {
        name: "Edit project choices",
      }),
    );
    await choose(user, dialog, "Final audio export", "None selected");
    await user.click(
      within(dialog).getByRole("button", { name: "Save choices" }),
    );
    await waitFor(() => expect(set).toHaveBeenCalledTimes(3));
    expect(set.mock.calls[2]?.[2]).toEqual({
      currentProjectFileId: null,
      finalExportAssociationId: null,
    });
    expect(save).not.toHaveBeenCalled();
    expect(select).not.toHaveBeenCalled();
  });

  it("keeps outside or unavailable picks when editing the other field", async () => {
    const saved = {
      ...initial,
      currentProjectFileId: "other-file",
      finalExportAssociationId: "assoc-missing",
      updatedAtMs: 10,
    };
    const { user, set } = setup({ picks: saved });
    const dialog = await openExports(user);
    await within(dialog).findByText("Selected project file outside this album");
    expect(
      within(dialog).getByText("Selected audio unavailable or rejected"),
    ).toBeTruthy();
    expect(dialog.textContent).not.toContain("other-file");
    expect(dialog.textContent).not.toContain("assoc-missing");
    await user.click(
      within(dialog).getByRole("button", { name: "Edit project choices" }),
    );
    await choose(user, dialog, "Current project file", "Demo.flp");
    await user.click(
      within(dialog).getByRole("button", { name: "Save choices" }),
    );
    await within(dialog).findByText("Project choices saved.");
    expect(set).toHaveBeenCalledWith(tides, saved, {
      currentProjectFileId: "demo-file",
      finalExportAssociationId: "assoc-missing",
    });
  });

  it("offers only available reviewed or suggested audio and cancels without writing", async () => {
    const { user, set } = setup();
    const dialog = await openExports(user);
    await user.click(
      await within(dialog).findByRole("button", {
        name: "Edit project choices",
      }),
    );
    const save = within(dialog).getByRole("button", { name: "Save choices" });
    expect(save.getAttribute("aria-disabled")).toBe("true");
    await user.click(save);
    expect(
      within(dialog).getByRole("combobox", { name: "Current project file" }),
    ).toBeTruthy();
    await user.click(
      within(dialog).getByRole("combobox", { name: "Final audio export" }),
    );
    const names = within(dialog)
      .getAllByRole("option")
      .map((el) => el.textContent);
    expect(names).toEqual(
      expect.arrayContaining([
        "None selected",
        "Mix.wav · Confirmed · Mix.flp",
        "Demo.mp3 · Suggested · Demo.flp",
      ]),
    );
    expect(names.join(" ")).not.toMatch(/Rejected.wav|Missing.wav/);
    await user.keyboard("{Escape}");
    await choose(user, dialog, "Current project file", "Demo.flp");
    await user.click(within(dialog).getByRole("button", { name: "Cancel" }));
    expect(set).not.toHaveBeenCalled();
    expect(document.activeElement).toBe(
      within(dialog).getByRole("button", { name: "Edit project choices" }),
    );
  });

  it("requires reload after an unconfirmed save and recovers from a failed read", async () => {
    const { user, get, set } = setup();
    const dialog = await openExports(user);
    await user.click(
      await within(dialog).findByRole("button", {
        name: "Edit project choices",
      }),
    );
    await choose(user, dialog, "Current project file", "Demo.flp");
    set.mockRejectedValueOnce(new Error("private path"));
    await user.click(
      within(dialog).getByRole("button", { name: "Save choices" }),
    );
    expect(await within(dialog).findByRole("alert")).toBeTruthy();
    expect(dialog.textContent).not.toContain("private path");
    expect(
      within(dialog).queryByRole("button", { name: "Edit project choices" }),
    ).toBeNull();
    get.mockRejectedValueOnce(new Error("private path"));
    await user.click(
      within(dialog).getByRole("button", { name: "Reload project choices" }),
    );
    await within(dialog).findByRole("alert");
    await user.click(
      within(dialog).getByRole("button", { name: "Reload project choices" }),
    );
    expect(
      await within(dialog).findByRole("button", {
        name: "Edit project choices",
      }),
    ).toBeTruthy();
    expect(document.activeElement).toBe(
      within(dialog).getByRole("button", { name: "Edit project choices" }),
    );
    expect(set).toHaveBeenCalledTimes(1);
  });

  it("refreshes album readiness when a current file save may have succeeded despite a lost reply", async () => {
    const { user, list, set, get } = setup();
    const dialog = await openExports(user);
    await user.click(
      await within(dialog).findByRole("button", {
        name: "Edit project choices",
      }),
    );
    await choose(user, dialog, "Current project file", "Demo.flp");
    set.mockRejectedValueOnce(new Error("Lost response"));
    list.mockResolvedValueOnce([
      {
        ...tides,
        trackInfo: [
          { ...track, ready: false, reasons: ["Current file unavailable"] },
        ],
      },
      lake,
    ]);
    await user.click(
      within(dialog).getByRole("button", { name: "Save choices" }),
    );
    await within(dialog).findByRole("alert");
    get.mockResolvedValueOnce({
      ...initial,
      currentProjectFileId: "demo-file",
      updatedAtMs: 42,
    });
    await user.click(
      within(dialog).getByRole("button", { name: "Reload project choices" }),
    );
    await within(dialog).findByRole("button", { name: "Edit project choices" });
    await user.click(within(dialog).getByRole("button", { name: "Close" }));
    expect(await screen.findByText("Current file unavailable")).toBeTruthy();
    expect(set).toHaveBeenCalledTimes(1);
  });

  it("shows refreshed readiness after a current project file changes", async () => {
    const { user, list, set } = setup();
    const dialog = await openExports(user);
    list.mockResolvedValueOnce([
      {
        ...tides,
        trackInfo: [
          { ...track, ready: false, reasons: ["Current file unavailable"] },
        ],
      },
      {
        ...lake,
        trackInfo: [
          {
            ...track,
            selected: "demo-file",
            ready: false,
            reasons: ["Current file unavailable"],
          },
        ],
      },
    ]);
    await user.click(
      await within(dialog).findByRole("button", {
        name: "Edit project choices",
      }),
    );
    await choose(user, dialog, "Current project file", "Demo.flp");
    await user.click(
      within(dialog).getByRole("button", { name: "Save choices" }),
    );
    await within(dialog).findByText("Project choices saved.");
    await waitFor(() => expect(list).toHaveBeenCalledTimes(2));
    await user.click(within(dialog).getByRole("button", { name: "Close" }));
    expect(await screen.findByText("Current file unavailable")).toBeTruthy();
    expect(set).toHaveBeenCalledTimes(1);
    await user.click(screen.getByRole("button", { name: "All albums" }));
    await user.click(await screen.findByRole("button", { name: /Lake/ }));
    expect(await screen.findByText("Current file unavailable")).toBeTruthy();
  });

  it("prevents closing or refreshing during a pending save", async () => {
    const { user, set } = setup();
    let finish!: (result: ProjectVersionPicks) => void;
    set.mockReturnValueOnce(
      new Promise((resolve) => {
        finish = resolve;
      }),
    );
    const dialog = await openExports(user);
    await user.click(
      await within(dialog).findByRole("button", {
        name: "Edit project choices",
      }),
    );
    await choose(user, dialog, "Current project file", "Demo.flp");
    await user.click(
      within(dialog).getByRole("button", { name: "Save choices" }),
    );
    expect(
      within(dialog).getByRole("button", { name: "Close" }),
    ).toHaveProperty("disabled", true);
    expect(
      within(dialog)
        .getByRole("button", { name: "Refresh exports" })
        .getAttribute("aria-disabled"),
    ).toBe("true");
    await user.keyboard("{Escape}");
    expect(
      screen.getByRole("dialog", { name: "Audio exports for Mix" }),
    ).toBeTruthy();
    await act(() => {
      finish({
        ...initial,
        currentProjectFileId: "demo-file",
        updatedAtMs: 42,
      });
      return Promise.resolve();
    });
    await within(dialog).findByText("Project choices saved.");
    await user.click(within(dialog).getByRole("button", { name: "Close" }));
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("keeps archived tracks read-only", async () => {
    const { user, set } = setup({ album: { ...tides, archived: true } });
    const dialog = await openExports(user);
    expect(
      await within(dialog).findByRole("button", {
        name: "Edit project choices",
      }),
    ).toHaveProperty("disabled", true);
    expect(set).not.toHaveBeenCalled();
  });

  it("omits the project controls for an unsupported store", async () => {
    const { user, get, set } = setup({ supported: false });
    const dialog = await openExports(user);
    await within(dialog).findByRole("heading", { name: "Mix.wav" });
    expect(
      within(dialog).queryByRole("region", { name: "Project choices" }),
    ).toBeNull();
    expect(get).not.toHaveBeenCalled();
    expect(set).not.toHaveBeenCalled();
  });
});
