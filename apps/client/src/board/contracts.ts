import {
  validateSavedCompactFacts,
  type SavedCompactFacts,
} from "../library/contracts";
import type { TimelineCursor, TimelinePage } from "./timeline";

export type BoardPresence = "present" | "missing";
export type BoardPriority = "none" | "low" | "medium" | "high";
export type BoardDisposition = "normal" | "abandoned" | "deprecated";
export type BoardSortKey = "name" | "bpm" | "progress" | "stage";
export type BoardSortDirection = "asc" | "desc";

/** Mirrors `MAX_BOARD_STAGE_NAME_CHARS` in the storage crate. */
export const BOARD_STAGE_NAME_MAX_LENGTH = 80;

/** Mirrors `MAX_BOARD_STAGES` in the storage crate. */
export const BOARD_STAGE_MAX_COUNT = 256;

export interface BoardStage {
  readonly id: string;
  readonly name: string;
  readonly rankKey: number;
  /** Stable key of a seeded stage; `null` for custom stages. */
  readonly builtInKey: string | null;
  readonly isTerminal: boolean;
}

/** BW-3 follows the built-in identity through renames and reordering. */
export function isProtectedBoardStage(stage: BoardStage): boolean {
  return stage.builtInKey === "finished";
}

/**
 * One stage display table keyed by the stable `builtInKey`. Stored seeded
 * names may still be the legacy Portuguese labels (`ideia`, `esboço`,
 * `arranjo`, `mix`, `finalizada`) or their English seed names. Either exact
 * seed spelling displays the English stage name; renames and custom stages
 * always display their stored name verbatim. This helper never rewrites
 * storage.
 */
const BUILT_IN_BOARD_STAGES: Readonly<
  Record<string, { readonly legacyName: string; readonly displayName: string }>
> = {
  idea: { legacyName: "ideia", displayName: "Idea" },
  sketch: { legacyName: "esboço", displayName: "Sketch" },
  arrangement: { legacyName: "arranjo", displayName: "Arrangement" },
  mix: { legacyName: "mix", displayName: "Mix" },
  finished: { legacyName: "finalizada", displayName: "Finalized" },
};

export function displayBoardStageName(
  stage: Pick<BoardStage, "builtInKey"> & { readonly name?: string },
): string {
  if (
    stage.builtInKey === null ||
    !Object.hasOwn(BUILT_IN_BOARD_STAGES, stage.builtInKey)
  ) {
    return stage.name ?? "";
  }
  const known = BUILT_IN_BOARD_STAGES[stage.builtInKey];
  if (known === undefined) return stage.name ?? "";
  if (stage.name === undefined) return known.displayName;
  return stage.name === known.legacyName || stage.name === known.displayName
    ? known.displayName
    : stage.name;
}

/**
 * Display label disambiguated by position only when another stage would read
 * identically (for example two custom "Review" stages). Writes and keys keep
 * raw stage ids; only visible labels and announcements use the suffix.
 */
export function displayBoardStageLabel(
  stage: Pick<BoardStage, "id" | "name" | "builtInKey" | "rankKey">,
  stages: readonly Pick<BoardStage, "id" | "name" | "builtInKey" | "rankKey">[],
): string {
  const display = displayBoardStageName(stage);
  const repeated =
    stages.filter((candidate) => displayBoardStageName(candidate) === display)
      .length > 1;
  if (!repeated) return display;
  const ordered = [...stages].sort(
    (left, right) =>
      left.rankKey - right.rankKey ||
      (left.id < right.id ? -1 : left.id > right.id ? 1 : 0),
  );
  const index = ordered.findIndex((candidate) => candidate.id === stage.id);
  return index === -1 ? display : `${display} (stage ${index + 1})`;
}

export interface BoardProject {
  readonly locationId: string;
  readonly projectFileId: string;
  readonly rootId: string;
  readonly rootDisplayName: string;
  readonly fileName: string;
  readonly relativePath: string;
  readonly byteSize: string;
  readonly modifiedAt: string;
  readonly presence: BoardPresence;
  readonly stageId: string;
  readonly progressPercent: number | null;
  readonly rating: number | null;
  readonly priority: BoardPriority;
  readonly isFavorite: boolean;
  readonly disposition: BoardDisposition;
  readonly tags: readonly string[];
  readonly bpm: number | null;
  readonly flTimeMs: string | null;
  /**
   * Bounded projection of already-saved compact facts for this file.
   * Optional so older payloads keep parsing; absence is unverified
   * evidence, never zero.
   */
  readonly compactFacts?: SavedCompactFacts;
}

export type { SavedCompactFacts };

/**
 * Applies only file-level shared fields from an updated board entry onto a
 * location row, preserving the row's own location identity, path, presence,
 * and fingerprint. Board writes are file-scoped in storage, so every location
 * of the same project file receives the same manual values.
 */
export function mergeSharedBoardFields(
  target: BoardProject,
  updated: BoardProject,
): BoardProject {
  if (target.projectFileId !== updated.projectFileId) return target;
  return {
    ...target,
    stageId: updated.stageId,
    progressPercent: updated.progressPercent,
    rating: updated.rating,
    priority: updated.priority,
    isFavorite: updated.isFavorite,
    disposition: updated.disposition,
    tags: [...updated.tags],
    bpm: updated.bpm,
    flTimeMs: updated.flTimeMs,
    ...(updated.compactFacts !== undefined
      ? { compactFacts: updated.compactFacts }
      : {}),
  };
}

export interface BoardStageCount {
  readonly stageId: string;
  readonly totalCount: number;
}

/** Bounds mirror the storage writer and the desktop command (migration 016). */
export const PROJECT_TASK_TITLE_MAX_LENGTH = 200;
export const PROJECT_TASK_NOTES_MAX_LENGTH = 2000;

/**
 * One ordered checklist row for a project file. `completedAtMs` is null
 * exactly when the task is open; `dueDateMs` is null when no due date is
 * set. `rankKey` orders the checklist; reads sort by rank, then id.
 */
export interface ProjectTask {
  readonly id: string;
  readonly projectFileId: string;
  readonly title: string;
  readonly notes: string;
  readonly completedAtMs: number | null;
  readonly dueDateMs: number | null;
  readonly rankKey: number;
  readonly createdAtMs: number;
  readonly updatedAtMs: number;
}

/**
 * One project's ordered checklist plus its completion summary.
 * `completedCount` counts tasks with a non-null completion stamp; the open
 * count is `totalCount - completedCount`.
 */
export interface TaskList {
  readonly projectFileId: string;
  readonly tasks: readonly ProjectTask[];
  readonly totalCount: number;
  readonly completedCount: number;
}

export interface BoardFreshness {
  /** Snapshot instant for this read, as UTC RFC 3339. */
  readonly generatedAt: string;
  /** Newest completed publication reflected by the committed read model. */
  readonly lastSuccessfulScanAt: string | null;
  readonly lastSuccessfulGeneration: number | null;
  readonly scannedRoots: number;
  readonly totalRoots: number;
  /** Hard per-lane card ceiling applied by the native read. */
  readonly cardLimit: number;
}

export interface BoardFieldPatch {
  readonly rating?: number | null;
  readonly priority?: BoardPriority;
  readonly isFavorite?: boolean;
  readonly disposition?: BoardDisposition;
}

export type ArchiveScope = "active" | "archived";

