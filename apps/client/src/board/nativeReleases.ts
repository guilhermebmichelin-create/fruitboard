import { NATIVE_COMMAND_SCHEMA_VERSION } from "../platform/contracts";
import { LibraryAdapterError } from "../library/contracts";
import { saveCover } from "../app/coverCache";
import {
  RELEASE_NOTES_MAX_LENGTH,
  isOwnedCover,
  type Album,
  type AlbumStore,
  type Cover,
  type OwnedCover,
  type ProjectVersionPicks,
  type ProjectVersionPickValues,
  type ReleaseAudioCandidate,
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
function nullableId(value: unknown): string | null {
  return value === null ? null : id(value);
}
function projectVersionPicks(
  value: unknown,
  projectId: string,
): ProjectVersionPicks {
  const row = record(value);
  const currentProjectFileId = nullableId(row["currentProjectFileId"]);
  const finalExportAssociationId = nullableId(row["finalExportAssociationId"]);
  const updatedAtMs = row["updatedAtMs"];
  check(
    id(row["projectId"]) === projectId &&
      (updatedAtMs === null ||
        (typeof updatedAtMs === "number" &&
          Number.isSafeInteger(updatedAtMs) &&
          updatedAtMs >= 0)) &&
      (currentProjectFileId === null && finalExportAssociationId === null) ===
        (updatedAtMs === null),
  );
  return {
    projectId,
    currentProjectFileId,
    finalExportAssociationId,
    updatedAtMs,
  };
}
function items(value: unknown, limit = 500): unknown[] {
  check(Array.isArray(value) && value.length <= limit);
  return value;
}

/** Backend owned-cover bounds (storage layer): 64 MiB, 16384 px/side, 48 MP. */
const MAX_COVER_BYTES = 64 * 1024 * 1024;
const MAX_COVER_DIMENSION = 16_384;
const MAX_COVER_PIXELS = 48_000_000;
/** Bounded PNG preview exchange for one owned cover. */
const MAX_THUMBNAIL_BYTES = 2 * 1024 * 1024;

function ownedCover(value: unknown): OwnedCover | null {
  if (value === null) return null;
  const row = record(value);
  const mediaType = row["mediaType"];
  check(mediaType === "jpeg" || mediaType === "png" || mediaType === "webp");
  const widthPx = row["widthPx"];
  const heightPx = row["heightPx"];
  const byteSize = row["byteSize"];
  check(
    typeof widthPx === "number" &&
      Number.isSafeInteger(widthPx) &&
      widthPx >= 1 &&
      widthPx <= MAX_COVER_DIMENSION &&
      typeof heightPx === "number" &&
      Number.isSafeInteger(heightPx) &&
      heightPx >= 1 &&
      heightPx <= MAX_COVER_DIMENSION &&
      widthPx * heightPx <= MAX_COVER_PIXELS,
  );
  check(
    typeof byteSize === "number" &&
      Number.isSafeInteger(byteSize) &&
      byteSize >= 1 &&
      byteSize <= MAX_COVER_BYTES,
  );
  check(
    typeof row["hasAlpha"] === "boolean" &&
      typeof row["available"] === "boolean",
  );
  const warnings = row["warnings"];
  check(
    Array.isArray(warnings) &&
      warnings.length <= 32 &&
      warnings.every(
        (entry) =>
          typeof entry === "string" && entry.length >= 1 && entry.length <= 64,
      ),
  );
  // Only the known fields are copied; unknown wire fields never pass through.
  return {
    owned: true,
    artworkId: id(row["artworkId"]),
    mediaType,
    widthPx,
    heightPx,
    byteSize,
    hasAlpha: row["hasAlpha"],
    available: row["available"],
    warnings: (warnings as string[]).slice(),
    thumbnailUrl: null,
  };
}

function parseThumbnail(value: unknown, releaseId: string) {
  const row = record(value);
  check(row["releaseId"] === releaseId);
  const state = row["state"];
  check(state === "present" || state === "missing" || state === "none");
  if (state === "present") {
    check(row["mediaType"] === "png");
    const data = row["dataBase64"];
    check(
      typeof data === "string" &&
        data.length > 0 &&
        data.length % 4 === 0 &&
        /^[A-Za-z0-9+/]+={0,2}$/.test(data),
    );
    const padding = data.endsWith("==") ? 2 : data.endsWith("=") ? 1 : 0;
    check((data.length / 4) * 3 - padding <= MAX_THUMBNAIL_BYTES);
    return { state, dataBase64: data };
  }
  check(row["mediaType"] === null && row["dataBase64"] === null);
  return { state, dataBase64: null };
}

function coversEqual(a: Cover | null, b: Cover | null): boolean {
  if (isOwnedCover(a) && isOwnedCover(b)) return a.artworkId === b.artworkId;
  return a === b;
}

function preserveThumbnail(before: Album, refreshed: Album): Album | undefined {
  if (
    isOwnedCover(before.cover) &&
    isOwnedCover(refreshed.cover) &&
    before.cover.available &&
    refreshed.cover.available &&
    before.cover.thumbnailUrl &&
    before.cover.artworkId === refreshed.cover.artworkId
  ) {
    return {
      ...refreshed,
      cover: { ...refreshed.cover, thumbnailUrl: before.cover.thumbnailUrl },
    };
  }
  return undefined;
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
    cover: ownedCover(row["cover"]),
    trackInfo: [],
  };
  return { album, totalTracks };
}
function track(value: unknown) {
  const {
    projectId,
    selectedProjectFileId,
    versionCount,
    archived,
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
    (archived === undefined || typeof archived === "boolean") &&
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
    ...(typeof archived === "boolean" ? { archived } : {}),
    ready,
    reasons: blockingReasons,
  };
}

