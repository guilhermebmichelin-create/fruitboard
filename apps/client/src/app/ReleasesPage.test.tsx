import { act, fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter } from "react-router";
import { describe, expect, it, vi } from "vitest";
import {
  createFakeBoardAdapter,
  makeBoardProject,
  type FakeGenreSeed,
} from "../board/fake";
import { AlbumProvider, ProjectAlbums } from "./Albums";
import {
  InitialCatalog,
  type Album,
  type AlbumStore,
  type OwnedCover,
} from "./albumSession";
import { LibraryAdapterError } from "../library/contracts";
import { ReleasesPage } from "./ReleasesPage";

function board() {
  return createFakeBoardAdapter({
    projects: [
      makeBoardProject({
        projectFileId: "a",
        locationId: "a1",
        fileName: "First.flp",
        stageId: "ws_idea",
      }),
      makeBoardProject({
        projectFileId: "a",
        locationId: "a2",
        fileName: "Copy.flp",
        stageId: "ws_idea",
      }),
      makeBoardProject({
        projectFileId: "b",
        locationId: "b & 1",
        fileName: "Second.flp",
        stageId: "ws_finished",
      }),
    ],
  });
}
function genreBoard(genres: Readonly<Record<string, FakeGenreSeed>>) {
  return createFakeBoardAdapter({
    projects: [
      makeBoardProject({
        projectFileId: "a",
        locationId: "a1",
        fileName: "First.flp",
        stageId: "ws_finished",
      }),
      makeBoardProject({
        projectFileId: "b",
        locationId: "b & 1",
        fileName: "Second.flp",
        stageId: "ws_finished",
        tags: ["live", "demo"],
      }),
      makeBoardProject({
        projectFileId: "c",
        locationId: "c1",
        fileName: "Third.flp",
        stageId: "ws_finished",
      }),
    ],
    genres,
  });
}
const genreAlbum: Album = {
  id: "record",
  title: "Tides",
  archived: false,
  kind: "album",
  cover: null,
  notes: "",
  tracks: ["b"],
  trackInfo: [
    {
      projectId: "song-b",
      selected: "b",
      versions: ["b"],
      audio: "None",
      ready: true,
      reasons: [],
    },
  ],
};
const album: Album = {
  id: "record",
  title: "Tides",
  archived: false,
  kind: "album",
  cover: null,
  notes: "",
  tracks: ["b"],
};
function setup(
  adapter: ReturnType<typeof board>,
  albums: Album[] = [],
  group = false,
) {
  render(
    <MemoryRouter>
      <InitialCatalog.Provider
        value={{
          albums,
          songs: group
            ? [
                {
                  title: "First Song",
                  versions: [
                    { id: "a", name: "Demo" },
                    { id: "b", name: "Final take" },
                  ],
                },
              ]
            : [],
        }}
      >
        <AlbumProvider>
          <ReleasesPage adapter={adapter} />
          {group && <ProjectAlbums id="a" />}
        </AlbumProvider>
      </InitialCatalog.Provider>
    </MemoryRouter>,
  );
  return userEvent.setup();
}
const button = (name: string | RegExp) => screen.getByRole("button", { name });
describe("release drafts", () => {
  it("keeps a failed edit available and opens the database-assigned ID after retry", async () => {
    const user = userEvent.setup();
    const save = vi
      .fn()
      .mockRejectedValueOnce(new Error("write failed"))
      .mockResolvedValue({ ...album, tracks: [] });
    render(
      <MemoryRouter>
        <AlbumProvider store={{ list: () => Promise.resolve([]), save }}>
          <ReleasesPage adapter={board()} />
        </AlbumProvider>
      </MemoryRouter>,
    );
    await user.click(await screen.findByRole("button", { name: "New album" }));
    await user.type(screen.getByPlaceholderText("Album title"), "Tides");
    await user.click(button("Save album"));
    expect(await screen.findByText(/Your edits are still here/)).toBeTruthy();
    expect(screen.getByDisplayValue("Tides")).toBeTruthy();
    await user.click(button("Save album"));
    expect(await screen.findByRole("heading", { name: "Tides" })).toBeTruthy();
    expect(screen.queryByText(/Session preview/)).toBeNull();
  });
  it("snaps a swipe to the next cover and opens only on the following tap", async () => {
    const user = setup(board(), [
      album,
      { ...album, id: "next", title: "North" },
    ]);
    const first = button(/Tides/);
    const second = button(/North/);
    const rail = first.parentElement!;
    const scrollTo = vi.fn();
    Object.defineProperties(rail, {
      scrollWidth: { value: 620 },
      clientWidth: { value: 300 },
      setPointerCapture: { value: vi.fn() },
      scrollTo: { value: scrollTo },
    });
    vi.spyOn(second, "getBoundingClientRect").mockReturnValue(
      new DOMRect(320, 0, 300, 300),
    );
    const pointer = {
      pointerType: "touch",
      pointerId: 5,
      isPrimary: true,
      button: 0,
      clientY: 40,
    };
    fireEvent.pointerDown(first, { ...pointer, clientX: 230 });
    fireEvent.pointerMove(first, { ...pointer, clientX: 145 });
    fireEvent.pointerUp(rail, { ...pointer, clientX: 145 });
    fireEvent.click(first, { detail: 1 });
    expect(scrollTo).toHaveBeenCalledWith({ left: 320 });
    expect(screen.queryByText("Tracklist")).toBeNull();
    await user.click(second);
    expect(screen.getByRole("heading", { name: "North" })).toBeTruthy();
  });
  it("starts empty even with projects, creates a named album and sequences selected files only", async () => {
    const adapter = board();
    const user = setup(adapter);
    expect(
      screen.getByRole("heading", { name: "Your first album" }),
    ).toBeTruthy();
    await user.click(button("New album"));
    await user.click(button("Save album"));
    expect(screen.getByRole("alert").textContent).toMatch(/Enter a title/);
    await user.type(screen.getByLabelText("Title"), "North");
    await user.click(button("Save album"));
    expect(screen.getByText("No cover")).toBeTruthy();
    await user.click(button("Add tracks"));
    expect(screen.getAllByRole("button", { name: /^Add .*flp/ })).toHaveLength(
      2,
    );
    await user.click(button(/^Add (First|Copy)/));
    await user.click(button("Add Second.flp"));
    await user.click(button("Done"));
    expect(screen.getByText("1 unfinished")).toBeTruthy();
    expect(
      screen.getByRole("link", { name: /Second/ }).getAttribute("href"),
    ).toBe("/project/b?location=b%20%26%201");
    await user.click(button("Move Second up"));
    const list = screen.getByRole("list");
    expect(within(list).getAllByRole("listitem")[0]?.textContent).toContain(
      "Second",
    );
    await user.click(button(/^Remove (First|Copy) from album/));
    expect(screen.getAllByText("Ready")).toHaveLength(2);
    await user.click(button("Archive album"));
    expect(button(/North/)).toBeTruthy();
    expect((await adapter.getBoard()).projects).toHaveLength(3);
    await user.click(button(/North/));
    await user.click(button("Restore album"));
    expect(button(/North/).textContent).toContain("1 track");
  });
  it("keeps the previous cover on decode failure and requires confirmation to remove it", async () => {
    const user = setup(board(), [{ ...album, cover: { print: 1, seed: 34 } }]);
    await user.click(button(/Tides/));
    await user.upload(
      screen.getByLabelText("Album cover"),
      new File(["broken"], "invalid.png", { type: "image/png" }),
    );
    expect(await screen.findByRole("alert")).toBeTruthy();
    await user.click(button("Remove cover"));
    await user.click(button("Cancel"));
    expect(button("Replace cover")).toBeTruthy();
    await user.click(button("Remove cover"));
    await user.click(button("Confirm removal"));
    expect(button("Add cover")).toBeTruthy();
  });
  it("allows a different version per album and one track per song", async () => {
    const user = setup(
      board(),
      [album, { ...album, id: "other", title: "Lake", tracks: ["b"] }],
      true,
    );
    await user.click(button(/Tides/));
    expect(
      await screen.findAllByText("Final take", { selector: "bdi" }),
    ).toHaveLength(3);
    await user.click(button("Add tracks"));
    expect(button("Added Second.flp").hasAttribute("disabled")).toBe(true);
    await user.click(button("Done"));
    await user.click(screen.getByText(/Albums \(2\)/));
    const trigger = screen.getByRole("combobox", {
      name: "Album version for Tides",
    });
    await user.click(trigger);
    await user.click(screen.getByRole("option", { name: "Demo" }));
    expect(
      screen.getByRole("combobox", { name: "Album version for Lake" })
        .textContent,
    ).toContain("Final take");
    expect(screen.getByText("1 unfinished")).toBeTruthy();
    expect(
      (await screen.findByRole("link", { name: /First Song/ })).getAttribute(
        "href",
      ),
    ).toMatch(/^\/project\/a\?/);
  });
  it("accepts liner notes at exactly 20,000 UTF-16 units and rejects one more on create", async () => {
    const user = setup(board());
    await user.click(button("New album"));
    await user.type(screen.getByLabelText("Title"), "Tides");
    const notes = screen.getByRole("textbox", { name: /Release notes/ });
    // U+1D11E is a surrogate pair: 2 UTF-16 units per symbol.
    const exact = "\u{1D11E}".repeat(10_000);
    expect(exact.length).toBe(20_000);
    fireEvent.change(notes, { target: { value: exact + "x" } });
    await user.click(button("Save album"));
    expect(
      await screen.findByText(/Release notes can be at most 20,000/),
    ).toBeTruthy();
    expect((notes as HTMLTextAreaElement).value).toBe(exact + "x");
    expect(screen.getByRole("heading", { name: "New album" })).toBeTruthy();
    fireEvent.change(notes, { target: { value: exact } });
    await user.click(button("Save album"));
    expect(await screen.findByRole("heading", { name: "Tides" })).toBeTruthy();
    expect(screen.queryByText(/Release notes can be at most/)).toBeNull();
  });
  it("rejects over-limit liner notes on edit without changing the saved notes", async () => {
    const user = setup(board(), [{ ...album, notes: "Original liner notes" }]);
    await user.click(button(/Tides/));
    await user.click(button("Edit album"));
    const notes = screen.getByRole("textbox", { name: /Release notes/ });
    const over = "\u{1D11E}".repeat(10_000) + "x";
    fireEvent.change(notes, { target: { value: over } });
    await user.click(button("Save album"));
    expect(
      await screen.findByText(/Release notes can be at most 20,000/),
    ).toBeTruthy();
    expect((notes as HTMLTextAreaElement).value).toBe(over);
    await user.click(button("Cancel"));
    expect(screen.getByText("Original liner notes")).toBeTruthy();
    await user.click(button("Edit album"));
    fireEvent.change(screen.getByRole("textbox", { name: /Release notes/ }), {
      target: { value: "\u{1D11E}".repeat(10_000) },
    });
    await user.click(button("Save album"));
    expect(await screen.findByRole("heading", { name: /^Tides/ })).toBeTruthy();
  });
  it("marks archived members and does not count a failed read as a ready album", async () => {
    const adapter = board();
    await adapter.setProjectArchived("b", true);
    vi.spyOn(adapter, "getBoard").mockRejectedValueOnce(new Error("private"));
    const user = setup(adapter, [album]);
    await user.click(await screen.findByRole("button", { name: "Try again" }));
    expect(await screen.findByText("All tracks archived")).toBeTruthy();
    await user.click(button(/Tides/));
    expect(screen.getByText("Archived")).toBeTruthy();
  });
});

