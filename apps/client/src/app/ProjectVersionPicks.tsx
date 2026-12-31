import {
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import { Choice } from "./Choice";
import {
  useAlbums,
  type Album,
  type ProjectVersionPicks as Picks,
  type ReleaseAudioCandidate,
} from "./albumSession";
import {
  displayName,
  versionLabels,
  type AlbumVersion,
} from "./albumVersionLabels";

type Selection = Pick<
  Picks,
  "currentProjectFileId" | "finalExportAssociationId"
>;
type Props = {
  album: Album;
  projectId: string;
  versions: AlbumVersion[];
  exports: ReleaseAudioCandidate[];
  locked: boolean;
  activity: (editing: boolean, saving: boolean) => void;
  currentChanged: (projectId: string) => void;
};

function eligible(row: ReleaseAudioCandidate) {
  return (
    row.present &&
    row.presence === "present" &&
    (row.state === "suggested" || row.state === "confirmed")
  );
}

function labelsForAudio(
  exports: ReleaseAudioCandidate[],
  versions: AlbumVersion[],
  projectId: string,
) {
  const ids = new Set([
    projectId,
    ...versions.map((v) => v.id),
    ...exports.map((e) => e.associationId),
  ]);
  const sources = versionLabels(versions, [projectId]);
  const names = exports.map((item, index) => {
    const name = displayName(item.exportDisplayFilename);
    return !name || ids.has(name) ? "Export " + (index + 1) : name;
  });
  const counts = new Map<string, number>();
  for (const name of names) counts.set(name, (counts.get(name) ?? 0) + 1);
  return exports.map((item, index) => {
    const version = versions.findIndex((v) => v.id === item.projectFileId);
    const name = names[index]!;
    const unique =
      (counts.get(name) ?? 0) > 1 ? name + " · Export " + (index + 1) : name;
    const source = version >= 0 ? sources[version] : undefined;
    const review = item.state[0]!.toUpperCase() + item.state.slice(1);
    return unique + " · " + review + (source ? " · " + source : "");
  });
}

function asSelection(picks: Picks): Selection {
  return {
    currentProjectFileId: picks.currentProjectFileId,
    finalExportAssociationId: picks.finalExportAssociationId,
  };
}
function same(left: Selection, right: Selection) {
  return (
    left.currentProjectFileId === right.currentProjectFileId &&
    left.finalExportAssociationId === right.finalExportAssociationId
  );
}

export function ProjectVersionPicks({
  album,
  projectId,
  versions,
  exports,
  locked,
  activity,
  currentChanged,
}: Props) {
  const session = useAlbums();
  const get = session?.getProjectVersionPicks;
  const set = session?.setProjectVersionPicks;
  const [status, setStatus] = useState<"loading" | "ready" | "error">(
    "loading",
  );
  const [picks, setPicks] = useState<Picks | null>(null);
  const [draft, setDraft] = useState<Selection | null>(null);
  const [editing, setEditing] = useState(false);
  const [saving, setSaving] = useState(false);
  const [notice, setNotice] = useState("");
  const generation = useRef({ value: 0 });
  const editButton = useRef<HTMLButtonElement>(null);
  const currentField = useRef<HTMLButtonElement>(null);
  const reloadButton = useRef<HTMLButtonElement>(null);
  const focus = useRef<"edit" | "current" | "reload" | null>(null);

  const read = useCallback(() => {
    if (!get) return;
    const requests = generation.current;
    const turn = ++requests.value;
    void Promise.resolve()
      .then(() => get(projectId))
      .then(
        (next) => {
          if (requests.value !== turn) return;
          setPicks(next);
          setStatus("ready");
        },
        () => {
          if (requests.value === turn) setStatus("error");
        },
      );
  }, [get, projectId]);

  useEffect(() => {
    const requests = generation.current;
    read();
    return () => {
      requests.value++;
    };
  }, [read]);

  useLayoutEffect(() => {
    if (focus.current === "current" && editing) {
      currentField.current?.focus();
      focus.current = null;
    } else if (focus.current === "edit" && !editing && status === "ready") {
      editButton.current?.focus();
      focus.current = null;
    } else if (
      (focus.current === "reload" || focus.current === "edit") &&
      status === "error"
    ) {
      reloadButton.current?.focus();
      focus.current = null;
    }
  }, [editing, status]);

  const sourceLabels = versionLabels(versions, [projectId]);
  const audioLabels = labelsForAudio(exports, versions, projectId);
  const currentIndex = versions.findIndex(
    (v) => v.id === picks?.currentProjectFileId,
  );
  const finalIndex = exports.findIndex(
    (e) => e.associationId === picks?.finalExportAssociationId,
  );
  const currentSummary = !picks?.currentProjectFileId
    ? "None selected"
    : currentIndex >= 0
      ? sourceLabels[currentIndex]!
      : "Selected project file outside this album";
  const finalSummary = !picks?.finalExportAssociationId
    ? "None selected"
    : finalIndex >= 0 && eligible(exports[finalIndex]!)
      ? audioLabels[finalIndex]!
      : finalIndex >= 0
        ? "Selected audio unavailable or rejected"
        : "Selected audio unavailable or outside this album";

  function begin() {
    if (!picks || locked || !set || saving) return;
    setDraft(asSelection(picks));
    setNotice("");
    focus.current = "current";
    setEditing(true);
    activity(true, false);
  }
  function cancel() {
    if (saving) return;
    setDraft(null);
    setEditing(false);
    focus.current = "edit";
    activity(false, false);
  }
  async function save() {
    if (!picks || !draft || !set || locked || saving || same(picks, draft))
      return;
    const requests = generation.current;
    const turn = ++requests.value;
    setSaving(true);
    activity(true, true);
    try {
      const next = await set(album, picks, draft);
      if (requests.value !== turn) return;
      setPicks(next);
      setDraft(null);
      setEditing(false);
      setNotice("Project choices saved.");
      focus.current = "edit";
      activity(false, false);
      if (next.currentProjectFileId !== picks.currentProjectFileId)
        currentChanged(projectId);
    } catch {
      if (requests.value !== turn) return;
      // The write may have completed even when its reply was lost.
      currentChanged(projectId);
      setDraft(null);
      setEditing(false);
      setPicks(null);
      setNotice(
        "Could not confirm the save. Reload project choices before editing again.",
      );
      focus.current = "reload";
      setStatus("error");
      activity(false, false);
    } finally {
      if (requests.value === turn) setSaving(false);
    }
  }

  // Choice values are local indexes. Native identifiers never appear in the controls.
  const draftCurrentIndex = versions.findIndex(
    (v) => v.id === draft?.currentProjectFileId,
  );
  const draftFinalIndex = exports.findIndex(
    (e) => e.associationId === draft?.finalExportAssociationId && eligible(e),
  );
  const currentValue = !draft?.currentProjectFileId
    ? "none"
    : draftCurrentIndex >= 0
      ? "version-" + draftCurrentIndex
      : "keep";
  const finalValue = !draft?.finalExportAssociationId
    ? "none"
    : draftFinalIndex >= 0
      ? "audio-" + draftFinalIndex
      : "keep";

  return (
    <section className="project-version-picks" aria-label="Project choices">
      <h3>Project choices</h3>
      <p>
        These choices apply across albums. Each album keeps its own album
        version.
      </p>
      {status === "loading" && <p role="status">Loading project choices…</p>}
      {status === "error" && (
        <div role="alert">
          <p>{notice || "Could not load project choices."}</p>
          <button
            ref={reloadButton}
            type="button"
            className="sheet-action"
            onClick={() => {
              focus.current = "edit";
              setNotice("");
              setStatus("loading");
              setPicks(null);
              read();
            }}
          >
            Reload project choices
          </button>
        </div>
      )}
      {status === "ready" && picks && !editing && (
        <>
          <dl className="project-pick-summary">
            <div>
              <dt>Current project file</dt>
              <dd>
                <bdi>{currentSummary}</bdi>
              </dd>
            </div>
            <div>
              <dt>Final audio export</dt>
              <dd>
                <bdi>{finalSummary}</bdi>
              </dd>
            </div>
          </dl>
          {set && (
            <button
              ref={editButton}
              type="button"
              className="sheet-action"
              disabled={locked}
              onClick={begin}
            >
              Edit project choices
            </button>
          )}
          {locked && <p>Archived tracks are read-only here.</p>}
          {notice && <p role="status">{notice}</p>}
        </>
      )}
      {status === "ready" && picks && editing && draft && (
        <div className="project-pick-editor">
          <div className="project-pick-field">
            <span>Current project file</span>
            <Choice
              ref={currentField}
              aria-label="Current project file"
              value={currentValue}
              disabled={saving || locked}
              onValueChange={(value) => {
                if (value === "none")
                  setDraft({ ...draft, currentProjectFileId: null });
                else if (value === "keep")
                  setDraft({
                    ...draft,
                    currentProjectFileId: picks.currentProjectFileId,
                  });
                else if (value.startsWith("version-")) {
                  const version = versions[Number(value.slice(8))];
                  if (version)
                    setDraft({ ...draft, currentProjectFileId: version.id });
                }
              }}
            >
              <option value="none">None selected</option>
              {picks.currentProjectFileId && currentIndex < 0 && (
                <option value="keep">{currentSummary}</option>
              )}
              {versions.map((_, index) => (
                <option key={index} value={"version-" + index}>
                  {sourceLabels[index]}
                </option>
              ))}
            </Choice>
          </div>
          <div className="project-pick-field">
            <span>Final audio export</span>
            <Choice
              aria-label="Final audio export"
              value={finalValue}
              disabled={saving || locked}
              onValueChange={(value) => {
                if (value === "none")
                  setDraft({ ...draft, finalExportAssociationId: null });
                else if (value === "keep")
                  setDraft({
                    ...draft,
                    finalExportAssociationId: picks.finalExportAssociationId,
                  });
                else if (value.startsWith("audio-")) {
                  const audio = exports[Number(value.slice(6))];
                  if (audio && eligible(audio))
                    setDraft({
                      ...draft,
                      finalExportAssociationId: audio.associationId,
                    });
                }
              }}
            >
              <option value="none">None selected</option>
              {picks.finalExportAssociationId &&
                (finalIndex < 0 || !eligible(exports[finalIndex]!)) && (
                  <option value="keep">{finalSummary}</option>
                )}
              {exports.map((audio, index) =>
                eligible(audio) ? (
                  <option key={index} value={"audio-" + index}>
                    {audioLabels[index]}
                  </option>
                ) : null,
              )}
            </Choice>
          </div>
          <p>
            Only available suggested or confirmed exports can be newly selected.
            Changing a pick does not change its review status.
          </p>
          <div className="project-pick-actions">
            <button
              type="button"
              className="sheet-action"
              disabled={saving}
              onClick={cancel}
            >
              Cancel
            </button>
            <button
              type="button"
              className="sheet-action"
              aria-disabled={saving || same(picks, draft) || locked}
              onClick={() => void save()}
            >
              {saving ? "Saving choices…" : "Save choices"}
            </button>
          </div>
        </div>
      )}
    </section>
  );
}
