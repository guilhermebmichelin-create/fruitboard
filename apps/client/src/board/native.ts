import { NATIVE_COMMAND_SCHEMA_VERSION } from "../platform/contracts";
import { LibraryAdapterError } from "../library/contracts";
import {
  parseBoardData,
  parseBoardProject,
  type BoardAdapter,
  type BoardData,
  type BoardProject,
} from "./contracts";

export const GET_BOARD_COMMAND = "get_board";
export const SET_BOARD_STAGE_COMMAND = "set_board_stage";
export const SET_BOARD_PROGRESS_COMMAND = "set_board_progress";

export const GET_BOARD_ARGUMENTS = Object.freeze({
  request: Object.freeze({ schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION }),
});

export interface BoardTransport {
  readonly invoke: (
    command: string,
    args: Record<string, unknown>,
  ) => Promise<unknown>;
}

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null;

const isCorrelationId = (value: unknown): value is string =>
  typeof value === "string" && /^correlation_[0-9a-f]{32}$/.test(value);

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
  };
}
