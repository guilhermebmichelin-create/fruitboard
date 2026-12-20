import { useEffect, useId, useRef, useState } from "react";
import type { FlStudioVersion } from "./flStudioVersions";

export function FlStudioVersionPicker({
  open,
  versions,
  lastSelectedVersionId,
  onOpen,
  onCancel,
}: {
  readonly open: boolean;
  readonly versions: readonly FlStudioVersion[];
  readonly lastSelectedVersionId: string | null;
  readonly onOpen: (versionId: string) => void;
  readonly onCancel: () => void;
}) {
  const dialogRef = useRef<HTMLDialogElement>(null);
  const headingId = useId();
  const descriptionId = useId();
  const initialSelection =
    lastSelectedVersionId !== null &&
    versions.some((version) => version.id === lastSelectedVersionId)
      ? lastSelectedVersionId
      : (versions[0]?.id ?? "");
  const [selection, setSelection] = useState({
    initialSelection,
    selectedVersionId: initialSelection,
  });
  if (selection.initialSelection !== initialSelection) {
    setSelection({ initialSelection, selectedVersionId: initialSelection });
  }
  const selectedVersionId = selection.selectedVersionId;

  useEffect(() => {
    const dialog = dialogRef.current;
    if (dialog === null) return;
    if (open && !dialog.open) {
      if (typeof dialog.showModal === "function") {
        try {
          dialog.showModal();
        } catch {
          dialog.setAttribute("open", "");
        }
      } else {
        dialog.setAttribute("open", "");
      }
    }
    return () => {
      if (!dialog.open) return;
      if (typeof dialog.close === "function") {
        dialog.close();
      } else {
        dialog.removeAttribute("open");
      }
    };
  }, [open]);

  if (!open || versions.length < 2) return null;

  return (
    <dialog
      aria-describedby={descriptionId}
      aria-labelledby={headingId}
      aria-modal="true"
      className="fl-studio-version-dialog"
      onCancel={(event) => {
        event.preventDefault();
        onCancel();
      }}
      ref={dialogRef}
    >
      <form
        className="fl-studio-version-dialog__content"
        onSubmit={(event) => {
          event.preventDefault();
          if (selectedVersionId) onOpen(selectedVersionId);
        }}
      >
        <h2 id={headingId}>Choose FL Studio version</h2>
        <p id={descriptionId}>
          Choose which installed version will open this project. Your last
          choice is selected.
        </p>
        <fieldset className="fl-studio-version-dialog__versions">
          <legend className="library-visually-hidden">
            Installed FL Studio versions
          </legend>
          {versions.map((version) => (
            <label key={version.id}>
              <input
                autoFocus={selectedVersionId === version.id}
                checked={selectedVersionId === version.id}
                name="fl-studio-version"
                onChange={() =>
                  setSelection({
                    initialSelection,
                    selectedVersionId: version.id,
                  })
                }
                type="radio"
                value={version.id}
              />
              <span>{version.name}</span>
            </label>
          ))}
        </fieldset>
        <div className="fl-studio-version-dialog__actions">
          <button
            className="library-button library-button--secondary"
            onClick={onCancel}
            type="button"
          >
            Cancel
          </button>
          <button
            className="library-button library-button--primary"
            disabled={!selectedVersionId}
            type="submit"
          >
            Open project
          </button>
        </div>
      </form>
    </dialog>
  );
}
