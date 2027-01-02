import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useRef,
  useState,
} from "react";
import { LibraryAdapterError } from "../library/contracts";
import type {
  ExportAssociationState,
  ExportFormat,
  ExportPresence,
} from "../exports/contracts";
export const kinds = {
  album: "Album",
  ep: "EP",
  soundtrack: "Soundtrack",
  collection: "Collection",
};
/**
 * A cover owned by the native store: the image bytes stay on the device
 * and only metadata plus a bounded thumbnail preview reach the client.
 * `available` is false when the owned copy is missing or corrupt, and
 * `thumbnailUrl` is null until (or unless) a preview was fetched.
 */
export type OwnedCover = {
  owned: true;
  artworkId: string;
  mediaType: "jpeg" | "png" | "webp";
  widthPx: number;
  heightPx: number;
  byteSize: number;
  hasAlpha: boolean;
  available: boolean;
  warnings: readonly string[];
  thumbnailUrl: string | null;
};
export type Cover =
  | {
      url: string;
      width: number;
      height: number;
      name: string;
      bytes?: ArrayBuffer;
    }
  | { print: number; seed: number }
  | OwnedCover;
export function isOwnedCover(cover: Cover | null): cover is OwnedCover {
  return !!cover && "owned" in cover;
}
export type TrackInfo = {
  projectId: string;
  selected: string | null;
  versions: string[];
  /** Whether the logical project is archived, when reported by storage. */
  archived?: boolean;
  audio: "Confirmed" | "Suggested" | "None";
  ready: boolean;
  reasons: string[];
};
export type Album = {
  id: string;
  title: string;
  kind: keyof typeof kinds;
  notes: string;
  cover: Cover | null;
  archived: boolean;
  requiresAudio?: boolean;
  // Each entry identifies the chosen file for one song. Locations are copies.
  tracks: string[];
  trackInfo?: TrackInfo[];
};
/** Release liner-notes bound, in UTF-16 units (JS string length). Mirrors SQLite. */
export const RELEASE_NOTES_MAX_LENGTH = 20_000;
/** A path-free, read-only export association for one release membership. */
export type ReleaseAudioCandidate = {
  associationId: string;
  projectFileId: string;
  exportDisplayFilename: string;
  format: ExportFormat;
  state: ExportAssociationState;
  presence: ExportPresence;
  present: boolean;
  modifiedAtMs: number;
};
/** Explicit project-wide choices. Neither choice is inferred from file age. */
export type ProjectVersionPicks = {
  projectId: string;
  currentProjectFileId: string | null;
  finalExportAssociationId: string | null;
  updatedAtMs: number | null;
};
export type ProjectVersionPickValues = Pick<
  ProjectVersionPicks,
  "currentProjectFileId" | "finalExportAssociationId"
>;
export type AlbumStore = {
  list(): Promise<Album[]>;
  save(before: Album | undefined, after: Album): Promise<Album>;
  getProjectVersionPicks?(projectId: string): Promise<ProjectVersionPicks>;
  setProjectVersionPicks?(
    album: Album,
    expected: ProjectVersionPicks,
    next: ProjectVersionPickValues,
  ): Promise<ProjectVersionPicks>;
  /** Read all bounded export candidates for a logical project in this album. */
  listReleaseTrackAudio?(
    album: Album,
    projectId: string,
  ): Promise<ReleaseAudioCandidate[]>;
  /** Select a version already associated with this track in this release. */
  setReleaseTrackVersion?(
    album: Album,
    projectId: string,
    projectFileId: string,
  ): Promise<Album>;
  /** Restore the last removed membership using its logical project ID. */
  undoRemoveReleaseMembership?(album: Album, projectId: string): Promise<Album>;
  /**
   * Open the native cover picker for one release. Resolves the updated
   * album, or null when the picker was cancelled (no change). Absent in
   * preview/no-store adapters, which keep the file-input flow instead.
   */
  pickReleaseCover?(releaseId: string): Promise<Album | null>;
  /** Unset one release's owned cover. The stored asset itself is kept. */
  removeReleaseCover?(releaseId: string): Promise<Album>;
};
export type Song = { title?: string; versions: { id: string; name: string }[] };
type Catalog = { albums: Album[]; songs?: Song[] };
export type TrackRemoval = {
  albumId: string;
  projectId: string;
  versionIds: string[];
  name: string;
  selectedVersion: string | null | undefined;
  previousTracks?: string[] | undefined;
  previousTrackInfo?: TrackInfo[] | undefined;
  remainingTracks: string[];
  error?: "retry" | "reload" | undefined;
};
export const InitialCatalog = createContext<Catalog>({ albums: [] });

