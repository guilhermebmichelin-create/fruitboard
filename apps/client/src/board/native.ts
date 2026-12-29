import { NATIVE_COMMAND_SCHEMA_VERSION } from "../platform/contracts";
import { createAlbumStore, createGenreCommands } from "./nativeReleases";
import { notifyProjectNoteChanged, validNoteSearch } from "./noteSearch";
import { LibraryAdapterError } from "../library/contracts";
import { SCAN_STATUS_CHANGED_EVENT } from "../library/native";
import {
  BOARD_STAGE_NAME_MAX_LENGTH,
  JOURNAL_BODY_MAX_LENGTH,
  PROJECT_NOTE_BODY_MAX_LENGTH,
  PROJECT_NOTE_TITLE_MAX_LENGTH,
  parseBoardData,
  parseBoardProject,
  parseBoardStages,
  parseJournalEntry,
  parseJournalHistory,
  parseJournalList,
  parseProjectDetailData,
  parseProjectNote,
  parseProjectNoteHistory,
  parseProjectTask,
  parseTaskList,
  validateBoardTags,
  type BoardAdapter,
  type BoardData,
  type BoardFieldPatch,
  type BoardFilters,
  type BoardProject,
  type BoardStage,
  type JournalEntry,
  type JournalHistory,
  type JournalList,
  type ProjectDetailData,
  type ProjectNote,
  type ProjectNoteHistory,
  type ProjectTask,
  type TaskList,
} from "./contracts";
import {
  parseTimelinePage,
  type TimelineCursor,
  type TimelinePage,
} from "./timeline";

export const GET_BOARD_COMMAND = "get_board";
export const SET_PROJECT_ARCHIVED_COMMAND = "set_project_archived";
export const GET_PROJECT_DETAIL_COMMAND = "get_project_detail";
export const SET_BOARD_STAGE_COMMAND = "set_board_stage";
export const SET_BOARD_PROGRESS_COMMAND = "set_board_progress";
export const CREATE_BOARD_STAGE_COMMAND = "create_board_stage";
export const RENAME_BOARD_STAGE_COMMAND = "rename_board_stage";
export const REORDER_BOARD_STAGES_COMMAND = "reorder_board_stages";
export const DELETE_BOARD_STAGE_COMMAND = "delete_board_stage";
export const GET_PROJECT_NOTE_COMMAND = "get_project_note";
export const SET_PROJECT_NOTE_COMMAND = "set_project_note";
export const GET_PROJECT_NOTE_HISTORY_COMMAND = "get_project_note_history";
export const RESTORE_PROJECT_NOTE_REVISION_COMMAND =
  "restore_project_note_revision";
export const GET_JOURNAL_COMMAND = "get_journal";
export const CREATE_JOURNAL_ENTRY_COMMAND = "create_journal_entry";
export const UPDATE_JOURNAL_ENTRY_COMMAND = "update_journal_entry";
export const GET_JOURNAL_HISTORY_COMMAND = "get_journal_history";
export const DELETE_JOURNAL_ENTRY_COMMAND = "delete_journal_entry";
export const RESTORE_JOURNAL_ENTRY_COMMAND = "restore_journal_entry";
export const PURGE_JOURNAL_ENTRY_COMMAND = "purge_journal_entry";
export const REMOVE_JOURNAL_REVISION_COMMAND = "remove_journal_revision";
export const LIST_PROJECT_TASKS_COMMAND = "list_project_tasks";
export const ADD_PROJECT_TASK_COMMAND = "add_project_task";
export const UPDATE_PROJECT_TASK_COMMAND = "update_project_task";
export const SET_TASK_COMPLETED_COMMAND = "set_task_completed";
export const DELETE_PROJECT_TASK_COMMAND = "delete_project_task";
export const REORDER_PROJECT_TASKS_COMMAND = "reorder_project_tasks";
export const SET_BOARD_FIELDS_COMMAND = "set_board_fields";
export const SET_BOARD_TAGS_COMMAND = "set_board_tags";
export const GET_PROJECT_TIMELINE_COMMAND = "get_project_timeline";

