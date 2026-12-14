import { describe, expect, it, vi } from "vitest";
import { LibraryAdapterError } from "../library/contracts";
import { createNativeBoardAdapter, GET_BOARD_COMMAND } from "./native";
import type { BoardData } from "./contracts";

const correlationId = "correlation_00000000000000000000000000000001";

const boardData: BoardData = {
  stages: [
    {
      id: "ws_idea",
      name: "ideia",
      rankKey: 0,
      builtInKey: "idea",
      isTerminal: false,
    },
    {
      id: "ws_sketch",
      name: "esboço",
      rankKey: 1,
      builtInKey: "sketch",
      isTerminal: false,
    },
    {
      id: "ws_arrangement",
      name: "arranjo",
      rankKey: 2,
      builtInKey: "arrangement",
      isTerminal: false,
    },
    {
      id: "ws_mix",
      name: "mix",
      rankKey: 3,
      builtInKey: "mix",
      isTerminal: false,
    },
    {
      id: "ws_finished",
      name: "finalizada",
      rankKey: 4,
      builtInKey: "finished",
      isTerminal: true,
    },
  ],
  projects: [
    {
      locationId: "loc-1",
      projectFileId: "file-1",
      rootId: "root-1",
      rootDisplayName: "Projects",
      fileName: "Song.flp",
      relativePath: "Song.flp",
      byteSize: "1024",
      modifiedAt: "2026-01-02T00:00:00Z",
      presence: "present",
      stageId: "ws_idea",
      progressPercent: null,
      bpm: 128,
      flTimeMs: "11520000",
    },
  ],
};

describe("createNativeBoardAdapter", () => {
  it("reads the board with the typed command and schema version", async () => {
    const invoke = vi.fn().mockResolvedValue({
      status: "ok",
      schemaVersion: 1,
      correlationId,
      data: boardData,
    });
    const adapter = createNativeBoardAdapter({ invoke });
    await expect(adapter.getBoard()).resolves.toEqual(boardData);
    expect(invoke).toHaveBeenCalledExactlyOnceWith(GET_BOARD_COMMAND, {
      request: { schemaVersion: 1 },
    });
  });

  it("maps typed not_found and invalid_request envelopes", async () => {
    const notFound = createNativeBoardAdapter({
      invoke: vi.fn().mockResolvedValue({
        status: "error",
        schemaVersion: 1,
        correlationId,
        error: {
          code: "not_found",
          message: "The requested item is no longer available.",
          retryable: false,
        },
      }),
    });
    await expect(
      notFound.setStage("file-1", "ws_unknown"),
    ).rejects.toMatchObject({ code: "not_found" });

    const invalid = createNativeBoardAdapter({
      invoke: vi.fn().mockResolvedValue({
        status: "error",
        schemaVersion: 1,
        correlationId,
        error: {
          code: "invalid_request",
          message: "The request was not valid.",
          retryable: false,
        },
      }),
    });
    await expect(invalid.getBoard()).rejects.toMatchObject({
      code: "internal",
    });
  });

  it("rejects malformed envelopes and payloads without leaking details", async () => {
    const adapter = createNativeBoardAdapter({
      invoke: vi.fn().mockResolvedValue({
        status: "ok",
        schemaVersion: 2,
        correlationId,
        data: boardData,
      }),
    });
    await expect(adapter.getBoard()).rejects.toBeInstanceOf(
      LibraryAdapterError,
    );

    const badPayload = createNativeBoardAdapter({
      invoke: vi.fn().mockResolvedValue({
        status: "ok",
        schemaVersion: 1,
        correlationId,
        data: { stages: [], projects: [{ locationId: "x" }] },
      }),
    });
    await expect(badPayload.getBoard()).rejects.toBeInstanceOf(
      LibraryAdapterError,
    );
  });

  it("maps transport failures to unavailable", async () => {
    const adapter = createNativeBoardAdapter({
      invoke: vi.fn().mockRejectedValue(new Error("private")),
    });
    await expect(adapter.getBoard()).rejects.toMatchObject({
      code: "unavailable",
    });
  });
});