export interface BoardFilters {
  readonly noteSearch?: string | undefined;
  readonly archiveScope?: ArchiveScope | undefined;
  readonly search: string;
  readonly presence: BoardPresence | null;
  readonly stageId: string | null;
  readonly favoritesOnly: boolean;
  readonly tags: readonly string[];
  readonly query?: string;
  readonly rating?: number | null;
  readonly priority?: BoardPriority | null;
  readonly disposition?: BoardDisposition | null;
  readonly tagMode?: "and" | "or";
  readonly albums?: readonly string[];
  readonly albumMode?: "and" | "or";
  /** Resolved from the current release catalogue for a Board read only. */
  readonly albumProjectFileIds?: readonly string[];
  readonly genres?: readonly string[];
  readonly genreMode?: "and" | "or";
}

export interface BoardData {
  readonly stages: readonly BoardStage[];
  readonly projects: readonly BoardProject[];
  readonly counts: readonly BoardStageCount[];
  readonly totalProjects: number;
  readonly matchedProjects: number;
  readonly truncated: boolean;
  readonly freshness: BoardFreshness;
}

/**
 * Bounds mirror the storage writer and the desktop command (migrations
 * 014 and 028). The v2 stored body holds Markdown-subset source text;
 * 40,000 guarantees every 20,000-character v1 body escapes losslessly.
 */
export const PROJECT_NOTE_TITLE_MAX_LENGTH = 200;
export const PROJECT_NOTE_BODY_MAX_LENGTH = 40_000;
/** Current note document version (migration 028); v1 stays readable. */
export const PROJECT_NOTE_DOCUMENT_VERSION = 2;
/**
 * Per-read page ceiling for note revision history (migration 026). This is
 * never a cap on accessible history: older pages stay reachable through
 * `getProjectNoteHistory(projectFileId, beforeRevision)`.
 */
export const PROJECT_NOTE_HISTORY_PAGE_LIMIT = 500;

/**
 * The current structured note for a project file: a heading (`title`) plus
 * body text and its latest revision metadata. `revisionNumber` is 0 exactly
 * when the note was never saved (`updatedAtMs` null). A cleared note keeps
 * its clear revision: empty title/body with `revisionNumber >= 1` and a
 * non-null `updatedAtMs`.
 */
export interface ProjectNote {
  readonly projectFileId: string;
  readonly title: string;
  readonly body: string;
  readonly updatedAtMs: number | null;
  readonly revisionNumber: number;
  readonly documentVersion: number;
}

/** One immutable full snapshot in a project note's revision history. */
export interface ProjectNoteRevision {
  readonly id: string;
  readonly projectFileId: string;
  readonly revisionNumber: number;
  readonly title: string;
  readonly body: string;
  readonly documentVersion: number;
  readonly createdAtMs: number;
}

/** One newest-first page of note revision history with the exact total. */
export interface ProjectNoteHistory {
  readonly note: ProjectNote;
  readonly revisions: readonly ProjectNoteRevision[];
  readonly totalRevisions: number;
  readonly hasMore: boolean;
  readonly nextBeforeRevision: number | null;
}

/**
 * Composed Project Detail read for one project file: the current Board
 * entry, every committed location sharing the same `project_file_id`
 * (presented as versions), the configured stages, and Board freshness.
 * Metadata facts, dependencies, and safe open actions keep their existing
 * Library commands.
 */
export interface ProjectDetailData {
  readonly project: BoardProject;
  readonly versions: readonly BoardProject[];
  readonly stages: readonly BoardStage[];
  readonly freshness: BoardFreshness;
}

export interface BoardAdapter {
  readonly releases?: import("../app/albumSession").AlbumStore;
  getBoard(filters?: BoardFilters): Promise<BoardData>;
  setProjectArchived(projectFileId: string, archived: boolean): Promise<void>;
  /**
   * Optional single-project composed read. Adapters without it fall back to
   * locating the project in the bounded Board snapshot.
   */
  getProjectDetail?(projectFileId: string): Promise<ProjectDetailData>;
  setStage(projectFileId: string, stageId: string): Promise<BoardProject>;
  setProgress(
    projectFileId: string,
    progressPercent: number | null,
  ): Promise<BoardProject>;
  getProjectNote(projectFileId: string): Promise<ProjectNote>;
  setProjectNote(
    projectFileId: string,
    title: string,
    body: string,
    baseRevision: number,
  ): Promise<ProjectNote>;
  /** Reads one newest-first history page; `beforeRevision` pages older. */
  getProjectNoteHistory(
    projectFileId: string,
    beforeRevision?: number,
  ): Promise<ProjectNoteHistory>;
  /** Restores a snapshot by appending a new revision after checking base. */
  restoreProjectNoteRevision(
    projectFileId: string,
    revisionNumber: number,
    baseRevision: number,
  ): Promise<ProjectNote>;
  getJournal(projectFileId: string): Promise<JournalList>;
  createJournalEntry(
    projectFileId: string,
    occurredAtMs: number,
    body: string,
  ): Promise<JournalEntry>;
  updateJournalEntry(
    entryId: string,
    occurredAtMs: number,
    body: string,
  ): Promise<JournalEntry>;
  getJournalHistory(entryId: string): Promise<JournalHistory>;
  /** Moves an active entry to journal history, keeping its revisions restorable. */
  deleteJournalEntry(entryId: string): Promise<JournalEntry>;
  /** Restores a deleted entry at its journal date with retained revisions. */
  restoreJournalEntry(entryId: string): Promise<JournalEntry>;
  /**
   * Purges a deleted entry and every remaining revision from the active
   * database. Resolves with the purged entry id.
   */
  purgeJournalEntry(entryId: string): Promise<string>;
  /**
   * Removes one older revision without renumbering the others or changing
   * the current snapshot. Resolves with the removed revision id.
   */
  removeJournalRevision(entryId: string, revisionId: string): Promise<string>;
  listProjectTasks(projectFileId: string): Promise<TaskList>;
  addProjectTask(
    projectFileId: string,
    input: {
      readonly title: string;
      readonly notes?: string;
      readonly dueDateMs?: number | null;
    },
  ): Promise<ProjectTask>;
  updateProjectTask(
    taskId: string,
    input: {
      readonly title?: string;
      readonly notes?: string;
      /** Absent leaves the due date unchanged; null clears it. */
      readonly dueDateMs?: number | null;
    },
  ): Promise<ProjectTask>;
  setTaskCompleted(taskId: string, completed: boolean): Promise<ProjectTask>;
  /** Deletes the task; resolves with the deleted task id. */
  deleteProjectTask(taskId: string): Promise<string>;
  reorderProjectTasks(
    projectFileId: string,
    orderedIds: readonly string[],
  ): Promise<TaskList>;
  /**
   * Per-project semantic history, newest first. Scan-derived entries come
   * from completed publications only; watcher bursts and technical retries
   * never create timeline entries.
   */
  getTimeline(
    projectFileId: string,
    cursor?: TimelineCursor,
  ): Promise<TimelinePage>;
  /**
   * Optional native notification after a completed scan. The Board refreshes
   * its bounded snapshot; adapters without a stream keep the current data.
   */
  subscribe?(listener: () => void): () => void;
  createStage(name: string): Promise<readonly BoardStage[]>;
  renameStage(stageId: string, name: string): Promise<readonly BoardStage[]>;
  reorderStages(stageIds: readonly string[]): Promise<readonly BoardStage[]>;
  deleteStage(
    stageId: string,
    replacementStageId: string | null,
  ): Promise<readonly BoardStage[]>;
  setFields(
    projectFileId: string,
    patch: BoardFieldPatch,
  ): Promise<BoardProject>;
  setTags(projectFileId: string, tags: string[]): Promise<BoardProject>;
  /**
   * Optional genre read/write for one logical project. Adapters without
   * these methods leave the Releases genre column unknown. The FLP file's
   * saved genre wins while present; manual choices return when absent.
   */
  getProjectGenre?(projectId: string): Promise<ProjectGenre>;
  setManualGenres?(
    projectId: string,
    genres: readonly string[],
  ): Promise<readonly string[]>;
}

