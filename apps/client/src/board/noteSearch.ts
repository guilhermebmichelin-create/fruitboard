export const NOTE_SEARCH_DEBOUNCE_MS = 180;
export const NOTE_SEARCH_MAX_CHARACTERS = 160;

export function hasNoteSearch(value: string): boolean {
  return /[^\p{White_Space}]/u.test(value) || !validNoteSearch(value);
}

export function validNoteSearch(value: unknown): boolean {
  return (
    value === undefined ||
    (typeof value === "string" &&
      Array.from(value).length <= NOTE_SEARCH_MAX_CHARACTERS &&
      !/[\p{Cc}\p{Cs}]/u.test(value))
  );
}

const noteChanges = new EventTarget();

export function notifyProjectNoteChanged(): void {
  noteChanges.dispatchEvent(new Event("change"));
}

export function subscribeProjectNoteChanges(listener: () => void): () => void {
  noteChanges.addEventListener("change", listener);
  return () => noteChanges.removeEventListener("change", listener);
}
