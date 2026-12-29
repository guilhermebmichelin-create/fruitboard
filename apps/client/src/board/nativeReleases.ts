import { NATIVE_COMMAND_SCHEMA_VERSION } from "../platform/contracts";
import { saveCover, withCovers } from "../app/coverCache";
import {
  RELEASE_NOTES_MAX_LENGTH,
  type Album,
  type AlbumStore,
  type TrackInfo,
} from "../app/albumSession";
import {
  parseProjectGenre,
  validateManualGenres,
  type ProjectGenre,
} from "./contracts";

type Execute = <T>(
  command: string,
  args: Record<string, unknown>,
  parse: (value: unknown) => T,
) => Promise<T>;

function check(condition: unknown): asserts condition {
  if (!condition) throw new Error("Invalid release response");
}
function record(value: unknown) {
  check(value && typeof value === "object" && !Array.isArray(value));
  return value as Record<string, unknown>;
}
function id(value: unknown) {
  check(typeof value === "string" && /^[a-zA-Z0-9_-]{1,128}$/.test(value));
  return value;
}
function items(value: unknown, limit = 500): unknown[] {
  check(Array.isArray(value) && value.length <= limit);
  return value;
}
function summary(value: unknown) {
  const row = record(value);
  const { title, kind, notes, archivedAtMs, requiresAudio } = row;
  const { totalTracks } = record(row["completion"]);
  check(
    typeof title === "string" &&
      title.trim() &&
      typeof notes === "string" &&
      notes.length <= RELEASE_NOTES_MAX_LENGTH,
  );
  check(
    kind === "album" ||
      kind === "ep" ||
      kind === "collection" ||
      kind === "soundtrack",
  );
  check(archivedAtMs === null || Number.isSafeInteger(archivedAtMs));
  check(typeof requiresAudio === "boolean");
  check(
    typeof totalTracks === "number" &&
      Number.isSafeInteger(totalTracks) &&
      totalTracks >= 0 &&
      totalTracks <= 500,
  );
  const album: Album = {
    id: id(row["id"]),
    title,
    kind,
    notes,
    archived: archivedAtMs !== null,
    requiresAudio,
    tracks: [],
    cover: null,
    trackInfo: [],
  };
  return { album, totalTracks };
}
function track(value: unknown) {
  const {
    projectId,
    selectedProjectFileId,
    versionCount,
    hasConfirmedAudio,
    hasSuggestedAudio,
    ready,
    blockingReasons,
  } = record(value);
  check(
    typeof versionCount === "number" &&
      Number.isSafeInteger(versionCount) &&
      versionCount >= 0 &&
      versionCount <= 500,
  );
  check(
    typeof hasConfirmedAudio === "boolean" &&
      typeof hasSuggestedAudio === "boolean" &&
      typeof ready === "boolean" &&
      Array.isArray(blockingReasons) &&
      blockingReasons.every((v) => typeof v === "string"),
  );
  const audio: TrackInfo["audio"] = hasConfirmedAudio
    ? "Confirmed"
    : hasSuggestedAudio
      ? "Suggested"
      : "None";
  return {
    projectId: id(projectId),
    audio,
    selected: selectedProjectFileId === null ? null : id(selectedProjectFileId),
    versionCount,
    ready,
    reasons: blockingReasons,
  };
}