describe("release track genres", () => {
  it("shows the FLP file genre while present, with tags beside it, and caches per project", async () => {
    const adapter = genreBoard({
      "song-b": {
        fileGenreStatus: "present",
        fileGenre: "Techno",
        manualGenres: ["House"],
      },
    });
    const twoVersions: Album = {
      ...genreAlbum,
      tracks: ["a", "b"],
      trackInfo: [
        {
          projectId: "song-b",
          selected: "a",
          versions: ["a", "b"],
          audio: "None",
          ready: true,
          reasons: [],
        },
        {
          projectId: "song-b",
          selected: "a",
          versions: ["a", "b"],
          audio: "None",
          ready: true,
          reasons: [],
        },
      ],
    };
    const user = setup(adapter, [twoVersions]);
    await user.click(button(/Tides/));
    expect(await screen.findAllByText("Techno")).toHaveLength(2);
    expect(screen.getAllByText("live · demo")).toHaveLength(1);
    expect(screen.queryByText("House")).toBeNull();
    expect(adapter.calls.getProjectGenre).toBe(1);
  });
  it("returns manual genres when confirmed-empty, says No genre set when empty, and — when unknown", async () => {
    const adapter = genreBoard({
      "song-a": {
        fileGenreStatus: "confirmed-empty",
        manualGenres: ["House", "Disco"],
      },
      "song-b": { fileGenreStatus: "confirmed-empty" },
      "song-c": { fileGenreStatus: "unknown" },
    });
    const three: Album = {
      ...genreAlbum,
      tracks: ["a", "b", "c"],
      trackInfo: ["song-a", "song-b", "song-c"].map((projectId, i) => ({
        projectId,
        selected: ["a", "b", "c"][i]!,
        versions: [["a", "b", "c"][i]!],
        audio: "None" as const,
        ready: true,
        reasons: [],
      })),
    };
    const user = setup(adapter, [three]);
    await user.click(button(/Tides/));
    expect(await screen.findByText("House, Disco")).toBeTruthy();
    expect(screen.getByText("No genre set")).toBeTruthy();
    const list = screen.getByRole("list");
    expect(within(list).getAllByText("—")).toHaveLength(1);
  });
  it("edits manual genres with duplicate and length errors that keep prior values", async () => {
    const adapter = genreBoard({
      "song-b": { fileGenreStatus: "confirmed-empty" },
    });
    const user = setup(adapter, [genreAlbum]);
    await user.click(button(/Tides/));
    expect(await screen.findByText("No genre set")).toBeTruthy();
    await user.click(button("Edit manual genres for Second"));
    expect(
      screen.getByText(/genre saved in the FLP file wins while it is present/),
    ).toBeTruthy();
    const input = screen.getByLabelText("Manual genre for Second");
    await user.type(input, " House ");
    await user.click(button("Add genre"));
    expect(await screen.findByText("House")).toBeTruthy();
    await user.type(input, "house");
    await user.click(button("Add genre"));
    expect(
      await screen.findByText(/already in the manual genres/),
    ).toBeTruthy();
    expect(screen.getAllByText("House")).toHaveLength(1);
    fireEvent.change(input, { target: { value: "x".repeat(81) } });
    await user.click(button("Add genre"));
    expect(await screen.findByText(/1 to 80 characters/)).toBeTruthy();
    await user.click(button("Save manual genres for Second"));
    expect(await screen.findByText("House")).toBeTruthy();
    expect(screen.queryByText(/previous genres are unchanged/)).toBeNull();
    await expect(adapter.getProjectGenre!("song-b")).resolves.toMatchObject({
      manualGenres: ["House"],
      effectiveGenres: ["House"],
    });
  });
  it("rejects a ninth manual genre and a failed save without changing prior values", async () => {
    const prior = ["G1", "G2", "G3", "G4", "G5", "G6", "G7", "G8"];
    const adapter = genreBoard({
      "song-b": {
        fileGenreStatus: "confirmed-empty",
        manualGenres: prior,
      },
    });
    const user = setup(adapter, [genreAlbum]);
    await user.click(button(/Tides/));
    const label = prior.join(", ");
    expect(await screen.findByText(label)).toBeTruthy();
    await user.click(button("Edit manual genres for Second"));
    const input = screen.getByLabelText("Manual genre for Second");
    await user.type(input, "G9");
    await user.click(button("Add genre"));
    expect(await screen.findByText(/at most 8 manual genres/)).toBeTruthy();
    await user.click(button("Cancel"));
    expect(screen.getByText(label)).toBeTruthy();
    await user.click(button("Edit manual genres for Second"));
    vi.spyOn(adapter, "setManualGenres").mockRejectedValueOnce(
      new Error("write failed"),
    );
    await user.click(button("Save manual genres for Second"));
    expect(
      await screen.findByText(/Could not save the manual genres/),
    ).toBeTruthy();
    await user.click(button("Cancel"));
    expect(screen.getByText(label)).toBeTruthy();
    await expect(adapter.getProjectGenre!("song-b")).resolves.toMatchObject({
      manualGenres: prior,
    });
  });
});

