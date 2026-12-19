import { describe, expect, it } from "vitest";
import type { ScanRoot } from "../platform/contracts";
import { LibraryAdapterError } from "./contracts";
import type { PublishedFileLocation } from "./contracts";
import { createFakeLibraryScanAdapter } from "./fake";
import type {
  InventoryArtifact,
  InventoryClass,
  InventoryRoot,
} from "./installedPlugins";

const rootA: ScanRoot = {
  id: "root-a",
  displayName: "Projects",
  canonicalPath: "C:\\Synthetic\\Music\\Projects",
  mode: "localNtfs",
  enabled: true,
  availability: "available",
  lastErrorCode: null,
  mediaReadGranted: false,
  mediaReadGrantedAtMs: null,
};

describe("fake installed inventory", () => {
  const artifacts: InventoryArtifact[] = Array.from(
    { length: 125 },
    (_, index) => ({
      id: `artifact_${index}`,
      format: "vst3",
      artifactKind: "bundle",
      displayLabel: `Synthetic ${index}`,
      verification: "metadata_backed",
      metadataStatus: "valid",
      presence: index === 124 ? "missing" : "present",
      vendor: null,
      version: null,
      kind: "effect",
      classCount: 1,
      sharedVst3Class: index === 0 || index === 100,
    }),
  );
  const classes: InventoryClass[] = Array.from({ length: 105 }, (_, index) => ({
    id: `class_${index}`,
    artifactId: "artifact_0",
    format: "vst3",
    displayName: `Class ${index}`,
    vendor: null,
    version: null,
    category: "Audio Module Class",
    subCategories: [],
    kind: "effect",
    metadataSource: "resources",
    inventoryVersion: 1,
    normalizationVersion: 1,
    sharedVst3Class: true,
  }));
  const folder: InventoryRoot = {
    id: "folder_1",
    sourceKind: "user-folder",
    displayLabel: "Synthetic",
    active: true,
    lastOutcome: null,
  };

  it("does not discover on read, filters before native-sized paging, and pages classes independently", async () => {
    const fake = createFakeLibraryScanAdapter({
      inventoryArtifacts: artifacts,
      inventoryClasses: classes,
    });
    const first = await fake.getInstalledPlugins!({ presence: "present" });
    expect(fake.calls.inventoryRefreshes).toBe(0);
    expect(first.artifacts?.items).toHaveLength(100);
    const cursor = first.artifacts?.nextCursor;
    expect(cursor).toBeTruthy();
    const second = await fake.getInstalledPlugins!({
      presence: "present",
      cursor: cursor!,
    });
    expect(second.artifacts?.items).toHaveLength(24);
    expect(first.artifacts?.items[0]?.sharedVst3Class).toBe(true);
    expect(second.artifacts?.items[0]?.sharedVst3Class).toBe(true);
    expect(
      (await fake.getInstalledPlugins!({ presence: "missing" })).artifacts
        ?.items,
    ).toHaveLength(1);
    const classFirst = await fake.getInstalledPlugins!({
      artifactId: "artifact_0",
    });
    expect(classFirst.classes?.items).toHaveLength(100);
    const classSecond = await fake.getInstalledPlugins!({
      artifactId: "artifact_0",
      cursor: classFirst.classes!.nextCursor!,
    });
    expect(classSecond.classes?.items).toHaveLength(5);
    await expect(
      fake.getInstalledPlugins!({ presence: "missing", cursor: cursor! }),
    ).rejects.toMatchObject({ code: "invalid_cursor" });
  });

  it("models picker cancellation, folder changes, clear and late refresh fencing", async () => {
    const fake = createFakeLibraryScanAdapter({
      inventoryArtifacts: artifacts,
      inventoryPickerResult: folder,
    });
    const first = await fake.getInstalledPlugins!({});
    const active = await fake.refreshInstalledPlugins!();
    await expect(fake.refreshInstalledPlugins!()).rejects.toMatchObject({
      code: "unavailable",
    });
    expect((await fake.addPluginSearchFolder!()).status).toBe("added");
    fake.completeInventoryRefresh();
    expect((await fake.getInstalledPlugins!({})).latestRefresh).toBeNull();
    await expect(
      fake.getInstalledPlugins!({ cursor: first.artifacts!.nextCursor! }),
    ).rejects.toMatchObject({ code: "stale_cursor" });
    const next = await fake.refreshInstalledPlugins!();
    await expect(
      fake.cancelInstalledPlugins!(active.requestId),
    ).rejects.toMatchObject({ code: "not_found" });
    await fake.cancelInstalledPlugins!(next.requestId);
    fake.completeInventoryRefresh();
    expect((await fake.getInstalledPlugins!({})).latestRefresh?.outcome).toBe(
      "cancelled",
    );
    await fake.refreshInstalledPlugins!();
    await fake.clearInstalledPlugins!();
    fake.completeInventoryRefresh();
    const cleared = await fake.getInstalledPlugins!({});
    expect(cleared.latestRefresh).toBeNull();
    expect(cleared.artifacts?.items).toHaveLength(0);
    expect(cleared.roots).toEqual([folder]);
    await fake.removePluginSearchFolder!(folder.id);
    expect((await fake.getInstalledPlugins!({})).roots).toEqual([]);
    expect(
      (await createFakeLibraryScanAdapter().addPluginSearchFolder!()).status,
    ).toBe("cancelled");
  });

  it("models the disabled feature for every command", async () => {
    const fake = createFakeLibraryScanAdapter({ inventoryDisabled: true });
    for (const request of [
      fake.getInstalledPlugins!({}),
      fake.refreshInstalledPlugins!(),
      fake.cancelInstalledPlugins!("request_1"),
      fake.clearInstalledPlugins!(),
      fake.addPluginSearchFolder!(),
      fake.removePluginSearchFolder!("root_1"),
    ]) {
      await expect(request).rejects.toMatchObject({ code: "unavailable" });
    }
  });
});