export class BoardAdapterError extends Error {
  readonly code: string;
  constructor(code: string) {
    super(code);
    this.name = "BoardAdapterError";
    this.code = code;
  }
}

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null;

const isNonEmptyString = (value: unknown): value is string =>
  typeof value === "string" && value.length > 0;

export function parseBoardStage(value: unknown): BoardStage {
  if (!isRecord(value)) throw new BoardAdapterError("internal");
  const { id, name, rankKey, builtInKey, isTerminal } = value;
  if (
    !isNonEmptyString(id) ||
    !isNonEmptyString(name) ||
    typeof rankKey !== "number" ||
    !Number.isSafeInteger(rankKey) ||
    rankKey < 0 ||
    !(builtInKey === null || isNonEmptyString(builtInKey)) ||
    typeof isTerminal !== "boolean"
  ) {
    throw new BoardAdapterError("internal");
  }
  return { id, name, rankKey, builtInKey, isTerminal };
}

export function parseBoardProject(value: unknown): BoardProject {
  if (!isRecord(value)) throw new BoardAdapterError("internal");
  const locationId = value["locationId"];
  const projectFileId = value["projectFileId"];
  const rootId = value["rootId"];
  const rootDisplayName = value["rootDisplayName"];
  const fileName = value["fileName"];
  const relativePath = value["relativePath"];
  const byteSize = value["byteSize"];
  const modifiedAt = value["modifiedAt"];
  const presence = value["presence"];
  const stageId = value["stageId"];
  const progressPercent = value["progressPercent"];
  const rating = value["rating"];
  const priority = value["priority"];
  const isFavorite = value["isFavorite"];
  const disposition = value["disposition"];
  const tags = value["tags"];
  const bpm = value["bpm"];
  const flTimeMs = value["flTimeMs"];
  if (
    !isNonEmptyString(locationId) ||
    !isNonEmptyString(projectFileId) ||
    !isNonEmptyString(rootId) ||
    !isNonEmptyString(rootDisplayName) ||
    !isNonEmptyString(fileName) ||
    !isNonEmptyString(relativePath) ||
    typeof byteSize !== "string" ||
    !/^(0|[1-9]\d*)$/.test(byteSize) ||
    typeof modifiedAt !== "string" ||
    modifiedAt.length === 0 ||
    (presence !== "present" && presence !== "missing") ||
    !isNonEmptyString(stageId)
  ) {
    throw new BoardAdapterError("internal");
  }
  if (
    progressPercent !== null &&
    (typeof progressPercent !== "number" ||
      !Number.isInteger(progressPercent) ||
      progressPercent < 0 ||
      progressPercent > 100)
  ) {
    throw new BoardAdapterError("internal");
  }
  if (
    rating !== null &&
    rating !== undefined &&
    (typeof rating !== "number" ||
      !Number.isInteger(rating) ||
      rating < 1 ||
      rating > 5)
  ) {
    throw new BoardAdapterError("internal");
  }
  if (
    priority !== "none" &&
    priority !== "low" &&
    priority !== "medium" &&
    priority !== "high"
  ) {
    throw new BoardAdapterError("internal");
  }
  if (typeof isFavorite !== "boolean") {
    throw new BoardAdapterError("internal");
  }
  if (
    disposition !== "normal" &&
    disposition !== "abandoned" &&
    disposition !== "deprecated"
  ) {
    throw new BoardAdapterError("internal");
  }
  if (
    !Array.isArray(tags) ||
    tags.length > 24 ||
    tags.some(
      (tag: unknown): boolean =>
        typeof tag !== "string" ||
        tag.trim().length === 0 ||
        tag.trim().length > 40,
    )
  ) {
    throw new BoardAdapterError("internal");
  }
  const tagList = (tags as readonly unknown[]).map((tag) => tag as string);
  if (
    bpm !== null &&
    (typeof bpm !== "number" || !Number.isFinite(bpm) || bpm < 0 || bpm > 999)
  ) {
    throw new BoardAdapterError("internal");
  }
  if (
    flTimeMs !== null &&
    (typeof flTimeMs !== "string" || !/^(0|[1-9]\d*)$/.test(flTimeMs))
  ) {
    throw new BoardAdapterError("internal");
  }
  const compactFacts: unknown = value["compactFacts"];
  const validatedCompactFacts =
    compactFacts === undefined
      ? undefined
      : validateSavedCompactFacts(compactFacts);
  if (compactFacts !== undefined && validatedCompactFacts === null) {
    throw new BoardAdapterError("internal");
  }
  return {
    locationId,
    projectFileId,
    rootId,
    rootDisplayName,
    fileName,
    relativePath,
    byteSize,
    modifiedAt,
    presence,
    stageId,
    progressPercent,
    rating: rating ?? null,
    priority,
    isFavorite,
    disposition,
    tags: [...tagList],
    bpm,
    flTimeMs:
      validatedCompactFacts?.provenanceState === "promoted-profile"
        ? null
        : flTimeMs,
    ...(validatedCompactFacts ? { compactFacts: validatedCompactFacts } : {}),
  };
}

const isSafeNonNegativeInteger = (value: unknown): value is number =>
  typeof value === "number" && Number.isSafeInteger(value) && value >= 0;

const isNoteTitle = (value: unknown): value is string =>
  typeof value === "string" &&
  value.length <= PROJECT_NOTE_TITLE_MAX_LENGTH &&
  !value.includes("\0");

const isNoteBody = (value: unknown): value is string =>
  typeof value === "string" &&
  value.length <= PROJECT_NOTE_BODY_MAX_LENGTH &&
  !value.includes("\0");

/** Document versions 1 (plain text) and 2 (Markdown subset) are readable. */
const isNoteDocumentVersion = (value: unknown): value is 1 | 2 =>
  value === 1 || value === 2;

export function parseProjectNote(value: unknown): ProjectNote {
  if (!isRecord(value)) throw new BoardAdapterError("internal");
  const projectFileId = value["projectFileId"];
  const title = value["title"];
  const body = value["body"];
  const updatedAtMs = value["updatedAtMs"];
  const revisionNumber = value["revisionNumber"];
  const documentVersion = value["documentVersion"];
  if (
    !isNonEmptyString(projectFileId) ||
    !isNoteTitle(title) ||
    !isNoteBody(body) ||
    !isSafeNonNegativeInteger(revisionNumber) ||
    !isNoteDocumentVersion(documentVersion) ||
    (updatedAtMs !== null && !isSafeNonNegativeInteger(updatedAtMs)) ||
    (revisionNumber === 0 && updatedAtMs !== null) ||
    (revisionNumber > 0 && updatedAtMs === null)
  ) {
    throw new BoardAdapterError("internal");
  }
  return {
    projectFileId,
    title,
    body,
    updatedAtMs,
    revisionNumber,
    documentVersion,
  };
}

