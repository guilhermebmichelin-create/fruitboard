import { describe, expect, it, vi } from "vitest";
import { EMPTY_BOARD_FILTERS } from "../board/contracts";
import {
  createNativeLibraryScanAdapter,
  clampLibraryLimit,
  parseCancelScanResult,
  parseScanConsoleState,
  parseScanStartResult,
  parseProjectOpenActionResult,
  parseFlStudioVersionList,
  parseScanStatus,
  CANCEL_SCAN_COMMAND,
  OPEN_CONTAINING_FOLDER_COMMAND,
  OPEN_IN_FL_STUDIO_COMMAND,
  GET_FL_STUDIO_VERSIONS_COMMAND,
  GET_LIBRARY_PAGE_COMMAND,
  GET_SCAN_CONSOLE_STATE_COMMAND,
  LIST_SCAN_STATUSES_COMMAND,
  RETRY_SCAN_COMMAND,
  SCAN_NOW_COMMAND,
  SCAN_STATUS_CHANGED_EVENT,
  type NativeLibraryTransport,
} from "./native";
import { DEFAULT_LIBRARY_VIEW, LibraryAdapterError } from "./contracts";
import { INVENTORY_SOURCE_KINDS } from "./installedPlugins";

const correlationId = "correlation_00000000000000000000000000000001";

const okEnvelope = (data: unknown) => ({
  status: "ok",
  schemaVersion: 1,
  correlationId,
  data,
});

const errorEnvelope = (code: string, message: string, retryable: boolean) => ({
  status: "error",
  schemaVersion: 1,
  correlationId,
  error: { code, message, retryable },
});

describe("installed inventory native boundary", () => {
  const root = {
    id: "root_1",
    sourceKind: "user-folder",
    displayLabel: "Synthetic",
    active: true,
    lastOutcome: null,
  };
  const snapshot = {
    generation: 0,
    activeRefresh: null,
    latestRefresh: null,
    sourceKinds: [...INVENTORY_SOURCE_KINDS],
    roots: [],
    artifacts: { items: [], hasMore: false, nextCursor: null },
    classes: null,
  };
  const responses: Record<string, unknown> = {
    get_plugin_inventory: snapshot,
    refresh_plugin_inventory: {
      requestId: "request_1",
      generation: 0,
      status: "started",
      startedAtMs: 42,
    },
    cancel_plugin_inventory_refresh: {
      requestId: "request_1",
      status: "cancelling",
    },
    clear_plugin_inventory: { cleared: true, generation: 1 },
    add_plugin_search_folder: { status: "added", root },
    remove_plugin_search_folder: { rootId: "root_1", removed: true },
  };

  it("uses the six commands with bounded requests and an explicit native page size", async () => {
    const invoke = vi.fn((command: string) =>
      Promise.resolve(okEnvelope(responses[command])),
    );
    const adapter = createNativeLibraryScanAdapter({
      invoke,
      listen: () => () => {},
    });
    await adapter.getInstalledPlugins?.({ format: "vst3" });
    await adapter.refreshInstalledPlugins?.();
    await adapter.cancelInstalledPlugins?.("request_1");
    await adapter.clearInstalledPlugins?.();
    await adapter.addPluginSearchFolder?.();
    await adapter.removePluginSearchFolder?.("root_1");
    expect(invoke.mock.calls).toEqual([
      [
        "get_plugin_inventory",
        { request: { schemaVersion: 1, pageSize: 100, format: "vst3" } },
      ],
      ["refresh_plugin_inventory", { request: { schemaVersion: 1 } }],
      [
        "cancel_plugin_inventory_refresh",
        { request: { schemaVersion: 1, requestId: "request_1" } },
      ],
      ["clear_plugin_inventory", { request: { schemaVersion: 1 } }],
      ["add_plugin_search_folder", { request: { schemaVersion: 1 } }],
      [
        "remove_plugin_search_folder",
        { request: { schemaVersion: 1, rootId: "root_1" } },
      ],
    ]);
  });

  it("rejects malformed input before invoking native and rejects malformed envelopes", async () => {
    const invoke = vi.fn(() => Promise.resolve(okEnvelope(snapshot)));
    const adapter = createNativeLibraryScanAdapter({
      invoke,
      listen: () => () => {},
    });
    await expect(
      adapter.getInstalledPlugins?.({ artifactId: "C:\\private" }),
    ).rejects.toMatchObject({ code: "internal" });
    await expect(
      adapter.removePluginSearchFolder?.("../private"),
    ).rejects.toMatchObject({ code: "internal" });
    expect(invoke).not.toHaveBeenCalled();
    for (const envelope of [
      { ...okEnvelope(snapshot), path: "C:\\private" },
      { ...okEnvelope(snapshot), schemaVersion: 2 },
      { ...okEnvelope(snapshot), correlationId: "../private" },
      { ...okEnvelope(snapshot), data: { ...snapshot, path: "C:\\private" } },
      {
        ...errorEnvelope(
          "unavailable",
          "The requested service is temporarily unavailable.",
          true,
        ),
        error: { code: "unavailable", message: "C:\\private", retryable: true },
      },
      {
        ...errorEnvelope(
          "unavailable",
          "The requested service is temporarily unavailable.",
          true,
        ),
        extra: true,
      },
    ]) {
      const invalidAdapter = createNativeLibraryScanAdapter({
        invoke: () => Promise.resolve(envelope),
        listen: () => () => {},
      });
      await expect(
        invalidAdapter.getInstalledPlugins?.({}),
      ).rejects.toMatchObject({ code: "internal" });
    }
  });

  it("maps the default disabled envelope without exposing raw transport errors", async () => {
    const disabled = createNativeLibraryScanAdapter({
      invoke: () =>
        Promise.resolve(
          errorEnvelope(
            "unavailable",
            "The requested service is temporarily unavailable.",
            true,
          ),
        ),
      listen: () => () => {},
    });
    await expect(disabled.getInstalledPlugins?.({})).rejects.toMatchObject({
      code: "unavailable",
    });
    await expect(disabled.refreshInstalledPlugins?.()).rejects.toMatchObject({
      code: "unavailable",
    });
    await expect(
      disabled.cancelInstalledPlugins?.("request_1"),
    ).rejects.toMatchObject({ code: "unavailable" });
    await expect(disabled.clearInstalledPlugins?.()).rejects.toMatchObject({
      code: "unavailable",
    });
    await expect(disabled.addPluginSearchFolder?.()).rejects.toMatchObject({
      code: "unavailable",
    });
    await expect(
      disabled.removePluginSearchFolder?.("root_1"),
    ).rejects.toMatchObject({ code: "unavailable" });
    const broken = createNativeLibraryScanAdapter({
      invoke: () => Promise.reject(new Error("C:\\private")),
      listen: () => () => {},
    });
    await expect(broken.getInstalledPlugins?.({})).rejects.toMatchObject({
      code: "unavailable",
      message: "unavailable",
    });
  });
});