export const GET_BOARD_ARGUMENTS = Object.freeze({
  request: Object.freeze({ schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION }),
});

export interface BoardTransport {
  readonly invoke: (
    command: string,
    args: Record<string, unknown>,
  ) => Promise<unknown>;
  readonly listen?: (
    event: string,
    handler: (payload: unknown) => void,
  ) => Promise<() => void>;
}

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null;

const isSafeTimestamp = (value: unknown): value is number =>
  typeof value === "number" && Number.isSafeInteger(value) && value >= 0;

const isJournalBodyInput = (value: unknown): value is string =>
  typeof value === "string" &&
  value.length <= JOURNAL_BODY_MAX_LENGTH &&
  !value.includes("\0") &&
  value.trim() !== "";

const isValidTaskStamp = (value: unknown): boolean =>
  value === undefined ||
  value === null ||
  (typeof value === "number" && Number.isSafeInteger(value) && value >= 0);

const isCorrelationId = (value: unknown): value is string =>
  typeof value === "string" && /^correlation_[0-9a-f]{32}$/.test(value);

function isCompletedScanEvent(payload: unknown): boolean {
  if (!isRecord(payload) || !Array.isArray(payload["roots"])) return false;
  return payload["roots"].some(
    (root) => isRecord(root) && root["state"] === "completed",
  );
}

function unwrapBoardEnvelope<T>(
  value: unknown,
  parseData: (data: unknown) => T,
): T {
  if (
    !isRecord(value) ||
    value["schemaVersion"] !== NATIVE_COMMAND_SCHEMA_VERSION ||
    !isCorrelationId(value["correlationId"])
  ) {
    throw new LibraryAdapterError("internal");
  }
  if (value["status"] === "error") {
    const error = value["error"];
    if (!isRecord(error) || typeof error["code"] !== "string") {
      throw new LibraryAdapterError("internal");
    }
    const code = error["code"];
    if (code === "not_found") throw new LibraryAdapterError("not_found");
    if (code === "invalid_request") throw new LibraryAdapterError("internal");
    if (
      code === "unavailable" ||
      code === "conflict" ||
      code === "internal" ||
      code === "cancelled" ||
      // Cover picking reports these distinctly so the picker can keep the
      // previous cover with a specific message.
      code === "unsupported" ||
      code === "resource_limit"
    ) {
      throw new LibraryAdapterError(code);
    }
    throw new LibraryAdapterError("internal");
  }
  if (value["status"] !== "ok" || !("data" in value)) {
    throw new LibraryAdapterError("internal");
  }
  try {
    return parseData(value["data"]);
  } catch (error) {
    if (error instanceof LibraryAdapterError) throw error;
    throw new LibraryAdapterError("internal");
  }
}

function hasControlCharacter(value: string): boolean {
  return [...value].some((character) => {
    const codePoint = character.codePointAt(0) ?? 0;
    return codePoint <= 0x1f || codePoint === 0x7f;
  });
}

function stageNameArgument(name: string): string {
  const trimmed = name.trim();
  if (
    trimmed === "" ||
    [...trimmed].length > BOARD_STAGE_NAME_MAX_LENGTH ||
    // Same control-character ban as storage/desktop validation.
    hasControlCharacter(trimmed)
  ) {
    throw new LibraryAdapterError("internal");
  }
  return trimmed;
}