export function parseProjectNoteRevision(value: unknown): ProjectNoteRevision {
  if (!isRecord(value)) throw new BoardAdapterError("internal");
  const {
    id,
    projectFileId,
    revisionNumber,
    title,
    body,
    documentVersion,
    createdAtMs,
  } = value;
  if (
    !isNonEmptyString(id) ||
    !isNonEmptyString(projectFileId) ||
    !isSafeNonNegativeInteger(revisionNumber) ||
    revisionNumber < 1 ||
    !isNoteTitle(title) ||
    !isNoteBody(body) ||
    !isNoteDocumentVersion(documentVersion) ||
    !isSafeNonNegativeInteger(createdAtMs)
  ) {
    throw new BoardAdapterError("internal");
  }
  return {
    id,
    projectFileId,
    revisionNumber,
    title,
    body,
    documentVersion,
    createdAtMs,
  };
}

export function parseProjectNoteHistory(value: unknown): ProjectNoteHistory {
  if (!isRecord(value)) throw new BoardAdapterError("internal");
  const { note, revisions, totalRevisions, hasMore, nextBeforeRevision } =
    value;
  if (
    !Array.isArray(revisions) ||
    !isSafeNonNegativeInteger(totalRevisions) ||
    typeof hasMore !== "boolean" ||
    (nextBeforeRevision !== null &&
      (!isSafeNonNegativeInteger(nextBeforeRevision) || nextBeforeRevision < 1))
  ) {
    throw new BoardAdapterError("internal");
  }
  const parsedNote = parseProjectNote(note);
  const parsedRevisions = revisions.map(parseProjectNoteRevision);
  if (
    parsedRevisions.length > totalRevisions ||
    parsedRevisions.some(
      (revision) =>
        revision.projectFileId !== parsedNote.projectFileId ||
        revision.revisionNumber > parsedNote.revisionNumber,
    ) ||
    parsedRevisions.some(
      (revision, index) =>
        index > 0 &&
        parsedRevisions[index - 1]!.revisionNumber <= revision.revisionNumber,
    ) ||
    (hasMore
      ? parsedRevisions.length === 0 ||
        nextBeforeRevision !==
          parsedRevisions[parsedRevisions.length - 1]!.revisionNumber
      : nextBeforeRevision !== null)
  ) {
    throw new BoardAdapterError("internal");
  }
  return {
    note: parsedNote,
    revisions: parsedRevisions,
    totalRevisions,
    hasMore,
    nextBeforeRevision,
  };
}

export function parseBoardStageCount(value: unknown): BoardStageCount {
  if (!isRecord(value)) throw new BoardAdapterError("internal");
  const stageId = value["stageId"];
  const totalCount = value["totalCount"];
  if (
    !isNonEmptyString(stageId) ||
    typeof totalCount !== "number" ||
    !Number.isSafeInteger(totalCount) ||
    totalCount < 0
  ) {
    throw new BoardAdapterError("internal");
  }
  return { stageId, totalCount };
}

const isTaskStamp = (value: unknown): value is number | null =>
  value === null ||
  (typeof value === "number" && Number.isSafeInteger(value) && value >= 0);

export function parseProjectTask(value: unknown): ProjectTask {
  if (!isRecord(value)) throw new BoardAdapterError("internal");
  const id = value["id"];
  const projectFileId = value["projectFileId"];
  const title = value["title"];
  const notes = value["notes"];
  const completedAtMs = value["completedAtMs"];
  const dueDateMs = value["dueDateMs"];
  const rankKey = value["rankKey"];
  const createdAtMs = value["createdAtMs"];
  const updatedAtMs = value["updatedAtMs"];
  if (
    !isNonEmptyString(id) ||
    !isNonEmptyString(projectFileId) ||
    typeof title !== "string" ||
    title.length === 0 ||
    title.length > PROJECT_TASK_TITLE_MAX_LENGTH ||
    typeof notes !== "string" ||
    notes.length > PROJECT_TASK_NOTES_MAX_LENGTH ||
    !isTaskStamp(completedAtMs) ||
    !isTaskStamp(dueDateMs) ||
    typeof rankKey !== "number" ||
    !Number.isSafeInteger(rankKey) ||
    rankKey < 0 ||
    typeof createdAtMs !== "number" ||
    !Number.isSafeInteger(createdAtMs) ||
    createdAtMs < 0 ||
    typeof updatedAtMs !== "number" ||
    !Number.isSafeInteger(updatedAtMs) ||
    updatedAtMs < 0
  ) {
    throw new BoardAdapterError("internal");
  }
  return {
    id,
    projectFileId,
    title,
    notes,
    completedAtMs,
    dueDateMs,
    rankKey,
    createdAtMs,
    updatedAtMs,
  };
}

export function parseTaskList(value: unknown): TaskList {
  if (!isRecord(value)) throw new BoardAdapterError("internal");
  const { projectFileId, tasks, totalCount, completedCount } = value;
  if (
    !isNonEmptyString(projectFileId) ||
    !Array.isArray(tasks) ||
    typeof totalCount !== "number" ||
    !Number.isSafeInteger(totalCount) ||
    totalCount < 0 ||
    typeof completedCount !== "number" ||
    !Number.isSafeInteger(completedCount) ||
    completedCount < 0
  ) {
    throw new BoardAdapterError("internal");
  }
  const parsedTasks = tasks.map(parseProjectTask);
  if (
    parsedTasks.length !== totalCount ||
    completedCount !==
      parsedTasks.filter((task) => task.completedAtMs !== null).length ||
    completedCount > totalCount ||
    parsedTasks.some((task) => task.projectFileId !== projectFileId)
  ) {
    throw new BoardAdapterError("internal");
  }
  return { projectFileId, tasks: parsedTasks, totalCount, completedCount };
}

/** Short completion summary for a checklist: "1 of 3 done". */
export function formatTaskSummary(
  totalCount: number,
  completedCount: number,
): string {
  return `${completedCount} of ${totalCount} done`;
}

/**
 * Parses a `YYYY-MM-DD` date field into a UTC-midnight Unix-millisecond
 * instant for `dueDateMs`. Blank input clears the due date (null).
 * Impossible calendar dates (for example 2026-02-30) are rejected.
 */
export function parseTaskDueDateInput(value: string): number | null {
  const trimmed = value.trim();
  if (trimmed === "") return null;
  if (!/^\d{4}-(0[1-9]|1[0-2])-(0[1-9]|[12]\d|3[01])$/.test(trimmed)) {
    throw new BoardAdapterError("internal");
  }
  const ms = Date.parse(`${trimmed}T00:00:00Z`);
  if (
    !Number.isSafeInteger(ms) ||
    ms < 0 ||
    new Date(ms).toISOString().slice(0, 10) !== trimmed
  ) {
    throw new BoardAdapterError("internal");
  }
  return ms;
}

/** Formats `dueDateMs` back as the `YYYY-MM-DD` date-field value. */
export function formatTaskDueDate(dueDateMs: number | null): string {
  if (dueDateMs === null) return "";
  return new Date(dueDateMs).toISOString().slice(0, 10);
}

