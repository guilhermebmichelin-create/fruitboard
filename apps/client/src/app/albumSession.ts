import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useRef,
  useState,
} from "react";
import { LibraryAdapterError } from "../library/contracts";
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
export type AlbumStore = {
  list(): Promise<Album[]>;
  save(before: Album | undefined, after: Album): Promise<Album>;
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
  for (const album of albums) {
    for (const info of album.trackInfo ?? []) {
      if (info.versions.length < 2) continue;
      const song = {
        versions: info.versions.map((id, i) => ({
          id,
          name: "Version " + (i + 1),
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
  function member(album: Album, id: string) {
    const song = songs.get(id);
    return album.tracks.find(
      (track) => track === id || (song && songs.get(track) === song),
    );
  }
  return {
    albums,
    update,
    removals,
    canUndoRemoval,
    removeTrack,
    undoRemoval,
    dismissRemoval,
    songs,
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