const scanRoot = {
  id: "root-1",
  displayName: "Projects",
  canonicalPath: "C:\\Music\\Projects",
  mode: "localNtfs",
  enabled: true,
  availability: "available",
  lastErrorCode: null,
  mediaReadGranted: false,
  mediaReadGrantedAtMs: null,
};

const baseStatus = {
  root: scanRoot,
  state: "queued",
  jobId: "job-1",
  runId: null,
  cancellationRequested: false,
  retryAvailable: false,
  counters: { filesObserved: 0, directoriesVisited: 0, totalFiles: null },
  lastSuccessfulScanAt: null,
  lastOutcomeAt: "2026-01-02T03:04:05.123Z",
  errorCode: null,
};

const baseRecord = {
  locationId: "location-1",
  rootId: "root-1",
  rootDisplayName: "Projects",
  rootCanonicalPath: "C:\\Music\\Projects",
  fileName: "Kick.flp",
  relativePath: "Kick.flp",
  byteSize: "49152",
  modifiedAt: "2026-08-30T13:15:00.123456789Z",
  presence: "present",
};

describe("finished scan attempt validation", () => {
  const interrupted = {
    jobId: "previous-job",
    runId: "previous-run",
    state: "interrupted",
    finishedAt: "2026-01-02T03:04:05.123Z",
    errorCode: "conflict",
  };

  it("reads historical interruption separately from current queued/running work and older hosts", () => {
    expect(parseScanStatus(baseStatus)).toEqual(baseStatus);
    for (const current of [
      baseStatus,
      { ...baseStatus, state: "running", runId: "current-run" },
    ]) {
      expect(
        parseScanStatus({ ...current, lastFinishedAttempt: interrupted })
          .lastFinishedAttempt,
      ).toEqual(interrupted);
    }
    // Cancelling a queued retry updates the job without replacing its failed run.
    expect(
      parseScanStatus({
        ...baseStatus,
        state: "cancelled",
        runId: "previous-run",
        jobId: "previous-job",
        lastFinishedAttempt: {
          ...interrupted,
          state: "failed",
          errorCode: "internal",
        },
      }).lastFinishedAttempt?.state,
    ).toBe("failed");
  });

  it("rejects malformed history and a terminal summary that impersonates the active run", () => {
    for (const invalid of [
      false,
      [],
      { ...interrupted, state: "queued" },
      { ...interrupted, runId: null },
      { ...interrupted, jobId: null },
      { ...interrupted, finishedAt: null },
      { ...interrupted, finishedAt: "not-a-date" },
      { ...interrupted, errorCode: "private/path.flp" },
      { ...interrupted, state: "completed" },
    ]) {
      expect(() =>
        parseScanStatus({ ...baseStatus, lastFinishedAttempt: invalid }),
      ).toThrow(LibraryAdapterError);
    }
    expect(() =>
      parseScanStatus({
        ...baseStatus,
        state: "running",
        runId: "previous-run",
        lastFinishedAttempt: interrupted,
      }),
    ).toThrow(LibraryAdapterError);
  });
});

