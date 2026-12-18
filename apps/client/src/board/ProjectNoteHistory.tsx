import { useEffect, useRef, useState } from "react";
import { useFocusAfterCommit } from "../app/useFocusAfterCommit";
import type {
  BoardAdapter,
  ProjectNote,
  ProjectNoteRevision,
} from "./contracts";
import { formatProjectNoteDate, isClearedProjectNote } from "./projectNote";
import { ProjectNoteBodyPreview } from "./ProjectNotePreview";

function getErrorCode(error: unknown): string {
  if (
    typeof error === "object" &&
    error !== null &&
    "code" in error &&
    typeof (error as { readonly code: unknown }).code === "string"
  ) {
    return (error as { readonly code: string }).code;
  }
  return "internal";
}

type HistoryLoadState = "loading" | "error" | "ready";

type RestoreConflict =
  | {
      readonly kind: "ready";
      readonly latest: ProjectNote;
      readonly revisionNumber: number;
    }
  | { readonly kind: "error"; readonly revisionNumber: number };

function NoteStatePreview({
  note,
  label,
}: {
  readonly note: ProjectNote;
  readonly label: string;
}) {
  const cleared = isClearedProjectNote(note);
  const date = formatProjectNoteDate(note.updatedAtMs);
  return (
    <div className="note-history__state" aria-label={label}>
      <p className="board-card__journal-meta">
        revision {note.revisionNumber}
        {date === null ? "" : ` · saved ${date}`}
        {cleared ? " · cleared" : ""}
      </p>
      {cleared ? (
        <p className="board-hint">this note was cleared.</p>
      ) : (
        <>
          <p className="note-history__title">
            <bdi>{note.title.trim() === "" ? "untitled note" : note.title}</bdi>
          </p>
          {note.body.trim() !== "" && (
            <div className="note-history__body">
              <ProjectNoteBodyPreview
                body={note.body}
                documentVersion={note.documentVersion}
              />
            </div>
          )}
        </>
      )}
    </div>
  );
}

