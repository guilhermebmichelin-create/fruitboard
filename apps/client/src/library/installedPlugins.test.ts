import { describe, expect, it } from "vitest";
import {
  isInventoryCursor,
  isInventoryId,
  INVENTORY_SOURCE_KINDS,
  inventoryQueryArguments,
  parseInventoryArtifact,
  parseInventoryCancellation,
  parseInventoryClear,
  parseInventoryFolderRemoval,
  parseInventoryRefreshStarted,
  parseInventoryFolderAdd,
  parseInventorySnapshot,
} from "./installedPlugins";

describe("installed inventory command payloads", () => {
  it("accepts only bounded opaque identifiers and cursors", () => {
    expect(isInventoryId("root_123-abc")).toBe(true);
    expect(isInventoryCursor("pi1|1|0123456789abcdef|present|vst3|id")).toBe(
      true,
    );
    for (const value of [
      "",
      "C:\\private",
      "../private",
      "id\0",
      "a".repeat(129),
    ])
      expect(isInventoryId(value)).toBe(false);
    for (const value of [
      "",
      "C:\\private",
      "../private",
      "a".repeat(257),
      "pi1|01|0123456789abcdef|present|vst3|id",
    ])
      expect(isInventoryCursor(value)).toBe(false);
  });

  it("checks the complete refresh response", () => {
    const value = {
      requestId: "request_1",
      generation: 1,
      status: "started",
      startedAtMs: 20,
    };
    expect(parseInventoryRefreshStarted(value)).toEqual(value);
    for (const invalid of [
      { ...value, status: "running" },
      { ...value, generation: -1 },
      { ...value, startedAtMs: Number.MAX_SAFE_INTEGER + 1 },
      { ...value, path: "C:\\private" },
      { ...value, requestId: "../private" },
    ])
      expect(() => parseInventoryRefreshStarted(invalid)).toThrow();
  });

  it("accepts bounded artifact metadata and rejects private or inconsistent fields", () => {
    const artifact = {
      id: "artifact_1",
      format: "vst2",
      artifactKind: "file",
      displayLabel: "Synthetic",
      verification: "filename_only",
      metadataStatus: "not_applicable",
      presence: "present",
      vendor: null,
      version: null,
      kind: "unknown",
      classCount: 0,
      sharedVst3Class: false,
    };
    expect(parseInventoryArtifact(artifact).displayLabel).toBe("Synthetic");
    for (const invalid of [
      { ...artifact, path: "C:\\private" },
      { ...artifact, id: "../private" },
      { ...artifact, vendor: "unproven" },
      { ...artifact, classCount: 257 },
      { ...artifact, sharedVst3Class: true },
      { ...artifact, displayLabel: "a".repeat(129) },
    ])
      expect(() => parseInventoryArtifact(invalid)).toThrow();
  });

  it("rejects stale identities and unexpected fields", () => {
    expect(
      parseInventoryCancellation(
        { requestId: "req_1", status: "cancelling" },
        "req_1",
      ).status,
    ).toBe("cancelling");
    expect(() =>
      parseInventoryCancellation(
        { requestId: "req_2", status: "cancelling" },
        "req_1",
      ),
    ).toThrow();
    expect(() =>
      parseInventoryCancellation(
        { requestId: "req_1", status: "cancelling", path: "private" },
        "req_1",
      ),
    ).toThrow();
    expect(
      parseInventoryFolderRemoval({ rootId: "root_1", removed: true }, "root_1")
        .removed,
    ).toBe(true);
    expect(() =>
      parseInventoryFolderRemoval(
        { rootId: "root_2", removed: true },
        "root_1",
      ),
    ).toThrow();
    expect(
      parseInventoryClear({ cleared: true, generation: 3 }).generation,
    ).toBe(3);
    expect(() =>
      parseInventoryClear({ cleared: true, generation: -1 }),
    ).toThrow();
  });
});