function transportWith(
  invokeImpl: () => unknown,
  listenImpl: NativeLibraryTransport["listen"] = () => () => {},
): {
  transport: NativeLibraryTransport;
  invoke: ReturnType<typeof vi.fn>;
  listen: ReturnType<typeof vi.fn>;
} {
  const invoke: NativeLibraryTransport["invoke"] = () => {
    try {
      return Promise.resolve(invokeImpl());
    } catch {
      return Promise.reject(new Error("native invoke failed"));
    }
  };
  const invokeMock = vi.fn(invoke);
  const listenMock = vi.fn(listenImpl);
  return {
    transport: { invoke: invokeMock, listen: listenMock },
    invoke: invokeMock,
    listen: listenMock,
  };
}

async function expectCode(promise: Promise<unknown>, code: string) {
  await expect(promise).rejects.toMatchObject({ code });
  await expect(promise).rejects.toBeInstanceOf(LibraryAdapterError);
}

describe("native scan-now seam", () => {
  it("queues with jobId set and a null runId", async () => {
    const { transport, invoke } = transportWith(() =>
      okEnvelope({
        rootId: "root-1",
        jobId: "job-1",
        runId: null,
        outcome: "queued",
      }),
    );
    const adapter = createNativeLibraryScanAdapter(transport);
    await expect(adapter.scanNow("root-1")).resolves.toEqual({
      rootId: "root-1",
      jobId: "job-1",
      runId: null,
      outcome: "queued",
    });
    expect(invoke).toHaveBeenCalledExactlyOnceWith(SCAN_NOW_COMMAND, {
      request: { schemaVersion: 1, rootId: "root-1" },
    });
  });

  it("surfaces already_queued and already_running coalescing verbatim", async () => {
    const queued = transportWith(() =>
      okEnvelope({
        rootId: "root-1",
        jobId: "job-1",
        runId: null,
        outcome: "already_queued",
      }),
    );
    await expect(
      createNativeLibraryScanAdapter(queued.transport).scanNow("root-1"),
    ).resolves.toMatchObject({ outcome: "already_queued", runId: null });

    const running = transportWith(() =>
      okEnvelope({
        rootId: "root-1",
        jobId: "job-1",
        runId: "run-7",
        outcome: "already_running",
      }),
    );
    await expect(
      createNativeLibraryScanAdapter(running.transport).scanNow("root-1"),
    ).resolves.toMatchObject({ outcome: "already_running", runId: "run-7" });
  });

  it("rejects a queued result that carries a runId", async () => {
    const { transport } = transportWith(() =>
      okEnvelope({
        rootId: "root-1",
        jobId: "job-1",
        runId: "run-1",
        outcome: "queued",
      }),
    );
    await expectCode(
      createNativeLibraryScanAdapter(transport).scanNow("root-1"),
      "internal",
    );
  });

  it("maps not_found, conflict, unavailable, and internal codes", async () => {
    for (const [code, message, retryable] of [
      ["not_found", "The requested item is no longer available.", false],
      [
        "conflict",
        "The request could not be completed because its state changed.",
        true,
      ],
      [
        "unavailable",
        "The requested service is temporarily unavailable.",
        true,
      ],
      ["internal", "Fruitboard could not complete the request.", false],
    ] as const) {
      const { transport } = transportWith(() =>
        errorEnvelope(code, message, retryable),
      );
      await expectCode(
        createNativeLibraryScanAdapter(transport).scanNow("root-1"),
        code,
      );
    }
  });

  it("surfaces the feature-off unavailable envelope as recoverable", async () => {
    const { transport } = transportWith(() =>
      errorEnvelope(
        "unavailable",
        "The requested service is temporarily unavailable.",
        true,
      ),
    );
    const error = await createNativeLibraryScanAdapter(transport)
      .scanNow("root-1")
      .catch((failure: unknown) => failure);
    expect(error).toBeInstanceOf(LibraryAdapterError);
    expect((error as LibraryAdapterError).code).toBe("unavailable");
  });

  it("rejects empty root and job IDs without invoking native code", async () => {
    const { transport, invoke } = transportWith(() => okEnvelope({}));
    const adapter = createNativeLibraryScanAdapter(transport);
    await expectCode(adapter.scanNow(""), "not_found");
    await expectCode(adapter.cancelScan(""), "not_found");
    await expectCode(adapter.retryScan(""), "not_found");
    await expectCode(
      adapter.getLibraryPage({ rootId: "", limit: 4, cursor: null }),
      "not_found",
    );
    expect(invoke).not.toHaveBeenCalled();
  });
});

