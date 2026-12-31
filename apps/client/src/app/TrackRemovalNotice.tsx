import { useEffect, useRef, type Ref } from "react";
import { useAlbums, type Album, type TrackRemoval } from "./albumSession";

export function TrackRemovalNotice({
  removal,
  undoButton,
  restored,
  dismissed,
}: {
  removal: TrackRemoval;
  undoButton?: Ref<HTMLButtonElement> | undefined;
  restored: (album: Album, position: number) => void;
  dismissed: () => void;
}) {
  const session = useAlbums()!;
  const notice = useRef<HTMLDivElement>(null);
  const restoreActionFocus = useRef(false);
  const album = session.albums.find((item) => item.id === removal.albumId);
  useEffect(() => {
    if (session.busy || !restoreActionFocus.current || !removal.error) return;
    restoreActionFocus.current = false;
    if (
      document.activeElement === document.body ||
      notice.current?.contains(document.activeElement)
    ) {
      notice.current
        ?.querySelector<HTMLButtonElement>("[data-undo-action]")
        ?.focus();
    }
  }, [session.busy, removal]);
  if (!album || album.archived) return null;
  const description = removal.name + " from " + album.title;
  return (
    <div className="track-removal-notice" ref={notice}>
      <p role="status">
        {removal.name} removed from {album.title}.
      </p>
      {removal.error && (
        <p role="alert">
          {removal.error === "retry"
            ? "Could not undo the removal. Try again."
            : "Could not confirm the track was restored. Reload albums to check the tracklist."}
        </p>
      )}
      <div className="record-actions">
        {removal.error === "reload" ? (
          <button
            data-undo-action=""
            disabled={session.busy}
            onClick={session.refresh}
          >
            Reload albums
          </button>
        ) : (
          <button
            ref={undoButton}
            data-undo-action=""
            disabled={session.busy}
            aria-label={"Undo removal of " + description}
            onClick={(event) => {
              restoreActionFocus.current =
                document.activeElement === event.currentTarget;
              void session.undoRemoval(removal.albumId, restored);
            }}
          >
            Undo removal
          </button>
        )}
        <button
          disabled={session.busy}
          aria-label={"Dismiss removal of " + description}
          onClick={() => {
            session.dismissRemoval(removal.albumId);
            dismissed();
          }}
        >
          Dismiss
        </button>
      </div>
    </div>
  );
}
