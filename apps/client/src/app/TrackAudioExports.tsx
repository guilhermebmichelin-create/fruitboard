import {
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  type ReactNode,
} from "react";
import { createPortal } from "react-dom";
import {
  useAlbums,
  type Album,
  type ReleaseAudioCandidate,
} from "./albumSession";
import { ProjectVersionPicks } from "./ProjectVersionPicks";
import {
  displayName,
  versionLabels,
  type AlbumVersion,
} from "./albumVersionLabels";
import { Sheet } from "./Sheet";

type LoadExports = (
  album: Album,
  projectId: string,
) => Promise<ReleaseAudioCandidate[]>;

// Only display the filename component. Unknown or identifier-only labels use
// a numbered fallback, so paths and internal identifiers never appear here.
function displayLabel(
  value: string | undefined,
  ids: ReadonlySet<string>,
  fallback: string,
) {
  const label = displayName(value);
  return !label || ids.has(label) ? fallback : label;
}

function availability(candidate: ReleaseAudioCandidate) {
  if (candidate.presence === "present")
    return candidate.present ? "Available" : "Unavailable";
  if (candidate.presence === "permission_denied") return "Permission denied";
  return candidate.presence === "offline" ? "Offline" : "Missing";
}

const dateFormatter = new Intl.DateTimeFormat("en", {
  dateStyle: "medium",
  timeStyle: "short",
});

function dateLabel(ms: number) {
  const date = new Date(ms);
  if (!Number.isFinite(date.getTime())) return null;
  return {
    iso: date.toISOString(),
    label: dateFormatter.format(date),
  };
}