describe("native cancel/retry seam", () => {
  it("returns terminal already_* no-ops with the recorded runId", async () => {
    for (const outcome of [
      "already_cancelled",
      "already_completed",
      "already_failed",
    ] as const) {
      const { transport, invoke } = transportWith(() =>
        okEnvelope({
          rootId: "root-1",
          jobId: "job-1",
          runId: "run-3",
          outcome,
        }),
      );
      const adapter = createNativeLibraryScanAdapter(transport);
      await expect(adapter.cancelScan("job-1")).resolves.toEqual({
        rootId: "root-1",
        jobId: "job-1",
        runId: "run-3",
        outcome,
      });
      expect(invoke).toHaveBeenCalledExactlyOnceWith(CANCEL_SCAN_COMMAND, {
        request: { schemaVersion: 1, jobId: "job-1" },
      });
    }
  });

  it("returns queued cancellation with a null runId", async () => {
    const { transport } = transportWith(() =>
      okEnvelope({
        rootId: "root-1",
        jobId: "job-1",
        runId: null,
        outcome: "cancelled",
      }),
    );
    await expect(
      createNativeLibraryScanAdapter(transport).cancelScan("job-1"),
    ).resolves.toMatchObject({ outcome: "cancelled", runId: null });
  });

  it("surfaces unknown jobs as not_found", async () => {
    const { transport } = transportWith(() =>
      errorEnvelope(
        "not_found",
        "The requested item is no longer available.",
        false,
      ),
    );
    await expectCode(
      createNativeLibraryScanAdapter(transport).cancelScan("job-missing"),
      "not_found",
    );
  });

  it("retries with exact typed arguments and coalescing", async () => {
    const { transport, invoke } = transportWith(() =>
      okEnvelope({
        rootId: "root-1",
        jobId: "job-1",
        runId: null,
        outcome: "queued",
      }),
    );
    await expect(
      createNativeLibraryScanAdapter(transport).retryScan("job-1"),
    ).resolves.toMatchObject({ outcome: "queued" });
    expect(invoke).toHaveBeenCalledExactlyOnceWith(RETRY_SCAN_COMMAND, {
      request: { schemaVersion: 1, jobId: "job-1" },
    });
  });

  it("surfaces exhausted terminal retry as conflict", async () => {
    const { transport } = transportWith(() =>
      errorEnvelope(
        "conflict",
        "The request could not be completed because its state changed.",
        true,
      ),
    );
    await expectCode(
      createNativeLibraryScanAdapter(transport).retryScan("job-1"),
      "conflict",
    );
  });
});

describe("native status list seam", () => {
  it("accepts a queued native status with a null runId and keeps native order", async () => {
    const second = { ...baseStatus, root: { ...scanRoot, id: "root-2" } };
    const { transport, invoke } = transportWith(() =>
      okEnvelope([{ ...baseStatus }, second]),
    );
    const statuses =
      await createNativeLibraryScanAdapter(transport).listScanStatuses();
    expect(statuses.map((status) => status.root.id)).toEqual([
      "root-1",
      "root-2",
    ]);
    expect(statuses[0]).toMatchObject({
      state: "queued",
      jobId: "job-1",
      runId: null,
      retryAvailable: false,
    });
    expect(invoke).toHaveBeenCalledExactlyOnceWith(LIST_SCAN_STATUSES_COMMAND, {
      request: { schemaVersion: 1 },
    });
  });

  it("keeps running counters with an honest null total", async () => {
    const { transport } = transportWith(() =>
      okEnvelope([
        {
          ...baseStatus,
          state: "running",
          runId: "run-1",
          counters: {
            filesObserved: 2,
            directoriesVisited: 0,
            totalFiles: null,
          },
        },
      ]),
    );
    const [status] =
      await createNativeLibraryScanAdapter(transport).listScanStatuses();
    expect(status?.counters).toEqual({
      filesObserved: 2,
      directoriesVisited: 0,
      totalFiles: null,
    });
  });

  it("enforces status identities while allowing retained terminal jobs without runs", async () => {
    const terminalWithoutRun = [
      { ...baseStatus, state: "completed", runId: null },
      { ...baseStatus, state: "cancelled", runId: null },
      { ...baseStatus, state: "failed", runId: null },
      { ...baseStatus, state: "interrupted", runId: null },
    ];
    const { transport } = transportWith(() => okEnvelope(terminalWithoutRun));
    const statuses =
      await createNativeLibraryScanAdapter(transport).listScanStatuses();
    expect(
      statuses.map(({ state, jobId, runId }) => [state, jobId, runId]),
    ).toEqual(
      terminalWithoutRun.map(({ state, jobId, runId }) => [
        state,
        jobId,
        runId,
      ]),
    );

    for (const status of [
      { ...baseStatus, jobId: null },
      { ...baseStatus, state: "idle", jobId: "job-1" },
      { ...baseStatus, state: "running", runId: null },
      { ...baseStatus, state: "running", jobId: null, runId: "run-1" },
      { ...baseStatus, state: "completed", jobId: null, runId: "run-1" },
    ]) {
      const { transport: invalidTransport } = transportWith(() =>
        okEnvelope([status]),
      );
      await expectCode(
        createNativeLibraryScanAdapter(invalidTransport).listScanStatuses(),
        "internal",
      );
    }
  });

  it("parses the native retry capability and rejects impossible recovery flags", async () => {
    const { transport } = transportWith(() =>
      okEnvelope([
        {
          ...baseStatus,
          state: "failed",
          errorCode: "unavailable",
          retryAvailable: true,
          jobId: "job-1",
        },
      ]),
    );
    const [status] =
      await createNativeLibraryScanAdapter(transport).listScanStatuses();
    expect(status?.retryAvailable).toBe(true);

    for (const patch of [
      { retryAvailable: true },
      { state: "failed", retryAvailable: true, jobId: null },
      {
        state: "failed",
        retryAvailable: true,
        root: { ...scanRoot, enabled: false },
      },
    ]) {
      const { transport: invalidTransport } = transportWith(() =>
        okEnvelope([{ ...baseStatus, ...patch }]),
      );
      await expectCode(
        createNativeLibraryScanAdapter(invalidTransport).listScanStatuses(),
        "internal",
      );
    }
  });

  it("rejects the queued status shape when it carries a historical runId", async () => {
    for (const patch of [
      { runId: "run-1" },
      { errorCode: "internal" },
      {
        counters: {
          filesObserved: 1.5,
          directoriesVisited: 0,
          totalFiles: null,
        },
      },
      {
        counters: { filesObserved: 0, directoriesVisited: 0, totalFiles: 10.5 },
      },
    ]) {
      const { transport } = transportWith(() =>
        okEnvelope([{ ...baseStatus, ...patch }]),
      );
      await expectCode(
        createNativeLibraryScanAdapter(transport).listScanStatuses(),
        "internal",
      );
    }
  });

  it("rejects malformed statuses without trusting them", async () => {
    for (const status of [
      { ...baseStatus, state: "scanning" },
      {
        ...baseStatus,
        counters: {
          filesObserved: -1,
          directoriesVisited: 0,
          totalFiles: null,
        },
      },
      { ...baseStatus, lastOutcomeAt: "1717386245123456789" },
      { ...baseStatus, lastOutcomeAt: "2026-01-02T03:04:05.1234567890Z" },
      { ...baseStatus, errorCode: "future_error" },
    ]) {
      const { transport } = transportWith(() => okEnvelope([status]));
      await expectCode(
        createNativeLibraryScanAdapter(transport).listScanStatuses(),
        "internal",
      );
    }
  });
});

