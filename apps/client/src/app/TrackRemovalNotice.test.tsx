import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter } from "react-router";
import { describe, expect, it, vi } from "vitest";
import { createFakeBoardAdapter, makeBoardProject } from "../board/fake";
import { LibraryAdapterError } from "../library/contracts";
import { AlbumProvider, ProjectAlbums } from "./Albums";
import { ReleasesPage } from "./ReleasesPage";
import {
  InitialCatalog,
  type Album,
  type AlbumStore,
  type TrackInfo,
} from "./albumSession";

function track(
  projectId: string,
  selected: string,
  versions = [selected],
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
const tracks = [
  track("song-a", "a"),
  track("song-b", "b2", ["b1", "b2"]),
  track("song-c", "c"),
];
const album: Album = {
  id: "album-a",
  title: "Tides",
  kind: "album",
  notes: "",
  archived: false,
  cover: null,
  tracks: ["a", "b2", "c"],
  trackInfo: tracks,
};
const other: Album = { ...album, id: "album-b", title: "Lake" };

function setup(albums = [album, other], project = false, supportsUndo = true) {
  let rows = albums;
  const list = vi.fn<AlbumStore["list"]>(() => Promise.resolve(rows));
  const save = vi.fn<AlbumStore["save"]>((before, after) => {
    const saved = {
      ...after,
      trackInfo: after.tracks.map(
        (id) =>
          before?.trackInfo?.find((entry) => entry.versions.includes(id)) ??
          tracks.find((entry) => entry.versions.includes(id))!,
      ),
    };
    rows = rows.map((entry) => (entry.id === saved.id ? saved : entry));
    return Promise.resolve(saved);
  });
  const undo = vi.fn<NonNullable<AlbumStore["undoRemoveReleaseMembership"]>>(
    (current, projectId) => {
      const original = albums.find((entry) => entry.id === current.id)!;
      const index = original.trackInfo!.findIndex(
        (entry) => entry.projectId === projectId,
      );
      const restored = {
        ...current,
        tracks: [
          ...current.tracks.slice(0, index),
          original.tracks[index]!,
          ...current.tracks.slice(index),
        ],
        trackInfo: [
          ...(current.trackInfo ?? []).slice(0, index),
          original.trackInfo![index]!,
          ...(current.trackInfo ?? []).slice(index),
        ],
      };
      rows = rows.map((entry) => (entry.id === current.id ? restored : entry));
      return Promise.resolve(restored);
    },
  );
  const store: AlbumStore = {
    list,
    save,
    ...(supportsUndo ? { undoRemoveReleaseMembership: undo } : {}),
  };
  const board = createFakeBoardAdapter({
    projects: [
      ["a", "First.flp"],
      ["b1", "Demo.flp"],
      ["b2", "Middle.flp"],
      ["c", "Last.flp"],
    ].map(([projectFileId, fileName]) =>
      makeBoardProject({
        projectFileId: projectFileId!,
        locationId: projectFileId! + "-location",
        fileName: fileName!,
        stageId: "ws_finished",
      }),
    ),
  });
  render(
    <MemoryRouter initialEntries={["/releases?album=album-a"]}>
      <AlbumProvider store={store}>
        {project ? <ProjectAlbums id="b1" /> : <ReleasesPage adapter={board} />}
      </AlbumProvider>
    </MemoryRouter>,
  );
  return { user: userEvent.setup(), list, save, undo };
}

// A frame can run before React commits the changed tracklist or checkbox.
async function withImmediateFrame(action: () => Promise<void>) {
  const frame = vi
    .spyOn(window, "requestAnimationFrame")
    .mockImplementation((callback) => {
      callback(0);
      return 1;
    });
  try {
    await action();
  } finally {
    frame.mockRestore();
  }
}

describe("track removal undo", () => {
  it("focuses Undo after the removal notice mounts, even with an early frame", async () => {
    const { user } = setup();
    const remove = await screen.findByRole("button", {
      name: "Remove Middle from album",
    });
    await withImmediateFrame(() => user.click(remove));
    const button = await screen.findByRole("button", {
      name: "Undo removal of Middle from Tides",
    });
    expect(document.activeElement).toBe(button);
  });

  it("waits for removal, restores a middle track's selected version, and returns focus", async () => {
    const { user, save, undo } = setup();
    let complete!: (value: Album) => void;
    const pending = new Promise<Album>((resolve) => {
      complete = resolve;
    });
    save.mockReturnValueOnce(pending);
    const remove = await screen.findByRole<HTMLButtonElement>("button", {
      name: "Remove Middle from album",
    });
    await user.click(remove);
    expect(screen.queryByRole("button", { name: /Undo removal/ })).toBeNull();
    expect(remove.disabled).toBe(true);
    await act(async () => {
      complete({
        ...album,
        tracks: ["a", "c"],
        trackInfo: [tracks[0]!, tracks[2]!],
      });
      await pending;
    });
    const button = await screen.findByRole("button", {
      name: "Undo removal of Middle from Tides",
    });
    await waitFor(() => expect(document.activeElement).toBe(button));
    await withImmediateFrame(() => user.click(button));
    expect(undo).toHaveBeenCalledWith(
      expect.objectContaining({ id: "album-a", tracks: ["a", "c"] }),
      "song-b",
    );
    const link = await screen.findByRole("link", { name: "Middle" });
    const rows = within(screen.getByRole("list")).getAllByRole("listitem");
    expect(rows[1]?.contains(link)).toBe(true);
    await waitFor(() => expect(document.activeElement).toBe(rows[1]));
    expect(
      screen.getByText("Middle restored to Tides at position 2."),
    ).toBeTruthy();
    expect(screen.queryByRole("button", { name: /Undo removal/ })).toBeNull();
  });

  it("offers undo for an empty album and retries a temporary failure", async () => {
    const single = { ...album, tracks: ["b2"], trackInfo: [tracks[1]!] };
    const { user, undo } = setup([single]);
    undo.mockRejectedValueOnce(new LibraryAdapterError("unavailable"));
    await user.click(
      await screen.findByRole("button", { name: "Remove Middle from album" }),
    );
    expect(
      await screen.findByText(/No tracks yet. Add a project/),
    ).toBeTruthy();
    const button = await screen.findByRole("button", {
      name: /Undo removal of Middle/,
    });
    await user.click(button);
    expect(await screen.findByRole("alert")).toHaveProperty(
      "textContent",
      "Could not undo the removal. Try again.",
    );
    await waitFor(() => expect(document.activeElement).toBe(button));
    expect(screen.queryByText(/restored to Tides/)).toBeNull();
    await user.click(button);
    expect(await screen.findByRole("link", { name: "Middle" })).toBeTruthy();
    expect(undo).toHaveBeenCalledTimes(2);
  });

  it("requires a reload for a conflict and clears the offer after reloading", async () => {
    const { user, undo, list } = setup();
    undo.mockRejectedValueOnce(new LibraryAdapterError("conflict"));
    await user.click(
      await screen.findByRole("button", { name: "Remove Middle from album" }),
    );
    await user.click(
      await screen.findByRole("button", { name: /Undo removal of Middle/ }),
    );
    expect(await screen.findByRole("alert")).toHaveProperty(
      "textContent",
      "Could not confirm the track was restored. Reload albums to check the tracklist.",
    );
    expect(
      screen.queryByRole("button", { name: /Undo removal of Middle/ }),
    ).toBeNull();
    const reload = screen.getByRole("button", { name: "Reload albums" });
    await waitFor(() => expect(document.activeElement).toBe(reload));
    await user.click(reload);
    await waitFor(() =>
      expect(
        screen.queryByRole("button", { name: /Dismiss removal/ }),
      ).toBeNull(),
    );
    expect(list).toHaveBeenCalledTimes(2);
  });

  it("does not offer undo for a failed removal or an unsupported native store", async () => {
    const { user, save } = setup([album], false, false);
    save.mockRejectedValueOnce(new LibraryAdapterError("unavailable"));
    await user.click(
      await screen.findByRole("button", { name: "Remove Middle from album" }),
    );
    expect(await screen.findByRole("alert")).toBeTruthy();
    expect(screen.queryByRole("button", { name: /Undo removal/ })).toBeNull();
    await user.click(
      screen.getByRole("button", { name: "Remove Middle from album" }),
    );
    await waitFor(() =>
      expect(
        screen.queryByRole("button", { name: "Remove Middle from album" }),
      ).toBeNull(),
    );
    expect(
      within(screen.getByRole("list")).getAllByRole("listitem"),
    ).toHaveLength(2);
    expect(screen.queryByRole("button", { name: /Undo removal/ })).toBeNull();
  });

  it("supersedes the previous offer and clears it when the track is re-added", async () => {
    const { user } = setup();
    await user.click(
      await screen.findByRole("button", { name: "Remove Middle from album" }),
    );
    expect(
      await screen.findByRole("button", { name: /Undo removal of Middle/ }),
    ).toBeTruthy();
    await user.click(
      screen.getByRole("button", { name: "Remove Last from album" }),
    );
    expect(
      await screen.findByRole("button", { name: /Undo removal of Last/ }),
    ).toBeTruthy();
    expect(
      screen.queryByRole("button", { name: /Undo removal of Middle/ }),
    ).toBeNull();
    await user.click(screen.getByRole("button", { name: "Add tracks" }));
    await user.click(
      await screen.findByRole("button", { name: "Add Last.flp" }),
    );
    await user.click(screen.getByRole("button", { name: "Done" }));
    expect(screen.queryByRole("button", { name: /Undo removal/ })).toBeNull();
  });

  it("clears the offer when the remaining tracks are reordered", async () => {
    const { user } = setup();
    await user.click(
      await screen.findByRole("button", { name: "Remove Middle from album" }),
    );
    expect(
      await screen.findByRole("button", { name: /Undo removal of Middle/ }),
    ).toBeTruthy();
    await user.click(screen.getByRole("button", { name: "Move Last up" }));
    await waitFor(() =>
      expect(screen.queryByRole("button", { name: /Undo removal/ })).toBeNull(),
    );
    const rows = within(screen.getByRole("list")).getAllByRole("listitem");
    expect(rows[0]?.textContent).toContain("Last");
  });

  it("dismisses the offer and focuses Add tracks", async () => {
    const { user } = setup();
    await user.click(
      await screen.findByRole("button", { name: "Remove Middle from album" }),
    );
    await user.click(
      await screen.findByRole("button", { name: /Dismiss removal of Middle/ }),
    );
    expect(screen.queryByRole("button", { name: /Undo removal/ })).toBeNull();
    await waitFor(() =>
      expect(document.activeElement).toBe(
        screen.getByRole("button", { name: "Add tracks" }),
      ),
    );
  });

  it("keeps offers associated with their album across navigation", async () => {
    const { user } = setup();
    await user.click(
      await screen.findByRole("button", { name: "Remove Middle from album" }),
    );
    expect(
      await screen.findByRole("button", {
        name: /Undo removal of Middle from Tides/,
      }),
    ).toBeTruthy();
    await user.click(screen.getByRole("button", { name: "All albums" }));
    await user.click(screen.getByRole("button", { name: /Lake/ }));
    expect(screen.queryByRole("button", { name: /Undo removal/ })).toBeNull();
    expect(
      screen.getByRole("button", { name: "Remove Middle from album" }),
    ).toBeTruthy();
    await user.click(screen.getByRole("button", { name: "All albums" }));
    await user.click(screen.getByRole("button", { name: /Tides/ }));
    expect(
      screen.getByRole("button", { name: /Undo removal of Middle from Tides/ }),
    ).toBeTruthy();
  });

  it("undoes removal from the project album checkbox", async () => {
    const { user, undo } = setup([album], true);
    await user.click(await screen.findByText(/Albums \(1\)/));
    const checkbox = screen.getByRole("checkbox", { name: "Tides" });
    await withImmediateFrame(() => user.click(checkbox));
    const button = await screen.findByRole("button", {
      name: "Undo removal of Track from Tides",
    });
    await waitFor(() => expect(document.activeElement).toBe(button));
    await withImmediateFrame(() => user.click(button));
    await waitFor(() => expect(checkbox).toHaveProperty("checked", true));
    expect(undo).toHaveBeenCalledWith(
      expect.objectContaining({ id: "album-a" }),
      "song-b",
    );
    await waitFor(() => expect(document.activeElement).toBe(checkbox));
  });

  it("leaves archived albums read-only", async () => {
    const { user } = setup([{ ...album, archived: true }], true);
    await user.click(await screen.findByText(/Albums \(1\)/));
    expect(
      screen.getByRole("checkbox", { name: /Tides.*archived/ }),
    ).toHaveProperty("disabled", true);
    expect(screen.queryByRole("button", { name: /Undo removal/ })).toBeNull();
  });

  it("restores the exact local preview order and version", async () => {
    const board = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "a",
          locationId: "loc-a",
          fileName: "First.flp",
          stageId: "ws_finished",
        }),
        makeBoardProject({
          projectFileId: "b2",
          locationId: "loc-b",
          fileName: "Middle.flp",
          stageId: "ws_finished",
        }),
        makeBoardProject({
          projectFileId: "c",
          locationId: "loc-c",
          fileName: "Last.flp",
          stageId: "ws_finished",
        }),
      ],
    });
    render(
      <MemoryRouter initialEntries={["/releases?album=album-a"]}>
        <InitialCatalog.Provider value={{ albums: [album] }}>
          <AlbumProvider>
            <ReleasesPage adapter={board} />
          </AlbumProvider>
        </InitialCatalog.Provider>
      </MemoryRouter>,
    );
    const user = userEvent.setup();
    await user.click(
      await screen.findByRole("button", { name: "Remove Middle from album" }),
    );
    await user.click(
      await screen.findByRole("button", { name: /Undo removal of Middle/ }),
    );
    const middle = await screen.findByRole("link", { name: "Middle" });
    expect(middle.getAttribute("href")).toContain("/project/b2");
    expect(
      within(screen.getByRole("list"))
        .getAllByRole("listitem")[1]
        ?.contains(middle),
    ).toBe(true);
  });
});
