import assert from "node:assert/strict";
import { runInNewContext } from "node:vm";
import test from "node:test";
import { preparePlaybackProject } from "../scripts/lib/installed-playback-setup.mjs";

const directory = String.raw`C:\isolated\Playback Fixture`;
const fingerprint = "a".repeat(64);

// Exercise the same serialized function and command envelopes used by CDP.
// The stub only models the existing desktop command transport.
function fixture(overrides = {}) {
  const calls = [];
  const root = {
    id: "root-1",
    canonicalPath: directory,
    displayName: "Playback Fixture",
    mode: "localNtfs",
    enabled: true,
    availability: "available",
    mediaReadGranted: false,
    mediaReadGrantedAtMs: null,
    ...overrides.root,
  };
  let roots = overrides.existing ?? [];
  let polls = 0;
  const location = { hash: "" };
  const invoke = async (command, args) => {
    calls.push([command, args.request]);
    assert.equal(args.request.schemaVersion, 1);
    const request = args.request;
    let data;
    switch (command) {
      case "get_app_health":
        data = {
          status: "ok",
          runtime: "desktop",
          mediaPlaybackAvailable: true,
          ...overrides.health,
        };
        break;
      case "list_scan_roots":
        data = roots;
        break;
      case "add_scan_root":
        assert.equal(request.path, directory);
        assert.equal(request.mode, "localNtfs");
        assert.equal(request.displayName, "Playback Fixture");
        roots = [root];
        data = root;
        break;
      case "scan_now":
        assert.equal(request.rootId, root.id);
        data = {
          rootId: root.id,
          jobId: "job-1",
          runId: null,
          outcome: "queued",
        };
        break;
      case "list_scan_statuses": {
        polls++;
        const state =
          overrides.scanState ?? (polls === 1 ? "running" : "completed");
        const replacement = overrides.replacement && state === "completed";
        const jobId = replacement ? "job-2" : "job-1";
        const runId = replacement ? "run-2" : "run-1";
        const status = {
          root,
          jobId,
          runId,
          state,
          errorCode: null,
          lastSuccessfulScanAt:
            state === "completed" ? "2026-12-31T12:00:00Z" : null,
          lastFinishedAttempt:
            state === "completed"
              ? {
                  jobId,
                  runId,
                  state,
                  errorCode: null,
                  finishedAt: "2026-12-31T12:00:00Z",
                }
              : null,
        };
        data = [overrides.scanStatus ? overrides.scanStatus(status) : status];
        break;
      }
      case "get_library_page":
        assert.equal(request.rootId, root.id);
        assert.equal(request.cursor, null);
        assert.equal(request.snapshotId, null);
        data = {
          rootId: root.id,
          snapshotId: "snapshot-1",
          nextCursor: null,
          records:
            overrides.noPublishedProject === true
              ? []
              : [
                  {
                    rootId: root.id,
                    projectFileId: "project-1",
                    fileName: "Phase8.flp",
                    presence: "present",
                  },
                ],
        };
        break;
      case "enumerate_exports":
        assert.equal(request.rootId, root.id);
        data = { rootId: root.id, outcome: "complete", authoritative: true };
        break;
      case "list_export_candidates":
        assert.equal(request.rootId, root.id);
        data = {
          rootId: root.id,
          page: {
            hasMore: false,
            nextCursor: null,
            items: [
              {
                exportedAudioId: "audio-1",
                displayFilename: "Phase8.wav",
                format: "wav",
                presence: "present",
                ambiguousHardlink: false,
                fingerprint,
              },
            ],
          },
        };
        break;
      case "associate_export_manually":
        assert.equal(request.projectFileId, "project-1");
        assert.equal(request.exportedAudioId, "audio-1");
        assert.equal(request.expectedFingerprint, fingerprint);
        data = {
          association: {
            id: "association-1",
            projectFileId: "project-1",
            exportedAudioId: "audio-1",
            fingerprint,
            state: "confirmed",
            playbackGate: "confirmed_current",
          },
        };
        break;
      default:
        throw new Error("Unexpected command");
    }
    if (overrides.failCommand === command)
      throw new Error("private native diagnostic");
    return {
      schemaVersion: 1,
      correlationId: "correlation_" + "0".repeat(32),
      status: "ok",
      data,
    };
  };
  const run = (path = directory) =>
    runInNewContext("(" + preparePlaybackProject.toString() + ")", {
      window: { __TAURI_INTERNALS__: { invoke }, location },
      // Accelerate polling while preserving the invocation deadline.
      setTimeout: (callback, ms) => setTimeout(callback, ms === 500 ? 0 : ms),
      clearTimeout,
    })(path);
  return { calls, location, run };
}

