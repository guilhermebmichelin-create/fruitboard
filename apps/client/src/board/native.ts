import { NATIVE_COMMAND_SCHEMA_VERSION } from "../platform/contracts";
import { LibraryAdapterError } from "../library/contracts";
import { SCAN_STATUS_CHANGED_EVENT } from "../library/native";
import {
  BOARD_STAGE_NAME_MAX_LENGTH,
  JOURNAL_BODY_MAX_LENGTH,
  parseBoardData,
  parseBoardProject,
  parseBoardStages,
  parseJournalEntry,
  parseJournalHistory,
  parseJournalList,
  parseProjectDetailData,
  parseProjectNote,
  PROJECT_NOTE_BODY_MAX_LENGTH,
  PROJECT_NOTE_TITLE_MAX_LENGTH,
  type BoardAdapter,
  type BoardData,
  type BoardProject,
  type BoardStage,
  type JournalEntry,
  type JournalHistory,
  type JournalList,
  type ProjectDetailData,
  type ProjectNote,
} from "./contracts";

export const GET_BOARD_COMMAND = "get_board";
export const GET_PROJECT_DETAIL_COMMAND = "get_project_detail";
export const SET_BOARD_STAGE_COMMAND = "set_board_stage";
export const SET_BOARD_PROGRESS_COMMAND = "set_board_progress";
export const CREATE_BOARD_STAGE_COMMAND = "create_board_stage";
export const RENAME_BOARD_STAGE_COMMAND = "rename_board_stage";
export const REORDER_BOARD_STAGES_COMMAND = "reorder_board_stages";
export const DELETE_BOARD_STAGE_COMMAND = "delete_board_stage";
export const GET_PROJECT_NOTE_COMMAND = "get_project_note";
export const SET_PROJECT_NOTE_COMMAND = "set_project_note";
export const GET_JOURNAL_COMMAND = "get_journal";
export const CREATE_JOURNAL_ENTRY_COMMAND = "create_journal_entry";
export const UPDATE_JOURNAL_ENTRY_COMMAND = "update_journal_entry";
export const GET_JOURNAL_HISTORY_COMMAND = "get_journal_history";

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
      code === "cancelled"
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

  return {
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
    async getBoard(): Promise<BoardData> {
      return execute(
        GET_BOARD_COMMAND,
        GET_BOARD_ARGUMENTS as unknown as Record<string, unknown>,
        parseBoardData,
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
      progressPercent: number,
    ): Promise<BoardProject> {
      if (
        projectFileId === "" ||
        !Number.isInteger(progressPercent) ||
        progressPercent < 0 ||
        progressPercent > 100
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
    ): Promise<ProjectNote> {
      if (projectFileId === "") {
        throw new LibraryAdapterError("not_found");
      }
      if (
        title.length > PROJECT_NOTE_TITLE_MAX_LENGTH ||
        body.length > PROJECT_NOTE_BODY_MAX_LENGTH
      ) {
        throw new LibraryAdapterError("internal");
      }
      return execute(
        SET_PROJECT_NOTE_COMMAND,
        {
          request: {
            schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
            projectFileId,
            title,
            body,
          },
        },
        parseProjectNote,
      );
    },
  };
}
