import { fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter } from "react-router";
import { describe, expect, it, vi } from "vitest";
import { createFakeBoardAdapter, makeBoardProject } from "../board/fake";
import { AlbumProvider, ProjectAlbums } from "./Albums";
import { InitialCatalog, type Album } from "./albumSession";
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
