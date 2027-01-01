import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter } from "react-router";
import { describe, expect, it, vi } from "vitest";
import { LibraryAdapterError } from "../library/contracts";
import { AlbumProvider, ProjectAlbums } from "./Albums";
import type { Album, AlbumStore, TrackInfo } from "./albumSession";

function info(selected: string | null, versions: string[]): TrackInfo {
  return {
    projectId: "song-a",
    selected,
    versions,
    audio: "None",
    ready: true,
    reasons: [],
  };
}
function album(id: string, title: string, track: TrackInfo): Album {
  return {
    id,
    title,
    kind: "album",
    notes: "",
    archived: false,
    cover: null,
    tracks: [track.selected ?? track.versions[0]!],
    trackInfo: [track],
  };
}
const first = album("album-1", "Winter", info(null, ["a1", "a2"]));
const second = album("album-2", "Summer", info("a3", ["a3", "a4"]));

function setup(initial: Album[] = [first, second]) {
  let albums = initial;
  const save = vi.fn<AlbumStore["save"]>((before, after) => {
    if (!before) return Promise.reject(new LibraryAdapterError("internal"));
    const saved = {
      ...after,
      trackInfo: (before.trackInfo ?? []).filter((entry) =>
        after.tracks.some((file) => entry.versions.includes(file)),
      ),
    };
    albums = albums.map((entry) => (entry.id === saved.id ? saved : entry));
    return Promise.resolve(saved);
  });
  const undo = vi.fn<NonNullable<AlbumStore["undoRemoveReleaseMembership"]>>(
    (current) => {
      const restored = initial.find((entry) => entry.id === current.id)!;
      albums = albums.map((entry) =>
        entry.id === restored.id ? restored : entry,
      );
      return Promise.resolve(restored);
    },
  );
  const select = vi.fn<NonNullable<AlbumStore["setReleaseTrackVersion"]>>(
    (current, projectId, file) => {
      const changed: Album = {
        ...current,
        tracks: current.tracks.map((entry, i) =>
          current.trackInfo?.[i]?.projectId === projectId ? file : entry,
        ),
        trackInfo:
          current.trackInfo?.map((entry) =>
            entry.projectId === projectId
              ? { ...entry, selected: file }
              : entry,
          ) ?? [],
      };
      albums = albums.map((entry) =>
        entry.id === changed.id ? changed : entry,
      );
      return Promise.resolve(changed);
    },
  );
  const store: AlbumStore = {
    list: () => Promise.resolve(albums),
    save,
    setReleaseTrackVersion: select,
    undoRemoveReleaseMembership: undo,
  };
  render(
    <MemoryRouter>
      <AlbumProvider store={store}>
        <ProjectAlbums id="a1" />
      </AlbumProvider>
    </MemoryRouter>,
  );
  return { user: userEvent.setup(), select, undo, getAlbums: () => albums };
}