describe("native library page seam", () => {
  it("forwards note search with the archive view and rejects control characters", async () => {
    const { transport, invoke } = transportWith(() =>
      okEnvelope({
        rootId: "root-1",
        snapshotId: "snapshot-1",
        records: [],
        nextCursor: null,
      }),
    );
    const adapter = createNativeLibraryScanAdapter(transport);
    const filters = { ...EMPTY_BOARD_FILTERS, noteSearch: "café 東京" };
    const view = {
      ...DEFAULT_LIBRARY_VIEW,
      archiveScope: "archived" as const,
      filters,
    };
    const request = { rootId: "root-1", cursor: null, limit: 4, view };
    await adapter.getLibraryPage(request);
    expect(invoke).toHaveBeenCalledExactlyOnceWith(GET_LIBRARY_PAGE_COMMAND, {
      request: { ...request, schemaVersion: 1, snapshotId: null },
    });
    await expect(
      adapter.getLibraryPage({
        ...request,
        view: { ...view, filters: { ...filters, noteSearch: "pitch\u007f" } },
      }),
    ).rejects.toMatchObject({ code: "internal" });
    expect(invoke).toHaveBeenCalledTimes(1);
  });

  it("clamps the limit to 1..200 and sends a null snapshot", async () => {
    expect(clampLibraryLimit(0)).toBe(1);
    expect(clampLibraryLimit(500)).toBe(200);
    expect(clampLibraryLimit(Number.NaN)).toBe(4);
    const { transport, invoke } = transportWith(() =>
      okEnvelope({
        rootId: "root-1",
        snapshotId: "snapshot-1",
        records: [],
        nextCursor: null,
      }),
    );
    const adapter = createNativeLibraryScanAdapter(transport);
    await adapter.getLibraryPage({
      rootId: "root-1",
      limit: 500,
      cursor: null,
    });
    expect(invoke).toHaveBeenCalledExactlyOnceWith(GET_LIBRARY_PAGE_COMMAND, {
      request: {
        schemaVersion: 1,
        rootId: "root-1",
        limit: 200,
        cursor: null,
        snapshotId: null,
      },
    });
  });

  it("returns per-root records verbatim without merging or sorting", async () => {
    const second = { ...baseRecord, locationId: "location-2" };
    const { transport } = transportWith(() =>
      okEnvelope({
        rootId: "root-1",
        snapshotId: "snapshot-1",
        records: [second, baseRecord],
        nextCursor: "cursor-2",
      }),
    );
    const page = await createNativeLibraryScanAdapter(transport).getLibraryPage(
      { rootId: "root-1", limit: 4, cursor: null },
    );
    // Native order is kept; the adapter never sorts by display spelling.
    expect(page.records.map((record) => record.locationId)).toEqual([
      "location-2",
      "location-1",
    ]);
    expect(page.nextCursor).toBe("cursor-2");
  });

  it("rejects a record from another root in the actual page adapter", async () => {
    const { transport } = transportWith(() =>
      okEnvelope({
        rootId: "root-1",
        snapshotId: "snapshot-1",
        records: [{ ...baseRecord, rootId: "root-2" }],
        nextCursor: null,
      }),
    );
    await expectCode(
      createNativeLibraryScanAdapter(transport).getLibraryPage({
        rootId: "root-1",
        limit: 4,
        cursor: null,
      }),
      "internal",
    );
  });

  it("surfaces invalid_cursor and stale_cursor for page-one restart", async () => {
    for (const [code, message] of [
      [
        "invalid_cursor",
        "The page continuation is not valid; start from the first page.",
      ],
      ["stale_cursor", "The list changed; start again from the first page."],
    ] as const) {
      const { transport } = transportWith(() =>
        errorEnvelope(code, message, false),
      );
      await expectCode(
        createNativeLibraryScanAdapter(transport).getLibraryPage({
          rootId: "root-1",
          limit: 4,
          cursor: "cursor-stale",
        }),
        code,
      );
    }
  });

  it("rejects numeric byte sizes and malformed timestamps", async () => {
    for (const record of [
      { ...baseRecord, byteSize: 1024 },
      { ...baseRecord, byteSize: "007" },
      { ...baseRecord, byteSize: "18446744073709551616" },
      { ...baseRecord, byteSize: "9223372036854775808" },
      { ...baseRecord, modifiedAt: "not-a-date" },
      { ...baseRecord, modifiedAt: "2026-01-02T03:04:05.1234567890Z" },
      { ...baseRecord, modifiedAt: "2026-02-30T03:04:05Z" },
      { ...baseRecord, modifiedAt: "2026-99-99T99:99:99Z" },
      { ...baseRecord, modifiedAt: "2026-01-02T03:04:05+24:00" },
      { ...baseRecord, presence: "partial" },
    ]) {
      const { transport } = transportWith(() =>
        okEnvelope({
          rootId: "root-1",
          snapshotId: "snapshot-1",
          records: [record],
          nextCursor: null,
        }),
      );
      await expectCode(
        createNativeLibraryScanAdapter(transport).getLibraryPage({
          rootId: "root-1",
          limit: 4,
          cursor: null,
        }),
        "internal",
      );
    }
  });

  it("accepts maximum decimal numerics and nanosecond fractions", async () => {
    const { transport } = transportWith(() =>
      okEnvelope({
        rootId: "root-1",
        snapshotId: "snapshot-1",
        records: [
          {
            ...baseRecord,
            byteSize: "9223372036854775807",
            modifiedAt: "2026-01-02T03:04:05.123456789Z",
          },
        ],
        nextCursor: null,
      }),
    );
    const page = await createNativeLibraryScanAdapter(transport).getLibraryPage(
      { rootId: "root-1", limit: 4, cursor: null },
    );
    expect(page.records[0]?.byteSize).toBe("9223372036854775807");
    expect(page.records[0]?.modifiedAt).toBe("2026-01-02T03:04:05.123456789Z");
    expect(page.snapshotId).toBe("snapshot-1");
  });
});