const isTimestamp = (value: unknown): value is string =>
  typeof value === "string" &&
  value.length > 0 &&
  Number.isFinite(Date.parse(value));

export function parseBoardFreshness(value: unknown): BoardFreshness {
  if (!isRecord(value)) throw new BoardAdapterError("internal");
  const generatedAt = value["generatedAt"];
  const lastSuccessfulScanAt = value["lastSuccessfulScanAt"];
  const lastSuccessfulGeneration = value["lastSuccessfulGeneration"];
  const scannedRoots = value["scannedRoots"];
  const totalRoots = value["totalRoots"];
  const cardLimit = value["cardLimit"];
  if (
    !isTimestamp(generatedAt) ||
    (lastSuccessfulScanAt !== null && !isTimestamp(lastSuccessfulScanAt)) ||
    (lastSuccessfulGeneration !== null &&
      (typeof lastSuccessfulGeneration !== "number" ||
        !Number.isSafeInteger(lastSuccessfulGeneration) ||
        lastSuccessfulGeneration < 0)) ||
    typeof scannedRoots !== "number" ||
    !Number.isSafeInteger(scannedRoots) ||
    scannedRoots < 0 ||
    typeof totalRoots !== "number" ||
    !Number.isSafeInteger(totalRoots) ||
    totalRoots < 0 ||
    scannedRoots > totalRoots ||
    typeof cardLimit !== "number" ||
    !Number.isSafeInteger(cardLimit) ||
    cardLimit <= 0
  ) {
    throw new BoardAdapterError("internal");
  }
  return {
    generatedAt,
    lastSuccessfulScanAt,
    lastSuccessfulGeneration,
    scannedRoots,
    totalRoots,
    cardLimit,
  };
}

export function parseBoardData(value: unknown): BoardData {
  if (!isRecord(value)) throw new BoardAdapterError("internal");
  const {
    stages,
    projects,
    counts,
    totalProjects,
    matchedProjects,
    truncated,
    freshness,
  } = value;
  if (
    !Array.isArray(stages) ||
    !Array.isArray(projects) ||
    !Array.isArray(counts) ||
    typeof totalProjects !== "number" ||
    !Number.isSafeInteger(totalProjects) ||
    totalProjects < 0 ||
    typeof matchedProjects !== "number" ||
    !Number.isSafeInteger(matchedProjects) ||
    matchedProjects < 0 ||
    matchedProjects > totalProjects ||
    typeof truncated !== "boolean"
  ) {
    throw new BoardAdapterError("internal");
  }
  const parsedStages = stages.map(parseBoardStage);
  const parsedProjects = projects.map(parseBoardProject);
  const parsedCounts = counts.map(parseBoardStageCount);
  const parsedFreshness = parseBoardFreshness(freshness);
  if (
    parsedCounts.length !== parsedStages.length ||
    new Set(parsedStages.map((stage) => stage.id)).size !== parsedStages.length
  ) {
    throw new BoardAdapterError("internal");
  }
  const stageIds = new Set(parsedStages.map((stage) => stage.id));
  const seenCounts = new Set<string>();
  let summed = 0;
  for (const count of parsedCounts) {
    if (!stageIds.has(count.stageId) || seenCounts.has(count.stageId)) {
      throw new BoardAdapterError("internal");
    }
    seenCounts.add(count.stageId);
    summed += count.totalCount;
    if (!Number.isSafeInteger(summed)) {
      throw new BoardAdapterError("internal");
    }
  }
  if (summed !== matchedProjects) {
    throw new BoardAdapterError("internal");
  }
  if (
    truncated !==
    parsedCounts.some((count) => count.totalCount > parsedFreshness.cardLimit)
  ) {
    throw new BoardAdapterError("internal");
  }
  return {
    stages: parsedStages,
    projects: parsedProjects,
    counts: parsedCounts,
    totalProjects,
    matchedProjects,
    truncated,
    freshness: parsedFreshness,
  };
}

/**
 * True when the board snapshot was generated before the newest completed
 * scan reflected in the same response. Equal instants keep the snapshot
 * current; a missing scan never makes the board stale.
 */
export function isBoardStale(freshness: BoardFreshness): boolean {
  if (freshness.lastSuccessfulScanAt === null) return false;
  const generatedAt = Date.parse(freshness.generatedAt);
  const lastScanAt = Date.parse(freshness.lastSuccessfulScanAt);
  return (
    Number.isFinite(generatedAt) &&
    Number.isFinite(lastScanAt) &&
    lastScanAt > generatedAt
  );
}

/** Deterministic UTC label used by the Board freshness line, with seconds so
 * sub-minute scan races stay distinguishable. */
export function formatBoardTime(value: string): string {
  const timestamp = Date.parse(value);
  if (!Number.isFinite(timestamp)) return "unknown time";
  return `${new Date(timestamp).toISOString().slice(0, 19).replace("T", " ")} UTC`;
}

/**
 * Millisecond-precision UTC label. Used when two distinct instants print
 * identically at second precision inside a stale row.
 */
export function formatBoardTimePrecise(value: string): string {
  const timestamp = Date.parse(value);
  if (!Number.isFinite(timestamp)) return "unknown time";
  return `${new Date(timestamp).toISOString().slice(0, 23).replace("T", " ")} UTC`;
}

export function parseBoardStages(value: unknown): readonly BoardStage[] {
  if (!isRecord(value)) throw new BoardAdapterError("internal");
  const { stages } = value;
  if (!Array.isArray(stages)) {
    throw new BoardAdapterError("internal");
  }
  return stages.map(parseBoardStage);
}

export function parseProjectDetailData(
  value: unknown,
  projectFileId: string,
): ProjectDetailData {
  if (!isRecord(value)) throw new BoardAdapterError("internal");
  const { project, versions, stages, freshness } = value;
  if (!Array.isArray(versions) || !Array.isArray(stages)) {
    throw new BoardAdapterError("internal");
  }
  const parsedProject = parseBoardProject(project);
  if (parsedProject.projectFileId !== projectFileId) {
    throw new BoardAdapterError("internal");
  }
  const parsedVersions = versions.map(parseBoardProject);
  const parsedStages = stages.map(parseBoardStage);
  const parsedFreshness = parseBoardFreshness(freshness);
  if (
    parsedVersions.length === 0 ||
    !parsedVersions.some(
      (version) => version.locationId === parsedProject.locationId,
    ) ||
    parsedVersions.some(
      (version) => version.projectFileId !== parsedProject.projectFileId,
    ) ||
    new Set(parsedVersions.map((version) => version.locationId)).size !==
      parsedVersions.length ||
    new Set(parsedStages.map((stage) => stage.id)).size !==
      parsedStages.length ||
    !parsedStages.some((stage) => stage.id === parsedProject.stageId)
  ) {
    throw new BoardAdapterError("internal");
  }
  return {
    project: parsedProject,
    versions: parsedVersions,
    stages: parsedStages,
    freshness: parsedFreshness,
  };
}

