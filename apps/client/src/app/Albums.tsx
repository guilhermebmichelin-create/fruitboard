import type { ReactNode } from "react";
import {
  Context,
  useAlbumSession,
  useAlbums,
  type AlbumStore,
} from "./albumSession";
import { Link } from "react-router";
import { Choice } from "./Choice";
import { AlbumFlagIcon } from "../icons";

export function AlbumProvider({
  children,
  store,
}: {
  children: ReactNode;
  store?: AlbumStore | undefined;
}) {
  const value = useAlbumSession(store);
  return <Context.Provider value={value}>{children}</Context.Provider>;
}
export function ProjectAlbums({ id }: { id: string }) {
  const session = useAlbums();
  if (!session?.albums.length) return null;
  const { member, albums, update, songs } = session;
  const song = songs.get(id);
  const included = albums.filter((a) => member(a, id));
  return (
    <details className="project-albums">
      <summary>
        <AlbumFlagIcon /> Albums ({included.length})
      </summary>
      {session.issue && (
        <p role="alert">
          Album changes could not be confirmed.{" "}
          <button onClick={session.refresh}>Reload albums</button>
        </p>
      )}
      <p>
        Choose an album version here. This does not change the project’s current
        version.
      </p>
      {albums.map((album) => {
        const version = member(album, id);
        if (!version && album.archived) return null;
        return (
          <div key={album.id}>
            <label>
              <input
                type="checkbox"
                checked={!!version}
                disabled={album.archived || session.busy}
                onChange={() =>
                  update(album.id, {
                    tracks: version
                      ? album.tracks.filter((t) => t !== version)
                      : [...album.tracks, id],
                  })
                }
              />
              <bdi>{album.title}</bdi>
              {album.archived && " (archived)"}
            </label>
            {version && song && (
              <Choice
                aria-label={"Album version for " + album.title}
                value={version}
                disabled={album.archived || session.busy}
                onValueChange={(v) =>
                  update(album.id, {
                    tracks: album.tracks.map((t) => (t === version ? v : t)),
                  })
                }
              >
                {song.versions.map((v) => (
                  <option value={v.id} key={v.id}>
                    {v.name}
                  </option>
                ))}
              </Choice>
            )}
            <Link to={"/releases?album=" + encodeURIComponent(album.id)}>
              View album
            </Link>
          </div>
        );
      })}
    </details>
  );
}
