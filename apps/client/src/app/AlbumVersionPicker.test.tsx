import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter } from "react-router";
import { describe, expect, it, vi } from "vitest";
import { createFakeBoardAdapter, makeBoardProject } from "../board/fake";
import { LibraryAdapterError } from "../library/contracts";
import { AlbumProvider } from "./Albums";
import { ReleasesPage } from "./ReleasesPage";
import {
  InitialCatalog,
  type Album,
  type AlbumStore,
  type TrackInfo,
} from "./albumSession";

function track(
  projectId: string,
  selected: string | null,
  versions: string[],
): TrackInfo {
  return {
    projectId,
    selected,
    versions,
    audio: "None",
    ready: true,
    reasons: [],
  };
}

const opening = track("song-opening", "opening", ["opening"]);
const middle = track("song-middle", "mix", ["demo", "mix"]);
const closing = track("song-closing", "closing", ["closing"]);
const tides: Album = {
  id: "tides",
  title: "Tides",
  kind: "album",
  notes: "",
  cover: null,
  archived: false,
  tracks: ["opening", "mix", "closing"],
  trackInfo: [opening, middle, closing],
};
const lake: Album = {
  ...tides,
  id: "lake",
  title: "Lake",
  tracks: ["alternate"],
  trackInfo: [track("song-middle", "alternate", ["demo", "mix", "alternate"])],
};

function board() {
  return createFakeBoardAdapter({
    projects: [
      ["opening", "Opening.flp"],
      ["demo", "Demo.flp"],
      ["mix", "Mix.flp"],
      ["alternate", "Alternate.flp"],
      ["closing", "Closing.flp"],
    ].map(([id, fileName]) =>
      makeBoardProject({
        projectFileId: id!,
        locationId: id! + "-location",
        fileName: fileName!,
        stageId: "ws_finished",
      }),
    ),
  });
}

function setup(albums = [tides, lake], supportsVersion = true) {
  let rows = albums;
  const removed = new Map<
    string,
    { info: TrackInfo; file: string; index: number }
  >();
  const list = vi.fn<AlbumStore["list"]>(() => Promise.resolve(rows));
  const save = vi.fn<AlbumStore["save"]>((before, after) => {
    if (!before) return Promise.reject(new Error("Unexpected creation"));
    const info = before.trackInfo ?? [];
    const index = before.tracks.findIndex((id) => !after.tracks.includes(id));
    if (index >= 0 && info[index])
      removed.set(before.id, {
        info: info[index],
        file: before.tracks[index]!,
        index,
      });
    const saved = {
      ...after,
      trackInfo: after.tracks.map((id) =>
        info.find((entry) => entry.versions.includes(id))!,
      ),
    };
    rows = rows.map((row) => (row.id === after.id ? saved : row));
    return Promise.resolve(saved);
  });
  const setVersion = vi.fn<NonNullable<AlbumStore["setReleaseTrackVersion"]>>(
    (album, projectId, fileId) => {
      const info = album.trackInfo!.find(
        (entry) => entry.projectId === projectId,
      )!;
      const index = album.trackInfo!.indexOf(info);
      const saved = {
        ...album,
        tracks: album.tracks.map((id, i) => (i === index ? fileId : id)),
        trackInfo: album.trackInfo!.map((entry, i) =>
          i === index ? { ...entry, selected: fileId } : entry,
        ),
      };
      rows = rows.map((row) => (row.id === album.id ? saved : row));
      return Promise.resolve(saved);
    },
  );
  const undo = vi.fn<NonNullable<AlbumStore["undoRemoveReleaseMembership"]>>(
    (album, projectId) => {
      const receipt = removed.get(album.id)!;
      if (receipt.info.projectId !== projectId)
        return Promise.reject(new Error("Wrong project"));
      const tracks = album.tracks.slice();
      const trackInfo = album.trackInfo!.slice();
      tracks.splice(receipt.index, 0, receipt.file);
      trackInfo.splice(receipt.index, 0, receipt.info);
      const saved = { ...album, tracks, trackInfo };
      rows = rows.map((row) => (row.id === album.id ? saved : row));
      return Promise.resolve(saved);
    },
  );
  const store: AlbumStore = {
    list,
    save,
    undoRemoveReleaseMembership: undo,
    ...(supportsVersion ? { setReleaseTrackVersion: setVersion } : {}),
  };
  render(
    <MemoryRouter initialEntries={["/releases?album=tides"]}>
      <AlbumProvider store={store}>
        <ReleasesPage adapter={board()} />
      </AlbumProvider>
    </MemoryRouter>,
  );
  return {
    user: userEvent.setup(),
    setVersion,
    save,
    list,
    undo,
    rows: () => rows,
  };
}