describe("native envelope hardening", () => {
  it("maps invalid_request and unknown codes to internal", async () => {
    for (const envelope of [
      errorEnvelope("invalid_request", "The request was not valid.", false),
      errorEnvelope("future_error", "C:\\private.flp", true),
      { status: "ok", correlationId, data: {} },
      { status: "ok", schemaVersion: 2, correlationId, data: {} },
      {
        status: "error",
        schemaVersion: 1,
        correlationId,
        error: {
          code: "unavailable",
          message: "wrong message",
          retryable: true,
        },
      },
      {
        status: "error",
        schemaVersion: 1,
        correlationId,
        error: {
          code: "conflict",
          message:
            "The request could not be completed because its state changed.",
          retryable: false,
        },
      },
    ]) {
      const { transport } = transportWith(() => envelope);
      await expectCode(
        createNativeLibraryScanAdapter(transport).listScanStatuses(),
        "internal",
      );
    }
  });

  it("maps transport failures to recoverable unavailable", async () => {
    const { transport } = transportWith(() => {
      throw new Error("Bearer secret C:\\private.flp");
    });
    const error = await createNativeLibraryScanAdapter(transport)
      .listScanStatuses()
      .catch((failure: unknown) => failure);
    expect(error).toBeInstanceOf(LibraryAdapterError);
    expect((error as LibraryAdapterError).code).toBe("unavailable");
  });

  it("parses the closed outcome unions strictly", () => {
    expect(() =>
      parseScanStartResult({
        rootId: "root-1",
        jobId: "job-1",
        runId: null,
        outcome: "already_failed",
      }),
    ).toThrowError(LibraryAdapterError);
    expect(() =>
      parseCancelScanResult({
        rootId: "root-1",
        jobId: "job-1",
        runId: null,
        outcome: "queued",
      }),
    ).toThrowError(LibraryAdapterError);
    expect(() =>
      parseScanStatus({ ...baseStatus, state: "queued", runId: "run-1" }),
    ).toThrowError(LibraryAdapterError);
  });
});