describe("release audio requirement", () => {
  const initial: Album = {
    ...album,
    requiresAudio: false,
    tracks: ["b", "a", "c"],
    trackInfo: [
      {
        projectId: "suggested",
        selected: "b",
        versions: ["b"],
        audio: "Suggested",
        ready: true,
        reasons: [],
      },
      {
        projectId: "silent",
        selected: "a",
        versions: ["a"],
        audio: "None",
        ready: true,
        reasons: [],
      },
      {
        projectId: "archived",
        selected: "c",
        versions: ["c"],
        audio: "None",
        ready: false,
        reasons: ["Archived"],
      },
    ],
  };
  const required: Album = {
    ...initial,
    requiresAudio: true,
    trackInfo: initial.trackInfo!.map((track) =>
      track.projectId === "silent"
        ? { ...track, ready: false, reasons: ["Audio missing or unavailable"] }
        : track,
    ),
  };
  function setupAudio(albums: Album[], save: AlbumStore["save"]) {
    render(
      <MemoryRouter>
        <AlbumProvider store={{ list: () => Promise.resolve(albums), save }}>
          <ReleasesPage adapter={board()} />
        </AlbumProvider>
      </MemoryRouter>,
    );
    return userEvent.setup();
  }
  function audioCheckbox() {
    return screen.getByRole<HTMLInputElement>("checkbox", {
      name: "Require audio for this album",
    });
  }

  it("waits for the saved rule and updates active readiness while retaining archived counts", async () => {
    let finish!: (value: Album) => void;
    const pending = new Promise<Album>((resolve) => {
      finish = resolve;
    });
    const save = vi
      .fn<AlbumStore["save"]>()
      .mockReturnValueOnce(pending)
      .mockResolvedValueOnce(initial);
    const other: Album = { ...initial, id: "other", title: "Lake" };
    const user = setupAudio([initial, other], save);
    await user.click(await screen.findByRole("button", { name: /Tides/ }));
    expect(
      screen.getByText("Ready · 1 archived").getAttribute("data-ready"),
    ).toBe("true");
    const control = audioCheckbox();
    expect(control.checked).toBe(false);
    expect(
      screen.getByText(/Available confirmed or suggested exports count/),
    ).toBeTruthy();
    control.focus();
    await user.keyboard(" ");
    expect(save).toHaveBeenCalledWith(initial, {
      ...initial,
      requiresAudio: true,
    });
    expect(control.disabled).toBe(true);
    expect(control.checked).toBe(false);
    await user.click(control);
    expect(save).toHaveBeenCalledTimes(1);
    await act(async () => {
      finish(required);
      await pending;
    });
    expect(control.checked).toBe(true);
    expect(control.disabled).toBe(false);
    expect(document.activeElement).toBe(control);
    expect(
      screen.getByText("1 not ready · 1 archived").getAttribute("data-ready"),
    ).toBe("false");
    expect(screen.getByText("Suggested")).toBeTruthy();
    expect(screen.getByText("Audio missing or unavailable")).toBeTruthy();
    expect(
      await screen.findByText("Audio is required for this album."),
    ).toBeTruthy();
    await user.click(button("All albums"));
    await user.click(button(/Lake/));
    expect(audioCheckbox().checked).toBe(false);
    await user.click(button("All albums"));
    await user.click(button(/Tides/));
    const savedControl = audioCheckbox();
    expect(savedControl.checked).toBe(true);
    await user.click(savedControl);
    expect(save).toHaveBeenLastCalledWith(required, {
      ...required,
      requiresAudio: false,
    });
    expect(
      await screen.findByText("Audio is optional for this album."),
    ).toBeTruthy();
    expect(savedControl.checked).toBe(false);
    expect(screen.getByText("Ready · 1 archived")).toBeTruthy();
    expect(save).toHaveBeenCalledTimes(2);
  });

  it("keeps the previous value on failure and permits a retry", async () => {
    const save = vi
      .fn<AlbumStore["save"]>()
      .mockRejectedValueOnce(new Error("write failed"))
      .mockResolvedValueOnce(required);
    const user = setupAudio([initial], save);
    await user.click(await screen.findByRole("button", { name: /Tides/ }));
    const control = audioCheckbox();
    await user.click(control);
    expect(await screen.findByRole("alert")).toHaveProperty(
      "textContent",
      expect.stringContaining("Album changes could not be confirmed."),
    );
    expect(control.checked).toBe(false);
    expect(control.disabled).toBe(false);
    expect(screen.getByText("Ready · 1 archived")).toBeTruthy();
    await user.click(control);
    expect(
      await screen.findByText("Audio is required for this album."),
    ).toBeTruthy();
    expect(control.checked).toBe(true);
    expect(screen.queryByRole("alert")).toBeNull();
    expect(save).toHaveBeenCalledTimes(2);
  });

  it("keeps archived albums read-only and never marks all archived tracks ready", async () => {
    const archived: Album = {
      ...initial,
      archived: true,
      requiresAudio: true,
      tracks: ["c"],
      trackInfo: [initial.trackInfo![2]!],
    };
    const save = vi.fn<AlbumStore["save"]>();
    const user = setupAudio([archived], save);
    await user.click(await screen.findByRole("button", { name: /Archived/ }));
    await user.click(button(/Tides/));
    expect(audioCheckbox().checked).toBe(true);
    expect(audioCheckbox().disabled).toBe(true);
    expect(
      screen.getByText("All tracks archived").getAttribute("data-ready"),
    ).toBe("false");
    await user.click(audioCheckbox());
    expect(save).not.toHaveBeenCalled();
  });

  it("does not mark an empty album ready", async () => {
    const user = setupAudio(
      [{ ...initial, tracks: [], trackInfo: [] }],
      vi.fn<AlbumStore["save"]>(),
    );
    await user.click(await screen.findByRole("button", { name: /Tides/ }));
    expect(screen.getByText("No tracks yet").getAttribute("data-ready")).toBe(
      "false",
    );
  });

  it("leaves the session preview without a native audio control", async () => {
    const user = setup(board(), [initial]);
    await user.click(button(/Tides/));
    expect(
      screen.queryByRole("checkbox", { name: "Require audio for this album" }),
    ).toBeNull();
  });
});