// Native storage bounds this result to 100 associations. The timestamp on the
// wire is a signed i64 nanosecond count. JSON numbers at current dates can lose
// sub-microsecond precision, which is not needed for the displayed milliseconds.
const MAX_RELEASE_AUDIO_CANDIDATES = 100;
const MAX_SIGNED_I64 = 9_223_372_036_854_775_808;
function audioCandidate(
  value: unknown,
  allowedFiles: ReadonlySet<string>,
): ReleaseAudioCandidate {
  const row = record(value);
  const associationId = id(row["associationId"]);
  const projectFileId = id(row["projectFileId"]);
  id(row["exportedAudioId"]);
  const filename = row["exportDisplayFilename"];
  const format = row["format"];
  const state = row["state"];
  const presence = row["presence"];
  const present = row["present"];
  const modifiedAtNs = row["exportedModifiedAtNs"];
  const updatedAtMs = row["associationUpdatedAtMs"];
  check(
    allowedFiles.has(projectFileId) &&
      (format === "wav" || format === "mp3" || format === "flac") &&
      (state === "suggested" ||
        state === "confirmed" ||
        state === "rejected") &&
      (presence === "present" ||
        presence === "missing" ||
        presence === "offline" ||
        presence === "permission_denied") &&
      typeof present === "boolean" &&
      (!present || presence === "present") &&
      typeof modifiedAtNs === "number" &&
      Number.isInteger(modifiedAtNs) &&
      modifiedAtNs >= -MAX_SIGNED_I64 &&
      modifiedAtNs <= MAX_SIGNED_I64 &&
      typeof updatedAtMs === "number" &&
      Number.isSafeInteger(updatedAtMs) &&
      updatedAtMs >= 0,
  );
  // Storage validates a Windows filename before saving it. Recheck the
  // path-free UI boundary and reject control and bidi characters here.
  check(
    typeof filename === "string" &&
      filename.length > 0 &&
      filename.length <= 255 &&
      !/[\\/:<>"|?*%~\p{Cc}\u061c\u200b-\u200f\u2028-\u202e\u2060-\u206f\ufeff]/u.test(
        filename,
      ) &&
      !filename.startsWith("$") &&
      !filename.includes("${") &&
      !/[. ]$/.test(filename) &&
      filename.toLowerCase().endsWith("." + format),
  );
  return {
    associationId,
    projectFileId,
    exportDisplayFilename: filename,
    format,
    state,
    presence,
    present,
    modifiedAtMs: Math.trunc(modifiedAtNs / 1_000_000),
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
                    new Set(ids).size === ids.length &&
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

  /**
   * Attach the bounded PNG preview for one available owned cover. The
   * fetch only runs when cover != null && available, and any failure
   * (error, mismatch, oversize, missing state) degrades this sleeve to
   * the unavailable placeholder instead of failing the whole list.
   */
  async function withThumbnail(album: Album): Promise<Album> {
    const cover = album.cover;
    if (!isOwnedCover(cover) || !cover.available) return album;
    try {
      const thumbnail = await request(
        "get_release_cover_thumbnail",
        { releaseId: album.id },
        (value) => parseThumbnail(value, album.id),
      );
      if (thumbnail.state !== "present" || !thumbnail.dataBase64) return album;
      return {
        ...album,
        cover: {
          ...cover,
          thumbnailUrl: `data:image/png;base64,${thumbnail.dataBase64}`,
        },
      };
    } catch {
      return album;
    }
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
    // Native mode shows owned covers only; pre-existing IndexedDB covers
    // are not read here (known limitation of this slice).
    const enriched: Album[] = [];
    for (const album of albums) enriched.push(await withThumbnail(album));
    return enriched;
  }

  async function save(before: Album | undefined, after: Album): Promise<Album> {
    const { title, kind, notes, archived, tracks, cover } = after;
    if (!before)
      return (await request("create_release", { title, kind, notes }, summary))
        .album;
    const releaseId = before.id;
    if (before.requiresAudio !== after.requiresAudio) {
      // The setting is a separate release-scoped command. Reject combined
      // patches so no other edits can be silently discarded.
      check(
        typeof after.requiresAudio === "boolean" &&
          !before.archived &&
          before.title === title &&
          before.kind === kind &&
          before.notes === notes &&
          before.archived === archived &&
          before.tracks === tracks &&
          coversEqual(before.cover, cover),
      );
      id(releaseId);
      const requiresAudio = after.requiresAudio;
      await request(
        "set_release_audio_requirement",
        { releaseId, requiresAudio },
        (value) => {
          const { album } = summary(value);
          check(
            album.id === releaseId && album.requiresAudio === requiresAudio,
          );
        },
      );
      // Read again to obtain the authoritative track blockers and completion
      // after the rule changes. A failed or stale read must not update the UI.
      const refreshed = await readAlbum(releaseId);
      check(refreshed.requiresAudio === requiresAudio);
      if (
        isOwnedCover(before.cover) &&
        isOwnedCover(refreshed.cover) &&
        refreshed.cover.available &&
        before.cover.available &&
        before.cover.thumbnailUrl &&
        before.cover.artworkId === refreshed.cover.artworkId
      ) {
        return {
          ...refreshed,
          cover: {
            ...refreshed.cover,
            thumbnailUrl: before.cover.thumbnailUrl,
          },
        };
      }
      return withThumbnail(refreshed);
    }
    if (!coversEqual(before.cover, cover)) {
      // Owned covers change through pick/remove, never the IndexedDB
      // preview path. Unsetting one through the patch still routes to
      // remove_release_cover so the one-field shape keeps working.
      if (isOwnedCover(before.cover) && cover === null) {
        const removed = await request(
          "remove_release_cover",
          { releaseId },
          (value) => {
            const { album } = summary(value);
            check(album.id === releaseId && album.cover === null);
            return album;
          },
        );
        return {
          ...before,
          ...removed,
          tracks: before.tracks,
          trackInfo: before.trackInfo ?? [],
          cover: null,
        };
      }
      if (isOwnedCover(cover)) throw new Error("Invalid release response");
      return { ...before, cover: await saveCover(releaseId, cover) };
    }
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
      return setReleaseTrackVersion(before, old.projectId, file);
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

  async function pickReleaseCover(releaseId: string): Promise<Album | null> {
    check(/^[a-zA-Z0-9_-]{1,128}$/.test(releaseId));
    const picked = await request(
      "pick_release_cover",
      { releaseId },
      (value) => {
        const row = record(value);
        check(typeof row["cancelled"] === "boolean");
        if (row["cancelled"]) {
          // A closed dialog is a silent no-op: the current cover stays.
          check(row["release"] === null);
          return null;
        }
        const { album } = summary(row["release"]);
        check(album.id === releaseId && isOwnedCover(album.cover));
        return album;
      },
    );
    if (!picked) return null;
    return withThumbnail(picked);
  }

  async function removeReleaseCover(releaseId: string): Promise<Album> {
    check(/^[a-zA-Z0-9_-]{1,128}$/.test(releaseId));
    // Unset only: the backend keeps the stored asset for other albums.
    return request("remove_release_cover", { releaseId }, (value) => {
      const { album } = summary(value);
      check(album.id === releaseId && album.cover === null);
      return album;
    });
  }

  async function listReleaseTrackAudio(
    album: Album,
    projectId: string,
  ): Promise<ReleaseAudioCandidate[]> {
    const releaseId = id(album.id);
    id(projectId);
    const matches = album.trackInfo?.filter(
      (entry) => entry.projectId === projectId,
    );
    check(
      album.trackInfo &&
        album.trackInfo.length === album.tracks.length &&
        matches?.length === 1,
    );
    const versions = matches[0]!.versions.map(id);
    const allowedFiles = new Set(versions);
    check(versions.length > 0 && allowedFiles.size === versions.length);
    return request(
      "list_release_track_audio",
      { releaseId, projectId },
      (value) => {
        const row = record(value);
        check(row["releaseId"] === releaseId && row["projectId"] === projectId);
        const candidates = items(
          row["candidates"],
          MAX_RELEASE_AUDIO_CANDIDATES,
        ).map((candidate) => audioCandidate(candidate, allowedFiles));
        check(
          new Set(candidates.map((item) => item.associationId)).size ===
            candidates.length,
        );
        return candidates;
      },
    );
  }

  async function getProjectVersionPicks(
    projectId: string,
  ): Promise<ProjectVersionPicks> {
    id(projectId);
    return request("get_project_version_picks", { projectId }, (value) =>
      projectVersionPicks(value, projectId),
    );
  }

  async function setProjectVersionPicks(
    album: Album,
    expected: ProjectVersionPicks,
    next: ProjectVersionPickValues,
  ): Promise<ProjectVersionPicks> {
    const releaseId = id(album.id);
    const projectId = id(expected.projectId);
    const before = projectVersionPicks(expected, projectId);
    const values = record(next);
    const currentProjectFileId = nullableId(values["currentProjectFileId"]);
    const finalExportAssociationId = nullableId(
      values["finalExportAssociationId"],
    );
    const tracks = album.trackInfo;
    check(
      !album.archived &&
        tracks &&
        tracks.length === album.tracks.length &&
        new Set(tracks.map((track) => track.projectId)).size === tracks.length,
    );
    const trackIndex = tracks.findIndex(
      (track) => track.projectId === projectId,
    );
    const member = tracks[trackIndex];
    check(
      member &&
        !member.archived &&
        member.versions.length <= 500 &&
        new Set(member.versions.map(id)).size === member.versions.length &&
        (!member.selected || member.versions.includes(member.selected)),
    );
    const currentChanged = currentProjectFileId !== before.currentProjectFileId;
    const finalChanged =
      finalExportAssociationId !== before.finalExportAssociationId;
    check(
      !currentChanged ||
        currentProjectFileId === null ||
        member.versions.includes(currentProjectFileId),
    );

    if (currentChanged || finalChanged) {
      // Recheck membership and archive state against storage before replacing
      // project-wide choices. The album snapshot may have changed meanwhile.
      const fresh = await request(
        "list_release_tracks",
        { releaseId },
        (value) => {
          const row = record(value);
          const { album: release, totalTracks } = summary(row["release"]);
          const entries = items(row["tracks"]).map(track);
          check(
            release.id === releaseId &&
              !release.archived &&
              entries.length === totalTracks &&
              new Set(entries.map((entry) => entry.projectId)).size ===
                entries.length,
          );
          const entry = entries.find((entry) => entry.projectId === projectId);
          check(entry && !entry.archived);
          return entry;
        },
      );
      if (currentChanged && currentProjectFileId !== null) {
        await request(
          "list_release_track_versions",
          { releaseId, projectId },
          (value) => {
            const row = record(value);
            check(
              row["releaseId"] === releaseId && row["projectId"] === projectId,
            );
            const versions = items(row["versions"]).map((version) =>
              id(record(version)["projectFileId"]),
            );
            check(
              versions.length === fresh.versionCount &&
                new Set(versions).size === versions.length &&
                versions.includes(currentProjectFileId),
            );
          },
        );
      }
      if (finalChanged && finalExportAssociationId !== null) {
        const candidates = await listReleaseTrackAudio(album, projectId);
        check(
          candidates.some(
            (candidate) =>
              candidate.associationId === finalExportAssociationId &&
              candidate.present &&
              candidate.presence === "present" &&
              candidate.state !== "rejected",
          ),
        );
      }
    }

    // The native command replaces both choices. Preserve an untouched choice
    // even when it is absent from this album or its file is now unavailable.
    const latest = await getProjectVersionPicks(projectId);
    if (
      latest.currentProjectFileId !== before.currentProjectFileId ||
      latest.finalExportAssociationId !== before.finalExportAssociationId ||
      latest.updatedAtMs !== before.updatedAtMs
    )
      throw new LibraryAdapterError("conflict");
    if (!currentChanged && !finalChanged) return latest;
    return request(
      "set_project_version_picks",
      { projectId, currentProjectFileId, finalExportAssociationId },
      (value) => {
        const saved = projectVersionPicks(value, projectId);
        check(
          saved.currentProjectFileId === currentProjectFileId &&
            saved.finalExportAssociationId === finalExportAssociationId,
        );
        return saved;
      },
    );
  }

  async function setReleaseTrackVersion(
    album: Album,
    projectId: string,
    projectFileId: string,
  ): Promise<Album> {
    const releaseId = id(album.id);
    id(projectId);
    id(projectFileId);
    const info = album.trackInfo;
    check(
      !album.archived &&
        info &&
        info.length === album.tracks.length &&
        new Set(info.map((entry) => entry.projectId)).size === info.length,
    );
    const index = info.findIndex((entry) => entry.projectId === projectId);
    const selected = info[index];
    check(
      selected &&
        !selected.archived &&
        selected.versions.includes(projectFileId) &&
        new Set(selected.versions).size === selected.versions.length,
    );
    if (selected.selected === projectFileId) return album;
    const changed = await request(
      "set_release_track_version",
      { releaseId, projectId, projectFileId },
      (value) => {
        const result = track(value);
        check(
          result.projectId === projectId &&
            result.selected === projectFileId &&
            !result.archived &&
            result.versionCount === selected.versions.length,
        );
        return result;
      },
    );
    try {
      const refreshed = await readAlbum(releaseId);
      const refreshedInfo = refreshed.trackInfo;
      check(
        !refreshed.archived &&
          refreshedInfo &&
          refreshedInfo.length === info.length &&
          !refreshedInfo[index]?.archived &&
          refreshedInfo.every(
            (entry, i) =>
              entry.projectId === info[i]?.projectId &&
              entry.selected ===
                (i === index ? changed.selected : info[i]?.selected) &&
              entry.versions.length === info[i]?.versions.length &&
              entry.versions.every((file) => info[i]?.versions.includes(file)),
          ),
      );
      return (
        preserveThumbnail(album, refreshed) ?? (await withThumbnail(refreshed))
      );
    } catch {
      // The write was acknowledged. A failed or inconsistent read must be
      // reloaded before the caller can safely retry.
      throw new LibraryAdapterError("internal");
    }
  }

  async function undoRemoveReleaseMembership(
    album: Album,
    projectId: string,
  ): Promise<Album> {
    const releaseId = id(album.id);
    id(projectId);
    check(
      !album.archived &&
        album.trackInfo &&
        album.trackInfo.length === album.tracks.length &&
        !album.trackInfo.some((entry) => entry.projectId === projectId),
    );
    const restored = await request(
      "undo_remove_release_membership",
      { releaseId, projectId },
      (value) => {
        const row = record(value);
        id(row["id"]);
        const rank = row["rankKey"];
        const trackNumber = row["trackNumber"];
        check(
          typeof rank === "number" &&
            Number.isSafeInteger(rank) &&
            rank >= 0 &&
            typeof trackNumber === "number" &&
            Number.isSafeInteger(trackNumber) &&
            trackNumber >= 1 &&
            trackNumber <= 500,
        );
        const result = track(value);
        check(result.projectId === projectId && result.versionCount > 0);
        return { ...result, trackNumber };
      },
    );
    try {
      // Undo restores the saved rank and versions in native storage. Read the
      // full album rather than appending or reconstructing the order locally.
      const refreshed = await readAlbum(releaseId);
      const index = refreshed.trackInfo?.findIndex(
        (entry) => entry.projectId === projectId,
      );
      const info =
        index === undefined ? undefined : refreshed.trackInfo?.[index];
      check(
        info &&
          index === restored.trackNumber - 1 &&
          info.selected === restored.selected &&
          info.versions.length === restored.versionCount &&
          new Set(info.versions).size === restored.versionCount,
      );
      return (
        preserveThumbnail(album, refreshed) ?? (await withThumbnail(refreshed))
      );
    } catch {
      // The write was acknowledged. A readback failure needs a reload before
      // another attempt, even if the read itself reported unavailable.
      throw new LibraryAdapterError("internal");
    }
  }
  return {
    list,
    save,
    pickReleaseCover,
    removeReleaseCover,
    getProjectVersionPicks,
    setProjectVersionPicks,
    setReleaseTrackVersion,
    listReleaseTrackAudio,
    undoRemoveReleaseMembership,
  };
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