describe("native scan-status-changed subscription", () => {
  it("subscribes to the typed event and unsubscribes safely", () => {
    const handlers = new Map<string, () => void>();
    const unlisten = vi.fn();
    const { transport, listen } = transportWith(
      () => okEnvelope([]),
      (event: string, handler: () => void) => {
        handlers.set(event, handler);
        return unlisten;
      },
    );
    const adapter = createNativeLibraryScanAdapter(transport);
    const listener = vi.fn();
    const stateChange = vi.fn();
    const unsubscribe = adapter.subscribe(listener, stateChange);
    expect(listen).toHaveBeenCalledExactlyOnceWith(
      SCAN_STATUS_CHANGED_EVENT,
      expect.any(Function),
    );
    expect(stateChange).toHaveBeenCalledExactlyOnceWith("attached");
    handlers.get(SCAN_STATUS_CHANGED_EVENT)?.();
    expect(listener).toHaveBeenCalledTimes(1);
    unsubscribe();
    expect(unlisten).toHaveBeenCalledOnce();
    handlers.get(SCAN_STATUS_CHANGED_EVENT)?.();
    expect(listener).toHaveBeenCalledTimes(1);
  });

  it("handles async listen and dispose-before-resolve", async () => {
    let resolveListen!: (unlisten: () => void) => void;
    const gate = new Promise<() => void>((resolve) => {
      resolveListen = resolve;
    });
    const unlisten = vi.fn();
    const { transport } = transportWith(
      () => okEnvelope([]),
      () => gate,
    );
    const adapter = createNativeLibraryScanAdapter(transport);
    const unsubscribe = adapter.subscribe(vi.fn());
    unsubscribe();
    resolveListen(unlisten);
    await gate;
    await Promise.resolve();
    expect(unlisten).toHaveBeenCalledOnce();
  });

  it("survives a listen failure without throwing", () => {
    const { transport } = transportWith(
      () => okEnvelope([]),
      () => {
        throw new Error("listen failed");
      },
    );
    const adapter = createNativeLibraryScanAdapter(transport);
    const stateChange = vi.fn();
    expect(() => adapter.subscribe(vi.fn(), stateChange)).not.toThrow();
    expect(stateChange).toHaveBeenCalledExactlyOnceWith("unavailable");
  });

  it("reports an asynchronous registration rejection", async () => {
    const { transport } = transportWith(
      () => okEnvelope([]),
      () => Promise.reject(new Error("listen rejected")),
    );
    const stateChange = vi.fn();
    const unsubscribe = createNativeLibraryScanAdapter(transport).subscribe(
      vi.fn(),
      stateChange,
    );
    await Promise.resolve();
    expect(stateChange).toHaveBeenCalledExactlyOnceWith("unavailable");
    unsubscribe();
  });
});

describe("native console-state seam", () => {
  it("reports an enabled build with the exact typed request", async () => {
    const { transport, invoke } = transportWith(() =>
      okEnvelope({ enabled: true, runtimeAvailable: true }),
    );
    const adapter = createNativeLibraryScanAdapter(transport);
    await expect(adapter.getConsoleState()).resolves.toEqual({
      enabled: true,
      runtimeAvailable: true,
    });
    expect(invoke).toHaveBeenCalledExactlyOnceWith(
      GET_SCAN_CONSOLE_STATE_COMMAND,
      {
        request: { schemaVersion: 1 },
      },
    );
  });

  it("reports a feature-disabled build verbatim", async () => {
    const { transport } = transportWith(() =>
      okEnvelope({ enabled: false, runtimeAvailable: false }),
    );
    await expect(
      createNativeLibraryScanAdapter(transport).getConsoleState(),
    ).resolves.toEqual({ enabled: false, runtimeAvailable: false });
  });

  it("rejects a malformed console state instead of guessing", async () => {
    for (const data of [
      {},
      { enabled: "true" },
      { enabled: null },
      { enabled: false, runtimeAvailable: true },
      "enabled",
    ]) {
      const { transport } = transportWith(() => okEnvelope(data));
      await expectCode(
        createNativeLibraryScanAdapter(transport).getConsoleState(),
        "internal",
      );
    }
  });

  it("parses only the documented shape", () => {
    expect(
      parseScanConsoleState({ enabled: true, runtimeAvailable: true }),
    ).toEqual({ enabled: true, runtimeAvailable: true });
    expect(
      parseScanConsoleState({ enabled: false, runtimeAvailable: false }),
    ).toEqual({ enabled: false, runtimeAvailable: false });
    for (const value of [
      null,
      {},
      { enabled: 1 },
      { enabled: "yes", runtimeAvailable: true },
      { enabled: true, runtimeAvailable: null },
      [],
    ]) {
      expect(() => parseScanConsoleState(value)).toThrow(LibraryAdapterError);
    }
  });

  it("surfaces the stable unavailable error from the probe", async () => {
    const { transport } = transportWith(() =>
      errorEnvelope(
        "unavailable",
        "The requested service is temporarily unavailable.",
        true,
      ),
    );
    await expectCode(
      createNativeLibraryScanAdapter(transport).getConsoleState(),
      "unavailable",
    );
  });
});