export function TrackAudioExports({
  album,
  projectId,
  trackName,
  trackNumber,
  versions,
  load,
  status: audioStatus,
  currentChanged,
}: {
  album: Album;
  projectId: string;
  trackName: string;
  trackNumber: number;
  versions: AlbumVersion[];
  load: LoadExports;
  status: ReactNode;
  currentChanged: (projectId: string) => void;
}) {
  const session = useAlbums();
  const [open, setOpen] = useState(false);
  const [choiceActivity, setChoiceActivity] = useState({
    editing: false,
    saving: false,
  });
  const [status, setStatus] = useState<"loading" | "ready" | "error">(
    "loading",
  );
  const [exports, setExports] = useState<ReleaseAudioCandidate[]>([]);
  const request = useRef(0);
  const trigger = useRef<HTMLButtonElement>(null);
  const closeButton = useRef<HTMLButtonElement>(null);
  const refreshButton = useRef<HTMLButtonElement>(null);
  const restoreFocus = useRef(false);
  const ids = new Set([projectId, ...versions.map((version) => version.id)]);
  const candidateIds =
    open && status === "ready"
      ? new Set([
          ...ids,
          ...exports.map((candidate) => candidate.associationId),
        ])
      : ids;
  const sourceLabels =
    open && status === "ready" ? versionLabels(versions, [projectId]) : [];
  const name = displayLabel(trackName, ids, "Track " + trackNumber);
  const heading = "Audio exports for " + name;

  // Closing, switching tracks or leaving the page invalidates any pending read.
  useEffect(
    () => () => {
      request.current++;
    },
    [album.id, projectId],
  );
  useLayoutEffect(() => {
    if (open) closeButton.current?.focus();
    else if (restoreFocus.current) {
      restoreFocus.current = false;
      trigger.current?.focus();
    }
  }, [open]);

  function refresh() {
    const turn = ++request.current;
    setStatus("loading");
    setExports([]);
    void Promise.resolve()
      .then(() => load(album, projectId))
      .then(
        (rows) => {
          if (turn !== request.current) return;
          setExports(
            rows.slice().sort((a, b) => b.modifiedAtMs - a.modifiedAtMs),
          );
          setStatus("ready");
        },
        () => {
          if (turn === request.current) setStatus("error");
        },
      );
  }

  function close() {
    if (choiceActivity.saving) return;
    request.current++;
    setExports([]);
    setChoiceActivity({ editing: false, saving: false });
    restoreFocus.current = true;
    setOpen(false);
  }

  return (
    <div className="track-audio-exports" data-heading="Audio">
      <span>{audioStatus}</span>
      <button
        ref={trigger}
        className="track-audio-trigger"
        aria-label={"View audio exports for " + name}
        onClick={() => {
          setOpen(true);
          refresh();
        }}
      >
        View exports
      </button>
      {open &&
        createPortal(
          <Sheet label={heading} dismiss={close} className="track-audio-sheet">
            <header className="track-audio-header">
              <h2>{heading}</h2>
              <button
                ref={closeButton}
                className="sheet-action"
                disabled={choiceActivity.saving}
                onClick={close}
              >
                Close
              </button>
            </header>
            <p>
              All associated exports, newest first. No final export is selected
              automatically.
            </p>
            <button
              ref={refreshButton}
              className="sheet-action"
              aria-disabled={status === "loading" || choiceActivity.editing}
              onClick={() => {
                if (status !== "loading" && !choiceActivity.editing) refresh();
              }}
            >
              Refresh exports
            </button>
            {status === "loading" && (
              <p role="status">Loading audio exports…</p>
            )}
            {status === "error" && (
              <div role="alert">
                <p>Could not load audio exports. Try again.</p>
                <button
                  className="sheet-action"
                  onClick={() => {
                    refreshButton.current?.focus();
                    refresh();
                  }}
                >
                  Try again
                </button>
              </div>
            )}
            {status === "ready" && !exports.length && (
              <p role="status">
                No audio exports are associated with this track.
              </p>
            )}
            {status === "ready" &&
              session?.getProjectVersionPicks &&
              session.setProjectVersionPicks && (
                <ProjectVersionPicks
                  key={projectId}
                  album={album}
                  projectId={projectId}
                  versions={versions}
                  exports={exports}
                  locked={
                    album.archived ||
                    !!album.trackInfo?.find(
                      (track) => track.projectId === projectId,
                    )?.archived
                  }
                  activity={(editing, saving) =>
                    setChoiceActivity({ editing, saving })
                  }
                  currentChanged={currentChanged}
                />
              )}
            {status === "ready" && exports.length > 0 && (
              <ul className="track-audio-list" aria-label="Audio exports">
                {exports.map((candidate) => {
                  const index = versions.findIndex(
                    (version) => version.id === candidate.projectFileId,
                  );
                  const filename = displayLabel(
                    candidate.exportDisplayFilename,
                    candidateIds,
                    "Unnamed audio export",
                  );
                  const label = sourceLabels[index];
                  const sourceName =
                    !label || candidateIds.has(label)
                      ? index >= 0
                        ? "Version " + (index + 1)
                        : "Unknown version"
                      : label;
                  const date = dateLabel(candidate.modifiedAtMs);
                  const counts =
                    candidate.present &&
                    candidate.presence === "present" &&
                    (candidate.state === "confirmed" ||
                      candidate.state === "suggested");
                  return (
                    <li key={candidate.associationId}>
                      <h3>
                        <bdi>{filename}</bdi>
                      </h3>
                      <p>
                        {date ? (
                          <time dateTime={date.iso}>{date.label}</time>
                        ) : (
                          "Date unavailable"
                        )}
                      </p>
                      <dl>
                        <div>
                          <dt>Source project</dt>
                          <dd>
                            <bdi>{sourceName}</bdi>
                          </dd>
                        </div>
                        <div>
                          <dt>Format</dt>
                          <dd>{candidate.format.toUpperCase()}</dd>
                        </div>
                        <div>
                          <dt>Review</dt>
                          <dd>
                            {candidate.state[0]!.toUpperCase() +
                              candidate.state.slice(1)}
                          </dd>
                        </div>
                        <div>
                          <dt>Availability</dt>
                          <dd>{availability(candidate)}</dd>
                        </div>
                        <div>
                          <dt>Audio requirement</dt>
                          <dd
                            className={
                              counts ? "track-audio-counts" : undefined
                            }
                          >
                            {counts
                              ? "Counts toward audio availability"
                              : "Does not count toward audio availability"}
                          </dd>
                        </div>
                      </dl>
                    </li>
                  );
                })}
              </ul>
            )}
          </Sheet>,
          document.body,
        )}
    </div>
  );
}
