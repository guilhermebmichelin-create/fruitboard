import { describe, expect, it, vi } from "vitest";
import { createNativeBoardAdapter } from "./native";
import type { Album, OwnedCover } from "../app/albumSession";

const release = {
  id: "record",
  title: "Winter",
  kind: "ep",
  notes: "Notes",
  archivedAtMs: null,
  requiresAudio: true,
  cover: null,
  completion: { totalTracks: 2 },
};
const owned = {
  artworkId: "art-1",
  mediaType: "png",
  widthPx: 3000,
  heightPx: 3000,
  byteSize: 12345,
  hasAlpha: false,
  available: true,
  warnings: ["cover_not_square"],
};
const emptyPage = (cover: unknown) => ({
  releases: [{ ...release, cover, completion: { totalTracks: 0 } }],
  hasMore: false,
  nextCursor: null,
});
const thumbnailPresent = {
  releaseId: "record",
  state: "present",
  mediaType: "png",
  dataBase64: "aGVsbG8=",
};
const first = {
  projectId: "song",
  selectedProjectFileId: "take_b",
  versionCount: 2,
  hasConfirmedAudio: true,
  hasSuggestedAudio: true,
  ready: true,
  blockingReasons: [],
};
const second = {
  projectId: "other",
  selectedProjectFileId: "take_c",
  versionCount: 1,
  hasConfirmedAudio: false,
  hasSuggestedAudio: true,
  ready: false,
  blockingReasons: ["Source missing or unavailable"],
};
const versions = {
  releaseId: "record",
  projectId: "song",
  versions: [{ projectFileId: "take_a" }, { projectFileId: "take_b" }],
};
const page = { releases: [release], hasMore: false, nextCursor: null };
const detail = { release, tracks: [first, second] };
function store(...responses: unknown[]) {
  const invoke = vi.fn<
    (command: string, args: Record<string, unknown>) => Promise<unknown>
  >(() =>
    Promise.resolve({
      status: "ok",
      schemaVersion: 1,
      correlationId: "correlation_00000000000000000000000000000001",
      data: responses.shift(),
    }),
  );
  return { invoke, adapter: createNativeBoardAdapter({ invoke }).releases! };
}
describe("native album catalog", () => {
  it("paginates releases and retains logical song identities when reordering and choosing a version", async () => {
    const { adapter, invoke } = store(
      { ...page, hasMore: true, nextCursor: "v1:1" },
      detail,
      versions,
      {
        ...page,
        releases: [
          {
            ...release,
            id: "archived",
            archivedAtMs: 5,
            completion: { totalTracks: 0 },
          },
        ],
      },
      { ...detail, tracks: [second, first] },
      versions,
      { ...first, selectedProjectFileId: "take_a" },
      {
        ...detail,
        tracks: [second, { ...first, selectedProjectFileId: "take_a" }],
      },
      versions,
    );
    const [record, archived] = await adapter.list();
    expect(invoke.mock.calls[0]?.[1]).toMatchObject({
      request: { archiveScope: "all" },
    });
    expect(record?.requiresAudio).toBe(true);
    expect(record?.trackInfo?.map((t) => t.audio)).toEqual([
      "Confirmed",
      "Suggested",
    ]);
    expect(record?.tracks).toEqual(["take_b", "take_c"]);
    expect(archived?.archived).toBe(true);
    expect(invoke.mock.calls[3]?.[1]).toMatchObject({
      request: { archiveScope: "all", cursor: "v1:1" },
    });
    const reordered = await adapter.save(record, {
      ...record!,
      tracks: ["take_c", "take_b"],
    });
    expect(invoke.mock.calls[4]).toEqual([
      "reorder_release_tracks",
      {
        request: {
          schemaVersion: 1,
          releaseId: "record",
          projectIds: ["other", "song"],
        },
      },
    ]);
    const picked = await adapter.save(reordered, {
      ...reordered,
      tracks: ["take_c", "take_a"],
    });
    expect(invoke.mock.calls[6]).toEqual([
      "set_release_track_version",
      {
        request: {
          schemaVersion: 1,
          releaseId: "record",
          projectId: "song",
          projectFileId: "take_a",
        },
      },
    ]);
    expect(picked.tracks).toEqual(["take_c", "take_a"]);
  });

  it("uses the assigned ID for edits, membership and archival", async () => {
    const empty = { ...release, completion: { totalTracks: 0 } };
    const { adapter, invoke } = store(
      empty,
      { ...empty, title: "New" },
      second,
      {
        release: { ...release, completion: { totalTracks: 1 } },
        tracks: [second],
      },
      { releaseId: "record", projectId: "other", removed: true },
      { release: empty, tracks: [] },
      { ...empty, archivedAtMs: 8 },
    );
    const draft: Album = {
      id: "draft",
      title: "Winter",
      notes: "Notes",
      kind: "ep",
      archived: false,
      cover: null,
      tracks: [],
    };
    const created = await adapter.save(undefined, draft);
    expect(created.id).toBe("record");
    const edited = await adapter.save(created, { ...created, title: "New" });
    expect(invoke.mock.calls[1]?.[1]).toMatchObject({
      request: {
        releaseId: "record",
        title: "New",
        kind: "ep",
        notes: "Notes",
      },
    });
    const added = await adapter.save(edited, { ...edited, tracks: ["take_c"] });
    expect(invoke.mock.calls[2]?.[1]).toMatchObject({
      request: { projectFileId: "take_c" },
    });
    const removed = await adapter.save(added, { ...added, tracks: [] });
    expect(invoke.mock.calls[4]?.[1]).toMatchObject({
      request: { projectId: "other" },
    });
    expect(
      (await adapter.save(removed, { ...removed, archived: true })).archived,
    ).toBe(true);
  });
  it("reads and writes project genres through the native commands", async () => {
    const present = {
      projectId: "song",
      fileGenreStatus: "present",
      fileGenre: "Techno",
      manualGenres: ["House"],
      effectiveSource: "file",
      effectiveGenres: ["Techno"],
    };
    const { adapter, invoke } = store(present, {
      projectId: "song",
      manualGenres: ["Disco"],
    });
    const board = createNativeBoardAdapter({ invoke });
    await expect(board.getProjectGenre!("song")).resolves.toEqual(present);
    expect(invoke.mock.calls[0]).toEqual([
      "get_project_genre",
      { request: { schemaVersion: 1, projectId: "song" } },
    ]);
    await expect(board.setManualGenres!("song", ["Disco"])).resolves.toEqual([
      "Disco",
    ]);
    expect(invoke.mock.calls[1]).toEqual([
      "set_manual_genres",
      { request: { schemaVersion: 1, projectId: "song", genres: ["Disco"] } },
    ]);
    void adapter;
  });
  it("rejects a genre response for another project", async () => {
    const { invoke } = store({
      projectId: "other",
      fileGenreStatus: "unknown",
      fileGenre: null,
      manualGenres: [],
      effectiveSource: "none",
      effectiveGenres: [],
    });
    const board = createNativeBoardAdapter({ invoke });
    await expect(board.getProjectGenre!("song")).rejects.toThrow();
  });
  it("rejects mismatched identities and repeating cursors", async () => {
    await expect(
      store(page, {
        ...detail,
        release: { ...release, id: "wrong" },
      }).adapter.list(),
    ).rejects.toThrow();
    const repeated = {
      releases: [{ ...release, completion: { totalTracks: 0 } }],
      hasMore: true,
      nextCursor: "v1:1",
    };
    await expect(store(repeated, repeated).adapter.list()).rejects.toThrow();
  });
});

