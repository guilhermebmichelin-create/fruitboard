import { describe, expect, it, vi } from "vitest";
import type { Album, TrackInfo } from "../app/albumSession";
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
  mediaType: "png" as const,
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
  completion: { totalTracks: 2 },
};
const first: TrackInfo = {
  projectId: "song-a",
  selected: null,
  versions: ["file-a1", "file-a2"],
  archived: false,
  audio: "None",
  ready: false,
  reasons: ["Source missing or unavailable"],
};
const second: TrackInfo = {
  projectId: "song-b",
  selected: "file-b",
  versions: ["file-b"],
  archived: false,
  audio: "None",
  ready: true,
  reasons: [],
};
const album: Album = {
  id: "album-1",
  title: "Winter",
  kind: "album",
  notes: "",
  archived: false,
  cover: {
    owned: true,
    ...cover,
    thumbnailUrl: "data:image/png;base64,aGVsbG8=",
  },
  tracks: ["file-a1", "file-b"],
  trackInfo: [first, second],
};
const track = (
  projectId: string,
  selectedProjectFileId: string,
  versionCount: number,
) => ({
  projectId,
  selectedProjectFileId,
  versionCount,
  archived: false,
  hasConfirmedAudio: false,
  hasSuggestedAudio: false,
  ready: true,
  blockingReasons: [],
});
const chosen = track("song-a", "file-a1", 2);
const other = track("song-b", "file-b", 1);
const versions = {
  releaseId: "album-1",
  projectId: "song-a",
  versions: [{ projectFileId: "file-a1" }, { projectFileId: "file-a2" }],
};
function store(...responses: unknown[]) {
  const invoke = vi.fn<
    (command: string, args: Record<string, unknown>) => Promise<unknown>
  >(() => Promise.resolve(responses.shift()));
  return { invoke, releases: createNativeBoardAdapter({ invoke }).releases! };
}

describe("native album version selection", () => {
  it("sets a previously null choice even when the display file already matches", async () => {
    const { releases, invoke } = store(
      ok(chosen),
      ok({ release, tracks: [chosen, other] }),
      ok(versions),
    );
    const anotherAlbum: Album = { ...album, id: "album-2" };
    const saved = await releases.setReleaseTrackVersion!(
      album,
      "song-a",
      "file-a1",
    );
    expect(invoke.mock.calls).toEqual([
      [
        "set_release_track_version",
        {
          request: {
            schemaVersion: 1,
            releaseId: "album-1",
            projectId: "song-a",
            projectFileId: "file-a1",
          },
        },
      ],
      [
        "list_release_tracks",
        { request: { schemaVersion: 1, releaseId: "album-1" } },
      ],
      [
        "list_release_track_versions",
        {
          request: {
            schemaVersion: 1,
            releaseId: "album-1",
            projectId: "song-a",
          },
        },
      ],
    ]);
    expect(saved.tracks).toEqual(["file-a1", "file-b"]);
    expect(saved.trackInfo?.[0]).toMatchObject({
      selected: "file-a1",
      ready: true,
    });
    expect(saved.cover).toEqual(album.cover);
    expect(album.trackInfo?.[0]?.selected).toBeNull();
    expect(anotherAlbum.trackInfo?.[0]?.selected).toBeNull();
  });

  it("rejects foreign, archived, malformed and duplicate requests before invoking", async () => {
    const { releases, invoke } = store();
    const cases: [Album, string, string][] = [
      [{ ...album, id: "bad id" }, "song-a", "file-a1"],
      [{ ...album, archived: true }, "song-a", "file-a1"],
      [
        { ...album, trackInfo: [{ ...first, archived: true }, second] },
        "song-a",
        "file-a1",
      ],
      [{ ...album, trackInfo: [first, first] }, "song-a", "file-a1"],
      [
        {
          ...album,
          trackInfo: [{ ...first, versions: ["file-a1", "file-a1"] }, second],
        },
        "song-a",
        "file-a1",
      ],
      [{ ...album, trackInfo: [] }, "song-a", "file-a1"],
      [album, "song-missing", "file-a1"],
    ];
    cases.push([album, "song-a", "file-b"], [album, "song-a", "bad id"]);
    for (const [current, project, file] of cases)
      await expect(
        releases.setReleaseTrackVersion!(current, project, file),
      ).rejects.toThrow();
    expect(invoke).not.toHaveBeenCalled();
  });

  it("does not write an already selected version", async () => {
    const current = {
      ...album,
      trackInfo: [{ ...first, selected: "file-a1" }, second],
    };
    const { releases, invoke } = store();
    expect(
      await releases.setReleaseTrackVersion!(current, "song-a", "file-a1"),
    ).toBe(current);
    expect(invoke).not.toHaveBeenCalled();
  });

  it("preserves native errors and treats a failed read after a write as uncertain", async () => {
    const rejected = store(failure("conflict"));
    await expect(
      rejected.releases.setReleaseTrackVersion!(album, "song-a", "file-a1"),
    ).rejects.toMatchObject({ code: "conflict" });
    expect(rejected.invoke).toHaveBeenCalledTimes(1);
    const unreadable = store(ok(chosen), failure("unavailable"));
    await expect(
      unreadable.releases.setReleaseTrackVersion!(album, "song-a", "file-a1"),
    ).rejects.toMatchObject({ code: "internal" });
    expect(unreadable.invoke).toHaveBeenCalledTimes(2);
  });

  it("rejects mismatched replies and stale membership after rereading", async () => {
    const wrong = store(ok({ ...chosen, projectId: "song-b" }));
    await expect(
      wrong.releases.setReleaseTrackVersion!(album, "song-a", "file-a1"),
    ).rejects.toThrow();
    expect(wrong.invoke).toHaveBeenCalledTimes(1);
    const stale = store(
      ok(chosen),
      ok({ release, tracks: [other, chosen] }),
      ok(versions),
    );
    await expect(
      stale.releases.setReleaseTrackVersion!(album, "song-a", "file-a1"),
    ).rejects.toMatchObject({ code: "internal" });
    const changedVersions = store(
      ok(chosen),
      ok({ release, tracks: [chosen, other] }),
      ok({
        ...versions,
        versions: [{ projectFileId: "file-a1" }, { projectFileId: "file-a3" }],
      }),
    );
    await expect(
      changedVersions.releases.setReleaseTrackVersion!(
        album,
        "song-a",
        "file-a1",
      ),
    ).rejects.toMatchObject({ code: "internal" });
  });
});
