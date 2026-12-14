import { describe, expect, it, vi } from "vitest";
import { LibraryAdapterError } from "../library/contracts";
import { parseBoardData } from "./contracts";
import {
  CREATE_BOARD_STAGE_COMMAND,
  CREATE_JOURNAL_ENTRY_COMMAND,
  DELETE_BOARD_STAGE_COMMAND,
  GET_JOURNAL_COMMAND,
  GET_JOURNAL_HISTORY_COMMAND,
  RENAME_BOARD_STAGE_COMMAND,
  REORDER_BOARD_STAGES_COMMAND,
  UPDATE_JOURNAL_ENTRY_COMMAND,
  createNativeBoardAdapter,
  GET_BOARD_COMMAND,
  GET_PROJECT_NOTE_COMMAND,
  SET_PROJECT_NOTE_COMMAND,
} from "./native";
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
  counts: [
    { stageId: "ws_idea", totalCount: 1 },
    { stageId: "ws_sketch", totalCount: 0 },
    { stageId: "ws_arrangement", totalCount: 0 },
    { stageId: "ws_mix", totalCount: 0 },
    { stageId: "ws_finished", totalCount: 0 },
  ],
  totalProjects: 1,
  truncated: false,
  freshness: {
    generatedAt: "2026-01-02T00:00:00Z",
    lastSuccessfulScanAt: "2026-01-01T23:59:00Z",
    lastSuccessfulGeneration: 3,
    scannedRoots: 1,
    totalRoots: 1,
    cardLimit: 100,
  },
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

  it("accepts custom stages with a null built-in key", () => {
    const parsed = parseBoardData({
      stages: [
        {
          id: "ws_custom_1",
          name: "revisão",
          rankKey: 5,
          builtInKey: null,
          isTerminal: false,
        },
      ],
      projects: [],
      counts: [{ stageId: "ws_custom_1", totalCount: 0 }],
      totalProjects: 0,
      truncated: false,
      freshness: {
        generatedAt: "2026-01-02T00:00:00Z",
        lastSuccessfulScanAt: null,
        lastSuccessfulGeneration: null,
        scannedRoots: 0,
        totalRoots: 0,
        cardLimit: 100,
      },
    });
    expect(parsed.stages[0]?.builtInKey).toBeNull();
  });

  it("sends stage configuration with typed commands and schema versions", async () => {
    const customStage = {
      id: "ws_custom_1",
      name: "revisão",
      rankKey: 5,
      builtInKey: null,
      isTerminal: false,
    };
    const invoke = vi.fn().mockResolvedValue({
      status: "ok",
      schemaVersion: 1,
      correlationId,
      data: { stages: [customStage] },
    });
    const adapter = createNativeBoardAdapter({ invoke });

    await expect(adapter.createStage(" revisão ")).resolves.toEqual([
      customStage,
    ]);
    expect(invoke).toHaveBeenCalledWith(CREATE_BOARD_STAGE_COMMAND, {
      request: { schemaVersion: 1, name: "revisão" },
    });

    await expect(adapter.renameStage("ws_custom_1", "nova")).resolves.toEqual([
      customStage,
    ]);
    expect(invoke).toHaveBeenCalledWith(RENAME_BOARD_STAGE_COMMAND, {
      request: { schemaVersion: 1, stageId: "ws_custom_1", name: "nova" },
    });

    await expect(adapter.reorderStages(["ws_idea"])).resolves.toEqual([
      customStage,
    ]);
    expect(invoke).toHaveBeenCalledWith(REORDER_BOARD_STAGES_COMMAND, {
      request: { schemaVersion: 1, stageIds: ["ws_idea"] },
    });

    await expect(
      adapter.deleteStage("ws_custom_1", "ws_idea"),
    ).resolves.toEqual([customStage]);
    expect(invoke).toHaveBeenCalledWith(DELETE_BOARD_STAGE_COMMAND, {
      request: {
        schemaVersion: 1,
        stageId: "ws_custom_1",
        replacementStageId: "ws_idea",
      },
    });

    await expect(adapter.deleteStage("ws_custom_1", null)).resolves.toEqual([
      customStage,
    ]);
    expect(invoke).toHaveBeenLastCalledWith(DELETE_BOARD_STAGE_COMMAND, {
      request: {
        schemaVersion: 1,
        stageId: "ws_custom_1",
        replacementStageId: null,
      },
    });
  });

  it("rejects invalid stage configuration arguments before invoking", async () => {
    const invoke = vi.fn();
    const adapter = createNativeBoardAdapter({ invoke });
    await expect(adapter.createStage("   ")).rejects.toMatchObject({
      code: "internal",
    });
    await expect(adapter.renameStage("", "nome")).rejects.toMatchObject({
      code: "not_found",
    });
    await expect(adapter.reorderStages([])).rejects.toMatchObject({
      code: "internal",
    });
    await expect(adapter.deleteStage("ws_mix", "")).rejects.toMatchObject({
      code: "internal",
    });
    expect(invoke).not.toHaveBeenCalled();
  });

  it("maps transport failures to unavailable", async () => {
    const adapter = createNativeBoardAdapter({
      invoke: vi.fn().mockRejectedValue(new Error("private")),
    });
    await expect(adapter.getBoard()).rejects.toMatchObject({
      code: "unavailable",
    });
  });

  it("subscribes to completed scan events and unsubscribes safely", async () => {
    const unlisten = vi.fn();
    let handler: ((payload: unknown) => void) | undefined;
    const listen = vi.fn((_event: string, next: (payload: unknown) => void) => {
      handler = next;
      return Promise.resolve(unlisten);
    });
    const listener = vi.fn();
    const adapter = createNativeBoardAdapter({
      invoke: vi.fn(),
      listen,
    });
    const stop = adapter.subscribe?.(listener);
    await Promise.resolve();
    expect(listen).toHaveBeenCalledWith(
      "scan-status-changed",
      expect.any(Function),
    );
    handler?.({ roots: [{ rootId: "root-1", state: "running" }] });
    expect(listener).not.toHaveBeenCalled();
    handler?.({ roots: [{ rootId: "root-1", state: "completed" }] });
    expect(listener).toHaveBeenCalledTimes(1);
    stop?.();
    expect(unlisten).toHaveBeenCalledTimes(1);
  });

  it("reads and writes the project note with the typed commands", async () => {
    const note = {
      projectFileId: "file-1",
      title: "Bassline ideas",
      body: "Second bar needs a shorter tail.",
      updatedAtMs: 1_700_000_000_000,
    };
    const invoke = vi.fn().mockResolvedValue({
      status: "ok",
      schemaVersion: 1,
      correlationId,
      data: note,
    });
    const adapter = createNativeBoardAdapter({ invoke });
    await expect(adapter.getProjectNote("file-1")).resolves.toEqual(note);
    expect(invoke).toHaveBeenCalledWith(GET_PROJECT_NOTE_COMMAND, {
      request: { schemaVersion: 1, projectFileId: "file-1" },
    });
    await expect(
      adapter.setProjectNote("file-1", "Bassline ideas", "Updated body."),
    ).resolves.toEqual(note);
    expect(invoke).toHaveBeenCalledWith(SET_PROJECT_NOTE_COMMAND, {
      request: {
        schemaVersion: 1,
        projectFileId: "file-1",
        title: "Bassline ideas",
        body: "Updated body.",
      },
    });
  });

  it("rejects oversize note edits and malformed note payloads locally", async () => {
    const invoke = vi.fn().mockResolvedValue({
      status: "ok",
      schemaVersion: 1,
      correlationId,
      data: { projectFileId: "file-1", title: 42, body: "", updatedAtMs: null },
    });
    const adapter = createNativeBoardAdapter({ invoke });
    await expect(adapter.getProjectNote("file-1")).rejects.toMatchObject({
      code: "internal",
    });
    await expect(
      adapter.setProjectNote("file-1", "", "x".repeat(20_001)),
    ).rejects.toMatchObject({ code: "internal" });
    // The oversize edit never reached the transport.
    expect(invoke).toHaveBeenCalledTimes(1);
    await expect(adapter.getProjectNote("")).rejects.toMatchObject({
      code: "not_found",
    });
    expect(invoke).toHaveBeenCalledTimes(1);
  });

  it("reads and mutates the journal with typed commands and schema version", async () => {
    const entry = {
      id: "entry-1",
      projectFileId: "file-1",
      occurredAtMs: 1_700_000_000_000,
      body: "First sketch.",
      createdAtMs: 1_700_000_100_000,
      updatedAtMs: 1_700_000_100_000,
    };
    const invoke = vi.fn().mockResolvedValue({
      status: "ok",
      schemaVersion: 1,
      correlationId,
      data: { entries: [entry], totalEntries: 1, truncated: false },
    });
    const adapter = createNativeBoardAdapter({ invoke });
    await expect(adapter.getJournal("file-1")).resolves.toEqual({
      entries: [entry],
      totalEntries: 1,
      truncated: false,
    });
    expect(invoke).toHaveBeenCalledWith(GET_JOURNAL_COMMAND, {
      request: { schemaVersion: 1, projectFileId: "file-1" },
    });

    const createInvoke = vi.fn().mockResolvedValue({
      status: "ok",
      schemaVersion: 1,
      correlationId,
      data: entry,
    });
    const createAdapter = createNativeBoardAdapter({ invoke: createInvoke });
    await expect(
      createAdapter.createJournalEntry(
        "file-1",
        1_700_000_000_000,
        "First sketch.",
      ),
    ).resolves.toEqual(entry);
    expect(createInvoke).toHaveBeenCalledWith(CREATE_JOURNAL_ENTRY_COMMAND, {
      request: {
        schemaVersion: 1,
        projectFileId: "file-1",
        occurredAtMs: 1_700_000_000_000,
        body: "First sketch.",
      },
    });

    const updateInvoke = vi.fn().mockResolvedValue({
      status: "ok",
      schemaVersion: 1,
      correlationId,
      data: { ...entry, body: "Refined.", updatedAtMs: 1_700_000_200_000 },
    });
    const updateAdapter = createNativeBoardAdapter({ invoke: updateInvoke });
    await expect(
      updateAdapter.updateJournalEntry(
        "entry-1",
        1_700_000_000_000,
        "Refined.",
      ),
    ).resolves.toMatchObject({ id: "entry-1", body: "Refined." });
    expect(updateInvoke).toHaveBeenCalledWith(UPDATE_JOURNAL_ENTRY_COMMAND, {
      request: {
        schemaVersion: 1,
        entryId: "entry-1",
        occurredAtMs: 1_700_000_000_000,
        body: "Refined.",
      },
    });

    const historyInvoke = vi.fn().mockResolvedValue({
      status: "ok",
      schemaVersion: 1,
      correlationId,
      data: {
        entry,
        revisions: [
          {
            id: "revision-1",
            journalEntryId: "entry-1",
            revisionNumber: 1,
            body: "First sketch.",
            occurredAtMs: 1_700_000_000_000,
            createdAtMs: 1_700_000_100_000,
          },
        ],
        totalRevisions: 1,
        truncated: false,
      },
    });
    const historyAdapter = createNativeBoardAdapter({ invoke: historyInvoke });
    await expect(
      historyAdapter.getJournalHistory("entry-1"),
    ).resolves.toMatchObject({
      totalRevisions: 1,
    });
    expect(historyInvoke).toHaveBeenCalledWith(GET_JOURNAL_HISTORY_COMMAND, {
      request: { schemaVersion: 1, entryId: "entry-1" },
    });
  });

  it("maps journal not_found envelopes and rejects invalid input locally", async () => {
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
    await expect(notFound.getJournal("missing")).rejects.toMatchObject({
      code: "not_found",
    });
    await expect(notFound.getJournalHistory("missing")).rejects.toMatchObject({
      code: "not_found",
    });

    const unusedInvoke = vi.fn();
    const adapter = createNativeBoardAdapter({ invoke: unusedInvoke });
    await expect(adapter.getJournal("")).rejects.toMatchObject({
      code: "not_found",
    });
    await expect(
      adapter.createJournalEntry("file-1", 100, "   "),
    ).rejects.toMatchObject({ code: "internal" });
    await expect(
      adapter.updateJournalEntry("entry-1", -1, "Body."),
    ).rejects.toMatchObject({ code: "internal" });
    expect(unusedInvoke).not.toHaveBeenCalled();
  });
});