describe("inventory snapshot decoding", () => {
  const artifact = {
    id: "artifact_1",
    format: "vst3",
    artifactKind: "bundle",
    displayLabel: "<script>\u202e",
    verification: "metadata_backed",
    metadataStatus: "valid",
    presence: "present",
    vendor: "Vendor\u0001",
    version: "1",
    kind: "effect",
    classCount: 1,
    sharedVst3Class: true,
  };
  const root = {
    id: "root_1",
    sourceKind: "user-folder",
    displayLabel: "Synthetic",
    active: true,
    lastOutcome: null,
  };
  const counts = {
    rootsSeen: 2,
    rootsScanned: 1,
    rootsMissing: 1,
    rootsDeduplicated: 0,
    visitedEntries: 10,
    candidateArtifacts: 1,
    declaredClasses: 1,
    totalPathUtf16: 123,
    elapsedMs: 20,
  };
  const latest = {
    id: "request_1",
    generation: 1,
    outcome: "complete",
    reasonCode: null,
    startedAtMs: 1,
    completedAtMs: 2,
    counts,
    budgetExceeded: false,
    inventoryVersion: 1,
    normalizationVersion: 1,
  };
  const page = {
    items: [artifact],
    hasMore: true,
    nextCursor: "pi1|2|0123456789abcdef|present|vst3|artifact_1",
  };
  const snapshot = {
    generation: 2,
    activeRefresh: null,
    latestRefresh: latest,
    sourceKinds: [...INVENTORY_SOURCE_KINDS],
    roots: [root],
    artifacts: page,
    classes: null,
  };
  const item = {
    id: "class_1",
    artifactId: "artifact_1",
    format: "vst3",
    displayName: "Class",
    vendor: null,
    version: null,
    category: "Audio Module Class",
    subCategories: ["Fx"],
    kind: "effect",
    metadataSource: "resources",
    inventoryVersion: 1,
    normalizationVersion: 1,
    sharedVst3Class: true,
  };

  it("preserves untrusted display text as data and decodes independent page shapes", () => {
    expect(
      parseInventorySnapshot(snapshot, {}).artifacts?.items[0]?.displayLabel,
    ).toBe(artifact.displayLabel);
    const classPage = {
      ...snapshot,
      artifacts: null,
      classes: { items: [item], hasMore: false, nextCursor: null },
    };
    expect(
      parseInventorySnapshot(classPage, { artifactId: "artifact_1" }).classes
        ?.items[0]?.category,
    ).toBe("Audio Module Class");
    expect(() => parseInventorySnapshot(classPage, {})).toThrow();
    expect(() =>
      parseInventorySnapshot(
        {
          ...classPage,
          classes: {
            ...classPage.classes,
            items: [{ ...item, artifactId: "other" }],
          },
        },
        { artifactId: "artifact_1" },
      ),
    ).toThrow();
  });

  it("rejects unknown or private fields, bad relationships, and overlarge responses", () => {
    for (const invalid of [
      { ...snapshot, path: "C:\\secret" },
      { ...snapshot, roots: [{ ...root, path: "C:\\secret" }] },
      { ...snapshot, sourceKinds: ["unknown"] },
      { ...snapshot, generation: -1 },
      {
        ...snapshot,
        activeRefresh: {
          requestId: "../secret",
          generation: 1,
          startedAtMs: 0,
          cancellationRequested: false,
        },
      },
      { ...snapshot, latestRefresh: { ...latest, reasonCode: "time_limit" } },
      { ...snapshot, latestRefresh: { ...latest, completedAtMs: 0 } },
      {
        ...snapshot,
        latestRefresh: { ...latest, counts: { ...counts, rootsScanned: 3 } },
      },
      {
        ...snapshot,
        latestRefresh: { ...latest, counts: { ...counts, elapsedMs: -1 } },
      },
      {
        ...snapshot,
        artifacts: {
          ...page,
          nextCursor: "pi1|3|0123456789abcdef|present|vst3|artifact_1",
        },
      },
      {
        ...snapshot,
        artifacts: {
          ...page,
          nextCursor: "pi1|2|0123456789abcdef|present|vst3|wrong",
        },
      },
      { ...snapshot, artifacts: { ...page, hasMore: false } },
      {
        ...snapshot,
        artifacts: {
          ...page,
          items: Array.from({ length: 101 }, () => artifact),
        },
      },
      { ...snapshot, artifacts: { ...page, items: [artifact, artifact] } },
      { ...snapshot, roots: Array.from({ length: 65 }, () => root) },
      { ...snapshot, extra: "x".repeat(1024 * 1024) },
    ])
      expect(() => parseInventorySnapshot(invalid, {})).toThrow();
    expect(() =>
      parseInventorySnapshot(snapshot, { format: "clap" }),
    ).toThrow();
  });

  it("requires bounded native queries and picker-only folder responses", () => {
    expect(inventoryQueryArguments({ format: "vst3" })).toEqual({
      pageSize: 100,
      format: "vst3",
    });
    expect(inventoryQueryArguments({ artifactId: "artifact_1" })).toEqual({
      pageSize: 100,
      artifactId: "artifact_1",
    });
    expect(() =>
      inventoryQueryArguments({ artifactId: "artifact_1", format: "vst3" }),
    ).toThrow();
    expect(() => inventoryQueryArguments({ cursor: "../private" })).toThrow();
    expect(() =>
      inventoryQueryArguments({ artifactId: "../private" }),
    ).toThrow();
    expect(() =>
      inventoryQueryArguments({ path: "C:\\private" } as never),
    ).toThrow();
    expect(
      parseInventoryFolderAdd({ status: "cancelled", root: null }),
    ).toEqual({ status: "cancelled", root: null });
    expect(parseInventoryFolderAdd({ status: "added", root })).toEqual({
      status: "added",
      root,
    });
    expect(() =>
      parseInventoryFolderAdd({
        status: "added",
        root: { ...root, path: "secret" },
      }),
    ).toThrow();
  });
});
