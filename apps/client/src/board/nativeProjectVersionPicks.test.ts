import { describe, expect, it, vi } from "vitest";
import type {
  Album,
  ProjectVersionPicks,
  ProjectVersionPickValues,
} from "../app/albumSession";
import { createNativeBoardAdapter } from "./native";

const album: Album = {
  id: "release-1",
  title: "Winter",
  kind: "album",
  notes: "",
  cover: null,
  archived: false,
  tracks: ["file-a"],
  trackInfo: [
    {
      projectId: "song-a",
      selected: "file-a",
      versions: ["file-a", "file-b"],
      archived: false,
      audio: "Suggested",
      ready: true,
      reasons: [],
    },
  ],
};
const release = {
  id: album.id,
  title: album.title,
  kind: album.kind,
  notes: "",
  cover: null,
  archivedAtMs: null,
  requiresAudio: false,
  completion: { totalTracks: 1 },
};
const track = {
  projectId: "song-a",
  selectedProjectFileId: "file-a",
  versionCount: 2,
  archived: false,
  hasConfirmedAudio: false,
  hasSuggestedAudio: true,
  ready: true,
  blockingReasons: [],
};
const versions = {
  releaseId: album.id,
  projectId: "song-a",
  versions: [{ projectFileId: "file-a" }, { projectFileId: "file-b" }],
};
const candidate = {
  associationId: "audio-b",
  projectFileId: "file-b",
  exportedAudioId: "export-b",
  exportDisplayFilename: "Mix B.wav",
  format: "wav",
  state: "suggested",
  presence: "present",
  present: true,
  exportedModifiedAtNs: 1_700_000_000_123_000_000,
  associationUpdatedAtMs: 1_700_000_000_456,
};
const initial: ProjectVersionPicks = {
  projectId: "song-a",
  currentProjectFileId: "file-a",
  finalExportAssociationId: "old-audio",
  updatedAtMs: 1000,
};
const ok = (data: unknown) => ({
  status: "ok",
  schemaVersion: 1,
  correlationId: "correlation_00000000000000000000000000000001",
  data,
});
const error = (code: string) => ({
  status: "error",
  schemaVersion: 1,
  correlationId: "correlation_00000000000000000000000000000001",
  error: { code },
});

function setup(picks: ProjectVersionPicks = initial) {
  const state = {
    picks,
    release,
    tracks: [track],
    versions,
    candidates: [candidate],
    replies: new Map<string, unknown>(),
  };
  const invoke = vi.fn<
    (command: string, args: Record<string, unknown>) => Promise<unknown>
  >((command, args) =>
    Promise.resolve().then(() => {
      if (state.replies.has(command)) return state.replies.get(command);
      switch (command) {
        case "list_release_tracks":
          return ok({ release: state.release, tracks: state.tracks });
        case "list_release_track_versions":
          return ok(state.versions);
        case "list_release_track_audio":
          return ok({
            releaseId: album.id,
            projectId: "song-a",
            candidates: state.candidates,
          });
        case "get_project_version_picks":
          return ok(state.picks);
        case "set_project_version_picks": {
          const request = args["request"] as ProjectVersionPickValues & {
            projectId: string;
          };
          state.picks = {
            projectId: request.projectId,
            currentProjectFileId: request.currentProjectFileId,
            finalExportAssociationId: request.finalExportAssociationId,
            updatedAtMs:
              request.currentProjectFileId === null &&
              request.finalExportAssociationId === null
                ? null
                : 2000,
          };
          return ok(state.picks);
        }
        default:
          throw new Error("Unexpected command");
      }
    }),
  );
  return {
    state,
    invoke,
    store: createNativeBoardAdapter({ invoke }).releases!,
    commands: () => invoke.mock.calls.map(([command]) => command),
    writes: () =>
      invoke.mock.calls.filter(
        ([command]) => command === "set_project_version_picks",
      ),
  };
}

