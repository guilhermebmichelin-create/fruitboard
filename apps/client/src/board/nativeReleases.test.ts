import { describe, expect, it, vi } from "vitest";
import { createNativeBoardAdapter } from "./native";
import type { Album } from "../app/albumSession";

const release = {
  id: "record",
  title: "Winter",
  kind: "ep",
  notes: "Notes",
  archivedAtMs: null,
  requiresAudio: true,
  completion: { totalTracks: 2 },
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