describe("owned release covers (native picker)", () => {
  const ownedCover = (over: Partial<OwnedCover> = {}): OwnedCover => ({
    owned: true,
    artworkId: "art-1",
    mediaType: "png",
    widthPx: 3000,
    heightPx: 3000,
    byteSize: 1234,
    hasAlpha: false,
    available: true,
    warnings: [],
    thumbnailUrl: "data:image/png;base64,aGVsbG8=",
    ...over,
  });
  const ownedAlbum: Album = {
    ...album,
    cover: ownedCover({ warnings: ["cover_not_square"] }),
  };
  function setupNative(albums: Album[], store: Partial<AlbumStore>) {
    render(
      <MemoryRouter>
        <AlbumProvider
          store={{
            list: () => Promise.resolve(albums),
            save: (_before, after) => Promise.resolve(after),
            ...store,
          }}
        >
          <ReleasesPage adapter={board()} />
        </AlbumProvider>
      </MemoryRouter>,
    );
    return userEvent.setup();
  }

  it("uses the native picker (no file input), states backend bounds, and shows warnings as plain text", async () => {
    const pickReleaseCover = vi.fn(() =>
      Promise.resolve({ ...ownedAlbum, cover: ownedCover() }),
    );
    const user = setupNative([ownedAlbum], {
      pickReleaseCover,
      removeReleaseCover: (id) =>
        Promise.resolve({ ...ownedAlbum, id, cover: null }),
    });
    await user.click(await screen.findByRole("button", { name: /Tides/ }));
    expect(screen.queryByLabelText("Album cover")).toBeNull();
    expect(screen.getByText(/at most 64 MiB, 16,384 px per side/)).toBeTruthy();
    expect(screen.getByText("The cover is not square.")).toBeTruthy();
    expect(screen.queryByRole("alert")).toBeNull();
    await user.click(button("Replace cover"));
    expect(pickReleaseCover).toHaveBeenCalledWith("record");
    expect(await screen.findByText(/3000 × 3000 · PNG/)).toBeTruthy();
    expect(screen.queryByText("The cover is not square.")).toBeNull();
  });

  it("keeps the current cover silently when the native picker is cancelled", async () => {
    const user = setupNative([ownedAlbum], {
      pickReleaseCover: () => Promise.resolve(null),
      removeReleaseCover: (id) =>
        Promise.resolve({ ...ownedAlbum, id, cover: null }),
    });
    await user.click(await screen.findByRole("button", { name: /Tides/ }));
    await user.click(button("Replace cover"));
    expect(await screen.findByText("The cover is not square.")).toBeTruthy();
    expect(button("Replace cover")).toBeTruthy();
    expect(screen.queryByRole("alert")).toBeNull();
  });

  async function rejectedPick(code: "unsupported" | "resource_limit") {
    const user = setupNative([ownedAlbum], {
      pickReleaseCover: () => Promise.reject(new LibraryAdapterError(code)),
      removeReleaseCover: (id) =>
        Promise.resolve({ ...ownedAlbum, id, cover: null }),
    });
    await user.click(await screen.findByRole("button", { name: /Tides/ }));
    await user.click(button("Replace cover"));
    expect(button("Replace cover")).toBeTruthy();
    expect(screen.queryByText("The cover is not square.")).toBeTruthy();
  }

  it("shows an unsupported alert and keeps the previous cover", async () => {
    await rejectedPick("unsupported");
    expect(await screen.findByText(/format is not supported/)).toBeTruthy();
  });

  it("shows a too-large alert and keeps the previous cover", async () => {
    await rejectedPick("resource_limit");
    expect(await screen.findByText(/cover is too large/)).toBeTruthy();
  });

  it("removing a cover clears only that album after confirmation", async () => {
    const other: Album = {
      ...album,
      id: "other",
      title: "Lake",
      cover: ownedCover({ artworkId: "art-9" }),
    };
    const removeReleaseCover = vi.fn((id: string) =>
      Promise.resolve({ ...ownedAlbum, id, cover: null }),
    );
    const user = setupNative([ownedAlbum, other], {
      pickReleaseCover: () => Promise.resolve(null),
      removeReleaseCover,
    });
    await user.click(await screen.findByRole("button", { name: /Tides/ }));
    await user.click(button("Remove cover"));
    await user.click(button("Cancel"));
    expect(button("Replace cover")).toBeTruthy();
    await user.click(button("Remove cover"));
    await user.click(button("Confirm removal"));
    expect(removeReleaseCover).toHaveBeenCalledWith("record");
    expect(
      await screen.findByRole("button", { name: "Add cover" }),
    ).toBeTruthy();
    await user.click(button("All albums"));
    expect(screen.getByText("No cover")).toBeTruthy();
    const lake = button(/Lake/);
    expect(lake.querySelector('img[src^="data:image/png"]')).toBeTruthy();
  });

  it("shows the unavailable placeholder for an owned copy that is gone", async () => {
    const gone: Album = {
      ...album,
      cover: ownedCover({ available: false, thumbnailUrl: null }),
    };
    setupNative([gone], {
      pickReleaseCover: () => Promise.resolve(null),
      removeReleaseCover: (id) => Promise.resolve({ ...gone, id, cover: null }),
    });
    expect(await screen.findByText("Cover unavailable")).toBeTruthy();
  });

  it("hides the picker on archived albums", async () => {
    const archivedAlbum: Album = { ...ownedAlbum, archived: true };
    const user = setupNative([archivedAlbum], {
      pickReleaseCover: () => Promise.resolve(null),
      removeReleaseCover: (id) =>
        Promise.resolve({ ...archivedAlbum, id, cover: null }),
    });
    await user.click(await screen.findByRole("button", { name: /Archived/ }));
    await user.click(await screen.findByRole("button", { name: /Tides/ }));
    expect(screen.queryByRole("button", { name: "Replace cover" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Add cover" })).toBeNull();
    expect(screen.queryByLabelText("Album cover")).toBeNull();
  });
});