export function groupBoardProjects(
  stages: readonly BoardStage[],
  projects: readonly BoardProject[],
  sort?: { readonly key: BoardSortKey; readonly direction: BoardSortDirection },
): ReadonlyMap<string, readonly BoardProject[]> {
  const ordered = [...stages].sort(
    (a, b) => a.rankKey - b.rankKey || (a.id < b.id ? -1 : 1),
  );
  const groups = new Map<string, BoardProject[]>();
  for (const stage of ordered) groups.set(stage.id, []);
  for (const project of projects) {
    const bucket = groups.get(project.stageId);
    if (bucket !== undefined) bucket.push(project);
    else {
      // Unknown stage id (tampered payload) falls back to the first lane so
      // the card is never hidden, matching the native unknown-stage fallback.
      // (A missing manual cell instead defaults natively to the Idea lane.)
      const first = ordered[0];
      if (first !== undefined) groups.get(first.id)?.push(project);
    }
  }
  const sorted = sortBoardProjects(
    projects,
    stages,
    sort?.key ?? "name",
    sort?.direction ?? "asc",
  );
  const rank = new Map(
    sorted.map((project, index) => [project.locationId, index]),
  );
  for (const bucket of groups.values()) {
    bucket.sort(
      (a, b) => (rank.get(a.locationId) ?? 0) - (rank.get(b.locationId) ?? 0),
    );
  }
  return groups;
}

export function filterBoardProjects(
  projects: readonly BoardProject[],
  search: string,
  presence: BoardPresence | null,
): readonly BoardProject[] {
  return applyBoardFilters(projects, {
    search,
    presence,
    stageId: null,
    favoritesOnly: false,
    tags: [],
  });
}

export const EMPTY_BOARD_FILTERS: BoardFilters = {
  search: "",
  presence: null,
  stageId: null,
  favoritesOnly: false,
  tags: [],
  query: "",
  rating: null,
  priority: null,
  disposition: null,
  tagMode: "and",
  albums: [],
  albumMode: "and",
  genres: [],
  genreMode: "and",
};

export function applyBoardFilters(
  projects: readonly BoardProject[],
  filters: BoardFilters,
  stages: readonly BoardStage[] = [],
): readonly BoardProject[] {
  const query = filters.query?.trim() ?? "";
  const terms: Array<{ field: string; value: string }> = [];
  const tokens: string[] = [];
  let current = "";
  let quoted = false;
  for (const character of query) {
    if (character === '"') quoted = !quoted;
    else if (/\s/u.test(character) && !quoted) {
      if (current !== "") tokens.push(current);
      current = "";
    } else if (/\p{Cc}/u.test(character))
      throw new BoardAdapterError("validation");
    else current += character;
  }
  if (quoted) throw new BoardAdapterError("validation");
  if (current !== "") tokens.push(current);
  for (const token of tokens) {
    const colon = token.indexOf(":");
    const field = colon < 0 ? "" : token.slice(0, colon);
    const raw = colon < 0 ? token : token.slice(colon + 1);
    if (
      !raw ||
      ![
        "",
        "name",
        "path",
        "tag",
        "stage",
        "presence",
        "rating",
        "priority",
        "disposition",
        "favorite",
      ].includes(field)
    )
      throw new BoardAdapterError("validation");
    if (
      (field === "rating" && !/^[1-5]$/.test(raw)) ||
      (field === "presence" && !["present", "missing"].includes(raw)) ||
      (field === "priority" &&
        !["none", "low", "medium", "high"].includes(raw)) ||
      (field === "disposition" &&
        !["normal", "abandoned", "deprecated"].includes(raw)) ||
      (field === "favorite" && !["true", "false"].includes(raw))
    )
      throw new BoardAdapterError("validation");
    const value = raw.toLowerCase().replaceAll("\\", "/");
    terms.push({ field, value });
  }
  const term = filters.search.trim().toLowerCase().replaceAll("\\", "/");
  const wantedTags = filters.tags
    .map((tag) => tag.trim().toLowerCase())
    .filter((tag) => tag.length > 0);
  const albumFiles = filters.albums?.length
    ? new Set(filters.albumProjectFileIds)
    : null;
  return projects.filter((project) => {
    if (filters.presence !== null && project.presence !== filters.presence) {
      return false;
    }
    if (filters.stageId !== null && project.stageId !== filters.stageId) {
      return false;
    }
    if (filters.favoritesOnly && !project.isFavorite) return false;
    if (filters.rating != null && project.rating !== filters.rating)
      return false;
    if (filters.priority != null && project.priority !== filters.priority)
      return false;
    if (
      filters.disposition != null &&
      project.disposition !== filters.disposition
    )
      return false;
    if (albumFiles && !albumFiles.has(project.projectFileId)) return false;
    if ((filters.genres?.length ?? 0) > 0) return false;
    if (wantedTags.length > 0) {
      const owned = new Set(
        project.tags.map((tag) => tag.trim().toLowerCase()),
      );
      if (
        !(filters.tagMode === "or"
          ? wantedTags.some((tag) => owned.has(tag))
          : wantedTags.every((tag) => owned.has(tag)))
      )
        return false;
    }
    const name = project.fileName.toLowerCase();
    const path = project.relativePath.replaceAll("\\", "/").toLowerCase();
    if (term !== "" && !name.includes(term) && !path.includes(term))
      return false;
    return terms.every(({ field, value }) => {
      switch (field) {
        case "":
          return path.includes(value);
        case "name":
          return name.includes(value);
        case "path":
          return path.includes(value.replaceAll("\\", "/"));
        case "tag":
          return project.tags.some((tag) => tag.toLowerCase() === value);
        case "stage":
          return stages.some(
            (stage) =>
              stage.id === project.stageId &&
              stage.name.toLowerCase() === value,
          );
        case "presence":
          return project.presence === value;
        case "rating":
          return project.rating === Number(value);
        case "priority":
          return project.priority === value;
        case "disposition":
          return project.disposition === value;
        case "favorite":
          return project.isFavorite === (value === "true");
        default:
          return false;
      }
    });
  });
}

export function availableBoardTags(
  projects: readonly BoardProject[],
): readonly string[] {
  const seen = new Map<string, string>();
  for (const project of projects) {
    for (const tag of project.tags) {
      const key = tag.trim().toLowerCase();
      if (key !== "" && !seen.has(key)) seen.set(key, tag.trim());
    }
  }
  return [...seen.values()].sort((a, b) =>
    a.toLowerCase() < b.toLowerCase() ? -1 : 1,
  );
}

export function sortBoardProjects(
  projects: readonly BoardProject[],
  stages: readonly BoardStage[],
  key: BoardSortKey,
  direction: BoardSortDirection,
): readonly BoardProject[] {
  const rankByStage = new Map(stages.map((stage) => [stage.id, stage.rankKey]));
  const factor = direction === "asc" ? 1 : -1;
  const byName = (a: BoardProject, b: BoardProject): number =>
    a.fileName.toLowerCase() < b.fileName.toLowerCase()
      ? -1
      : a.fileName.toLowerCase() > b.fileName.toLowerCase()
        ? 1
        : a.locationId < b.locationId
          ? -1
          : 1;
  return [...projects].sort((a, b) => {
    switch (key) {
      case "bpm": {
        const left = a.bpm ?? Number.POSITIVE_INFINITY;
        const right = b.bpm ?? Number.POSITIVE_INFINITY;
        if (left !== right) return left < right ? -1 * factor : 1 * factor;
        return byName(a, b);
      }
      case "progress": {
        const left = a.progressPercent ?? -1;
        const right = b.progressPercent ?? -1;
        if (left !== right) return left < right ? -1 * factor : 1 * factor;
        return byName(a, b);
      }
      case "stage": {
        const left = rankByStage.get(a.stageId) ?? Number.MAX_SAFE_INTEGER;
        const right = rankByStage.get(b.stageId) ?? Number.MAX_SAFE_INTEGER;
        if (left !== right) return left < right ? -1 * factor : 1 * factor;
        return byName(a, b);
      }
      case "name":
      default:
        return byName(a, b) * factor;
    }
  });
}