export function createAlbumStore(execute: Execute): AlbumStore {
  function request<T>(
    command: string,
    fields: Record<string, unknown>,
    parse: (value: unknown) => T,
  ) {
    return execute(
      command,
      { request: { schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION, ...fields } },
      parse,
    );
  }

  async function readAlbum(
    releaseId: string,
    order?: string[],
  ): Promise<Album> {
    const { album, tracks } = await request(
      order ? "reorder_release_tracks" : "list_release_tracks",
      order ? { releaseId, projectIds: order } : { releaseId },
      (value) => {
        const row = record(value);
        const { album, totalTracks } = summary(row["release"]);
        const tracks = items(row["tracks"]).map(track);
        check(
          album.id === releaseId &&
            tracks.length === totalTracks &&
            new Set(tracks.map((t) => t.projectId)).size === tracks.length,
        );
        return { album, tracks };
      },
    );
    const trackInfo: TrackInfo[] = [];
    for (const t of tracks) {
      const versions =
        t.versionCount === 1 && t.selected
          ? [t.selected]
          : await request(
              "list_release_track_versions",
              { releaseId, projectId: t.projectId },
              (value) => {
                const row = record(value);
                check(
                  row["releaseId"] === releaseId &&
                    row["projectId"] === t.projectId,
                );
                const ids = items(row["versions"]).map((v) =>
                  id(record(v)["projectFileId"]),
                );
                check(
                  ids.length === t.versionCount &&
                    (!t.selected || ids.includes(t.selected)),
                );
                return ids;
              },
            );
      trackInfo.push({ ...t, versions });
    }
    return {
      ...album,
      trackInfo,
      tracks: trackInfo.map((t) => t.selected ?? t.versions[0] ?? t.projectId),
    };
  }

  async function list() {
    const albums: Album[] = [];
    const cursors = new Set<string>();
    let cursor: string | null = null;
    do {
      const page: {
        entries: ReturnType<typeof summary>[];
        next: string | null;
      } = await request(
        "list_releases",
        { archiveScope: "all", pageSize: 100, cursor },
        (value) => {
          const row = record(value);
          const entries = items(row["releases"], 100).map(summary);
          const next = row["nextCursor"];
          check(
            next === null ||
              (typeof next === "string" &&
                next.length > 0 &&
                next.length <= 32 &&
                entries.length > 0 &&
                !cursors.has(next)),
          );
          check(row["hasMore"] === (next !== null));
          return { entries, next };
        },
      );
      cursor = page.next;
      if (cursor) cursors.add(cursor);
      for (const { album, totalTracks } of page.entries)
        albums.push(totalTracks ? await readAlbum(album.id) : album);
    } while (cursor);
    return withCovers(albums);
  }

  async function save(before: Album | undefined, after: Album): Promise<Album> {
    const { title, kind, notes, archived, tracks, cover } = after;
    if (!before)
      return (await request("create_release", { title, kind, notes }, summary))
        .album;
    const releaseId = before.id;
    if (before.cover !== cover)
      return { ...before, cover: await saveCover(releaseId, cover) };
    if (
      before.archived !== archived ||
      before.title !== title ||
      before.notes !== notes ||
      before.kind !== kind
    ) {
      const changed =
        before.archived !== archived
          ? await request("archive_release", { releaseId, archived }, summary)
          : await request(
              "rename_release",
              { releaseId, title, kind, notes },
              summary,
            );
      check(changed.album.id === releaseId);
      return {
        ...before,
        ...changed.album,
        tracks: before.tracks,
        trackInfo: before.trackInfo ?? [],
        cover,
      };
    }
    if (before.tracks === tracks) return after;
    // A UI gesture changes exactly one membership, one version, or the order.
    const info = before.trackInfo ?? [];
    const added = tracks.filter((file) => !before.tracks.includes(file));
    const removed = info.filter((_, i) => !tracks.includes(before.tracks[i]!));
    check(added.length <= 1 && removed.length <= 1);
    const old = removed[0],
      file = added[0];
    if (old && file) {
      check(old.versions.includes(file));
      await request(
        "set_release_track_version",
        { releaseId, projectId: old.projectId, projectFileId: file },
        track,
      );
    } else if (old) {
      await request(
        "remove_release_membership",
        { releaseId, projectId: old.projectId },
        (value) => {
          const row = record(value);
          check(
            row["removed"] === true &&
              row["projectId"] === old.projectId &&
              row["releaseId"] === releaseId,
          );
        },
      );
    } else if (file) {
      await request(
        "add_project_to_release",
        { releaseId, projectFileId: file },
        track,
      );
    } else {
      const order = tracks.map((file) =>
        id(info[before.tracks.indexOf(file)]?.projectId),
      );
      return { ...(await readAlbum(releaseId, order)), cover };
    }
    return { ...(await readAlbum(releaseId)), cover };
  }
  return { list, save };
}

/**
 * Genre commands for one logical project, sharing the releases transport.
 * The stored FLP genre wins while present; manual choices are kept
 * underneath and return when the file supplies no genre.
 */
export function createGenreCommands(execute: Execute): {
  getProjectGenre(projectId: string): Promise<ProjectGenre>;
  setManualGenres(
    projectId: string,
    genres: readonly string[],
  ): Promise<readonly string[]>;
} {
  function request<T>(
    command: string,
    fields: Record<string, unknown>,
    parse: (value: unknown) => T,
  ) {
    return execute(
      command,
      { request: { schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION, ...fields } },
      parse,
    );
  }
  return {
    async getProjectGenre(projectId: string): Promise<ProjectGenre> {
      check(/^[a-zA-Z0-9_-]{1,128}$/.test(projectId));
      return request("get_project_genre", { projectId }, (value) =>
        parseProjectGenre(value, projectId),
      );
    },
    async setManualGenres(
      projectId: string,
      genres: readonly string[],
    ): Promise<readonly string[]> {
      check(/^[a-zA-Z0-9_-]{1,128}$/.test(projectId));
      check(validateManualGenres(genres) === null);
      return request(
        "set_manual_genres",
        { projectId, genres: [...genres] },
        (value) => {
          const row = record(value);
          check(row["projectId"] === projectId);
          const manual = row["manualGenres"];
          check(
            Array.isArray(manual) &&
              manual.every((entry) => typeof entry === "string"),
          );
          return [...manual];
        },
      );
    },
  };
}
