import type { ProjectNote } from "./contracts";

/** UTC calendar day (`YYYY-MM-DD`) for a note revision timestamp. */
export function formatProjectNoteDate(
  createdAtMs: number | null,
): string | null {
  if (createdAtMs === null) return null;
  const date = new Date(createdAtMs);
  return Number.isNaN(date.getTime()) ? null : date.toISOString().slice(0, 10);
}

/** True when the latest saved state is a saved clear revision. */
export function isClearedProjectNote(note: ProjectNote): boolean {
  return (
    note.revisionNumber > 0 &&
    note.title.trim() === "" &&
    note.body.trim() === ""
  );
}

/** True when a known file has never had a note saved. */
export function isNeverSavedProjectNote(note: ProjectNote): boolean {
  return note.revisionNumber === 0;
}
