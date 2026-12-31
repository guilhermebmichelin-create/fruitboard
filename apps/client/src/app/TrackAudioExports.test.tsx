import {
  act,
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter } from "react-router";
import { describe, expect, it, vi } from "vitest";
import { createFakeBoardAdapter, makeBoardProject } from "../board/fake";
import { AlbumProvider } from "./Albums";
import { ReleasesPage } from "./ReleasesPage";
import type { Album, AlbumStore, ReleaseAudioCandidate } from "./albumSession";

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

function candidate(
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

function setup(supported = true, duplicateNames = false) {
  const listAudio = vi.fn<NonNullable<AlbumStore["listReleaseTrackAudio"]>>(
    () => Promise.resolve([]),
  );
  const save = vi.fn<AlbumStore["save"]>(() =>
    Promise.reject(new Error("Unexpected write")),
  );
  const setReleaseTrackVersion = vi.fn<
    NonNullable<AlbumStore["setReleaseTrackVersion"]>
  >(() => Promise.reject(new Error("Unexpected version change")));
  const store: AlbumStore = {
    list: () => Promise.resolve([tides, lake]),
    save,
    setReleaseTrackVersion,
    ...(supported ? { listReleaseTrackAudio: listAudio } : {}),
  };
  const board = createFakeBoardAdapter({
    projects: [
      makeBoardProject({
        projectFileId: "mix-file",
        locationId: "mix-location",
        fileName: duplicateNames ? "Same.flp" : "Mix.flp",
        stageId: "ws_finished",
      }),
      makeBoardProject({
        projectFileId: "demo-file",
        locationId: "demo-location",
        fileName: duplicateNames ? "Same.flp" : "Demo.flp",
        stageId: "ws_finished",
      }),
    ],
  });
  render(
    <MemoryRouter initialEntries={["/releases?album=tides"]}>
      <AlbumProvider store={store}>
        <ReleasesPage adapter={board} />
      </AlbumProvider>
    </MemoryRouter>,
  );
  return { user: userEvent.setup(), listAudio, save, setReleaseTrackVersion };
}

describe("release track audio exports", () => {
  it("uses the same distinct source labels as the version picker for duplicate FLP names", async () => {
    const { user, listAudio, save, setReleaseTrackVersion } = setup(true, true);
    listAudio.mockResolvedValueOnce([
      candidate("demo-export", {
        projectFileId: "demo-file",
        exportDisplayFilename: "Demo.wav",
      }),
      candidate("mix-export", { exportDisplayFilename: "Mix.wav" }),
    ]);
    const picker = await screen.findByRole("combobox", {
      name: "Album version for Same",
    });
    await user.click(picker);
    expect(
      await screen.findByRole("option", { name: "Same.flp · Version 1" }),
    ).toBeTruthy();
    expect(
      screen.getByRole("option", { name: "Same.flp · Version 2" }),
    ).toBeTruthy();
    await user.keyboard("{Escape}");
    await user.click(
      await screen.findByRole("button", {
        name: "View audio exports for Same",
      }),
    );
    const dialog = await screen.findByRole("dialog", {
      name: "Audio exports for Same",
    });
    const demo = (
      await within(dialog).findByRole("heading", { name: "Demo.wav" })
    ).closest("li")!;
    const mix = within(dialog)
      .getByRole("heading", { name: "Mix.wav" })
      .closest("li")!;
    expect(within(demo).getByText("Same.flp · Version 1")).toBeTruthy();
    expect(within(mix).getByText("Same.flp · Version 2")).toBeTruthy();
    expect(dialog.textContent).not.toContain("demo-file");
    expect(dialog.textContent).not.toContain("mix-file");
    expect(save).not.toHaveBeenCalled();
    expect(setReleaseTrackVersion).not.toHaveBeenCalled();
  });

  it("loads on demand, orders by date, and separates review from availability", async () => {
    const { user, listAudio, save } = setup();
    listAudio.mockResolvedValueOnce([
      candidate("old", {
        exportDisplayFilename: "Old.wav",
        modifiedAtMs: 1_600_000_000_000,
      }),
      candidate("new", {
        projectFileId: "demo-file",
        exportDisplayFilename: "Demo.mp3",
        format: "mp3",
        state: "suggested",
        modifiedAtMs: 1_800_000_000_000,
      }),
      candidate("rejected", {
        exportDisplayFilename: "Rejected.flac",
        format: "flac",
        state: "rejected",
        modifiedAtMs: 1_700_000_000_000,
      }),
      candidate("detached", {
        exportDisplayFilename: "Detached.wav",
        present: false,
        modifiedAtMs: 1_650_000_000_000,
      }),
      candidate("offline", {
        exportDisplayFilename: "Offline.wav",
        presence: "offline",
        present: false,
      }),
      candidate("denied", {
        exportDisplayFilename: "Denied.wav",
        presence: "permission_denied",
        present: false,
      }),
      candidate("missing", {
        exportDisplayFilename: "Missing.wav",
        presence: "missing",
        present: false,
      }),
    ]);
    const trigger = await screen.findByRole("button", {
      name: "View audio exports for Mix",
    });
    expect(listAudio).not.toHaveBeenCalled();
    await user.click(trigger);
    const dialog = await screen.findByRole("dialog", {
      name: "Audio exports for Mix",
    });
    const list = await within(dialog).findByRole("list", {
      name: "Audio exports",
    });
    expect(
      within(list)
        .getAllByRole("heading", { level: 3 })
        .map((el) => el.textContent),
    ).toEqual([
      "Demo.mp3",
      "Rejected.flac",
      "Offline.wav",
      "Denied.wav",
      "Missing.wav",
      "Detached.wav",
      "Old.wav",
    ]);
    expect(listAudio).toHaveBeenCalledWith(tides, "song-middle");
    expect(within(dialog).getByText("Demo.flp")).toBeTruthy();
    expect(within(dialog).getByText("MP3")).toBeTruthy();
    expect(within(dialog).getByText("Suggested")).toBeTruthy();
    expect(within(dialog).getByText("Rejected")).toBeTruthy();
    expect(within(dialog).getByText("Unavailable")).toBeTruthy();
    expect(within(dialog).getByText("Offline")).toBeTruthy();
    expect(within(dialog).getByText("Permission denied")).toBeTruthy();
    expect(within(dialog).getByText("Missing")).toBeTruthy();
    expect(
      within(dialog).getAllByText("Counts toward audio availability"),
    ).toHaveLength(2);
    expect(
      within(dialog).getAllByText("Does not count toward audio availability"),
    ).toHaveLength(5);
    expect(list.querySelectorAll("time")).toHaveLength(7);
    expect(save).not.toHaveBeenCalled();
    await user.click(within(dialog).getByRole("button", { name: "Close" }));
    await waitFor(() => expect(document.activeElement).toBe(trigger));
  });

  it("supports a safe retry, refresh, empty results and cancel with focus return", async () => {
    const { user, listAudio, save } = setup();
    listAudio
      .mockRejectedValueOnce(new Error("Sensitive /private/location"))
      .mockResolvedValueOnce([])
      .mockResolvedValueOnce([candidate("fresh")]);
    const trigger = await screen.findByRole("button", {
      name: "View audio exports for Mix",
    });
    await user.click(trigger);
    const dialog = await screen.findByRole("dialog", {
      name: "Audio exports for Mix",
    });
    expect(await within(dialog).findByRole("alert")).toHaveProperty(
      "textContent",
      "Could not load audio exports. Try again.Try again",
    );
    expect(within(dialog).queryByText(/Sensitive/)).toBeNull();
    await user.click(within(dialog).getByRole("button", { name: "Try again" }));
    expect(
      await within(dialog).findByText(
        "No audio exports are associated with this track.",
      ),
    ).toBeTruthy();
    expect(document.activeElement).toBe(
      within(dialog).getByRole("button", { name: "Refresh exports" }),
    );
    await user.click(
      within(dialog).getByRole("button", { name: "Refresh exports" }),
    );
    expect(
      await within(dialog).findByRole("heading", { name: "Mix.wav" }),
    ).toBeTruthy();
    fireEvent(
      dialog,
      new Event("cancel", { bubbles: false, cancelable: true }),
    );
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(document.activeElement).toBe(trigger);
    expect(listAudio).toHaveBeenCalledTimes(3);
    expect(save).not.toHaveBeenCalled();
  });

  it("ignores a late result after closing and keeps albums independent", async () => {
    const { user, listAudio, save } = setup();
    let resolve!: (rows: ReleaseAudioCandidate[]) => void;
    const delayed = new Promise<ReleaseAudioCandidate[]>((finish) => {
      resolve = finish;
    });
    listAudio.mockReturnValueOnce(delayed).mockResolvedValueOnce([
      candidate("lake-audio", {
        projectFileId: "demo-file",
        exportDisplayFilename: "Lake.mp3",
        format: "mp3",
      }),
    ]);
    await user.click(
      await screen.findByRole("button", { name: "View audio exports for Mix" }),
    );
    const first = await screen.findByRole("dialog", {
      name: "Audio exports for Mix",
    });
    expect(within(first).getByRole("status")).toHaveProperty(
      "textContent",
      "Loading audio exports…",
    );
    await user.click(within(first).getByRole("button", { name: "Close" }));
    await user.click(screen.getByRole("button", { name: "All albums" }));
    await user.click(await screen.findByRole("button", { name: /Lake/ }));
    await user.click(
      await screen.findByRole("button", {
        name: "View audio exports for Demo",
      }),
    );
    const second = await screen.findByRole("dialog", {
      name: "Audio exports for Demo",
    });
    expect(
      await within(second).findByRole("heading", { name: "Lake.mp3" }),
    ).toBeTruthy();
    await act(async () => {
      resolve([candidate("stale", { exportDisplayFilename: "Stale.wav" })]);
      await delayed;
    });
    expect(
      within(second).queryByRole("heading", { name: "Stale.wav" }),
    ).toBeNull();
    expect(listAudio).toHaveBeenNthCalledWith(1, tides, "song-middle");
    expect(listAudio).toHaveBeenNthCalledWith(2, lake, "song-middle");
    expect(save).not.toHaveBeenCalled();
  });

  it("keeps read-only audio status when the adapter does not support export lists", async () => {
    const { listAudio } = setup(false);
    expect(await screen.findByText("Suggested")).toBeTruthy();
    expect(
      screen.queryByRole("button", { name: /View audio exports/ }),
    ).toBeNull();
    expect(listAudio).not.toHaveBeenCalled();
  });
});