function sameTracks(left: readonly string[], right: readonly string[]) {
  return left.length === right.length && left.every((id, i) => id === right[i]);
}
function trackProjectId(album: Album, index: number) {
  return album.trackInfo?.[index]?.projectId ?? album.tracks[index];
}

export function useAlbumSession(store?: AlbumStore) {
  const initial = useContext(InitialCatalog);
  const [albums, setAlbums] = useState(initial.albums);
  const [loading, setLoading] = useState(!!store);
  const [busy, setBusy] = useState(false);
  const [issue, setIssue] = useState<"load" | "save">();
  const [removals, setRemovals] = useState<Map<string, TrackRemoval>>(
    new Map(),
  );
  const writing = useRef(false);
  const generation = useRef(0);

  const refresh = useCallback(() => {
    if (!store || writing.current) return;
    const turn = ++generation.current;
    void store.list().then(
      (rows) => {
        if (turn !== generation.current) return;
        setAlbums(rows);
        setRemovals((previous) => {
          const next = new Map(previous);
          for (const [id, removal] of previous) {
            const album = rows.find((row) => row.id === id);
            if (
              !album ||
              album.archived ||
              removal.error === "reload" ||
              !sameTracks(album.tracks, removal.remainingTracks)
            )
              next.delete(id);
          }
          return next;
        });
        setLoading(false);
        setIssue(undefined);
      },
      () => {
        if (turn !== generation.current) return;
        setIssue("load");
        setLoading(false);
      },
    );
  }, [store]);
  useEffect(() => {
    refresh();
    const turn = generation.current;
    return () => {
      generation.current = turn + 1;
    };
  }, [refresh]);

  const songs = new Map(
    initial.songs?.flatMap((song) =>
      song.versions.map((v) => [v.id, song] as const),
    ),
  );
  // Membership is logical-project scoped. A file may identify the same song
  // in another album even when that file is not a version in this album.
  // Conflicting explicit associations must never resolve to a guess.
  const fileProjects = new Map<string, string | null>();
  for (const album of albums) {
    for (const info of album.trackInfo ?? []) {
      for (const file of info.versions) {
        const known = fileProjects.get(file);
        fileProjects.set(
          file,
          known === undefined || known === info.projectId
            ? info.projectId
            : null,
        );
      }
      if (info.versions.length < 2) continue;
      const song = {
        versions: info.versions.map((id, i) => ({
          id,
          name:
            songs.get(id)?.versions.find((version) => version.id === id)
              ?.name ?? "Version " + (i + 1),
        })),
      };
      for (const file of info.versions) songs.set(file, song);
    }
  }
  function save(
    before: Album | undefined,
    after: Album,
    done?: (saved: Album) => void,
    removal?: TrackRemoval,
  ) {
    function apply(saved: Album) {
      setAlbums((old) =>
        before
          ? old.map((a) => (a.id === before.id ? saved : a))
          : [saved, ...old],
      );
      if (before) {
        setRemovals((previous) => {
          const next = new Map(previous);
          if (saved.archived || !sameTracks(before.tracks, saved.tracks))
            next.delete(before.id);
          if (
            removal &&
            !saved.archived &&
            !saved.tracks.some(
              (_, i) => trackProjectId(saved, i) === removal.projectId,
            )
          )
            next.set(before.id, {
              ...removal,
              remainingTracks: saved.tracks.slice(),
            });
          return next;
        });
      }
      done?.(saved);
    }
    if (after.notes.length > RELEASE_NOTES_MAX_LENGTH) {
      // Over-limit drafts stay exactly as typed; nothing is saved or trimmed.
      setIssue("save");
      return;
    }
    if (!store) {
      if (before?.trackInfo && before.tracks !== after.tracks) {
        const info = after.tracks.map((id) =>
          before.trackInfo!.find(
            (track) => track.versions.includes(id) || track.selected === id,
          ),
        );
        if (info.every((track): track is TrackInfo => !!track))
          after = { ...after, trackInfo: info };
        else {
          const rest = { ...after };
          delete rest.trackInfo;
          after = rest;
        }
      }
      apply(after);
      return;
    }
    if (writing.current || loading) return;
    writing.current = true;
    generation.current++;
    setBusy(true);
    setIssue(undefined);
    void store
      .save(before, after)
      .then(apply, () => setIssue("save"))
      .finally(() => {
        writing.current = false;
        setBusy(false);
      });
  }
  function update(
    id: string,
    patch: Partial<Omit<Album, "id">>,
    done?: (saved: Album) => void,
  ) {
    const before = albums.find((a) => a.id === id);
    if (before) save(before, { ...before, ...patch }, done);
  }
  const canUndoRemoval = !store || !!store.undoRemoveReleaseMembership;
  const canSelectVersion = !store || !!store.setReleaseTrackVersion;
  async function selectVersion(
    albumId: string,
    index: number,
    projectFileId: string,
  ): Promise<boolean> {
    const before = albums.find((album) => album.id === albumId);
    if (
      !before ||
      before.archived ||
      !Number.isInteger(index) ||
      index < 0 ||
      index >= before.tracks.length ||
      writing.current ||
      loading ||
      !canSelectVersion
    )
      return false;
    const file = before.tracks[index]!;
    const info = before.trackInfo?.[index];
    // A null selection can have the first file as its display fallback.
    const versions =
      info?.versions ?? songs.get(file)?.versions.map((v) => v.id);
    if (
      !versions?.includes(projectFileId) ||
      new Set(versions).size !== versions.length ||
      !versions.includes(file) ||
      (info?.selected != null && info.selected !== file) ||
      (info ? info.selected === projectFileId : file === projectFileId) ||
      info?.archived ||
      (store && (!info || before.trackInfo?.length !== before.tracks.length))
    )
      return false;
    const projectId = info?.projectId ?? file;
    if (
      before.trackInfo &&
      before.trackInfo.filter((entry) => entry.projectId === projectId)
        .length !== 1
    )
      return false;
    writing.current = true;
    generation.current++;
    setBusy(true);
    setIssue(undefined);
    try {
      const previewSelection = (album: Album, at: number): Album => ({
        ...album,
        tracks: album.tracks.map((entry, i) =>
          i === at ? projectFileId : entry,
        ),
        ...(album.trackInfo
          ? {
              trackInfo: album.trackInfo.map((entry, i) =>
                i === at ? { ...entry, selected: projectFileId } : entry,
              ),
            }
          : {}),
      });
      const saved = store
        ? await store.setReleaseTrackVersion!(before, projectId, projectFileId)
        : previewSelection(before, index);
      if (
        saved.id !== albumId ||
        saved.archived ||
        saved.trackInfo?.[index]?.archived ||
        saved.tracks.length !== before.tracks.length ||
        saved.tracks.some(
          (entry, i) =>
            entry !== (i === index ? projectFileId : before.tracks[i]),
        ) ||
        (info &&
          (saved.trackInfo?.length !== before.trackInfo?.length ||
            saved.trackInfo?.some(
              (entry, i) =>
                entry.projectId !== before.trackInfo?.[i]?.projectId ||
                entry.selected !==
                  (i === index
                    ? projectFileId
                    : before.trackInfo?.[i]?.selected) ||
                entry.versions.length !==
                  before.trackInfo?.[i]?.versions.length ||
                entry.versions.some(
                  (file) => !before.trackInfo?.[i]?.versions.includes(file),
                ),
            )))
      )
        throw new LibraryAdapterError("internal");
      setAlbums((previous) =>
        previous.map((album) => (album.id === albumId ? saved : album)),
      );
      setRemovals((previous) => {
        const removal = previous.get(albumId);
        if (!removal || !sameTracks(removal.remainingTracks, before.tracks))
          return previous;
        const next = new Map(previous);
        const priorIndex = removal.previousTracks?.indexOf(file) ?? -1;
        const snapshot =
          !store && priorIndex >= 0 && removal.previousTracks
            ? previewSelection(
                {
                  ...before,
                  tracks: removal.previousTracks,
                  ...(removal.previousTrackInfo
                    ? { trackInfo: removal.previousTrackInfo }
                    : {}),
                },
                priorIndex,
              )
            : undefined;
        next.set(albumId, {
          ...removal,
          remainingTracks: saved.tracks.slice(),
          ...(snapshot
            ? {
                previousTracks: snapshot.tracks,
                previousTrackInfo: snapshot.trackInfo,
              }
            : {}),
        });
        return next;
      });
      return true;
    } catch {
      // A failed native readback can follow an acknowledged write. Reload is
      // available through the existing save issue before another attempt.
      setIssue("save");
      return false;
    } finally {
      writing.current = false;
      setBusy(false);
    }
  }
  function removeTrack(
    albumId: string,
    fileId: string,
    name: string,
    done?: (saved: Album) => void,
  ) {
    const before = albums.find((album) => album.id === albumId);
    if (!before || before.archived || writing.current || loading) return;
    const index = before.tracks.indexOf(fileId);
    const projectId = trackProjectId(before, index);
    if (index < 0 || !projectId) return;
    const info = before.trackInfo?.[index];
    const removal: TrackRemoval | undefined =
      canUndoRemoval && (!store || info)
        ? {
            albumId,
            projectId,
            versionIds: info?.versions.slice() ??
              songs.get(fileId)?.versions.map((version) => version.id) ?? [
                fileId,
              ],
            name,
            selectedVersion: info?.selected,
            ...(!store
              ? {
                  previousTracks: before.tracks.slice(),
                  previousTrackInfo: before.trackInfo?.slice(),
                }
              : {}),
            remainingTracks: [],
          }
        : undefined;
    save(
      before,
      { ...before, tracks: before.tracks.filter((_, i) => i !== index) },
      done,
      removal,
    );
  }
  function dismissRemoval(albumId: string) {
    if (writing.current) return;
    setRemovals((previous) => {
      const next = new Map(previous);
      next.delete(albumId);
      return next;
    });
  }
  async function undoRemoval(
    albumId: string,
    done?: (saved: Album, position: number) => void,
  ) {
    const removal = removals.get(albumId);
    const before = albums.find((album) => album.id === albumId);
    if (
      !removal ||
      !before ||
      before.archived ||
      removal.error === "reload" ||
      writing.current ||
      loading ||
      !canUndoRemoval ||
      !sameTracks(before.tracks, removal.remainingTracks)
    )
      return;
    writing.current = true;
    generation.current++;
    setBusy(true);
    setIssue(undefined);
    try {
      const saved = store
        ? await store.undoRemoveReleaseMembership!(before, removal.projectId)
        : {
            ...before,
            tracks: removal.previousTracks!.slice(),
            ...(removal.previousTrackInfo
              ? { trackInfo: removal.previousTrackInfo.slice() }
              : {}),
          };
      const positions = saved.tracks.flatMap((_, i) =>
        trackProjectId(saved, i) === removal.projectId ? [i] : [],
      );
      if (
        saved.id !== albumId ||
        positions.length !== 1 ||
        (removal.selectedVersion !== undefined &&
          saved.trackInfo?.[positions[0]!]?.selected !==
            removal.selectedVersion)
      )
        throw new LibraryAdapterError("internal");
      setAlbums((previous) =>
        previous.map((album) => (album.id === albumId ? saved : album)),
      );
      setRemovals((previous) => {
        const next = new Map(previous);
        next.delete(albumId);
        return next;
      });
      done?.(saved, positions[0]! + 1);
    } catch (error) {
      const retry =
        error instanceof LibraryAdapterError && error.code === "unavailable";
      setRemovals((previous) => {
        const next = new Map(previous);
        next.set(albumId, { ...removal, error: retry ? "retry" : "reload" });
        return next;
      });
    } finally {
      writing.current = false;
      setBusy(false);
    }
  }
  // Native owned-cover changes bypass the one-field save patch: the store
  // opens the dialog / unsets the cover and returns the release, while the
  // session keeps the current track membership. Failures propagate so the
  // picker can show its own alert and keep the previous cover.
  async function pickReleaseCover(releaseId: string): Promise<Album | null> {
    if (!store?.pickReleaseCover || writing.current || loading) return null;
    const before = albums.find((a) => a.id === releaseId);
    if (!before) return null;
    writing.current = true;
    generation.current++;
    setBusy(true);
    setIssue(undefined);
    try {
      const picked = await store.pickReleaseCover(releaseId);
      if (!picked) return null;
      const saved: Album = {
        ...picked,
        tracks: before.tracks,
        ...(before.trackInfo ? { trackInfo: before.trackInfo } : {}),
      };
      setAlbums((old) => old.map((a) => (a.id === releaseId ? saved : a)));
      return saved;
    } finally {
      writing.current = false;
      setBusy(false);
    }
  }
  async function removeReleaseCover(releaseId: string): Promise<Album> {
    if (!store?.removeReleaseCover || writing.current || loading)
      throw new Error("Cover removal is unavailable");
    const before = albums.find((a) => a.id === releaseId);
    if (!before) throw new Error("Cover removal is unavailable");
    writing.current = true;
    generation.current++;
    setBusy(true);
    setIssue(undefined);
    try {
      const removed = await store.removeReleaseCover(releaseId);
      const saved: Album = {
        ...removed,
        tracks: before.tracks,
        ...(before.trackInfo ? { trackInfo: before.trackInfo } : {}),
      };
      setAlbums((old) => old.map((a) => (a.id === releaseId ? saved : a)));
      return saved;
    } finally {
      writing.current = false;
      setBusy(false);
    }
  }
  function projectForFile(id: string): string | undefined {
    return fileProjects.has(id) ? (fileProjects.get(id) ?? undefined) : id;
  }
  function versionLabel(file: string, index: number): string {
    return (
      initial.songs
        ?.flatMap((song) => song.versions)
        .find((version) => version.id === file)?.name ??
      "Version " + (index + 1)
    );
  }
  function member(album: Album, id: string) {
    if (album.trackInfo) {
      const projectId = projectForFile(id);
      if (!projectId) return undefined;
      const index = album.trackInfo.findIndex(
        (entry) => entry.projectId === projectId,
      );
      return index < 0 ? undefined : album.tracks[index];
    }
    const song = songs.get(id);
    return album.tracks.find(
      (track) => track === id || (song && songs.get(track) === song),
    );
  }
  const listReleaseTrackAudio = useCallback(
    async (
      album: Album,
      projectId: string,
    ): Promise<ReleaseAudioCandidate[]> => {
      if (
        !store?.listReleaseTrackAudio ||
        !album.trackInfo?.some((entry) => entry.projectId === projectId)
      )
        throw new LibraryAdapterError("not_found");
      return store.listReleaseTrackAudio(album, projectId);
    },
    [store],
  );
  const getProjectVersionPicks = useCallback(
    async (projectId: string): Promise<ProjectVersionPicks> => {
      if (!store?.getProjectVersionPicks)
        throw new LibraryAdapterError("unsupported");
      return store.getProjectVersionPicks(projectId);
    },
    [store],
  );
  async function setProjectVersionPicks(
    album: Album,
    expected: ProjectVersionPicks,
    next: ProjectVersionPickValues,
  ): Promise<ProjectVersionPicks> {
    const current = albums.find((entry) => entry.id === album.id);
    const matches = current?.trackInfo?.filter(
      (entry) => entry.projectId === expected.projectId,
    );
    if (
      !store?.setProjectVersionPicks ||
      !current ||
      current.archived ||
      matches?.length !== 1 ||
      matches[0]?.archived ||
      writing.current ||
      loading
    )
      throw new LibraryAdapterError("conflict");
    writing.current = true;
    generation.current++;
    setBusy(true);
    setIssue(undefined);
    // A lost reply can follow a committed change, or a conflict with another
    // choice. Reconcile readiness in every album without repeating the write.
    let refreshReadiness = true;
    try {
      const saved = await store.setProjectVersionPicks(current, expected, next);
      refreshReadiness =
        saved.currentProjectFileId !== expected.currentProjectFileId;
      return saved;
    } finally {
      writing.current = false;
      setBusy(false);
      if (refreshReadiness) refresh();
    }
  }
  return {
    albums,
    update,
    listReleaseTrackAudio: store?.listReleaseTrackAudio
      ? listReleaseTrackAudio
      : undefined,
    getProjectVersionPicks: store?.getProjectVersionPicks
      ? getProjectVersionPicks
      : undefined,
    setProjectVersionPicks:
      store?.getProjectVersionPicks && store.setProjectVersionPicks
        ? setProjectVersionPicks
        : undefined,
    removals,
    canUndoRemoval,
    canSelectVersion,
    selectVersion,
    removeTrack,
    undoRemoval,
    dismissRemoval,
    songs,
    projectForFile,
    versionLabel,
    member,
    refresh,
    loading,
    busy,
    issue,
    native: !!store,
    pickReleaseCover: store?.pickReleaseCover ? pickReleaseCover : undefined,
    removeReleaseCover: store?.removeReleaseCover
      ? removeReleaseCover
      : undefined,
    add: (album: Album, done?: (saved: Album) => void) =>
      save(undefined, album, done),
  };
}
export const Context = createContext<ReturnType<typeof useAlbumSession> | null>(
  null,
);
export function useAlbums() {
  return useContext(Context);
}