describe("native project version picks", () => {
  it("reads both explicit choices and validates the project and response schema", async () => {
    const { store, invoke, state } = setup();
    expect(await store.getProjectVersionPicks!("song-a")).toEqual(initial);
    expect(invoke).toHaveBeenCalledExactlyOnceWith(
      "get_project_version_picks",
      {
        request: { schemaVersion: 1, projectId: "song-a" },
      },
    );
    for (const invalid of [
      { ...initial, projectId: "song-b" },
      { ...initial, currentProjectFileId: "bad id" },
      { ...initial, finalExportAssociationId: undefined },
      { ...initial, updatedAtMs: -1 },
      { ...initial, updatedAtMs: null },
      { ...initial, updatedAtMs: 1.5 },
    ]) {
      state.replies.set("get_project_version_picks", ok(invalid));
      await expect(
        store.getProjectVersionPicks!("song-a"),
      ).rejects.toMatchObject({
        code: "internal",
      });
    }
    state.replies.set("get_project_version_picks", error("not_found"));
    await expect(store.getProjectVersionPicks!("song-a")).rejects.toMatchObject(
      {
        code: "not_found",
      },
    );
  });

  it("revalidates both new picks, replaces them explicitly, and checks the acknowledgement", async () => {
    const { store, commands, writes } = setup();
    const result = await store.setProjectVersionPicks!(album, initial, {
      currentProjectFileId: "file-b",
      finalExportAssociationId: "audio-b",
    });
    expect(commands()).toEqual([
      "list_release_tracks",
      "list_release_track_versions",
      "list_release_track_audio",
      "get_project_version_picks",
      "set_project_version_picks",
    ]);
    expect(writes()).toEqual([
      [
        "set_project_version_picks",
        {
          request: {
            schemaVersion: 1,
            projectId: "song-a",
            currentProjectFileId: "file-b",
            finalExportAssociationId: "audio-b",
          },
        },
      ],
    ]);
    expect(result).toEqual({
      projectId: "song-a",
      currentProjectFileId: "file-b",
      finalExportAssociationId: "audio-b",
      updatedAtMs: 2000,
    });
  });

  it("preserves an untouched unavailable or out-of-album choice", async () => {
    const external = {
      ...initial,
      currentProjectFileId: "external-file",
      finalExportAssociationId: "external-audio",
    };
    const first = setup(external);
    await first.store.setProjectVersionPicks!(album, external, {
      currentProjectFileId: "file-b",
      finalExportAssociationId: "external-audio",
    });
    expect(first.commands()).not.toContain("list_release_track_audio");
    expect(first.writes()[0]?.[1]).toEqual({
      request: {
        schemaVersion: 1,
        projectId: "song-a",
        currentProjectFileId: "file-b",
        finalExportAssociationId: "external-audio",
      },
    });
    const second = setup(external);
    await second.store.setProjectVersionPicks!(album, external, {
      currentProjectFileId: "external-file",
      finalExportAssociationId: "audio-b",
    });
    expect(second.commands()).not.toContain("list_release_track_versions");
    expect(second.writes()[0]?.[1]).toEqual({
      request: {
        schemaVersion: 1,
        projectId: "song-a",
        currentProjectFileId: "external-file",
        finalExportAssociationId: "audio-b",
      },
    });
  });

  it("clears either or both picks with explicit null and leaves no-op writes untouched", async () => {
    const { store, writes, commands } = setup();
    expect(
      await store.setProjectVersionPicks!(album, initial, {
        currentProjectFileId: initial.currentProjectFileId,
        finalExportAssociationId: initial.finalExportAssociationId,
      }),
    ).toEqual(initial);
    expect(commands()).toEqual(["get_project_version_picks"]);
    expect(writes()).toHaveLength(0);
    const cleared = await store.setProjectVersionPicks!(album, initial, {
      currentProjectFileId: null,
      finalExportAssociationId: null,
    });
    expect(cleared).toEqual({
      projectId: "song-a",
      currentProjectFileId: null,
      finalExportAssociationId: null,
      updatedAtMs: null,
    });
    expect(writes()[0]?.[1]).toEqual({
      request: {
        schemaVersion: 1,
        projectId: "song-a",
        currentProjectFileId: null,
        finalExportAssociationId: null,
      },
    });
    const one = setup();
    await one.store.setProjectVersionPicks!(album, initial, {
      currentProjectFileId: "file-a",
      finalExportAssociationId: null,
    });
    expect(one.writes()[0]?.[1]).toEqual({
      request: {
        schemaVersion: 1,
        projectId: "song-a",
        currentProjectFileId: "file-a",
        finalExportAssociationId: null,
      },
    });
  });

  it("rejects stale choices, including timestamp-only changes, before writing", async () => {
    for (const changed of [
      { ...initial, currentProjectFileId: "file-b" },
      { ...initial, finalExportAssociationId: "other-audio" },
      { ...initial, updatedAtMs: 1001 },
    ]) {
      const { store, writes } = setup(changed);
      await expect(
        store.setProjectVersionPicks!(album, initial, {
          currentProjectFileId: "file-b",
          finalExportAssociationId: initial.finalExportAssociationId,
        }),
      ).rejects.toMatchObject({ code: "conflict" });
      expect(writes()).toHaveLength(0);
    }
  });

  it("rejects invalid local scope and missing replacement fields before invoking", async () => {
    const { store, invoke } = setup();
    const next = {
      currentProjectFileId: "file-b",
      finalExportAssociationId: "old-audio",
    };
    const cases: [Album, ProjectVersionPicks, ProjectVersionPickValues][] = [
      [{ ...album, id: "bad id" }, initial, next],
      [{ ...album, archived: true }, initial, next],
      [
        { ...album, trackInfo: [{ ...album.trackInfo![0]!, archived: true }] },
        initial,
        next,
      ],
      [{ ...album, tracks: [] }, initial, next],
      [
        {
          ...album,
          tracks: ["file-a", "file-a"],
          trackInfo: [album.trackInfo![0]!, album.trackInfo![0]!],
        },
        initial,
        next,
      ],
      [album, { ...initial, projectId: "song-b" }, next],
      [album, { ...initial, updatedAtMs: null }, next],
      [album, initial, { ...next, currentProjectFileId: "foreign-file" }],
      [album, initial, { ...next, finalExportAssociationId: "bad id" }],
      [
        album,
        initial,
        { currentProjectFileId: "file-b" } as ProjectVersionPickValues,
      ],
    ];
    for (const [scope, expected, values] of cases) {
      await expect(
        store.setProjectVersionPicks!(scope, expected, values),
      ).rejects.toThrow();
    }
    await expect(store.getProjectVersionPicks!("bad id")).rejects.toThrow();
    expect(invoke).not.toHaveBeenCalled();
  });

  it("rejects newly selected audio that is rejected, unavailable or outside this track", async () => {
    for (const unavailable of [
      { ...candidate, state: "rejected" },
      { ...candidate, presence: "offline", present: false },
      { ...candidate, presence: "missing", present: false },
      { ...candidate, presence: "permission_denied", present: false },
      { ...candidate, presence: "present", present: false },
      { ...candidate, projectFileId: "foreign-file" },
      { ...candidate, associationId: "different-audio" },
    ]) {
      const { store, state, writes } = setup();
      state.replies.set(
        "list_release_track_audio",
        ok({
          releaseId: album.id,
          projectId: "song-a",
          candidates: [unavailable],
        }),
      );
      await expect(
        store.setProjectVersionPicks!(album, initial, {
          currentProjectFileId: "file-a",
          finalExportAssociationId: "audio-b",
        }),
      ).rejects.toThrow();
      expect(writes()).toHaveLength(0);
    }
  });

  it("rejects a release or track archived or changed since the displayed snapshot", async () => {
    for (const fresh of [
      { release: { ...release, archivedAtMs: 100 }, tracks: [track] },
      { release, tracks: [{ ...track, archived: true }] },
      { release, tracks: [{ ...track, projectId: "song-b" }] },
      { release: { ...release, id: "release-2" }, tracks: [track] },
    ]) {
      const { store, state, writes } = setup();
      state.replies.set("list_release_tracks", ok(fresh));
      await expect(
        store.setProjectVersionPicks!(album, initial, {
          currentProjectFileId: "file-b",
          finalExportAssociationId: "old-audio",
        }),
      ).rejects.toThrow();
      expect(writes()).toHaveLength(0);
    }
    const { store, state, writes } = setup();
    state.replies.set(
      "list_release_track_versions",
      ok({
        ...versions,
        versions: [{ projectFileId: "file-a" }, { projectFileId: "file-c" }],
      }),
    );
    await expect(
      store.setProjectVersionPicks!(album, initial, {
        currentProjectFileId: "file-b",
        finalExportAssociationId: "old-audio",
      }),
    ).rejects.toThrow();
    expect(writes()).toHaveLength(0);
  });

  it("rejects malformed acknowledgements and propagates native failures", async () => {
    for (const reply of [
      ok({ ...initial, projectId: "song-b", currentProjectFileId: null }),
      ok({ ...initial, currentProjectFileId: "file-a" }),
      ok({
        ...initial,
        currentProjectFileId: null,
        finalExportAssociationId: undefined,
      }),
      { ...ok(initial), schemaVersion: 2 },
      error("conflict"),
    ]) {
      const { store, state } = setup();
      state.replies.set("set_project_version_picks", reply);
      await expect(
        store.setProjectVersionPicks!(album, initial, {
          currentProjectFileId: null,
          finalExportAssociationId: "old-audio",
        }),
      ).rejects.toMatchObject({
        code: reply.status === "error" ? "conflict" : "internal",
      });
    }
  });
});
