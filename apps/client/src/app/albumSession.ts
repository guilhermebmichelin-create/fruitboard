import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useRef,
  useState,
} from "react";
export const kinds = {
  album: "Album",
  ep: "EP",
  soundtrack: "Soundtrack",
  collection: "Collection",
};
export type Cover =
  | {
      url: string;
      width: number;
      height: number;
      name: string;
      bytes?: ArrayBuffer;
    }
  | { print: number; seed: number };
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
};
export type Song = { title?: string; versions: { id: string; name: string }[] };
type Catalog = { albums: Album[]; songs?: Song[] };
export const InitialCatalog = createContext<Catalog>({ albums: [] });

export function useAlbumSession(store?: AlbumStore) {
  const initial = useContext(InitialCatalog);
  const [albums, setAlbums] = useState(initial.albums);
  const [loading, setLoading] = useState(!!store);
  const [busy, setBusy] = useState(false);
  const [issue, setIssue] = useState<"load" | "save">();
  const writing = useRef(false);
  const generation = useRef(0);

  const refresh = useCallback(() => {
    if (!store || writing.current) return;
    const turn = ++generation.current;
    void store.list().then(
      (rows) => {
        if (turn !== generation.current) return;
        setAlbums(rows);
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
  ) {
    function apply(saved: Album) {
      setAlbums((old) =>
        before
          ? old.map((a) => (a.id === before.id ? saved : a))
          : [saved, ...old],
      );
      done?.(saved);
    }
    if (after.notes.length > RELEASE_NOTES_MAX_LENGTH) {
      // Over-limit drafts stay exactly as typed; nothing is saved or trimmed.
      setIssue("save");
      return;
    }
    if (!store) {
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
  function member(album: Album, id: string) {
    const song = songs.get(id);
    return album.tracks.find(
      (track) => track === id || (song && songs.get(track) === song),
    );
  }
  return {
    albums,
    update,
    songs,
    member,
    refresh,
    loading,
    busy,
    issue,
    native: !!store,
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