describe("album version picker", () => {
  it("changes only this membership and returns keyboard focus to its picker", async () => {
    const { user, setVersion, save, rows } = setup();
    const picker = await screen.findByRole("combobox", {
      name: "Album version for Mix",
    });
    await user.click(picker);
    expect(screen.getByRole("option", { name: "Demo.flp" })).toBeTruthy();
    expect(screen.queryByRole("option", { name: "Alternate.flp" })).toBeNull();
    await user.keyboard("{Home}{Enter}");
    await waitFor(() =>
      expect(setVersion).toHaveBeenCalledWith(
        expect.objectContaining({
          id: "tides",
          tracks: ["opening", "mix", "closing"],
        }),
        "song-middle",
        "demo",
      ),
    );
    await waitFor(() => expect(document.activeElement).toBe(picker));
    expect(picker.textContent).toContain("Demo.flp");
    expect(rows()[0]?.tracks).toEqual(["opening", "demo", "closing"]);
    expect(rows()[1]).toEqual(lake);
    expect(save).not.toHaveBeenCalled();
    expect(
      screen.getByText("Mix album version changed to Demo.flp."),
    ).toBeTruthy();
    await user.click(screen.getByRole("button", { name: "All albums" }));
    await user.click(screen.getByRole("button", { name: /Lake/ }));
    expect(
      await screen.findByRole("combobox", {
        name: "Album version for Alternate",
      }),
    ).toHaveProperty("textContent", expect.stringContaining("Alternate.flp"));
  });

  it("allows the first file to be selected when the stored selection is null", async () => {
    const unselected: Album = {
      ...tides,
      tracks: ["demo"],
      trackInfo: [track("song-middle", null, ["demo"])],
    };
    const { user, setVersion } = setup([unselected]);
    const picker = await screen.findByRole("combobox", {
      name: "Album version for Demo",
    });
    const row = picker.closest("li");
    expect(picker.textContent).toContain("No version selected");
    await user.click(picker);
    await user.keyboard("{ArrowDown}{Enter}");
    await waitFor(() =>
      expect(setVersion).toHaveBeenCalledWith(
        expect.objectContaining({ id: "tides" }),
        "song-middle",
        "demo",
      ),
    );
    expect(
      await screen.findByText("Demo.flp", {
        selector: ".album-version-picker > bdi",
      }),
    ).toBeTruthy();
    await waitFor(() => expect(document.activeElement).toBe(row));
  });

  it("keeps the old selection and focus after an unconfirmed write, then clears the error on reload", async () => {
    const { user, setVersion, list } = setup([
      {
        ...tides,
        trackInfo: [
          { ...opening, versions: ["opening", "opening-alt"] },
          middle,
          closing,
        ],
      },
    ]);
    let reject!: (error: Error) => void;
    const pending = new Promise<Album>((_resolve, fail) => {
      reject = fail;
    });
    setVersion.mockReturnValueOnce(pending);
    const picker = await screen.findByRole<HTMLButtonElement>("combobox", {
      name: "Album version for Mix",
    });
    await user.click(picker);
    await user.click(screen.getByRole("option", { name: "Demo.flp" }));
    expect(picker.disabled).toBe(true);
    await act(async () => {
      reject(new LibraryAdapterError("unavailable"));
      await pending.catch(() => {});
    });
    expect(
      await screen.findByText("Version change unconfirmed. Reload albums."),
    ).toBeTruthy();
    await waitFor(() => expect(document.activeElement).toBe(picker));
    expect(picker.textContent).toContain("Mix.flp");
    expect(screen.getByRole("alert").textContent).toContain(
      "Album changes could not be confirmed.",
    );
    await user.click(screen.getByRole("button", { name: "Reload albums" }));
    await waitFor(() => expect(list).toHaveBeenCalledTimes(2));
    await waitFor(() =>
      expect(
        screen.queryByText("Version change unconfirmed. Reload albums."),
      ).toBeNull(),
    );
    expect(picker.textContent).toContain("Mix.flp");
    setVersion.mockRejectedValueOnce(new LibraryAdapterError("unavailable"));
    const other = screen.getByRole("combobox", {
      name: "Album version for Opening",
    });
    await user.click(other);
    await user.click(screen.getByRole("option", { name: "Version 2" }));
    expect(
      await screen.findByText("Version change unconfirmed. Reload albums."),
    ).toBeTruthy();
    expect(
      screen.getAllByText("Version change unconfirmed. Reload albums."),
    ).toHaveLength(1);
    expect(
      document.getElementById(picker.getAttribute("aria-describedby")!)
        ?.textContent,
    ).not.toContain("unconfirmed");
  });

  it("disables selection for archived albums, archived projects and unsupported stores", async () => {
    const { user } = setup([{ ...tides, archived: true }]);
    const archived = await screen.findByRole("combobox", {
      name: "Album version for Mix",
    });
    expect(archived).toHaveProperty("disabled", true);
    await user.click(archived);
    expect(screen.queryByRole("listbox")).toBeNull();
  });

  it("disables the picker for an archived project or a store without version selection", async () => {
    const archived = { ...middle, archived: true };
    const { unmount } = render(
      <MemoryRouter initialEntries={["/releases?album=tides"]}>
        <InitialCatalog.Provider
          value={{
            albums: [{ ...tides, trackInfo: [opening, archived, closing] }],
          }}
        >
          <AlbumProvider>
            <ReleasesPage adapter={board()} />
          </AlbumProvider>
        </InitialCatalog.Provider>
      </MemoryRouter>,
    );
    expect(
      await screen.findByRole("combobox", { name: "Album version for Mix" }),
    ).toHaveProperty("disabled", true);
    unmount();
    setup([tides], false);
    expect(
      await screen.findByRole("combobox", { name: "Album version for Mix" }),
    ).toHaveProperty("disabled", true);
  });

  it("shows distinguishable labels without exposing paths or raw identifiers", async () => {
    const preview: Album = { ...tides, tracks: ["v1"] };
    delete preview.trackInfo;
    const { user } = (() => {
      render(
        <MemoryRouter initialEntries={["/releases?album=tides"]}>
          <InitialCatalog.Provider
            value={{
              albums: [preview],
              songs: [
                {
                  title: "Song",
                  versions: [
                    { id: "v1", name: "C:\\Synthetic\\private\\Shared.flp" },
                    { id: "v2", name: "/private/Shared.flp" },
                    { id: "v3", name: "v3" },
                  ],
                },
              ],
            }}
          >
            <AlbumProvider>
              <ReleasesPage adapter={createFakeBoardAdapter()} />
            </AlbumProvider>
          </InitialCatalog.Provider>
        </MemoryRouter>,
      );
      return { user: userEvent.setup() };
    })();
    await user.click(
      await screen.findByRole("combobox", { name: "Album version for Song" }),
    );
    const options = within(screen.getByRole("listbox")).getAllByRole("option");
    expect(options.map((option) => option.textContent)).toEqual([
      "Shared.flp · Version 1",
      "Shared.flp · Version 2",
      "Version 3",
    ]);
    expect(screen.queryByText(/private|v3/)).toBeNull();
  });

  it("preserves a version change when undoing a different track removal", async () => {
    const { user, rows, undo } = setup();
    await user.click(
      await screen.findByRole("button", { name: "Remove Opening from album" }),
    );
    await screen.findByRole("button", { name: /Undo removal of Opening/ });
    await user.click(
      screen.getByRole("combobox", { name: "Album version for Mix" }),
    );
    await user.click(screen.getByRole("option", { name: "Demo.flp" }));
    await waitFor(() => expect(rows()[0]?.tracks).toEqual(["demo", "closing"]));
    await user.click(
      screen.getByRole("button", { name: /Undo removal of Opening/ }),
    );
    await waitFor(() => expect(undo).toHaveBeenCalled());
    await waitFor(() =>
      expect(rows()[0]?.tracks).toEqual(["opening", "demo", "closing"]),
    );
    const list = screen.getByRole("list");
    expect(within(list).getAllByRole("listitem")).toHaveLength(3);
    expect(
      screen.getByRole("combobox", { name: "Album version for Demo" })
        .textContent,
    ).toContain("Demo.flp");
  });
});
