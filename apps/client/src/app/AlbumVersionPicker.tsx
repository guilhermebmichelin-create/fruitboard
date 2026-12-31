import { useId, useLayoutEffect, useRef, useState } from "react";
import { Choice } from "./Choice";
import { useAlbums } from "./albumSession";

type Version = { id: string; name: string | undefined };

function displayName(name: string | undefined) {
  return (
    name
      ?.split(/[\\/]/)
      .at(-1)
      ?.replace(/\p{Cc}/gu, "")
      .trim() || undefined
  );
}

// A source name may include a path. Only show its final component, and use a
// numbered label when the name is absent or contains only an identifier.
function versionLabels(versions: Version[]) {
  const ids = new Set(versions.map((version) => version.id));
  const labels = versions.map(({ name }, index) => {
    const basename = displayName(name);
    return !basename || ids.has(basename) ? "Version " + (index + 1) : basename;
  });
  const counts = new Map<string, number>();
  for (const label of labels) counts.set(label, (counts.get(label) ?? 0) + 1);
  return labels.map((label, index) =>
    (counts.get(label) ?? 0) > 1 ? label + " · Version " + (index + 1) : label,
  );
}

export function AlbumVersionPicker({
  albumId,
  index,
  name,
  versions,
  selected,
  locked,
  changed,
}: {
  albumId: string;
  index: number;
  name: string;
  versions: Version[];
  selected: string | null;
  locked: boolean;
  changed: (label: string, trackName: string) => void;
}) {
  const session = useAlbums()!;
  const description = useId();
  const cell = useRef<HTMLSpanElement>(null);
  const trigger = useRef<HTMLButtonElement>(null);
  const restoreFocus = useRef(false);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState(false);
  const [lastIssue, setLastIssue] = useState(session.issue);
  // A successful reload clears the contextual error for this row as well.
  if (session.issue !== lastIssue) {
    setLastIssue(session.issue);
    if (session.issue !== "save") setError(false);
  }
  const labels = versionLabels(versions);
  const selectedIndex = versions.findIndex(
    (version) => version.id === selected,
  );
  const selectedId = selectedIndex >= 0 ? selected : null;
  const selectable =
    versions.length > 1 || (versions.length > 0 && !selectedId);
  const safeTrackName = displayName(name);
  const trackName =
    !safeTrackName || versions.some((version) => version.id === safeTrackName)
      ? "Track " + (index + 1)
      : safeTrackName;

  // Disabling a focused button during a write can move focus to the document.
  // Leave focus alone if the user moved to another control while it was busy.
  useLayoutEffect(() => {
    if (pending || session.busy || !restoreFocus.current) return;
    restoreFocus.current = false;
    if (
      document.activeElement === document.body ||
      document.activeElement === trigger.current
    )
      (trigger.current ?? cell.current?.closest("li"))?.focus({
        preventScroll: true,
      });
  });

  async function select(value: string) {
    const position = versions.findIndex((version) => version.id === value);
    if (position < 0 || value === selectedId || pending || session.busy) return;
    restoreFocus.current = document.activeElement === trigger.current;
    setPending(true);
    setError(false);
    try {
      if (await session.selectVersion(albumId, index, value)) {
        changed(labels[position]!, trackName);
      } else {
        setError(true);
      }
    } catch {
      setError(true);
    } finally {
      setPending(false);
    }
  }

  return (
    <span
      ref={cell}
      data-heading="Album version"
      className="album-version-picker"
    >
      {selectable ? (
        <Choice
          ref={trigger}
          aria-label={"Album version for " + trackName}
          aria-describedby={description}
          value={selectedId ?? ""}
          disabled={
            locked || session.busy || pending || !session.canSelectVersion
          }
          onValueChange={(value) => void select(value)}
        >
          {!selectedId && (
            <option value="" disabled>
              No version selected
            </option>
          )}
          {versions.map((version, i) => (
            <option value={version.id} key={version.id}>
              {labels[i]}
            </option>
          ))}
        </Choice>
      ) : (
        <bdi>
          {selectedIndex >= 0 ? labels[selectedIndex] : "No version selected"}
        </bdi>
      )}
      {versions.length > 0 && (
        <small>
          {versions.length} {versions.length === 1 ? "version" : "versions"}
        </small>
      )}
      {selectable && (
        <span id={description} className="library-visually-hidden">
          {selectedIndex >= 0
            ? "Selected version: " + labels[selectedIndex]
            : "No version selected"}
          {error &&
            session.issue === "save" &&
            ". Version change unconfirmed. Reload albums."}
        </span>
      )}
      {error && session.issue === "save" && (
        <small className="album-version-error">
          Version change unconfirmed. Reload albums.
        </small>
      )}
    </span>
  );
}