export function createNativeBoardAdapter(
  transport: BoardTransport,
): BoardAdapter {
  const execute = async <Result>(
    command: string,
    args: Record<string, unknown>,
    parseData: (data: unknown) => Result,
  ): Promise<Result> => {
    let envelope: unknown;
    try {
      envelope = await transport.invoke(command, args);
    } catch {
      throw new LibraryAdapterError("unavailable");
    }
    return unwrapBoardEnvelope(envelope, parseData);
  };

  const genre = createGenreCommands(execute);
  return {
    releases: createAlbumStore(execute),
    getProjectGenre: (projectId) => genre.getProjectGenre(projectId),
    setManualGenres: (projectId, genres) =>
      genre.setManualGenres(projectId, genres),
    async getProjectDetail(projectFileId: string): Promise<ProjectDetailData> {
      if (projectFileId === "") {
        throw new LibraryAdapterError("not_found");
      }
      return execute(
        GET_PROJECT_DETAIL_COMMAND,
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            projectFileId,
          },
        },
        (value) => parseProjectDetailData(value, projectFileId),
      );
    },
    async getBoard(filters?: BoardFilters): Promise<BoardData> {
      if (!validNoteSearch(filters?.noteSearch)) {
        throw new LibraryAdapterError("internal");
      }
      // The native Board filters by release IDs in SQLite before pagination.
      // Resolved file IDs only belong to the in-memory preview adapter.
      const nativeFilters = filters && { ...filters };
      if (nativeFilters) delete nativeFilters.albumProjectFileIds;
      return execute(
        GET_BOARD_COMMAND,
        filters === undefined
          ? (GET_BOARD_ARGUMENTS as unknown as Record<string, unknown>)
          : {
              request: {
                schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
                filters: nativeFilters,
              },
            },
        parseBoardData,
      );
    },
    async setProjectArchived(projectFileId, archived) {
      if (!/^[a-z0-9_-]{1,128}$/i.test(projectFileId)) {
        throw new LibraryAdapterError("internal");
      }
      return execute(
        SET_PROJECT_ARCHIVED_COMMAND,
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            projectFileId,
            archived,
          },
        },
        (value) => {
          if (!isRecord(value) || value["archived"] !== archived) {
            throw new LibraryAdapterError("internal");
          }
        },
      );
    },
    async getTimeline(
      projectFileId: string,
      cursor?: TimelineCursor,
    ): Promise<TimelinePage> {
      if (projectFileId === "") {
        throw new LibraryAdapterError("not_found");
      }
      return execute(
        GET_PROJECT_TIMELINE_COMMAND,
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            projectFileId,
            ...(cursor === undefined ? {} : { cursor }),
          },
        },
        parseTimelinePage,
      );
    },
    async setStage(
      projectFileId: string,
      stageId: string,
    ): Promise<BoardProject> {
      if (projectFileId === "" || stageId === "") {
        throw new LibraryAdapterError("not_found");
      }
      return execute(
        SET_BOARD_STAGE_COMMAND,
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            projectFileId,
            stageId,
          },
        },
        parseBoardProject,
      );
    },
    async setProgress(
      projectFileId: string,
      progressPercent: number | null,
    ): Promise<BoardProject> {
      if (
        projectFileId === "" ||
        (progressPercent !== null &&
          (!Number.isInteger(progressPercent) ||
            progressPercent < 0 ||
            progressPercent > 100))
      ) {
        throw new LibraryAdapterError("internal");
      }
      return execute(
        SET_BOARD_PROGRESS_COMMAND,
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            projectFileId,
            progressPercent,
          },
        },
        parseBoardProject,
      );
    },
    async getJournal(projectFileId: string): Promise<JournalList> {
      if (projectFileId === "") {
        throw new LibraryAdapterError("not_found");
      }
      return execute(
        GET_JOURNAL_COMMAND,
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            projectFileId,
          },
        },
        parseJournalList,
      );
    },
    async listProjectTasks(projectFileId: string): Promise<TaskList> {
      if (projectFileId === "") {
        throw new LibraryAdapterError("not_found");
      }
      return execute(
        LIST_PROJECT_TASKS_COMMAND,
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            projectFileId,
          },
        },
        parseTaskList,
      );
    },
    async createJournalEntry(
      projectFileId: string,
      occurredAtMs: number,
      body: string,
    ): Promise<JournalEntry> {
      if (
        projectFileId === "" ||
        !isSafeTimestamp(occurredAtMs) ||
        !isJournalBodyInput(body)
      ) {
        throw new LibraryAdapterError(
          projectFileId === "" ? "not_found" : "internal",
        );
      }
      return execute(
        CREATE_JOURNAL_ENTRY_COMMAND,
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            projectFileId,
            occurredAtMs,
            body,
          },
        },
        parseJournalEntry,
      );
    },
    async updateJournalEntry(
      entryId: string,
      occurredAtMs: number,
      body: string,
    ): Promise<JournalEntry> {
      if (
        entryId === "" ||
        !isSafeTimestamp(occurredAtMs) ||
        !isJournalBodyInput(body)
      ) {
        throw new LibraryAdapterError(
          entryId === "" ? "not_found" : "internal",
        );
      }
      return execute(
        UPDATE_JOURNAL_ENTRY_COMMAND,
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            entryId,
            occurredAtMs,
            body,
          },
        },
        parseJournalEntry,
      );
    },
    async getJournalHistory(entryId: string): Promise<JournalHistory> {
      if (entryId === "") {
        throw new LibraryAdapterError("not_found");
      }
      return execute(
        GET_JOURNAL_HISTORY_COMMAND,
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            entryId,
          },
        },
        parseJournalHistory,
      );
    },
    async deleteJournalEntry(entryId: string): Promise<JournalEntry> {
      if (entryId === "") {
        throw new LibraryAdapterError("not_found");
      }
      return execute(
        DELETE_JOURNAL_ENTRY_COMMAND,
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            entryId,
          },
        },
        parseJournalEntry,
      );
    },
    async restoreJournalEntry(entryId: string): Promise<JournalEntry> {
      if (entryId === "") {
        throw new LibraryAdapterError("not_found");
      }
      return execute(
        RESTORE_JOURNAL_ENTRY_COMMAND,
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            entryId,
          },
        },
        parseJournalEntry,
      );
    },
    async purgeJournalEntry(entryId: string): Promise<string> {
      if (entryId === "") {
        throw new LibraryAdapterError("not_found");
      }
      return execute(
        PURGE_JOURNAL_ENTRY_COMMAND,
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            entryId,
          },
        },
        (data: unknown) => {
          if (
            typeof data !== "object" ||
            data === null ||
            (data as Record<string, unknown>)["entryId"] !== entryId
          ) {
            throw new LibraryAdapterError("internal");
          }
          return entryId;
        },
      );
    },
    async removeJournalRevision(
      entryId: string,
      revisionId: string,
    ): Promise<string> {
      if (entryId === "") {
        throw new LibraryAdapterError("not_found");
      }
      if (revisionId === "") {
        throw new LibraryAdapterError("not_found");
      }
      return execute(
        REMOVE_JOURNAL_REVISION_COMMAND,
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            entryId,
            revisionId,
          },
        },
        (data: unknown) => {
          if (
            typeof data !== "object" ||
            data === null ||
            (data as Record<string, unknown>)["revisionId"] !== revisionId
          ) {
            throw new LibraryAdapterError("internal");
          }
          return revisionId;
        },
      );
    },

    async addProjectTask(
      projectFileId: string,
      input: {
        readonly title: string;
        readonly notes?: string;
        readonly dueDateMs?: number | null;
      },
    ): Promise<ProjectTask> {
      if (projectFileId === "" || !isValidTaskStamp(input.dueDateMs)) {
        throw new LibraryAdapterError("internal");
      }
      return execute(
        ADD_PROJECT_TASK_COMMAND,
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            projectFileId,
            title: input.title,
            ...(input.notes === undefined ? {} : { notes: input.notes }),
            ...(input.dueDateMs === undefined
              ? {}
              : { dueDateMs: input.dueDateMs }),
          },
        },
        parseProjectTask,
      );
    },
    async updateProjectTask(
      taskId: string,
      input: {
        readonly title?: string;
        readonly notes?: string;
        readonly dueDateMs?: number | null;
      },
    ): Promise<ProjectTask> {
      if (taskId === "" || !isValidTaskStamp(input.dueDateMs)) {
        throw new LibraryAdapterError("internal");
      }
      return execute(
        UPDATE_PROJECT_TASK_COMMAND,
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            taskId,
            ...(input.title === undefined ? {} : { title: input.title }),
            ...(input.notes === undefined ? {} : { notes: input.notes }),
            ...(input.dueDateMs === undefined
              ? {}
              : { dueDateMs: input.dueDateMs }),
          },
        },
        parseProjectTask,
      );
    },
    async setTaskCompleted(
      taskId: string,
      completed: boolean,
    ): Promise<ProjectTask> {
      if (taskId === "") {
        throw new LibraryAdapterError("not_found");
      }
      return execute(
        SET_TASK_COMPLETED_COMMAND,
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            taskId,
            completed,
          },
        },
        parseProjectTask,
      );
    },
    async deleteProjectTask(taskId: string): Promise<string> {
      if (taskId === "") {
        throw new LibraryAdapterError("not_found");
      }
      const deleted = await execute(
        DELETE_PROJECT_TASK_COMMAND,
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            taskId,
          },
        },
        (data: unknown) => {
          if (
            typeof data !== "object" ||
            data === null ||
            (data as Record<string, unknown>)["taskId"] !== taskId
          ) {
            throw new LibraryAdapterError("internal");
          }
          return taskId;
        },
      );
      return deleted;
    },
    async reorderProjectTasks(
      projectFileId: string,
      orderedIds: readonly string[],
    ): Promise<TaskList> {
      if (
        projectFileId === "" ||
        orderedIds.some((id) => id === "") ||
        new Set(orderedIds).size !== orderedIds.length
      ) {
        throw new LibraryAdapterError("internal");
      }
      return execute(
        REORDER_PROJECT_TASKS_COMMAND,
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            projectFileId,
            orderedIds: [...orderedIds],
          },
        },
        parseTaskList,
      );
    },
    subscribe(listener: () => void): () => void {
      const listen = transport.listen;
      if (listen === undefined) return () => undefined;
      let disposed = false;
      let unlisten: (() => void) | null = null;
      const pending = listen(SCAN_STATUS_CHANGED_EVENT, (payload) => {
        if (!disposed && isCompletedScanEvent(payload)) listener();
      });
      void pending
        .then((stop) => {
          if (disposed) stop();
          else unlisten = stop;
        })
        .catch(() => undefined);
      return () => {
        disposed = true;
        unlisten?.();
        unlisten = null;
      };
    },
    async createStage(name: string): Promise<readonly BoardStage[]> {
      return execute(
        CREATE_BOARD_STAGE_COMMAND,
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            name: stageNameArgument(name),
          },
        },
        parseBoardStages,
      );
    },
    async renameStage(
      stageId: string,
      name: string,
    ): Promise<readonly BoardStage[]> {
      if (stageId === "") {
        throw new LibraryAdapterError("not_found");
      }
      return execute(
        RENAME_BOARD_STAGE_COMMAND,
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            stageId,
            name: stageNameArgument(name),
          },
        },
        parseBoardStages,
      );
    },
    async reorderStages(
      stageIds: readonly string[],
    ): Promise<readonly BoardStage[]> {
      if (stageIds.length === 0 || stageIds.some((stageId) => stageId === "")) {
        throw new LibraryAdapterError("internal");
      }
      return execute(
        REORDER_BOARD_STAGES_COMMAND,
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            stageIds: [...stageIds],
          },
        },
        parseBoardStages,
      );
    },
    async deleteStage(
      stageId: string,
      replacementStageId: string | null,
    ): Promise<readonly BoardStage[]> {
      if (stageId === "") {
        throw new LibraryAdapterError("not_found");
      }
      if (replacementStageId === "") {
        throw new LibraryAdapterError("internal");
      }
      return execute(
        DELETE_BOARD_STAGE_COMMAND,
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            stageId,
            replacementStageId,
          },
        },
        parseBoardStages,
      );
    },
    async getProjectNote(projectFileId: string): Promise<ProjectNote> {
      if (projectFileId === "") {
        throw new LibraryAdapterError("not_found");
      }
      return execute(
        GET_PROJECT_NOTE_COMMAND,
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            projectFileId,
          },
        },
        parseProjectNote,
      );
    },
    async setProjectNote(
      projectFileId: string,
      title: string,
      body: string,
      baseRevision: number,
    ): Promise<ProjectNote> {
      if (projectFileId === "") {
        throw new LibraryAdapterError("not_found");
      }
      if (
        title.length > PROJECT_NOTE_TITLE_MAX_LENGTH ||
        body.length > PROJECT_NOTE_BODY_MAX_LENGTH ||
        !isSafeTimestamp(baseRevision)
      ) {
        throw new LibraryAdapterError("internal");
      }
      const note = await execute(
        SET_PROJECT_NOTE_COMMAND,
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            projectFileId,
            title,
            body,
            baseRevision,
          },
        },
        parseProjectNote,
      );
      notifyProjectNoteChanged();
      return note;
    },
    async getProjectNoteHistory(
      projectFileId: string,
      beforeRevision?: number,
    ): Promise<ProjectNoteHistory> {
      if (projectFileId === "") {
        throw new LibraryAdapterError("not_found");
      }
      if (
        beforeRevision !== undefined &&
        (!isSafeTimestamp(beforeRevision) || beforeRevision < 1)
      ) {
        throw new LibraryAdapterError("internal");
      }
      return execute(
        GET_PROJECT_NOTE_HISTORY_COMMAND,
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            projectFileId,
            ...(beforeRevision === undefined ? {} : { beforeRevision }),
          },
        },
        parseProjectNoteHistory,
      );
    },
    async restoreProjectNoteRevision(
      projectFileId: string,
      revisionNumber: number,
      baseRevision: number,
    ): Promise<ProjectNote> {
      if (projectFileId === "") {
        throw new LibraryAdapterError("not_found");
      }
      if (
        !isSafeTimestamp(revisionNumber) ||
        revisionNumber < 1 ||
        !isSafeTimestamp(baseRevision)
      ) {
        throw new LibraryAdapterError("internal");
      }
      const note = await execute(
        RESTORE_PROJECT_NOTE_REVISION_COMMAND,
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            projectFileId,
            revisionNumber,
            baseRevision,
          },
        },
        parseProjectNote,
      );
      notifyProjectNoteChanged();
      return note;
    },

    async setFields(
      projectFileId: string,
      patch: BoardFieldPatch,
    ): Promise<BoardProject> {
      if (
        projectFileId === "" ||
        (patch.rating === undefined &&
          patch.priority === undefined &&
          patch.isFavorite === undefined &&
          patch.disposition === undefined)
      ) {
        throw new LibraryAdapterError("internal");
      }
      if (
        patch.rating !== undefined &&
        patch.rating !== null &&
        (!Number.isInteger(patch.rating) ||
          patch.rating < 1 ||
          patch.rating > 5)
      ) {
        throw new LibraryAdapterError("internal");
      }
      if (
        patch.priority !== undefined &&
        patch.priority !== "none" &&
        patch.priority !== "low" &&
        patch.priority !== "medium" &&
        patch.priority !== "high"
      ) {
        throw new LibraryAdapterError("internal");
      }
      if (
        patch.disposition !== undefined &&
        patch.disposition !== "normal" &&
        patch.disposition !== "abandoned" &&
        patch.disposition !== "deprecated"
      ) {
        throw new LibraryAdapterError("internal");
      }
      return execute(
        SET_BOARD_FIELDS_COMMAND,
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            projectFileId,
            ...(patch.rating !== undefined ? { rating: patch.rating } : {}),
            ...(patch.priority !== undefined
              ? { priority: patch.priority }
              : {}),
            ...(patch.isFavorite !== undefined
              ? { isFavorite: patch.isFavorite }
              : {}),
            ...(patch.disposition !== undefined
              ? { disposition: patch.disposition }
              : {}),
          },
        },
        parseBoardProject,
      );
    },
    async setTags(
      projectFileId: string,
      tags: string[],
    ): Promise<BoardProject> {
      if (projectFileId === "" || validateBoardTags(tags) !== null) {
        throw new LibraryAdapterError("internal");
      }
      return execute(
        SET_BOARD_TAGS_COMMAND,
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            projectFileId,
            tags,
          },
        },
        parseBoardProject,
      );
    },
  };
}