describe("native project open actions", () => {
  it("invokes both commands with identity and fingerprint only", async () => {
    const fl = transportWith(() => okEnvelope({ action: "flStudio" }));
    await expect(
      createNativeLibraryScanAdapter(fl.transport).openInFlStudio?.(baseRecord),
    ).resolves.toEqual({ action: "flStudio" });
    expect(fl.invoke).toHaveBeenCalledWith(OPEN_IN_FL_STUDIO_COMMAND, {
      request: {
        schemaVersion: 1,
        rootId: "root-1",
        locationId: "location-1",
        expectedByteSize: baseRecord.byteSize,
        expectedModifiedAt: baseRecord.modifiedAt,
      },
    });

    const folder = transportWith(() =>
      okEnvelope({ action: "containingFolder" }),
    );
    await expect(
      createNativeLibraryScanAdapter(folder.transport).openContainingFolder?.(
        baseRecord,
      ),
    ).resolves.toEqual({ action: "containingFolder" });
    expect(folder.invoke).toHaveBeenCalledWith(OPEN_CONTAINING_FOLDER_COMMAND, {
      request: {
        schemaVersion: 1,
        rootId: "root-1",
        locationId: "location-1",
        expectedByteSize: baseRecord.byteSize,
        expectedModifiedAt: baseRecord.modifiedAt,
      },
    });
  });

  it("surfaces typed not_found, unsupported, and access_denied errors", async () => {
    for (const [code, message, retryable] of [
      ["not_found", "The requested item is no longer available.", false],
      [
        "unsupported",
        "The requested operation is not supported for this location.",
        false,
      ],
      ["access_denied", "The requested location could not be accessed.", false],
    ] as const) {
      const { transport } = transportWith(() =>
        errorEnvelope(code, message, retryable),
      );
      await expectCode(
        createNativeLibraryScanAdapter(transport).openInFlStudio!(baseRecord),
        code,
      );
    }
  });

  it("discovers versions and opens only the selected opaque version id", async () => {
    const versions = {
      versions: [
        { id: "fls-0000000000000001", name: "FL Studio 2026" },
        { id: "fls-0000000000000002", name: "FL Studio 2025" },
      ],
      lastSelectedVersionId: "fls-0000000000000002",
    };
    const list = transportWith(() => okEnvelope(versions));
    const adapter = createNativeLibraryScanAdapter(list.transport);
    await expect(adapter.getFlStudioVersions()).resolves.toEqual(versions);
    expect(list.invoke).toHaveBeenCalledWith(GET_FL_STUDIO_VERSIONS_COMMAND, {
      request: { schemaVersion: 1 },
    });

    const open = transportWith(() => okEnvelope({ action: "flStudio" }));
    await expect(
      createNativeLibraryScanAdapter(open.transport).openInFlStudioVersion(
        baseRecord,
        "fls-0000000000000002",
      ),
    ).resolves.toEqual({ action: "flStudio" });
    expect(open.invoke).toHaveBeenCalledWith(OPEN_IN_FL_STUDIO_COMMAND, {
      request: {
        schemaVersion: 1,
        rootId: "root-1",
        locationId: "location-1",
        expectedByteSize: baseRecord.byteSize,
        expectedModifiedAt: baseRecord.modifiedAt,
        versionId: "fls-0000000000000002",
      },
    });
    await expect(
      createNativeLibraryScanAdapter(open.transport).openInFlStudioVersion(
        baseRecord,
        "C:\\Program Files\\FL64.exe",
      ),
    ).rejects.toMatchObject({ code: "internal" });
  });

  it("rejects version lists that expose paths, duplicate ids, or invalid selection ids", () => {
    const valid = {
      versions: [{ id: "fls-0000000000000001", name: "FL Studio 2026" }],
      lastSelectedVersionId: null,
    };
    expect(parseFlStudioVersionList(valid)).toEqual(valid);
    const firstVersion = valid.versions[0];
    if (firstVersion === undefined) {
      throw new Error("the valid version-list fixture must contain a version");
    }
    for (const malformed of [
      { ...valid, executable: "C:\\Program Files\\FL64.exe" },
      {
        ...valid,
        versions: [
          firstVersion,
          { id: firstVersion.id, name: "FL Studio duplicate" },
        ],
      },
      { ...valid, lastSelectedVersionId: "C:\\Program Files\\FL64.exe" },
      { ...valid, versions: [{ ...firstVersion, path: "C:\\FL64.exe" }] },
    ]) {
      expect(() => parseFlStudioVersionList(malformed)).toThrow(
        LibraryAdapterError,
      );
    }
  });

  it("rejects malformed or mismatched success data as internal", async () => {
    for (const data of [
      null,
      {},
      { action: "containingFolder" },
      { action: "flStudio", path: "C:\\Private\\project.flp" },
      { action: "other" },
    ]) {
      expect(() => parseProjectOpenActionResult(data, "flStudio")).toThrow(
        LibraryAdapterError,
      );
      const { transport } = transportWith(() => okEnvelope(data));
      await expectCode(
        createNativeLibraryScanAdapter(transport).openInFlStudio!(baseRecord),
        "internal",
      );
    }
    expect(
      parseProjectOpenActionResult({ action: "flStudio" }, "flStudio"),
    ).toEqual({
      action: "flStudio",
    });
  });
});
