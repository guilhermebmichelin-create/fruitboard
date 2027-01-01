import { describe, expect, it, vi } from "vitest";
import type { Album } from "../app/albumSession";
import { createNativeBoardAdapter } from "./native";

const correlationId = "correlation_00000000000000000000000000000001";
const ok = (data: unknown) => ({
  status: "ok",
  schemaVersion: 1,
  correlationId,
  data,
});
const failure = (code: string) => ({
  status: "error",
  schemaVersion: 1,
  correlationId,
  error: { code },
});
const cover = {
  artworkId: "art-1",
  mediaType: "png",
  widthPx: 3000,
  heightPx: 3000,
  byteSize: 12345,
  hasAlpha: false,
  available: true,
  warnings: [],
};
const release = {
  id: "album-1",
  title: "Winter",
  kind: "album",
  notes: "",
  archivedAtMs: null,
  requiresAudio: false,
  cover,
  completion: { totalTracks: 3 },
};
function track(
  projectId: string,
  selectedProjectFileId: string,
  rankKey: number,
  trackNumber: number,
) {
  return {
    id: "membership-" + projectId,
    projectId,
    selectedProjectFileId,
    rankKey,
    trackNumber,
    versionCount: 1,
    hasConfirmedAudio: false,
    hasSuggestedAudio: false,
    ready: true,
    blockingReasons: [],
  };
}
const first = track("logical-a", "file-a", 0, 1);
const middle = {
  ...track("logical-b", "file-b2", 3, 2),
  versionCount: 2,
};
const last = track("logical-c", "file-c", 7, 3);
const versions = {
  releaseId: "album-1",
  projectId: "logical-b",
  versions: [{ projectFileId: "file-b1" }, { projectFileId: "file-b2" }],
};
const thumbnail = {
  releaseId: "album-1",
  state: "present",
  mediaType: "png",
  dataBase64: "aGVsbG8=",
};
function store(...responses: unknown[]) {
  const invoke = vi.fn<
    (command: string, args: Record<string, unknown>) => Promise<unknown>
  >(() => Promise.resolve(ok(responses.shift())));
  return { invoke, albums: createNativeBoardAdapter({ invoke }).releases! };
}
const empty: Album = {
  id: "album-1",
  title: "Winter",
  kind: "album",
  notes: "",
  archived: false,
  requiresAudio: false,
  cover: null,
  tracks: [],
  trackInfo: [],
};