const rootB: ScanRoot = {
  id: "root-b",
  displayName: "Projects",
  canonicalPath: "D:\\Synthetic\\Archive\\Projects",
  mode: "localNtfs",
  enabled: true,
  availability: "available",
  lastErrorCode: null,
  mediaReadGranted: false,
  mediaReadGrantedAtMs: null,
};

const makeRecord = (
  root: ScanRoot,
  locationId: string,
  relativePath: string,
): PublishedFileLocation => ({
  locationId,
  rootId: root.id,
  rootDisplayName: root.displayName,
  rootCanonicalPath: root.canonicalPath,
  fileName: `${locationId}.flp`,
  relativePath,
  byteSize: "1024",
  modifiedAt: "2026-01-02T03:04:05.123456789Z",
  presence: "present",
});

async function expectErrorCode(
  promise: Promise<unknown>,
  code: LibraryAdapterError["code"],
) {
  await expect(promise).rejects.toMatchObject({ code });
}

describe("fake per-root pages", () => {
  it("never mixes roots and paginates each root from cursor:null", async () => {
    const adapter = createFakeLibraryScanAdapter({
      roots: [rootA, rootB],
      pageLimit: 1,
      files: [
        makeRecord(rootA, "a-one", "One.flp"),
        makeRecord(rootA, "a-two", "Two.flp"),
        makeRecord(rootB, "b-one", "One.flp"),
      ],
    });

    const firstA = await adapter.getLibraryPage({
      rootId: rootA.id,
      limit: 1,
      cursor: null,
    });
    expect(firstA.rootId).toBe(rootA.id);
    expect(firstA.records.map((record) => record.locationId)).toEqual([
      "a-one",
    ]);
    expect(firstA.snapshotId.length).toBeGreaterThan(0);
    expect(firstA.nextCursor).not.toBeNull();

    const secondA = await adapter.getLibraryPage({
      rootId: rootA.id,
      limit: 1,
      cursor: firstA.nextCursor,
    });
    expect(secondA.records.map((record) => record.locationId)).toEqual([
      "a-two",
    ]);
    expect(secondA.snapshotId).toBe(firstA.snapshotId);
    expect(secondA.nextCursor).toBeNull();

    const firstB = await adapter.getLibraryPage({
      rootId: rootB.id,
      limit: 10,
      cursor: null,
    });
    expect(firstB.rootId).toBe(rootB.id);
    expect(firstB.records.map((record) => record.locationId)).toEqual([
      "b-one",
    ]);
    expect(firstB.snapshotId).not.toBe(firstA.snapshotId);
  });

  it("rejects a cursor from root A when querying root B as invalid_cursor", async () => {
    const adapter = createFakeLibraryScanAdapter({
      roots: [rootA, rootB],
      pageLimit: 1,
      files: [
        makeRecord(rootA, "a-one", "One.flp"),
        makeRecord(rootA, "a-two", "Two.flp"),
      ],
    });
    const firstA = await adapter.getLibraryPage({
      rootId: rootA.id,
      limit: 1,
      cursor: null,
    });
    expect(firstA.nextCursor).not.toBeNull();
    await expectErrorCode(
      adapter.getLibraryPage({
        rootId: rootB.id,
        limit: 1,
        cursor: firstA.nextCursor,
      }),
      "invalid_cursor",
    );
  });

  it("rejects malformed cursors as invalid_cursor", async () => {
    const adapter = createFakeLibraryScanAdapter({
      roots: [rootA],
      files: [makeRecord(rootA, "a-one", "One.flp")],
    });
    for (const cursor of ["bogus", "fake-page-2", "fake-cursor.!!!"]) {
      await expectErrorCode(
        adapter.getLibraryPage({ rootId: rootA.id, limit: 4, cursor }),
        "invalid_cursor",
      );
    }
  });

  it("returns stale_cursor after publication and a complete page from null", async () => {
    const adapter = createFakeLibraryScanAdapter({
      roots: [rootA],
      pageLimit: 1,
      files: [
        makeRecord(rootA, "a-one", "One.flp"),
        makeRecord(rootA, "a-two", "Two.flp"),
      ],
    });
    const first = await adapter.getLibraryPage({
      rootId: rootA.id,
      limit: 1,
      cursor: null,
    });
    expect(first.nextCursor).not.toBeNull();

    adapter.completeScan(rootA.id);

    await expectErrorCode(
      adapter.getLibraryPage({
        rootId: rootA.id,
        limit: 1,
        cursor: first.nextCursor,
      }),
      "stale_cursor",
    );
    const restarted = await adapter.getLibraryPage({
      rootId: rootA.id,
      limit: 1,
      cursor: null,
    });
    expect(restarted.snapshotId).not.toBe(first.snapshotId);
    expect(restarted.records.map((record) => record.locationId)).toEqual([
      "a-one",
    ]);
  });

  it("keeps another root's cursor valid after a sibling publication", async () => {
    const adapter = createFakeLibraryScanAdapter({
      roots: [rootA, rootB],
      pageLimit: 1,
      files: [
        makeRecord(rootA, "a-one", "One.flp"),
        makeRecord(rootB, "b-one", "One.flp"),
        makeRecord(rootB, "b-two", "Two.flp"),
      ],
    });
    const firstB = await adapter.getLibraryPage({
      rootId: rootB.id,
      limit: 1,
      cursor: null,
    });
    adapter.completeScan(rootA.id);
    const secondB = await adapter.getLibraryPage({
      rootId: rootB.id,
      limit: 1,
      cursor: firstB.nextCursor,
    });
    expect(secondB.records.map((record) => record.locationId)).toEqual([
      "b-two",
    ]);
    expect(secondB.snapshotId).toBe(firstB.snapshotId);
  });

  it("reports not_found for an untracked root", async () => {
    const adapter = createFakeLibraryScanAdapter({ roots: [rootA] });
    await expectErrorCode(
      adapter.getLibraryPage({
        rootId: "root-unknown",
        limit: 4,
        cursor: null,
      }),
      "not_found",
    );
  });

  it("keeps jobId with a null runId while queued", async () => {
    const adapter = createFakeLibraryScanAdapter({ roots: [rootA] });
    const started = await adapter.scanNow(rootA.id);
    expect(started.runId).toBeNull();
    const statuses = await adapter.listScanStatuses();
    expect(statuses[0]).toMatchObject({
      jobId: started.jobId,
      runId: null,
      state: "queued",
    });
  });

  it("keeps cancellation terminal and reserves retry for failed work", async () => {
    const adapter = createFakeLibraryScanAdapter({ roots: [rootA] });
    const first = await adapter.scanNow(rootA.id);
    await adapter.cancelScan(first.jobId);

    const cancelled = (await adapter.listScanStatuses())[0]!;
    expect(cancelled).toMatchObject({
      state: "cancelled",
      jobId: first.jobId,
      retryAvailable: false,
    });
    await expectErrorCode(adapter.retryScan(first.jobId), "conflict");

    const fresh = await adapter.scanNow(rootA.id);
    expect(fresh.jobId).not.toBe(first.jobId);
    expect(fresh.outcome).toBe("queued");

    adapter.advanceRun(rootA.id);
    adapter.failScan(rootA.id, "unavailable");
    const failed = (await adapter.listScanStatuses())[0]!;
    expect(failed.retryAvailable).toBe(true);
    await expect(adapter.retryScan(fresh.jobId)).resolves.toMatchObject({
      outcome: "queued",
      jobId: fresh.jobId,
    });
  });

  it("rejects status reads while a status error is set and recovers when cleared", async () => {
    const adapter = createFakeLibraryScanAdapter({ roots: [rootA] });
    await expect(adapter.listScanStatuses()).resolves.toHaveLength(1);

    adapter.setStatusError("unavailable");
    await expectErrorCode(adapter.listScanStatuses(), "unavailable");

    adapter.setStatusError(null);
    await expect(adapter.listScanStatuses()).resolves.toMatchObject([
      { state: "idle" },
    ]);
  });

  it("finishes a queued cancellation immediately but a running cancellation only when the worker finishes", async () => {
    const adapter = createFakeLibraryScanAdapter({
      roots: [rootA],
      twoPhaseCancel: true,
    });

    const queued = await adapter.scanNow(rootA.id);
    await expect(adapter.cancelScan(queued.jobId)).resolves.toMatchObject({
      outcome: "cancelled",
      runId: null,
    });
    expect((await adapter.listScanStatuses())[0]).toMatchObject({
      state: "cancelled",
      jobId: queued.jobId,
      retryAvailable: false,
    });

    const running = await adapter.scanNow(rootA.id);
    adapter.advanceRun(rootA.id);
    const runningCancel = await adapter.cancelScan(running.jobId);
    expect(runningCancel).toEqual({
      rootId: rootA.id,
      jobId: running.jobId,
      runId: "fake-run-1",
      outcome: "cancellation_requested",
    });
    expect((await adapter.listScanStatuses())[0]).toMatchObject({
      state: "running",
      cancellationRequested: true,
      retryAvailable: false,
    });

    adapter.finishCancelledScan(rootA.id);
    expect((await adapter.listScanStatuses())[0]).toMatchObject({
      state: "cancelled",
      cancellationRequested: true,
      errorCode: "cancelled",
      retryAvailable: false,
    });
    await expectErrorCode(adapter.retryScan(running.jobId), "conflict");

    // Finishing again after the terminal state changes nothing.
    adapter.finishCancelledScan(rootA.id);
    expect((await adapter.listScanStatuses())[0]).toMatchObject({
      state: "cancelled",
      errorCode: "cancelled",
    });
  });

  it("rejects explicit scans for disabled roots", async () => {
    const adapter = createFakeLibraryScanAdapter({
      roots: [{ ...rootA, enabled: false }],
    });
    await expectErrorCode(adapter.scanNow(rootA.id), "conflict");
  });
});