describe("native release audio requirement", () => {
  const before: Album & { cover: OwnedCover } = {
    id: "record",
    title: "Winter",
    kind: "ep",
    notes: "Notes",
    archived: false,
    requiresAudio: false,
    cover: {
      owned: true,
      artworkId: "art-1",
      mediaType: "png",
      widthPx: 3000,
      heightPx: 3000,
      byteSize: 12345,
      hasAlpha: false,
      available: true,
      warnings: [],
      thumbnailUrl: "data:image/png;base64,aGVsbG8=",
    },
    tracks: ["take_b"],
  };

  it("writes each direction for the requested album and reads authoritative readiness", async () => {
    const initial = {
      ...release,
      requiresAudio: false,
      cover: owned,
      completion: { totalTracks: 2 },
    };
    const suggested = {
      ...second,
      projectId: "song",
      selectedProjectFileId: "take_b",
      ready: true,
      blockingReasons: [],
    };
    const noAudio = {
      ...second,
      hasSuggestedAudio: false,
      ready: true,
      blockingReasons: [],
    };
    const enabled = { ...initial, requiresAudio: true };
    const blocked = {
      ...noAudio,
      ready: false,
      blockingReasons: ["Audio missing or unavailable"],
    };
    const { adapter, invoke } = store(
      { releases: [initial], hasMore: false, nextCursor: null },
      { release: initial, tracks: [suggested, noAudio] },
      thumbnailPresent,
      enabled,
      { release: enabled, tracks: [suggested, blocked] },
      initial,
      { release: initial, tracks: [suggested, noAudio] },
    );
    const [original] = await adapter.list();
    const on = await adapter.save(original, {
      ...original!,
      requiresAudio: true,
    });
    expect(on.trackInfo?.map((t) => [t.audio, t.ready, t.reasons])).toEqual([
      ["Suggested", true, []],
      ["None", false, ["Audio missing or unavailable"]],
    ]);
    expect(on.cover).toMatchObject({
      artworkId: "art-1",
      thumbnailUrl: "data:image/png;base64,aGVsbG8=",
    });
    const off = await adapter.save(on, { ...on, requiresAudio: false });
    expect(off.trackInfo?.map((t) => t.ready)).toEqual([true, true]);
    expect(invoke.mock.calls.map((c) => c[0])).toEqual([
      "list_releases",
      "list_release_tracks",
      "get_release_cover_thumbnail",
      "set_release_audio_requirement",
      "list_release_tracks",
      "set_release_audio_requirement",
      "list_release_tracks",
    ]);
    expect(invoke.mock.calls[3]?.[1]).toEqual({
      request: { schemaVersion: 1, releaseId: "record", requiresAudio: true },
    });
    expect(invoke.mock.calls[5]?.[1]).toEqual({
      request: { schemaVersion: 1, releaseId: "record", requiresAudio: false },
    });
  });

  it("fetches a preview for a changed cover or a previously missing preview", async () => {
    for (const [cover, thumbnailUrl] of [
      [owned, null],
      [{ ...owned, artworkId: "art-2" }, before.cover.thumbnailUrl],
    ] as const) {
      const original: Album = {
        ...before,
        cover: { ...before.cover, thumbnailUrl },
      };
      const updated = { ...release, cover, completion: { totalTracks: 0 } };
      const { adapter, invoke } = store(
        updated,
        { release: updated, tracks: [] },
        thumbnailPresent,
      );
      const saved = await adapter.save(original, {
        ...original,
        requiresAudio: true,
      });
      expect(saved.cover).toMatchObject({
        artworkId: cover.artworkId,
        thumbnailUrl: "data:image/png;base64,aGVsbG8=",
      });
      expect(invoke.mock.calls.map((c) => c[0])).toEqual([
        "set_release_audio_requirement",
        "list_release_tracks",
        "get_release_cover_thumbnail",
      ]);
    }
  });

  it("rejects mixed, archived, and invalid-ID edits before dispatch", async () => {
    const { adapter, invoke } = store();
    for (const original of [
      { ...before, archived: true },
      { ...before, id: "invalid id" },
    ]) {
      await expect(
        adapter.save(original, { ...original, requiresAudio: true }),
      ).rejects.toThrow();
    }
    await expect(
      adapter.save(before, { ...before, requiresAudio: true, title: "Other" }),
    ).rejects.toThrow();
    expect(invoke).not.toHaveBeenCalled();
  });

  it("rejects wrong identities, stale values, and failed writes or reads", async () => {
    const enabled = { ...release, completion: { totalTracks: 0 } };
    const target = { ...before, requiresAudio: true };
    for (const response of [
      { ...enabled, id: "other-release" },
      { ...enabled, requiresAudio: false },
    ]) {
      const { adapter, invoke } = store(response);
      await expect(adapter.save(before, target)).rejects.toThrow();
      expect(invoke).toHaveBeenCalledTimes(1);
    }
    for (const response of [
      { release: { ...enabled, id: "other-release" }, tracks: [] },
      { release: { ...enabled, requiresAudio: false }, tracks: [] },
    ]) {
      const { adapter } = store(enabled, response);
      await expect(adapter.save(before, target)).rejects.toThrow();
    }
    const failedWrite = store();
    failedWrite.invoke.mockRejectedValueOnce(new Error("offline"));
    await expect(failedWrite.adapter.save(before, target)).rejects.toThrow();
    expect(failedWrite.invoke).toHaveBeenCalledTimes(1);
    const failedRead = store(enabled);
    failedRead.invoke.mockImplementationOnce(() =>
      Promise.resolve({
        status: "ok",
        schemaVersion: 1,
        correlationId: "correlation_00000000000000000000000000000001",
        data: enabled,
      }),
    );
    failedRead.invoke.mockRejectedValueOnce(new Error("offline"));
    await expect(failedRead.adapter.save(before, target)).rejects.toThrow();
    expect(before.requiresAudio).toBe(false);
  });
});