export function ProjectNoteHistoryPanel({
  adapter,
  projectFileId,
  currentNote,
  historyId,
  onRestored,
  onLatestLoaded,
}: {
  readonly adapter: BoardAdapter;
  readonly projectFileId: string;
  readonly currentNote: ProjectNote;
  readonly historyId: string;
  readonly onRestored: (note: ProjectNote) => void;
  /** Explicit reload of the latest saved version after a stale restore. */
  readonly onLatestLoaded: (note: ProjectNote) => void;
}) {
  const [state, setState] = useState<HistoryLoadState>("loading");
  const [attempt, setAttempt] = useState(0);
  const [revisions, setRevisions] = useState<readonly ProjectNoteRevision[]>(
    [],
  );
  const [totalRevisions, setTotalRevisions] = useState(0);
  const [hasMore, setHasMore] = useState(false);
  const [nextBeforeRevision, setNextBeforeRevision] = useState<number | null>(
    null,
  );
  const [loadingOlder, setLoadingOlder] = useState(false);
  const [olderError, setOlderError] = useState(false);
  const [selectedRevisionNumber, setSelectedRevisionNumber] = useState<
    number | null
  >(null);
  const [restoring, setRestoring] = useState(false);
  const [restoreError, setRestoreError] = useState(false);
  const [conflict, setConflict] = useState<RestoreConflict | null>(null);
  const [conflictLoading, setConflictLoading] = useState(false);
  const [statusMessage, setStatusMessage] = useState<string | null>(null);
  const { prepareFocus } = useFocusAfterCommit();
  const loadOlderButtonReference = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    let active = true;
    void adapter.getProjectNoteHistory(projectFileId).then(
      (page) => {
        if (!active) return;
        setRevisions(page.revisions);
        setTotalRevisions(page.totalRevisions);
        setHasMore(page.hasMore);
        setNextBeforeRevision(page.nextBeforeRevision);
        setState("ready");
      },
      () => {
        if (active) setState("error");
      },
    );
    return () => {
      active = false;
    };
  }, [adapter, attempt, currentNote.revisionNumber, projectFileId]);

  const loadOlder = async () => {
    if (loadingOlder || nextBeforeRevision === null) return;
    const restoreFocus = prepareFocus();
    setLoadingOlder(true);
    setOlderError(false);
    try {
      const page = await adapter.getProjectNoteHistory(
        projectFileId,
        nextBeforeRevision,
      );
      setRevisions((existing) => [...existing, ...page.revisions]);
      setTotalRevisions(page.totalRevisions);
      setHasMore(page.hasMore);
      setNextBeforeRevision(page.nextBeforeRevision);
    } catch {
      setOlderError(true);
    } finally {
      restoreFocus(
        () =>
          loadOlderButtonReference.current ??
          document.getElementById(historyId),
      );
      setLoadingOlder(false);
    }
  };

  const fetchLatestForConflict = async (revisionNumber: number) => {
    setConflictLoading(true);
    try {
      const latest = await adapter.getProjectNote(projectFileId);
      setConflict({ kind: "ready", latest, revisionNumber });
    } catch {
      setConflict({ kind: "error", revisionNumber });
    } finally {
      setConflictLoading(false);
    }
  };

  const restore = async (revisionNumber: number, baseRevision: number) => {
    setRestoring(true);
    setRestoreError(false);
    setConflict(null);
    setStatusMessage(null);
    try {
      const restored = await adapter.restoreProjectNoteRevision(
        projectFileId,
        revisionNumber,
        baseRevision,
      );
      const unchanged = restored.revisionNumber === currentNote.revisionNumber;
      onRestored(restored);
      setStatusMessage(
        unchanged
          ? `revision ${revisionNumber} is already the current note.`
          : `revision ${revisionNumber} restored as revision ${restored.revisionNumber}.`,
      );
    } catch (error) {
      if (getErrorCode(error) === "conflict") {
        await fetchLatestForConflict(revisionNumber);
      } else {
        setRestoreError(true);
      }
    } finally {
      setRestoring(false);
    }
  };

  const selectedRevision =
    selectedRevisionNumber === null
      ? null
      : (revisions.find(
          (revision) => revision.revisionNumber === selectedRevisionNumber,
        ) ?? null);

  return (
    <section
      aria-label="note revision history"
      className="note-history"
      id={historyId}
      tabIndex={-1}
    >
      <p
        aria-atomic="true"
        className="note-history__status"
        role="status"
      >
        {state === "loading"
          ? "loading history…"
          : (statusMessage ?? "")}
      </p>
      <p
        aria-atomic="true"
        className="library-inline-error"
        role="alert"
      >
        {conflict !== null
          ? conflict.kind === "error"
            ? "the latest saved version could not be loaded. try again."
            : "this note changed since this history was loaded. no restore was written."
          : state === "error"
            ? "the note history could not be loaded."
            : olderError
              ? "older versions could not be loaded. try again."
              : restoreError
                ? "the revision could not be restored. try again."
                : ""}
      </p>
      {state === "error" && (
        <>
          <button
            className="library-button library-button--secondary"
            type="button"
            onClick={() => {
              setState("loading");
              setAttempt((count) => count + 1);
            }}
          >
            try again
          </button>
        </>
      )}
      {state === "ready" && (
        <>
          {revisions.length === 0 ? (
            <p className="board-hint">no saved versions yet.</p>
          ) : (
            <>
              <p className="board-hint">
                showing {revisions.length} of {totalRevisions} saved versions.
              </p>
              <ol className="note-history__list board-card__journal-history">
                {revisions.map((revision) => {
                  const date = formatProjectNoteDate(revision.createdAtMs);
                  const cleared =
                    revision.title.trim() === "" && revision.body.trim() === "";
                  const current =
                    revision.revisionNumber === currentNote.revisionNumber;
                  return (
                    <li className="note-history__item" key={revision.id}>
                      <p className="board-card__journal-meta">
                        revision {revision.revisionNumber} ·{" "}
                        {date === null ? "unknown date" : `saved ${date}`}
                        {cleared ? " · cleared" : ""}
                        {current ? " · current" : ""}
                      </p>
                      <button
                        aria-pressed={
                          selectedRevisionNumber === revision.revisionNumber
                        }
                        className="board-clear"
                        type="button"
                        onClick={() => {
                          setSelectedRevisionNumber(revision.revisionNumber);
                          setRestoreError(false);
                          setStatusMessage(null);
                        }}
                      >
                        preview revision {revision.revisionNumber}
                      </button>
                    </li>
                  );
                })}
              </ol>
              {hasMore && (
                <button
                  aria-disabled={loadingOlder || undefined}
                  className="library-button library-button--secondary"
                  ref={loadOlderButtonReference}
                  type="button"
                  onClick={() => void loadOlder()}
                >
                  {loadingOlder
                    ? "loading older versions…"
                    : "load older versions"}
                </button>
              )}

            </>
          )}
          {selectedRevision !== null && (
            <section
              aria-label={`preview of revision ${selectedRevision.revisionNumber}`}
              className="note-history__preview"
            >
              <p className="board-card__journal-meta">
                revision {selectedRevision.revisionNumber} · saved{" "}
                {formatProjectNoteDate(selectedRevision.createdAtMs) ??
                  "unknown date"}
                {selectedRevision.title.trim() === "" &&
                selectedRevision.body.trim() === ""
                  ? " · cleared"
                  : ""}
              </p>
              <p className="note-history__title">
                <bdi>
                  {selectedRevision.title.trim() === ""
                    ? "untitled note"
                    : selectedRevision.title}
                </bdi>
              </p>
              {selectedRevision.body.trim() === "" ? (
                <p className="board-hint">no body text.</p>
              ) : (
                <div className="note-history__body">
                  <ProjectNoteBodyPreview
                    body={selectedRevision.body}
                    documentVersion={selectedRevision.documentVersion}
                  />
                </div>
              )}
              <button
                className="library-button library-button--primary"
                disabled={restoring}
                type="button"
                onClick={() =>
                  void restore(
                    selectedRevision.revisionNumber,
                    currentNote.revisionNumber,
                  )
                }
              >
                {restoring ? "restoring…" : "restore as new revision"}
              </button>

            </section>
          )}
          {conflict !== null && (
            <div className="note-history__conflict">
              {conflict.kind === "ready" ? (
                <>
                  <NoteStatePreview
                    label="latest saved version"
                    note={conflict.latest}
                  />
                  <div className="note-history__actions">
                    <button
                      className="library-button library-button--secondary"
                      disabled={restoring}
                      type="button"
                      onClick={() => {
                        onLatestLoaded(conflict.latest);
                        setConflict(null);
                        setStatusMessage("latest saved version loaded.");
                      }}
                    >
                      reload latest saved version
                    </button>
                    <button
                      className="library-button library-button--primary"
                      disabled={restoring}
                      type="button"
                      onClick={() =>
                        void restore(
                          conflict.revisionNumber,
                          conflict.latest.revisionNumber,
                        )
                      }
                    >
                      restore revision {conflict.revisionNumber} onto latest
                    </button>
                  </div>
                </>
              ) : (
                <>
                  <p className="library-inline-error">
                    the latest saved version could not be loaded. try again.
                  </p>
                  <button
                    className="library-button library-button--secondary"
                    disabled={conflictLoading}
                    type="button"
                    onClick={() =>
                      void fetchLatestForConflict(conflict.revisionNumber)
                    }
                  >
                    {conflictLoading
                      ? "loading latest saved version…"
                      : "load latest saved version"}
                  </button>
                </>
              )}
            </div>
          )}
        </>
      )}
    </section>
  );
}
