import { describe, expect, it, vi } from "vitest";
import type { Album } from "../app/albumSession";
import { createNativeBoardAdapter } from "./native";

const album: Album = {
  id: "album-a",
  title: "Winter",
  kind: "album",
  notes: "",
  archived: false,
  cover: null,
  tracks: ["file-a2", "file-b"],
  trackInfo: [
    {
      projectId: "song-a",
      selected: "file-a2",
      versions: ["file-a1", "file-a2"],
      audio: "None",
      ready: true,
      reasons: [],
    },
    {
      projectId: "song-b",
      selected: "file-b",
      versions: ["file-b"],
      audio: "None",
      ready: true,
      reasons: [],
    },
  ],
};

function candidate(overrides: Record<string, unknown> = {}) {
  return {
    associationId: "association-1",
    projectFileId: "file-a1",
    exportedAudioId: "audio-1",
    exportDisplayFilename: "Winter Mix.wav",
    format: "wav",
    state: "confirmed",
    presence: "present",
    present: true,
    exportedModifiedAtNs: 1_700_000_000_123_000_000,
    associationUpdatedAtMs: 1_700_000_000_456,
    ...overrides,
  };
}
function ok(data: unknown) {
  return {
    status: "ok",
    schemaVersion: 1,
    correlationId: "correlation_00000000000000000000000000000001",
    data,
  };
}
function response(candidates: unknown[]) {
  return ok({ releaseId: "album-a", projectId: "song-a", candidates });
}
function store(reply: unknown) {
  const invoke = vi.fn<
    (command: string, args: Record<string, unknown>) => Promise<unknown>
  >(() => Promise.resolve(reply));
  return { invoke, albums: createNativeBoardAdapter({ invoke }).releases! };
}

describe("native release track audio", () => {
  it("reads all associated versions for the requested membership with display milliseconds", async () => {
    const { albums, invoke } = store(
      response([
        candidate(),
        candidate({
          associationId: "association-2",
          projectFileId: "file-a2",
          exportedAudioId: "audio-2",
          exportDisplayFilename: "Winter Demo.mp3",
          format: "mp3",
          state: "suggested",
          exportedModifiedAtNs: 1_700_000_000_456_000_000,
        }),
      ]),
    );
    const result = await albums.listReleaseTrackAudio!(album, "song-a");
    expect(invoke).toHaveBeenCalledExactlyOnceWith("list_release_track_audio", {
      request: { schemaVersion: 1, releaseId: "album-a", projectId: "song-a" },
    });
    expect(result).toEqual([
      {
        associationId: "association-1",
        projectFileId: "file-a1",
        exportDisplayFilename: "Winter Mix.wav",
        format: "wav",
        state: "confirmed",
        presence: "present",
        present: true,
        modifiedAtMs: 1_700_000_000_123,
      },
      {
        associationId: "association-2",
        projectFileId: "file-a2",
        exportDisplayFilename: "Winter Demo.mp3",
        format: "mp3",
        state: "suggested",
        presence: "present",
        present: true,
        modifiedAtMs: 1_700_000_000_456,
      },
    ]);
  });

  it("preserves unavailable, detached and rejected candidates without treating them as present", async () => {
    const candidates = [
      candidate({ presence: "missing", present: false }),
      candidate({ associationId: "a2", presence: "offline", present: false }),
      candidate({
        associationId: "a3",
        presence: "permission_denied",
        present: false,
      }),
      candidate({ associationId: "a4", presence: "present", present: false }),
      candidate({ associationId: "a5", state: "rejected", present: false }),
    ];
    const { albums } = store(response(candidates));
    const result = await albums.listReleaseTrackAudio!(album, "song-a");
    expect(
      result.map(({ state, presence, present }) => [state, presence, present]),
    ).toEqual([
      ["confirmed", "missing", false],
      ["confirmed", "offline", false],
      ["confirmed", "permission_denied", false],
      ["confirmed", "present", false],
      ["rejected", "present", false],
    ]);
  });

  it("returns an empty list without inventing candidates and propagates native errors", async () => {
    const empty = store(response([]));
    await expect(
      empty.albums.listReleaseTrackAudio!(album, "song-a"),
    ).resolves.toEqual([]);
    const failed = store({
      status: "error",
      schemaVersion: 1,
      correlationId: "correlation_00000000000000000000000000000001",
      error: { code: "unavailable" },
    });
    await expect(
      failed.albums.listReleaseTrackAudio!(album, "song-a"),
    ).rejects.toMatchObject({
      code: "unavailable",
    });
  });

  it("rejects invalid album membership before requesting native data", async () => {
    const { albums, invoke } = store(response([]));
    for (const [current, projectId] of [
      [album, "not-a-member"],
      [album, "bad id"],
      [{ ...album, id: "bad id" }, "song-a"],
      [{ ...album, trackInfo: [] }, "song-a"],
      [
        { ...album, trackInfo: [album.trackInfo![0]!, album.trackInfo![0]!] },
        "song-a",
      ],
      [
        {
          ...album,
          trackInfo: [
            { ...album.trackInfo![0]!, versions: ["file-a1", "file-a1"] },
            album.trackInfo![1]!,
          ],
        },
        "song-a",
      ],
    ] as [Album, string][]) {
      await expect(
        albums.listReleaseTrackAudio!(current, projectId),
      ).rejects.toThrow();
    }
    expect(invoke).not.toHaveBeenCalled();
  });

  it("rejects cross-album, cross-project, malformed and oversized replies", async () => {
    const invalid = [
      ok({ releaseId: "album-b", projectId: "song-a", candidates: [] }),
      ok({ releaseId: "album-a", projectId: "song-b", candidates: [] }),
      response([candidate({ projectFileId: "file-b" })]),
      response([candidate({ associationId: "bad id" })]),
      response([candidate({ exportedAudioId: "bad id" })]),
      response([candidate({ format: "ogg" })]),
      response([candidate({ state: "automatic" })]),
      response([candidate({ presence: "unknown" })]),
      response([candidate({ presence: "missing", present: true })]),
      response([candidate({ present: "true" })]),
      response([candidate({ exportedModifiedAtNs: "1700000000123000000" })]),
      response([candidate({ exportedModifiedAtNs: Number.MAX_VALUE })]),
      response([candidate({ exportedModifiedAtNs: 0.1 })]),
      response([candidate({ associationUpdatedAtMs: -1 })]),
      response([candidate(), candidate()]),
      response(
        Array.from({ length: 101 }, (_, i) =>
          candidate({ associationId: "a-" + i }),
        ),
      ),
    ];
    for (const reply of invalid) {
      const { albums } = store(reply);
      await expect(
        albums.listReleaseTrackAudio!(album, "song-a"),
      ).rejects.toMatchObject({
        code: "internal",
      });
    }
  });

  it("rejects paths, unsafe labels and mismatched formats", async () => {
    for (const name of [
      "",
      "/exports/Winter.wav",
      "C:\\Synthetic\\Winter.wav",
      "file:Winter.wav",
      "Winter\\nMix.wav".replace("\\n", "\n"),
      "Winter\u202eMix.wav",
      "Winter.mp3",
      "x".repeat(255) + ".wav",
    ]) {
      const { albums } = store(
        response([candidate({ exportDisplayFilename: name })]),
      );
      await expect(
        albums.listReleaseTrackAudio!(album, "song-a"),
      ).rejects.toMatchObject({
        code: "internal",
      });
    }
  });
});
