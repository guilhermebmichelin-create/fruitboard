import { describe, expect, it, vi } from "vitest";
import { LibraryAdapterError } from "../library/contracts";
import { EMPTY_BOARD_FILTERS, parseBoardData } from "./contracts";
import {
  ADD_PROJECT_TASK_COMMAND,
  CREATE_BOARD_STAGE_COMMAND,
  CREATE_JOURNAL_ENTRY_COMMAND,
  DELETE_BOARD_STAGE_COMMAND,
  DELETE_JOURNAL_ENTRY_COMMAND,
  DELETE_PROJECT_TASK_COMMAND,
  GET_JOURNAL_COMMAND,
  GET_JOURNAL_HISTORY_COMMAND,
  LIST_PROJECT_TASKS_COMMAND,
  PURGE_JOURNAL_ENTRY_COMMAND,
  REMOVE_JOURNAL_REVISION_COMMAND,
  RENAME_BOARD_STAGE_COMMAND,
  REORDER_BOARD_STAGES_COMMAND,
  REORDER_PROJECT_TASKS_COMMAND,
  RESTORE_JOURNAL_ENTRY_COMMAND,
  SET_TASK_COMPLETED_COMMAND,
  UPDATE_JOURNAL_ENTRY_COMMAND,
  UPDATE_PROJECT_TASK_COMMAND,
  createNativeBoardAdapter,
  GET_BOARD_COMMAND,
  GET_PROJECT_NOTE_COMMAND,
  GET_PROJECT_NOTE_HISTORY_COMMAND,
  RESTORE_PROJECT_NOTE_REVISION_COMMAND,
  SET_BOARD_FIELDS_COMMAND,
  SET_BOARD_PROGRESS_COMMAND,
  SET_BOARD_TAGS_COMMAND,
  SET_PROJECT_NOTE_COMMAND,
  GET_PROJECT_TIMELINE_COMMAND,
} from "./native";
import type { BoardData, ProjectTask, TaskList } from "./contracts";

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
      rating: null,
      priority: "none",
      isFavorite: false,
      disposition: "normal",
      tags: [],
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
  matchedProjects: 1,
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
  it("passes album IDs to SQLite without preview-only membership lists", async () => {
    const invoke = vi.fn().mockResolvedValue({
      status: "ok",
      schemaVersion: 1,
      correlationId,
      data: boardData,
    });
    const filters = {
      ...EMPTY_BOARD_FILTERS,
      albums: ["album-a", "album-b"],
      albumMode: "or" as const,
    };
    await createNativeBoardAdapter({ invoke }).getBoard({
      ...filters,
      albumProjectFileIds: ["take-a"],
    });
    expect(invoke).toHaveBeenCalledExactlyOnceWith(GET_BOARD_COMMAND, {
      request: { schemaVersion: 1, filters },
    });
  });
  it("forwards literal note search within the existing Board filter request", async () => {
    const invoke = vi.fn().mockResolvedValue({
      status: "ok",
      schemaVersion: 1,
      correlationId,
      data: boardData,
    });
    const adapter = createNativeBoardAdapter({ invoke });
    const filters = { ...EMPTY_BOARD_FILTERS, noteSearch: 'café OR "mix"' };
    await expect(adapter.getBoard(filters)).resolves.toEqual(boardData);
    expect(invoke).toHaveBeenCalledExactlyOnceWith(GET_BOARD_COMMAND, {
      request: { schemaVersion: 1, filters },
    });
    await expect(
      adapter.getBoard({ ...filters, noteSearch: "x".repeat(161) }),
    ).rejects.toMatchObject({ code: "internal" });
    expect(invoke).toHaveBeenCalledTimes(1);
  });

  it("suppresses FL21 time and unqualified compact facts on Board cards", async () => {
    const invoke = vi.fn().mockResolvedValue({
      status: "ok",
      schemaVersion: 1,
      correlationId,
      data: {
        ...boardData,
        projects: boardData.projects.map((project) => ({
          ...project,
          compactFacts: {
            baseTempoBpm: 128,
            baseTempoStatus: "extracted",
            channelCount: 2,
            patternCount: 7,
            patternsStatus: "extracted",
            mixerInsertCount: 16,
            mixerStatus: "extracted",
            provenanceState: "promoted-profile",
          },
        })),
      },
    });
    const adapter = createNativeBoardAdapter({ invoke });
    const board = await adapter.getBoard();
    expect(board.projects[0]?.flTimeMs).toBeNull();
    expect(board.projects[0]?.compactFacts).toEqual({
      baseTempoBpm: 128,
      baseTempoStatus: "extracted",
      channelCount: 2,
      provenanceState: "promoted-profile",
    });
  });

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

  it("passes unsupported and resource_limit errors through distinctly", async () => {
    for (const code of ["unsupported", "resource_limit"]) {
      const adapter = createNativeBoardAdapter({
        invoke: vi.fn().mockResolvedValue({
          status: "error",
          schemaVersion: 1,
          correlationId,
          error: { code, message: "private", retryable: false },
        }),
      });
      await expect(adapter.getBoard()).rejects.toMatchObject({ code });
    }
    const unknown = createNativeBoardAdapter({
      invoke: vi.fn().mockResolvedValue({
        status: "error",
        schemaVersion: 1,
        correlationId,
        error: { code: "something_new", message: "private", retryable: false },
      }),
    });
    await expect(unknown.getBoard()).rejects.toMatchObject({
      code: "internal",
    });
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
      matchedProjects: 0,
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

  it("reads the project timeline with the typed command and cursor", async () => {
    const page = {
      events: [
        {
          id: "event-2",
          projectFileId: "file-1",
          eventType: "stage_changed",
          occurredAt: "2026-01-02T00:00:00Z",
          actor: "local_user",
          detail: {
            kind: "stage_changed",
            fromStageId: "ws_idea",
            toStageId: "ws_mix",
          },
          sourceId: null,
        },
        {
          id: "event-1",
          projectFileId: "file-1",
          eventType: "discovered",
          occurredAt: "2026-01-01T00:00:00Z",
          actor: "scanner",
          detail: { kind: "discovered" },
          sourceId: "run-1",
        },
      ],
      totalCount: 2,
      hasMore: false,
    };
    const invoke = vi.fn().mockResolvedValue({
      status: "ok",
      schemaVersion: 1,
      correlationId,
      data: page,
    });
    const adapter = createNativeBoardAdapter({ invoke });
    await expect(adapter.getTimeline("file-1")).resolves.toEqual(page);
    expect(invoke).toHaveBeenCalledExactlyOnceWith(
      GET_PROJECT_TIMELINE_COMMAND,
      {
        request: { schemaVersion: 1, projectFileId: "file-1" },
      },
    );
    await expect(
      adapter.getTimeline("file-1", {
        occurredAtMs: String(Date.parse("2026-01-02T00:00:00Z")),
        id: "event-2",
      }),
    ).resolves.toEqual(page);
    expect(invoke).toHaveBeenLastCalledWith(GET_PROJECT_TIMELINE_COMMAND, {
      request: {
        schemaVersion: 1,
        projectFileId: "file-1",
        cursor: {
          occurredAtMs: String(Date.parse("2026-01-02T00:00:00Z")),
          id: "event-2",
        },
      },
    });
    await expect(adapter.getTimeline("")).rejects.toMatchObject({
      code: "not_found",
    });
    expect(invoke).toHaveBeenCalledTimes(2);
  });

  it("maps unknown timeline projects to not_found", async () => {
    const adapter = createNativeBoardAdapter({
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
    await expect(adapter.getTimeline("missing-file")).rejects.toMatchObject({
      code: "not_found",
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
      body: "## Mix\n**Second bar** needs a shorter tail.",
      updatedAtMs: 1_700_000_000_000,
      revisionNumber: 1,
      documentVersion: 2,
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
      adapter.setProjectNote("file-1", "Bassline ideas", "Updated body.", 1),
    ).resolves.toEqual(note);
    expect(invoke).toHaveBeenCalledWith(SET_PROJECT_NOTE_COMMAND, {
      request: {
        schemaVersion: 1,
        projectFileId: "file-1",
        title: "Bassline ideas",
        body: "Updated body.",
        baseRevision: 1,
      },
    });
  });

  it("reads note history pages and restores a revision with base checking", async () => {
    const note = {
      projectFileId: "file-1",
      title: "Bassline ideas",
      body: "Second bar needs a shorter tail.",
      updatedAtMs: 1_700_000_002_000,
      revisionNumber: 2,
      documentVersion: 1,
    };
    const revision = {
      id: "revision-2",
      projectFileId: "file-1",
      revisionNumber: 2,
      title: "Bassline ideas",
      body: "Second bar needs a shorter tail.",
      documentVersion: 1,
      createdAtMs: 1_700_000_002_000,
    };
    const invoke = vi.fn().mockResolvedValue({
      status: "ok",
      schemaVersion: 1,
      correlationId,
      data: {
        note,
        revisions: [revision],
        totalRevisions: 2,
        hasMore: true,
        nextBeforeRevision: 2,
      },
    });
    const adapter = createNativeBoardAdapter({ invoke });
    await expect(adapter.getProjectNoteHistory("file-1")).resolves.toEqual({
      note,
      revisions: [revision],
      totalRevisions: 2,
      hasMore: true,
      nextBeforeRevision: 2,
    });
    expect(invoke).toHaveBeenCalledWith(GET_PROJECT_NOTE_HISTORY_COMMAND, {
      request: { schemaVersion: 1, projectFileId: "file-1" },
    });
    await adapter.getProjectNoteHistory("file-1", 2);
    expect(invoke).toHaveBeenLastCalledWith(GET_PROJECT_NOTE_HISTORY_COMMAND, {
      request: { schemaVersion: 1, projectFileId: "file-1", beforeRevision: 2 },
    });

    const restoreInvoke = vi.fn().mockResolvedValue({
      status: "ok",
      schemaVersion: 1,
      correlationId,
      data: note,
    });
    const restoreAdapter = createNativeBoardAdapter({ invoke: restoreInvoke });
    await expect(
      restoreAdapter.restoreProjectNoteRevision("file-1", 1, 2),
    ).resolves.toEqual(note);
    expect(restoreInvoke).toHaveBeenCalledWith(
      RESTORE_PROJECT_NOTE_REVISION_COMMAND,
      {
        request: {
          schemaVersion: 1,
          projectFileId: "file-1",
          revisionNumber: 1,
          baseRevision: 2,
        },
      },
    );
    await expect(
      restoreAdapter.restoreProjectNoteRevision("file-1", 0, 2),
    ).rejects.toMatchObject({ code: "internal" });
    await expect(
      restoreAdapter.getProjectNoteHistory("file-1", 0),
    ).rejects.toMatchObject({ code: "internal" });
    await expect(
      restoreAdapter.restoreProjectNoteRevision("", 1, 2),
    ).rejects.toMatchObject({ code: "not_found" });
  });

  it("maps stale note revision conflicts to conflict errors", async () => {
    const invoke = vi.fn().mockResolvedValue({
      status: "error",
      schemaVersion: 1,
      correlationId,
      error: {
        code: "conflict",
        message:
          "The request could not be completed because its state changed.",
        retryable: true,
      },
    });
    const adapter = createNativeBoardAdapter({ invoke });
    await expect(
      adapter.setProjectNote("file-1", "Draft", "body", 1),
    ).rejects.toMatchObject({ code: "conflict" });
    await expect(
      adapter.restoreProjectNoteRevision("file-1", 1, 1),
    ).rejects.toMatchObject({ code: "conflict" });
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
      adapter.setProjectNote("file-1", "", "x".repeat(40_001), 0),
    ).rejects.toMatchObject({ code: "internal" });
    await expect(
      adapter.setProjectNote("file-1", "Title", "Body", -1),
    ).rejects.toMatchObject({ code: "internal" });
    // The oversize edit never reached the transport.
    expect(invoke).toHaveBeenCalledTimes(1);
    await expect(adapter.getProjectNote("")).rejects.toMatchObject({
      code: "not_found",
    });
    expect(invoke).toHaveBeenCalledTimes(1);
  });

  it("rejects malformed note history pages", async () => {
    const note = {
      projectFileId: "file-1",
      title: "T",
      body: "B",
      updatedAtMs: 10,
      revisionNumber: 2,
      documentVersion: 1,
    };
    const revision = {
      id: "revision-1",
      projectFileId: "file-1",
      revisionNumber: 1,
      title: "T",
      body: "B",
      documentVersion: 1,
      createdAtMs: 10,
    };
    for (const data of [
      {
        note,
        revisions: [revision],
        totalRevisions: 2,
        hasMore: true,
        nextBeforeRevision: null,
      },
      {
        note,
        revisions: [revision],
        totalRevisions: 1,
        hasMore: false,
        nextBeforeRevision: 1,
      },
      {
        note,
        revisions: [{ ...revision, documentVersion: 3 }],
        totalRevisions: 1,
        hasMore: false,
        nextBeforeRevision: null,
      },
      {
        note: { ...note, revisionNumber: 1, updatedAtMs: null },
        revisions: [],
        totalRevisions: 0,
        hasMore: false,
        nextBeforeRevision: null,
      },
    ]) {
      const adapter = createNativeBoardAdapter({
        invoke: vi.fn().mockResolvedValue({
          status: "ok",
          schemaVersion: 1,
          correlationId,
          data,
        }),
      });
      await expect(
        adapter.getProjectNoteHistory("file-1"),
      ).rejects.toMatchObject({ code: "internal" });
    }
  });

  it("reads and mutates the journal with typed commands and schema version", async () => {
    const entry = {
      id: "entry-1",
      projectFileId: "file-1",
      occurredAtMs: 1_700_000_000_000,
      body: "First sketch.",
      createdAtMs: 1_700_000_100_000,
      updatedAtMs: 1_700_000_100_000,
      deletedAtMs: null,
    };
    const invoke = vi.fn().mockResolvedValue({
      status: "ok",
      schemaVersion: 1,
      correlationId,
      data: {
        entries: [entry],
        totalEntries: 1,
        truncated: false,
        deletedEntries: [],
        deletedTotalEntries: 0,
        deletedTruncated: false,
      },
    });
    const adapter = createNativeBoardAdapter({ invoke });
    await expect(adapter.getJournal("file-1")).resolves.toEqual({
      entries: [entry],
      totalEntries: 1,
      truncated: false,
      deletedEntries: [],
      deletedTotalEntries: 0,
      deletedTruncated: false,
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

    const deletedEntry = {
      ...entry,
      deletedAtMs: 1_700_000_300_000,
    };
    const deleteInvoke = vi.fn().mockResolvedValue({
      status: "ok",
      schemaVersion: 1,
      correlationId,
      data: deletedEntry,
    });
    const deleteAdapter = createNativeBoardAdapter({ invoke: deleteInvoke });
    await expect(deleteAdapter.deleteJournalEntry("entry-1")).resolves.toEqual(
      deletedEntry,
    );
    expect(deleteInvoke).toHaveBeenCalledWith(DELETE_JOURNAL_ENTRY_COMMAND, {
      request: { schemaVersion: 1, entryId: "entry-1" },
    });

    const restoreInvoke = vi.fn().mockResolvedValue({
      status: "ok",
      schemaVersion: 1,
      correlationId,
      data: entry,
    });
    const restoreAdapter = createNativeBoardAdapter({ invoke: restoreInvoke });
    await expect(
      restoreAdapter.restoreJournalEntry("entry-1"),
    ).resolves.toEqual(entry);
    expect(restoreInvoke).toHaveBeenCalledWith(RESTORE_JOURNAL_ENTRY_COMMAND, {
      request: { schemaVersion: 1, entryId: "entry-1" },
    });

    const purgeInvoke = vi.fn().mockResolvedValue({
      status: "ok",
      schemaVersion: 1,
      correlationId,
      data: { entryId: "entry-1" },
    });
    const purgeAdapter = createNativeBoardAdapter({ invoke: purgeInvoke });
    await expect(purgeAdapter.purgeJournalEntry("entry-1")).resolves.toBe(
      "entry-1",
    );
    expect(purgeInvoke).toHaveBeenCalledWith(PURGE_JOURNAL_ENTRY_COMMAND, {
      request: { schemaVersion: 1, entryId: "entry-1" },
    });

    const removeRevisionInvoke = vi.fn().mockResolvedValue({
      status: "ok",
      schemaVersion: 1,
      correlationId,
      data: { revisionId: "revision-1" },
    });
    const removeRevisionAdapter = createNativeBoardAdapter({
      invoke: removeRevisionInvoke,
    });
    await expect(
      removeRevisionAdapter.removeJournalRevision("entry-1", "revision-1"),
    ).resolves.toBe("revision-1");
    expect(removeRevisionInvoke).toHaveBeenCalledWith(
      REMOVE_JOURNAL_REVISION_COMMAND,
      {
        request: {
          schemaVersion: 1,
          entryId: "entry-1",
          revisionId: "revision-1",
        },
      },
    );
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
    await expect(adapter.deleteJournalEntry("")).rejects.toMatchObject({
      code: "not_found",
    });
    await expect(adapter.restoreJournalEntry("")).rejects.toMatchObject({
      code: "not_found",
    });
    await expect(adapter.purgeJournalEntry("")).rejects.toMatchObject({
      code: "not_found",
    });
    await expect(
      adapter.removeJournalRevision("", "revision-1"),
    ).rejects.toMatchObject({ code: "not_found" });
    await expect(
      adapter.removeJournalRevision("entry-1", ""),
    ).rejects.toMatchObject({ code: "not_found" });
    expect(unusedInvoke).not.toHaveBeenCalled();

    // Mismatched response IDs and malformed journal lists fail closed.
    const mismatched = createNativeBoardAdapter({
      invoke: vi.fn().mockResolvedValue({
        status: "ok",
        schemaVersion: 1,
        correlationId,
        data: { entryId: "other-entry" },
      }),
    });
    await expect(mismatched.purgeJournalEntry("entry-1")).rejects.toMatchObject(
      { code: "internal" },
    );
    const badList = createNativeBoardAdapter({
      invoke: vi.fn().mockResolvedValue({
        status: "ok",
        schemaVersion: 1,
        correlationId,
        data: {
          entries: [],
          totalEntries: 0,
          truncated: false,
          deletedEntries: [
            {
              id: "entry-1",
              projectFileId: "file-1",
              occurredAtMs: 1,
              body: "Text.",
              createdAtMs: 1,
              updatedAtMs: 1,
              deletedAtMs: null,
            },
          ],
          deletedTotalEntries: 1,
          deletedTruncated: false,
        },
      }),
    });
    await expect(badList.getJournal("file-1")).rejects.toMatchObject({
      code: "internal",
    });
  });

  it("lists, mutates, and reorders project tasks through typed commands", async () => {
    const task: ProjectTask = {
      id: "task-1",
      projectFileId: "file-1",
      title: "Mix drums",
      notes: "",
      completedAtMs: null,
      dueDateMs: null,
      rankKey: 0,
      createdAtMs: 1_234,
      updatedAtMs: 1_234,
    };
    const list: TaskList = {
      projectFileId: "file-1",
      tasks: [task],
      totalCount: 1,
      completedCount: 0,
    };
    const ok = (data: unknown) => ({
      status: "ok",
      schemaVersion: 1,
      correlationId,
      data,
    });
    const invoke = vi
      .fn()
      .mockResolvedValueOnce(ok(list))
      .mockResolvedValueOnce(ok(task))
      .mockResolvedValueOnce(ok({ ...task, completedAtMs: 1_234 }))
      .mockResolvedValueOnce(ok(list))
      .mockResolvedValueOnce(ok({ ...task, title: "edited" }))
      .mockResolvedValueOnce(ok({ taskId: "task-1" }));
    const adapter = createNativeBoardAdapter({ invoke });

    await expect(adapter.listProjectTasks("file-1")).resolves.toEqual(list);
    expect(invoke).toHaveBeenCalledWith(LIST_PROJECT_TASKS_COMMAND, {
      request: { schemaVersion: 1, projectFileId: "file-1" },
    });
    await expect(
      adapter.addProjectTask("file-1", { title: "Mix drums" }),
    ).resolves.toEqual(task);
    expect(invoke).toHaveBeenCalledWith(ADD_PROJECT_TASK_COMMAND, {
      request: {
        schemaVersion: 1,
        projectFileId: "file-1",
        title: "Mix drums",
      },
    });
    await expect(adapter.setTaskCompleted("task-1", true)).resolves.toEqual({
      ...task,
      completedAtMs: 1_234,
    });
    expect(invoke).toHaveBeenCalledWith(SET_TASK_COMPLETED_COMMAND, {
      request: { schemaVersion: 1, taskId: "task-1", completed: true },
    });
    await expect(
      adapter.reorderProjectTasks("file-1", ["task-1"]),
    ).resolves.toEqual(list);
    expect(invoke).toHaveBeenCalledWith(REORDER_PROJECT_TASKS_COMMAND, {
      request: {
        schemaVersion: 1,
        projectFileId: "file-1",
        orderedIds: ["task-1"],
      },
    });
    await expect(
      adapter.updateProjectTask("task-1", { title: "edited", dueDateMs: null }),
    ).resolves.toEqual({ ...task, title: "edited" });
    expect(invoke).toHaveBeenCalledWith(UPDATE_PROJECT_TASK_COMMAND, {
      request: {
        schemaVersion: 1,
        taskId: "task-1",
        title: "edited",
        dueDateMs: null,
      },
    });
    await expect(adapter.deleteProjectTask("task-1")).resolves.toBe("task-1");
    expect(invoke).toHaveBeenCalledWith(DELETE_PROJECT_TASK_COMMAND, {
      request: { schemaVersion: 1, taskId: "task-1" },
    });
  });

  it("rejects blank task ids and inconsistent task payloads", async () => {
    const adapter = createNativeBoardAdapter({
      invoke: vi.fn().mockResolvedValue({
        status: "ok",
        schemaVersion: 1,
        correlationId,
        data: {
          projectFileId: "file-1",
          tasks: [],
          totalCount: 1,
          completedCount: 0,
        },
      }),
    });
    await expect(adapter.listProjectTasks("")).rejects.toMatchObject({
      code: "not_found",
    });
    await expect(adapter.setTaskCompleted("", true)).rejects.toMatchObject({
      code: "not_found",
    });
    await expect(adapter.deleteProjectTask("")).rejects.toMatchObject({
      code: "not_found",
    });
    await expect(
      adapter.addProjectTask("file-1", { title: "T", dueDateMs: -1 }),
    ).rejects.toMatchObject({ code: "internal" });
    await expect(
      adapter.reorderProjectTasks("file-1", ["a", "a"]),
    ).rejects.toMatchObject({ code: "internal" });
    await expect(adapter.listProjectTasks("file-1")).rejects.toBeInstanceOf(
      LibraryAdapterError,
    );
  });

  it("sends an explicit null progressPercent to clear progress", async () => {
    const cleared = { ...boardData.projects[0], progressPercent: null };
    const invoke = vi.fn().mockResolvedValue({
      status: "ok",
      schemaVersion: 1,
      correlationId,
      data: cleared,
    });
    const adapter = createNativeBoardAdapter({ invoke });
    await expect(adapter.setProgress("file-1", null)).resolves.toEqual(cleared);
    expect(invoke).toHaveBeenCalledExactlyOnceWith(SET_BOARD_PROGRESS_COMMAND, {
      request: {
        schemaVersion: 1,
        projectFileId: "file-1",
        progressPercent: null,
      },
    });
    // Out-of-range numbers still never reach the transport.
    await expect(adapter.setProgress("file-1", 101)).rejects.toMatchObject({
      code: "internal",
    });
    expect(invoke).toHaveBeenCalledTimes(1);
  });

  it("writes quick fields and tags with the typed commands", async () => {
    const fieldsInvoke = vi.fn().mockResolvedValue({
      status: "ok",
      schemaVersion: 1,
      correlationId,
      data: { ...boardData.projects[0], rating: 5, isFavorite: true },
    });
    const fields = createNativeBoardAdapter({ invoke: fieldsInvoke });
    await fields.setFields("file-1", { rating: 5, isFavorite: true });
    expect(fieldsInvoke).toHaveBeenCalledExactlyOnceWith(
      SET_BOARD_FIELDS_COMMAND,
      {
        request: {
          schemaVersion: 1,
          projectFileId: "file-1",
          rating: 5,
          isFavorite: true,
        },
      },
    );

    const tagsInvoke = vi.fn().mockResolvedValue({
      status: "ok",
      schemaVersion: 1,
      correlationId,
      data: { ...boardData.projects[0], tags: ["Demo"] },
    });
    const tags = createNativeBoardAdapter({ invoke: tagsInvoke });
    await tags.setTags("file-1", ["Demo"]);
    expect(tagsInvoke).toHaveBeenCalledExactlyOnceWith(SET_BOARD_TAGS_COMMAND, {
      request: { schemaVersion: 1, projectFileId: "file-1", tags: ["Demo"] },
    });

    const invalid = createNativeBoardAdapter({ invoke: vi.fn() });
    await expect(invalid.setFields("file-1", {})).rejects.toBeInstanceOf(
      LibraryAdapterError,
    );
    await expect(
      invalid.setFields("file-1", { rating: 6 }),
    ).rejects.toBeInstanceOf(LibraryAdapterError);
    await expect(invalid.setTags("file-1", [""])).rejects.toBeInstanceOf(
      LibraryAdapterError,
    );
  });
});
