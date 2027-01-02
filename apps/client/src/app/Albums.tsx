import { useLayoutEffect, useRef, useState, type ReactNode } from "react";
import {
  Context,
  useAlbumSession,
  useAlbums,
  type AlbumStore,
  type Album,
} from "./albumSession";
import { Link } from "react-router";
import { Choice } from "./Choice";
import { AlbumFlagIcon } from "../icons";
import { TrackRemovalNotice } from "./TrackRemovalNotice";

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
  const { member, albums } = session;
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
          <ProjectAlbumRow
            key={album.id + ":" + id}
            album={album}
            id={id}
            version={version}
          />
        );
      })}
    </details>
  );
}

function ProjectAlbumRow({
  album,
  id,
  version,
}: {
  album: Album;
  id: string;
  version: string | undefined;
}) {
  const session = useAlbums()!;
  const song = session.songs.get(id);
  const checkbox = useRef<HTMLInputElement>(null);
  const undoButton = useRef<HTMLButtonElement>(null);
  const pendingFocus = useRef<"undo" | "checkbox" | null>(null);
  useLayoutEffect(() => {
    const target = pendingFocus.current;
    if (session.busy || !target) return;
    pendingFocus.current = null;
    if (
      document.activeElement !== document.body &&
      document.activeElement !== checkbox.current &&
      document.activeElement !== undoButton.current
    )
      return;
    const control = target === "undo" ? undoButton.current : checkbox.current;
    (control ?? checkbox.current)?.focus();
  }, [session.busy, session.removals, version]);
  const [message, announce] = useState("");
  const removal = session.removals.get(album.id);
  const relevant =
    removal && (removal.projectId === id || removal.versionIds.includes(id));
  return (
    <div>
      <label>
        <input
          ref={checkbox}
          type="checkbox"
          checked={!!version}
          disabled={album.archived || session.busy}
          onChange={() => {
            announce("");
            if (version) {
              session.removeTrack(
                album.id,
                version,
                song?.title ?? "Track",
                () => {
                  pendingFocus.current = "undo";
                },
              );
            } else {
              session.update(album.id, { tracks: [...album.tracks, id] });
            }
          }}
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
            session.update(album.id, {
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
      {relevant && !album.archived && (
        <TrackRemovalNotice
          removal={removal}
          undoButton={undoButton}
          restored={(_saved, position) => {
            announce(
              removal.name +
                " restored to " +
                album.title +
                " at position " +
                position +
                ".",
            );
            pendingFocus.current = "checkbox";
          }}
          dismissed={() => {
            pendingFocus.current = "checkbox";
          }}
        />
      )}
      <p role="status" className="library-visually-hidden">
        {message}
      </p>
    </div>
  );
}