export function normalizeBoardTag(input: string): string | null {
  const trimmed = input.trim();
  if (trimmed.length === 0 || trimmed.length > 40) return null;
  if (
    [...trimmed].some(
      (char) => char.codePointAt(0) !== undefined && /\p{Cc}/u.test(char),
    )
  ) {
    return null;
  }
  const normalized = trimmed.toLowerCase();
  if (normalized.length === 0 || normalized.length > 40) return null;
  return normalized;
}

/** Bounds mirror storage migration 036 and the desktop genre commands. */
export const MAX_MANUAL_GENRES_PER_PROJECT = 8;
export const MAX_GENRE_DISPLAY_CHARS = 80;
const MAX_FILE_GENRE_UTF16_UNITS = 4095;

export type FileGenreStatus = "present" | "confirmed-empty" | "unknown";

/**
 * Effective genre for one logical project. The current file's saved FLP
 * genre wins while `present`; otherwise the manual choices are effective.
 * `unknown` means analysis is unavailable and is never shown as a
 * confirmed-empty field.
 */
export interface ProjectGenre {
  readonly projectId: string;
  readonly fileGenreStatus: FileGenreStatus;
  readonly fileGenre: string | null;
  readonly manualGenres: readonly string[];
  readonly effectiveSource: "file" | "manual" | "none";
  readonly effectiveGenres: readonly string[];
}

const hasControlCharacter = (value: string): boolean =>
  [...value].some(
    (char) => char.codePointAt(0) !== undefined && /\p{Cc}/u.test(char),
  );

/** Trimmed display form of one manual choice, or null when storage rejects it. */
export function normalizeManualGenre(input: string): string | null {
  if (hasControlCharacter(input)) return null;
  const trimmed = input.trim();
  if (trimmed === "" || [...trimmed].length > MAX_GENRE_DISPLAY_CHARS) {
    return null;
  }
  return trimmed;
}

/**
 * Storage semantics: trim each choice, drop later normalized duplicates,
 * and reject invalid choices or more than 8 distinct choices.
 */
export function normalizeManualGenres(
  genres: readonly string[],
): readonly string[] | null {
  const displays: string[] = [];
  const seen = new Set<string>();
  for (const genre of genres) {
    const display =
      typeof genre === "string" ? normalizeManualGenre(genre) : null;
    if (display === null) return null;
    const normalized = display.toLowerCase();
    if (seen.has(normalized)) continue;
    seen.add(normalized);
    displays.push(display);
    if (displays.length > MAX_MANUAL_GENRES_PER_PROJECT) return null;
  }
  return displays;
}

/** Editor-facing validation: like Board tags, repeats are an error, not a drop. */
export function validateManualGenres(genres: readonly string[]): string | null {
  if (genres.length > MAX_MANUAL_GENRES_PER_PROJECT) {
    return "keep at most 8 manual genres.";
  }
  const seen = new Set<string>();
  for (const genre of genres) {
    const display = normalizeManualGenre(genre);
    if (display === null) {
      return "manual genres use 1 to 80 characters with no control characters.";
    }
    const normalized = display.toLowerCase();
    if (seen.has(normalized)) return "manual genres must not repeat.";
    seen.add(normalized);
  }
  return null;
}

function parseGenreList(
  value: unknown,
  limit: number,
): readonly string[] | null {
  if (!Array.isArray(value) || value.length > limit) return null;
  const seen = new Set<string>();
  for (const entry of value) {
    if (
      typeof entry !== "string" ||
      entry.trim() === "" ||
      entry !== entry.trim() ||
      [...entry].length > MAX_GENRE_DISPLAY_CHARS ||
      hasControlCharacter(entry)
    ) {
      return null;
    }
    const normalized = entry.toLowerCase();
    if (seen.has(normalized)) return null;
    seen.add(normalized);
  }
  return [...(value as string[])];
}

export function parseProjectGenre(
  value: unknown,
  projectId: string,
): ProjectGenre {
  if (!isRecord(value) || value["projectId"] !== projectId) {
    throw new BoardAdapterError("internal");
  }
  const status = value["fileGenreStatus"];
  if (
    status !== "present" &&
    status !== "confirmed-empty" &&
    status !== "unknown"
  ) {
    throw new BoardAdapterError("internal");
  }
  const fileGenre = value["fileGenre"];
  if (
    fileGenre !== null &&
    (typeof fileGenre !== "string" ||
      fileGenre.trim() === "" ||
      fileGenre.length > MAX_FILE_GENRE_UTF16_UNITS ||
      hasControlCharacter(fileGenre))
  ) {
    throw new BoardAdapterError("internal");
  }
  if ((status === "present") !== (fileGenre !== null)) {
    throw new BoardAdapterError("internal");
  }
  const manualGenres = parseGenreList(
    value["manualGenres"],
    MAX_MANUAL_GENRES_PER_PROJECT,
  );
  const effectiveGenres = parseGenreList(
    value["effectiveGenres"],
    MAX_MANUAL_GENRES_PER_PROJECT,
  );
  const source = value["effectiveSource"];
  if (manualGenres === null || effectiveGenres === null) {
    throw new BoardAdapterError("internal");
  }
  const sameList = (left: readonly string[], right: readonly string[]) =>
    left.length === right.length &&
    left.every((entry, i) => entry === right[i]);
  if (source === "file") {
    if (
      status !== "present" ||
      !sameList(effectiveGenres, [fileGenre as string])
    ) {
      throw new BoardAdapterError("internal");
    }
  } else if (source === "manual") {
    if (
      status === "present" ||
      manualGenres.length === 0 ||
      !sameList(effectiveGenres, manualGenres)
    ) {
      throw new BoardAdapterError("internal");
    }
  } else if (source === "none") {
    if (effectiveGenres.length > 0 || manualGenres.length > 0) {
      throw new BoardAdapterError("internal");
    }
  } else {
    throw new BoardAdapterError("internal");
  }
  return {
    projectId,
    fileGenreStatus: status,
    fileGenre,
    manualGenres,
    effectiveSource: source,
    effectiveGenres,
  };
}

export function validateBoardTags(tags: readonly string[]): string | null {
  if (tags.length > 24) return "keep at most 24 tags.";
  const seen = new Set<string>();
  for (const tag of tags) {
    const normalized = normalizeBoardTag(tag);
    if (normalized === null) return "tags use 1 to 40 characters.";
    if (seen.has(normalized)) return "tags must not repeat.";
    seen.add(normalized);
  }
  return null;
}

export function nextStageId(
  stages: readonly BoardStage[],
  stageId: string,
): string | null {
  const ordered = [...stages].sort((a, b) => a.rankKey - b.rankKey);
  const index = ordered.findIndex((stage) => stage.id === stageId);
  if (index === -1 || index + 1 >= ordered.length) return null;
  return ordered[index + 1]?.id ?? null;
}