describe("native owned covers", () => {
  it("parses a strict owned cover, drops unknown fields, and skips the thumbnail fetch when unavailable", async () => {
    const { adapter, invoke } = store(
      emptyPage({ ...owned, available: false, unexpected: "drop me" }),
    );
    const [album] = await adapter.list();
    expect(album?.cover).toEqual({
      owned: true,
      artworkId: "art-1",
      mediaType: "png",
      widthPx: 3000,
      heightPx: 3000,
      byteSize: 12345,
      hasAlpha: false,
      available: false,
      warnings: ["cover_not_square"],
      thumbnailUrl: null,
    });
    expect(invoke.mock.calls.map((c) => c[0])).toEqual(["list_releases"]);
  });

  it("rejects malformed owned-cover rows", async () => {
    const badCovers: unknown[] = [
      { ...owned, mediaType: "gif" },
      { ...owned, widthPx: 0 },
      { ...owned, widthPx: 16_385 },
      { ...owned, widthPx: 8000, heightPx: 8000 },
      { ...owned, byteSize: 0 },
      { ...owned, byteSize: 64 * 1024 * 1024 + 1 },
      { ...owned, hasAlpha: "yes" },
      { ...owned, available: 1 },
      { ...owned, warnings: [42] },
      { ...owned, warnings: "cover_not_square" },
      { ...owned, artworkId: "bad id!" },
      "cover",
    ];
    for (const cover of badCovers)
      await expect(store(emptyPage(cover)).adapter.list()).rejects.toThrow();
    const noCover: Record<string, unknown> = { ...release };
    delete noCover["cover"];
    await expect(
      store({
        releases: [{ ...noCover, completion: { totalTracks: 0 } }],
        hasMore: false,
        nextCursor: null,
      }).adapter.list(),
    ).rejects.toThrow();
  });

  it("fetches the thumbnail only for an available cover and builds the PNG data URL", async () => {
    const { adapter, invoke } = store(emptyPage(owned), thumbnailPresent);
    const [album] = await adapter.list();
    expect(album?.cover).toMatchObject({
      owned: true,
      thumbnailUrl: "data:image/png;base64,aGVsbG8=",
    });
    expect(invoke.mock.calls[1]).toEqual([
      "get_release_cover_thumbnail",
      { request: { schemaVersion: 1, releaseId: "record" } },
    ]);
  });

  it("never fetches a thumbnail when the release has no cover", async () => {
    const { adapter, invoke } = store(emptyPage(null));
    const [album] = await adapter.list();
    expect(album?.cover).toBeNull();
    expect(invoke.mock.calls.map((c) => c[0])).toEqual(["list_releases"]);
  });

  it("degrades only that sleeve for missing, mismatched, or oversize thumbnails", async () => {
    const cases: unknown[] = [
      {
        releaseId: "record",
        state: "missing",
        mediaType: null,
        dataBase64: null,
      },
      { releaseId: "record", state: "none", mediaType: null, dataBase64: null },
      { ...thumbnailPresent, releaseId: "other" },
      { ...thumbnailPresent, mediaType: "jpeg" },
      { ...thumbnailPresent, dataBase64: null },
      { ...thumbnailPresent, dataBase64: "A".repeat(2_796_204) },
      { ...thumbnailPresent, dataBase64: "not base64!" },
    ];
    for (const thumbnail of cases) {
      const { adapter } = store(emptyPage(owned), thumbnail);
      const [album] = await adapter.list();
      expect(album?.cover).toMatchObject({
        owned: true,
        artworkId: "art-1",
        thumbnailUrl: null,
      });
    }
  });

  it("survives a failing thumbnail command without failing the list", async () => {
    const invoke = vi
      .fn<
        (command: string, args: Record<string, unknown>) => Promise<unknown>
      >()
      .mockResolvedValueOnce({
        status: "ok",
        schemaVersion: 1,
        correlationId: "correlation_00000000000000000000000000000001",
        data: emptyPage(owned),
      })
      .mockRejectedValueOnce(new Error("offline"));
    const { releases } = createNativeBoardAdapter({ invoke });
    const [album] = await releases!.list();
    expect(album?.cover).toMatchObject({ owned: true, thumbnailUrl: null });
  });

  it("treats a cancelled pick as a silent no-op", async () => {
    const { adapter, invoke } = store({ cancelled: true, release: null });
    await expect(adapter.pickReleaseCover!("record")).resolves.toBeNull();
    expect(invoke.mock.calls).toEqual([
      [
        "pick_release_cover",
        { request: { schemaVersion: 1, releaseId: "record" } },
      ],
    ]);
  });

  it("replaces the cover on a successful pick and fetches its thumbnail", async () => {
    const picked = { ...release, cover: { ...owned, artworkId: "art-2" } };
    const { adapter, invoke } = store(
      { cancelled: false, release: picked },
      thumbnailPresent,
    );
    const album = await adapter.pickReleaseCover!("record");
    expect(album?.cover).toMatchObject({
      owned: true,
      artworkId: "art-2",
      thumbnailUrl: "data:image/png;base64,aGVsbG8=",
    });
    expect(invoke.mock.calls.map((c) => c[0])).toEqual([
      "pick_release_cover",
      "get_release_cover_thumbnail",
    ]);
  });

  it("binds pick responses to the requested release", async () => {
    await expect(
      store({
        cancelled: false,
        release: { ...release, id: "other", cover: owned },
      }).adapter.pickReleaseCover!("record"),
    ).rejects.toThrow();
    await expect(
      store({ cancelled: true, release: { ...release, cover: owned } }).adapter
        .pickReleaseCover!("record"),
    ).rejects.toThrow();
    await expect(
      store({ cancelled: false, release: { ...release } }).adapter
        .pickReleaseCover!("record"),
    ).rejects.toThrow();
  });

  it("unsets only that album's cover on remove", async () => {
    const { adapter, invoke } = store({ ...release, cover: null });
    const album = await adapter.removeReleaseCover!("record");
    expect(album.cover).toBeNull();
    expect(invoke.mock.calls).toEqual([
      [
        "remove_release_cover",
        { request: { schemaVersion: 1, releaseId: "record" } },
      ],
    ]);
    await expect(
      store({ ...release, cover: owned }).adapter.removeReleaseCover!("record"),
    ).rejects.toThrow();
  });

  it("issues no cover command when an owned cover is unchanged through save", async () => {
    const unavailable = { ...owned, available: false };
    const { adapter, invoke } = store(emptyPage(unavailable), {
      ...release,
      title: "New",
      cover: unavailable,
    });
    const [before] = await adapter.list();
    const saved = await adapter.save(before, { ...before!, title: "New" });
    expect(saved.title).toBe("New");
    expect(saved.cover).toMatchObject({ owned: true, artworkId: "art-1" });
    expect(invoke.mock.calls.map((c) => c[0])).toEqual([
      "list_releases",
      "rename_release",
    ]);
  });

  it("routes unsetting an owned cover through the save patch to remove_release_cover", async () => {
    const unavailable = { ...owned, available: false };
    const { adapter, invoke } = store(emptyPage(unavailable), {
      ...release,
      cover: null,
    });
    const [before] = await adapter.list();
    const saved = await adapter.save(before, { ...before!, cover: null });
    expect(saved.cover).toBeNull();
    expect(invoke.mock.calls.map((c) => c[0])).toEqual([
      "list_releases",
      "remove_release_cover",
    ]);
  });
});