describe("project album version choices", () => {
  it("sets a null choice and keeps another album's selection and available versions independent", async () => {
    const { user, select, getAlbums } = setup();
    await user.click(await screen.findByText("Albums (2)"));
    const winter = screen.getByRole("combobox", {
      name: "Album version for Winter",
    });
    const summer = screen.getByRole("combobox", {
      name: "Album version for Summer",
    });
    expect(winter.textContent).toContain("No version selected");
    expect(screen.getAllByRole("checkbox", { checked: true })).toHaveLength(2);
    await user.click(winter);
    const options = screen.getAllByRole("option");
    expect(options.map((option) => option.textContent)).not.toContain(
      "Version 3",
    );
    await user.click(screen.getByRole("option", { name: "Version 1" }));
    await waitFor(() =>
      expect(winter.textContent).not.toContain("No version selected"),
    );
    expect(select).toHaveBeenCalledWith(first, "song-a", "a1");
    expect(getAlbums()[0]?.trackInfo?.[0]?.selected).toBe("a1");
    expect(getAlbums()[1]?.trackInfo?.[0]?.selected).toBe("a3");
    await user.click(summer);
    expect(
      within(screen.getByRole("listbox")).getAllByRole("option"),
    ).toHaveLength(2);
    await user.keyboard("{Escape}");
  });

  it("keeps the prior choice visible after a failed save", async () => {
    const { user, select } = setup([
      { ...first, trackInfo: [{ ...first.trackInfo![0]!, selected: "a1" }] },
    ]);
    select.mockRejectedValueOnce(new LibraryAdapterError("conflict"));
    await user.click(await screen.findByText("Albums (1)"));
    const choice = screen.getByRole("combobox", {
      name: "Album version for Winter",
    });
    await user.click(choice);
    await user.click(screen.getByRole("option", { name: "Version 2" }));
    expect(await screen.findByRole("alert")).toHaveProperty(
      "textContent",
      expect.stringContaining("could not be confirmed"),
    );
    expect(choice.textContent).toContain("Version 1");
  });

  it("recognizes a logical membership while keeping unrelated and archived choices separate", async () => {
    const archived = {
      ...first,
      trackInfo: [{ ...first.trackInfo![0]!, archived: true }],
    };
    const unrelated = album("album-3", "Other", {
      ...info("b1", ["b1", "b2"]),
      projectId: "a1",
    });
    const { user, select } = setup([archived, second, unrelated]);
    await user.click(await screen.findByText("Albums (2)"));
    expect(
      screen.getByRole("combobox", { name: "Album version for Winter" }),
    ).toHaveProperty("disabled", true);
    expect(screen.getByRole("checkbox", { name: "Summer" })).toHaveProperty(
      "checked",
      true,
    );
    expect(screen.getByRole("checkbox", { name: "Other" })).toHaveProperty(
      "checked",
      false,
    );
    expect(select).not.toHaveBeenCalled();
  });

  it("does not guess membership when a file maps to conflicting projects", async () => {
    const conflicting = album("album-3", "Other", {
      ...info("a1", ["a1"]),
      projectId: "song-b",
    });
    const { user, select } = setup([first, conflicting]);
    await user.click(await screen.findByText("Albums (0)"));
    expect(screen.getAllByRole("checkbox", { checked: false })).toHaveLength(2);
    for (const checkbox of screen.getAllByRole("checkbox"))
      expect(checkbox).toHaveProperty("disabled", true);
    expect(screen.queryByRole("combobox")).toBeNull();
    expect(select).not.toHaveBeenCalled();
  });

  it("offers undo after removing another album's version of the same song", async () => {
    const { user, undo } = setup();
    await user.click(await screen.findByText("Albums (2)"));
    await user.click(screen.getByRole("checkbox", { name: "Summer" }));
    const button = await screen.findByRole("button", {
      name: "Undo removal of Track from Summer",
    });
    expect(screen.getByRole("checkbox", { name: "Summer" })).toHaveProperty(
      "checked",
      false,
    );
    await user.click(button);
    await waitFor(() =>
      expect(screen.getByRole("checkbox", { name: "Summer" })).toHaveProperty(
        "checked",
        true,
      ),
    );
    expect(undo).toHaveBeenCalledWith(
      expect.objectContaining({ id: "album-2" }),
      "song-a",
    );
  });

  it("uses distinct labels for each album's version order", async () => {
    const reversed = album("album-3", "Autumn", info("a2", ["a2", "a1"]));
    const { user } = setup([first, reversed]);
    await user.click(await screen.findByText("Albums (2)"));
    await user.click(
      screen.getByRole("combobox", { name: "Album version for Autumn" }),
    );
    expect(
      within(screen.getByRole("listbox"))
        .getAllByRole("option")
        .map((option) => option.textContent),
    ).toEqual(["Version 1", "Version 2"]);
  });

  it("returns focus to the checkbox when choosing a single previously unselected version", async () => {
    const { user } = setup([album("album-1", "Winter", info(null, ["a1"]))]);
    await user.click(await screen.findByText("Albums (1)"));
    await user.click(
      screen.getByRole("combobox", { name: "Album version for Winter" }),
    );
    await user.click(screen.getByRole("option", { name: "Version 1" }));
    await waitFor(() => expect(screen.queryByRole("combobox")).toBeNull());
    await waitFor(() =>
      expect(document.activeElement).toBe(
        screen.getByRole("checkbox", { name: "Winter" }),
      ),
    );
  });
});