export function formatBoardMeta(project: BoardProject): string {
  const bpm = project.bpm === null ? "—" : `${project.bpm}`;
  const time = project.flTimeMs === null ? "—" : formatFlTime(project.flTimeMs);
  return `${bpm} BPM · FL ${time}`;
}

export function formatFlTime(flTimeMs: string): string {
  const totalMs = Number(flTimeMs);
  if (!Number.isSafeInteger(totalMs) || totalMs < 0) return "—";
  const totalSeconds = Math.floor(totalMs / 1000);
  const hours = Math.floor(totalSeconds / 3600);
  const minutes = Math.floor((totalSeconds % 3600) / 60);
  const seconds = totalSeconds % 60;
  if (hours > 0) return `${hours}h${String(minutes).padStart(2, "0")}`;
  if (minutes > 0) return `${minutes}min`;
  return `${seconds}s`;
}

/** Bounds mirror the storage writer and the desktop command (migration 015). */
export const JOURNAL_BODY_MAX_LENGTH = 20_000;
/** Hard ceiling for each journal list section (migration 015 read bound). */
export const JOURNAL_LIST_LIMIT = 500;

/**
 * One timestamped journal entry for a project file. `occurredAtMs` is the
 * journal timestamp (the date the entry is about, editable); `createdAtMs`
 * never changes after the insert while `updatedAtMs` advances on every
 * content revision. `deletedAtMs` is the tombstone stamp: null while active,
 * a timestamp while waiting in the separate journal-history section.
 */
export interface JournalEntry {
  readonly id: string;
  readonly projectFileId: string;
  readonly occurredAtMs: number;
  readonly body: string;
  readonly createdAtMs: number;
  readonly updatedAtMs: number;
  readonly deletedAtMs: number | null;
}

/** One preserved version of a journal entry, including the initial creation. */
export interface JournalRevision {
  readonly id: string;
  readonly journalEntryId: string;
  readonly revisionNumber: number;
  readonly body: string;
  readonly occurredAtMs: number;
  readonly createdAtMs: number;
}

/**
 * Bounded per-project entry list with exact totals. `entries` holds active
 * entries only; deleted entries stay in the separate `deletedEntries`
 * history section and never count toward active totals or the timeline.
 */
export interface JournalList {
  readonly entries: readonly JournalEntry[];
  readonly totalEntries: number;
  readonly truncated: boolean;
  readonly deletedEntries: readonly JournalEntry[];
  readonly deletedTotalEntries: number;
  readonly deletedTruncated: boolean;
}

/** One entry with its revision history, oldest first. */
export interface JournalHistory {
  readonly entry: JournalEntry;
  readonly revisions: readonly JournalRevision[];
  readonly totalRevisions: number;
  readonly truncated: boolean;
}

const isSafeTimestamp = (value: unknown): value is number =>
  typeof value === "number" && Number.isSafeInteger(value) && value >= 0;

const isJournalBody = (value: unknown): value is string =>
  typeof value === "string" &&
  value.length <= JOURNAL_BODY_MAX_LENGTH &&
  !value.includes("\0");

export function parseJournalEntry(value: unknown): JournalEntry {
  if (!isRecord(value)) throw new BoardAdapterError("internal");
  const {
    id,
    projectFileId,
    occurredAtMs,
    body,
    createdAtMs,
    updatedAtMs,
    deletedAtMs,
  } = value;
  if (
    !isNonEmptyString(id) ||
    !isNonEmptyString(projectFileId) ||
    !isSafeTimestamp(occurredAtMs) ||
    !isJournalBody(body) ||
    !isSafeTimestamp(createdAtMs) ||
    !isSafeTimestamp(updatedAtMs) ||
    (deletedAtMs !== null && !isSafeTimestamp(deletedAtMs))
  ) {
    throw new BoardAdapterError("internal");
  }
  return {
    id,
    projectFileId,
    occurredAtMs,
    body,
    createdAtMs,
    updatedAtMs,
    deletedAtMs,
  };
}

export function parseJournalRevision(value: unknown): JournalRevision {
  if (!isRecord(value)) throw new BoardAdapterError("internal");
  const {
    id,
    journalEntryId,
    revisionNumber,
    body,
    occurredAtMs,
    createdAtMs,
  } = value;
  if (
    !isNonEmptyString(id) ||
    !isNonEmptyString(journalEntryId) ||
    typeof revisionNumber !== "number" ||
    !Number.isSafeInteger(revisionNumber) ||
    revisionNumber < 1 ||
    !isJournalBody(body) ||
    !isSafeTimestamp(occurredAtMs) ||
    !isSafeTimestamp(createdAtMs)
  ) {
    throw new BoardAdapterError("internal");
  }
  return {
    id,
    journalEntryId,
    revisionNumber,
    body,
    occurredAtMs,
    createdAtMs,
  };
}

export function parseJournalList(value: unknown): JournalList {
  if (!isRecord(value)) throw new BoardAdapterError("internal");
  const {
    entries,
    totalEntries,
    truncated,
    deletedEntries,
    deletedTotalEntries,
    deletedTruncated,
  } = value;
  if (
    !Array.isArray(entries) ||
    !Array.isArray(deletedEntries) ||
    typeof totalEntries !== "number" ||
    !Number.isSafeInteger(totalEntries) ||
    totalEntries < 0 ||
    typeof deletedTotalEntries !== "number" ||
    !Number.isSafeInteger(deletedTotalEntries) ||
    deletedTotalEntries < 0 ||
    typeof truncated !== "boolean" ||
    typeof deletedTruncated !== "boolean"
  ) {
    throw new BoardAdapterError("internal");
  }
  const parsedEntries = entries.map(parseJournalEntry);
  const parsedDeleted = deletedEntries.map(parseJournalEntry);
  if (
    parsedEntries.some((entry) => entry.deletedAtMs !== null) ||
    parsedDeleted.some((entry) => entry.deletedAtMs === null) ||
    parsedEntries.length > totalEntries ||
    truncated !== parsedEntries.length < totalEntries ||
    parsedDeleted.length > deletedTotalEntries ||
    deletedTruncated !== parsedDeleted.length < deletedTotalEntries
  ) {
    throw new BoardAdapterError("internal");
  }
  return {
    entries: parsedEntries,
    totalEntries,
    truncated,
    deletedEntries: parsedDeleted,
    deletedTotalEntries,
    deletedTruncated,
  };
}

export function parseJournalHistory(value: unknown): JournalHistory {
  if (!isRecord(value)) throw new BoardAdapterError("internal");
  const { entry, revisions, totalRevisions, truncated } = value;
  if (
    !Array.isArray(revisions) ||
    typeof totalRevisions !== "number" ||
    !Number.isSafeInteger(totalRevisions) ||
    totalRevisions < 0 ||
    typeof truncated !== "boolean"
  ) {
    throw new BoardAdapterError("internal");
  }
  const parsedEntry = parseJournalEntry(entry);
  const parsedRevisions = revisions.map(parseJournalRevision);
  if (
    parsedRevisions.length > totalRevisions ||
    truncated !== parsedRevisions.length < totalRevisions ||
    parsedRevisions.some(
      (revision) => revision.journalEntryId !== parsedEntry.id,
    )
  ) {
    throw new BoardAdapterError("internal");
  }
  return {
    entry: parsedEntry,
    revisions: parsedRevisions,
    totalRevisions,
    truncated,
  };
}