describe("native release membership undo", () => {
  it("restores the logical project in its original position and selected version", async () => {
    const { albums, invoke } = store(
      { releases: [release], hasMore: false, nextCursor: null },
      { release, tracks: [first, middle, last] },
      versions,
      thumbnail,
      { releaseId: "album-1", projectId: "logical-b", removed: true },
      {
        release: { ...release, completion: { totalTracks: 2 } },
        tracks: [first, { ...last, trackNumber: 2 }],
      },
      middle,
      { release, tracks: [first, middle, last] },
      versions,
    );
    const [original] = await albums.list();
    const removed = await albums.save(original, {
      ...original!,
      tracks: ["file-a", "file-c"],
    });
    const restored = await albums.undoRemoveReleaseMembership!(
      removed,
      "logical-b",
    );
    expect(restored.tracks).toEqual(["file-a", "file-b2", "file-c"]);
    expect(restored.trackInfo?.[1]).toMatchObject({
      projectId: "logical-b",
      selected: "file-b2",
      versions: ["file-b1", "file-b2"],
      ready: true,
    });
    expect(restored.cover).toMatchObject({
      artworkId: "art-1",
      thumbnailUrl: "data:image/png;base64,aGVsbG8=",
    });
    expect(invoke.mock.calls.map((call) => call[0])).toEqual([
      "list_releases",
      "list_release_tracks",
      "list_release_track_versions",
      "get_release_cover_thumbnail",
      "remove_release_membership",
      "list_release_tracks",
      "undo_remove_release_membership",
      "list_release_tracks",
      "list_release_track_versions",
    ]);
    expect(invoke.mock.calls[4]?.[1]).toEqual({
      request: {
        schemaVersion: 1,
        releaseId: "album-1",
        projectId: "logical-b",
      },
    });
    expect(invoke.mock.calls[6]?.[1]).toEqual({
      request: {
        schemaVersion: 1,
        releaseId: "album-1",
        projectId: "logical-b",
      },
    });
  });

  it("rejects invalid or duplicate requests before calling native storage", async () => {
    const { albums, invoke } = store();
    const existing: Album = {
      ...empty,
      tracks: ["file-b2"],
      trackInfo: [
        {
          projectId: "logical-b",
          selected: "file-b2",
          versions: ["file-b2"],
          audio: "None",
          ready: true,
          reasons: [],
        },
      ],
    };
    const invalid: [Album, string][] = [
      [{ ...empty, id: "bad id" }, "logical-b"],
      [empty, "bad id"],
      [{ ...empty, archived: true }, "logical-b"],
      [existing, "logical-b"],
      [{ ...empty, tracks: ["file-b2"] }, "logical-b"],
    ];
    for (const [album, projectId] of invalid) {
      await expect(
        albums.undoRemoveReleaseMembership!(album, projectId),
      ).rejects.toThrow();
    }
    expect(invoke).not.toHaveBeenCalled();
  });

  it("rejects mismatched or malformed undo replies before reading", async () => {
    for (const response of [
      { ...middle, projectId: "other" },
      { ...middle, id: "bad id" },
      { ...middle, rankKey: -1 },
      { ...middle, trackNumber: 0 },
      { ...middle, trackNumber: 501 },
      { ...middle, versionCount: 0 },
    ]) {
      const { albums, invoke } = store(response);
      await expect(
        albums.undoRemoveReleaseMembership!(empty, "logical-b"),
      ).rejects.toThrow();
      expect(invoke).toHaveBeenCalledTimes(1);
    }
  });

  it("rejects a stale restored position or selection after rereading", async () => {
    const simple = { ...middle, versionCount: 1 };
    for (const tracks of [
      [first, { ...simple, selectedProjectFileId: "file-b1" }],
      [simple, first],
    ]) {
      const { albums } = store(simple, {
        release: {
          ...release,
          cover: null,
          completion: { totalTracks: tracks.length },
        },
        tracks,
      });
      await expect(
        albums.undoRemoveReleaseMembership!(empty, "logical-b"),
      ).rejects.toThrow();
    }
  });

  it("rejects duplicated or missing restored version files", async () => {
    for (const files of [
      ["file-b2", "file-b2"],
      ["file-b2"],
      ["file-b1", "file-b3"],
    ]) {
      const { albums } = store(
        middle,
        {
          release: {
            ...release,
            cover: null,
            completion: { totalTracks: 2 },
          },
          tracks: [first, middle],
        },
        {
          ...versions,
          versions: files.map((projectFileId) => ({ projectFileId })),
        },
      );
      await expect(
        albums.undoRemoveReleaseMembership!(empty, "logical-b"),
      ).rejects.toMatchObject({ code: "internal" });
    }
  });

  it("preserves native conflict and not-found errors and propagates failed reads", async () => {
    for (const code of ["conflict", "not_found"]) {
      const invoke = vi.fn().mockResolvedValue(failure(code));
      const albums = createNativeBoardAdapter({ invoke }).releases!;
      await expect(
        albums.undoRemoveReleaseMembership!(empty, "logical-b"),
      ).rejects.toMatchObject({ code });
      expect(invoke).toHaveBeenCalledTimes(1);
    }
    const invoke = vi
      .fn()
      .mockResolvedValueOnce(ok(middle))
      .mockResolvedValueOnce(failure("unavailable"));
    const albums = createNativeBoardAdapter({ invoke }).releases!;
    await expect(
      albums.undoRemoveReleaseMembership!(empty, "logical-b"),
    ).rejects.toMatchObject({
      code: "internal",
    });
    expect(invoke).toHaveBeenCalledTimes(2);
  });
});