test("prepares the isolated project with the real command shapes and no permission or playback", async () => {
  const app = fixture();
  assert.equal(await app.run(), true);
  assert.equal(app.location.hash, "/project/project-1");
  assert.deepEqual(
    app.calls.map(([command]) => command),
    [
      "get_app_health",
      "list_scan_roots",
      "add_scan_root",
      "scan_now",
      "list_scan_statuses",
      "list_scan_statuses",
      "get_library_page",
      "enumerate_exports",
      "list_export_candidates",
      "associate_export_manually",
      "list_scan_roots",
    ],
  );
  assert.ok(
    !app.calls.some(([command]) => /grant|playback_session/.test(command)),
  );
});

test("refuses an untrusted path before making any command", async () => {
  for (const path of [
    "C:relative",
    String.raw`C:\other\..\Playback Fixture`,
    String.raw`\\server\Playback Fixture`,
    String.raw`C:\unrelated`,
  ]) {
    const app = fixture();
    await assert.rejects(app.run(path), { message: "fixture-path" });
    assert.deepEqual(app.calls, []);
    assert.equal(app.location.hash, "");
  }
});

test("refuses disabled playback and existing roots without making changes", async () => {
  const disabled = fixture({ health: { mediaPlaybackAvailable: false } });
  await assert.rejects(disabled.run(), { message: "desktop-health" });
  assert.deepEqual(
    disabled.calls.map(([command]) => command),
    ["get_app_health"],
  );
  const existing = fixture({ existing: [{ id: "old-root" }] });
  await assert.rejects(existing.run(), { message: "empty-roots" });
  assert.deepEqual(
    existing.calls.map(([command]) => command),
    ["get_app_health", "list_scan_roots"],
  );
  assert.equal(existing.location.hash, "");
});

test("refuses an unexpected grant and reports only fixed stages on native errors", async () => {
  const granted = fixture({
    root: { mediaReadGranted: true, mediaReadGrantedAtMs: 1 },
  });
  await assert.rejects(granted.run(), { message: "add-root" });
  assert.ok(!granted.calls.some(([command]) => command === "scan_now"));
  const failed = fixture({ failCommand: "enumerate_exports" });
  await assert.rejects(failed.run(), { message: "enumerate-audio" });
  assert.equal(failed.location.hash, "");
});

test("accepts a successful published scan that replaces the manual job", async () => {
  const app = fixture({ replacement: true });
  assert.equal(await app.run(), true);
  assert.equal(app.location.hash, "/project/project-1");
  assert.equal(
    app.calls.filter(([command]) => command === "list_scan_statuses").length,
    2,
  );
});

test("refuses an unverified replacement scan before reading the library", async () => {
  const cases = [
    (status) => ({ ...status, jobId: null }),
    (status) => ({ ...status, runId: null }),
    (status) => ({ ...status, errorCode: "internal" }),
    (status) => ({ ...status, errorCode: undefined }),
    (status) => ({ ...status, lastFinishedAttempt: null }),
    ...[
      { jobId: "other-job" },
      { runId: "other-run" },
      { state: "failed" },
      { errorCode: "internal" },
      { errorCode: undefined },
    ].map((change) => (status) => ({
      ...status,
      lastFinishedAttempt: { ...status.lastFinishedAttempt, ...change },
    })),
    ...[null, undefined, "", "  "].map((lastSuccessfulScanAt) => (status) => ({
      ...status,
      lastSuccessfulScanAt,
    })),
  ];
  for (const scanStatus of cases) {
    const app = fixture({
      replacement: true,
      scanState: "completed",
      scanStatus,
    });
    await assert.rejects(app.run(), { message: "scan-completion" });
    assert.ok(!app.calls.some(([command]) => command === "get_library_page"));
    assert.equal(app.location.hash, "");
  }
});

test("requires the fixture project in the published library", async () => {
  const app = fixture({ replacement: true, noPublishedProject: true });
  await assert.rejects(app.run(), { message: "library-publish" });
  assert.ok(!app.calls.some(([command]) => command === "enumerate_exports"));
  assert.equal(app.location.hash, "");
});

test("stops on terminal scan failure and bounds a scan that never completes", async () => {
  for (const state of ["failed", "cancelled", "interrupted", "running"]) {
    const app = fixture({ scanState: state });
    await assert.rejects(app.run(), {
      message: state === "running" ? "scan-wait" : "scan-failed",
    });
    const polls = app.calls.filter(
      ([command]) => command === "list_scan_statuses",
    );
    assert.equal(polls.length, state === "running" ? 120 : 1);
    assert.ok(!app.calls.some(([command]) => command === "enumerate_exports"));
  }
});
