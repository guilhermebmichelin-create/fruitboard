import assert from "node:assert/strict";
import test from "node:test";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
import {
  ownedTarget,
  installedExpression,
} from "../scripts/lib/installed-playback-transport.mjs";
import {
  checkPlaybackAuthority,
  checkMediaNavigation,
} from "../scripts/lib/installed-playback-authority.mjs";
import { runProbe } from "../scripts/probe-installed-playback.mjs";

const port = 47100;
const page = {
  type: "page",
  url: "http://tauri.localhost/#/home",
  webSocketDebuggerUrl: "ws://localhost:47100/devtools/page/AB1234",
};
test("only one packaged target on the owned loopback port is eligible", () => {
  assert.equal(
    ownedTarget([page], port)[0].webSocketDebuggerUrl,
    "ws://127.0.0.1:47100/devtools/page/AB1234",
  );
  assert.deepEqual(ownedTarget([page, page], port), []);
  for (const invalid of [
    { url: "http://tauri.localhost.invalid/" },
    { url: "http://user@tauri.localhost/" },
    { type: "worker" },
    { webSocketDebuggerUrl: "ws://example.com:47100/devtools/page/AB" },
    { webSocketDebuggerUrl: "ws://localhost:100/devtools/page/AB" },
    { webSocketDebuggerUrl: "ws://localhost:47100/devtools/browser/AB" },
  ]) {
    assert.deepEqual(ownedTarget([{ ...page, ...invalid }], port), []);
  }
});

test("embedded checks revalidate the app and return only booleans", async () => {
  const context = {
    window: { __TAURI_INTERNALS__: { invoke() {} } },
    location: { origin: "http://tauri.localhost", pathname: "/" },
  };
  for (const action of [
    () => {
      throw new Error("private");
    },
    () => ({ value: "private" }),
    () => false,
  ]) {
    assert.equal(
      await runInNewContext(installedExpression(action, null), context),
      false,
    );
  }
  const script = installedExpression((arg) => arg === "sample", "sample");
  assert.equal(await runInNewContext(script, context), true);
  context.location.origin = "https://different.invalid";
  assert.equal(await runInNewContext(script, context), false);
});

test("hosted playback config stays isolated and checks listener ownership", () => {
  const read = (file) =>
    readFileSync(new URL("../" + file, import.meta.url), "utf8");
  const runner = read("scripts/windows-playback-smoke.ps1");
  assert.match(
    runner,
    /\$env:GITHUB_ACTIONS -eq "true" -and \$env:RUNNER_ENVIRONMENT -eq "github-hosted"/,
  );
  assert.match(
    runner,
    /if \(\$hostedPlayback\) \{[^}]*\$configSource[\s\S]*?additionalBrowserArgs/,
  );
  assert.match(
    runner,
    /dataDirectory -NotePropertyValue "fruitboard-playback-\$runId"/,
  );
  assert.match(runner, /-LocalAddress "127\.0\.0\.1" -LocalPort \$Port/);
  assert.match(runner, /\$entry\.ParentProcessId -eq \$ApplicationPid/);
  assert.match(runner, /\$entry\.Name -ne "msedgewebview2\.exe"/);
  for (const name of ["tauri.conf.json", "tauri.package.conf.json"]) {
    assert.doesNotMatch(
      read("apps/desktop/src-tauri/" + name),
      /remote-debugging-port|additionalBrowserArgs/,
    );
  }
});

test("only fixed setup stage numbers can leave the WebView on failure", async () => {
  const context = {
    window: { __TAURI_INTERNALS__: { invoke() {} } },
    location: { origin: "http://tauri.localhost", pathname: "/" },
  };
  const fail = (message) => {
    throw new Error(message);
  };
  const run = (reason) =>
    runInNewContext(
      installedExpression(fail, reason, ["desktop-health", "start-scan"]),
      context,
    );
  assert.equal(await run("start-scan"), -2);
  assert.equal(await run("unexpected details"), false);
  const reports = [];
  await assert.rejects(
    runProbe({ evaluate: async () => -2 }, "fixture", (v) => reports.push(v)),
    /stage/,
  );
  assert.deepEqual(reports, ["prepare", "prepare-desktop-health"]);
});

test("probe demands a positive result at every stage and stops at failure", async () => {
  const calls = [];
  const app = {
    evaluate: async (_expression, limit, gesture) => {
      assert.equal(gesture, true);
      assert.ok(limit > 0);
      return calls.length !== 4;
    },
  };
  await assert.rejects(
    runProbe(app, "fixture", (s) => calls.push(s)),
    /stage/,
  );
  assert.deepEqual(calls, ["prepare", "permission", "play", "resume"]);
  calls.length = 0;
  await runProbe(
    { evaluate: async () => true },
    "fixture",
    (s) => calls.push(s),
    async (check) => {
      calls.push("move");
      await check();
      calls.push("restore");
    },
  );
  assert.deepEqual(calls, [
    "prepare",
    "permission",
    "play",
    "resume",
    "replay",
    "revoke",
    "denied",
    "move",
    "missing",
    "restore",
    "returned",
    "revoked",
    "navigation",
    "expired",
  ]);
});

test("probe expressions check the app origin and path before accessing the native bridge", async () => {
  const expressions = new Map();
  let stage;
  await runProbe(
    {
      evaluate: async (expression) => {
        expressions.set(stage, expression);
        return true;
      },
    },
    "fixture",
    (name) => (stage = name),
    async (check) => check(),
  );
  let bridgeAccesses = 0;
  const window = {
    get __TAURI_INTERNALS__() {
      bridgeAccesses++;
      return { invoke() {} };
    },
  };
  for (const location of [
    { origin: "http://tauri.localhost.invalid", pathname: "/" },
    { origin: "https://tauri.localhost", pathname: "/" },
    { origin: "http://tauri.localhost:1234", pathname: "/" },
    { origin: "http://tauri.localhost", pathname: "/other" },
  ]) {
    for (const expression of expressions.values()) {
      assert.equal(
        await runInNewContext(expression, { window, location }),
        false,
      );
    }
    assert.equal(bridgeAccesses, 0);
  }
  let navigationAttempts = 0;
  const location = {
    origin: "http://tauri.localhost",
    pathname: "/",
    hash: "#/project/project",
    href: "http://tauri.localhost/#/project/project",
    assign() {
      navigationAttempts++;
    },
  };
  for (const expression of expressions.values()) {
    assert.equal(
      await runInNewContext(expression, { window: {}, location }),
      false,
    );
  }
  const navigation = expressions.get("navigation");
  assert.ok(navigation);
  assert.equal(
    await runInNewContext(navigation, {
      window,
      location,
      document: {
        title: "Project · Fruitboard",
        getElementById: () => ({}),
      },
      setTimeout: (callback) => callback(),
    }),
    true,
  );
  assert.ok(bridgeAccesses > 0);
  assert.equal(navigationAttempts, 1);
});

// Chromium can reuse media metadata across different audio elements with the
// same URL and request mode, even when the response has no-store. Only a new
// request reaches the native authority. Keep those two layers separate here.
function audioTransport(
  authorize,
  timeoutFor = () => false,
  onTimeout = () => {},
) {
  const metadata = new Set();
  const requests = [];
  const loads = [];
  let nodes = 0;
  return {
    requests,
    loads,
    document: {
      querySelector: () => null,
      createElement: () => ({
        node: ++nodes,
        removeAttribute() {
          this.src = null;
        },
        load() {
          if (!this.src) return;
          const session = this.src.split("=")[1];
          const mode =
            this.crossOrigin === "anonymous"
              ? "cors"
              : this.crossOrigin === "use-credentials"
                ? "cors-credentials"
                : "no-cors";
          const key = JSON.stringify([this.src, mode]);
          const cached = metadata.has(key);
          loads.push({ node: this.node, session, mode, cached });
          if (!cached) {
            const outcome = timeoutFor(session, mode)
              ? "timeout"
              : authorize(session)
                ? "allowed"
                : "denied";
            requests.push({ session, mode, outcome });
            if (outcome === "timeout") {
              onTimeout();
              return;
            }
            if (outcome === "denied") {
              this.onerror();
              return;
            }
            metadata.add(key);
          }
          this.duration = 220;
          this.onloadedmetadata();
        },
      }),
    },
  };
}

// Exercise the decisions with a simulated clock. Only the installed run
// waits for a real native session and counts toward the phase review.
async function authority(kind, broken = "") {
  let now = 1,
    granted = false,
    serial = 0,
    timeout;
  const sessions = new Map();
  const stopped = [];
  const transport = audioTransport(
    (id) =>
      broken === "accept-old" ||
      (granted &&
        now < sessions.get(id) &&
        !(broken === "no-control" && id === "session-2")),
    (id, mode) =>
      mode === "cors" &&
      ((broken === "timeout-old" && id === "session-1") ||
        (broken === "timeout-control" && id === "session-2")),
    () => queueMicrotask(() => timeout?.()),
  );
  const root = {
    id: "only",
    mode: "localNtfs",
    displayName: "Playback Fixture",
  };
  const commands = {
    list_scan_roots: () => [{ ...root, mediaReadGranted: granted }],
    list_export_associations: () => ({
      page: {
        hasMore: false,
        items: [
          {
            id: "item",
            projectFileId: "project",
            state: "confirmed",
            playbackGate: "confirmed_current",
            exportDisplayFilename: "Phase8.wav",
          },
        ],
      },
    }),
    grant_scan_root_media_read: () => ({
      scanRootId: "only",
      mediaReadGranted: (granted = true),
    }),
    revoke_scan_root_media_read: () => ({
      scanRootId: "only",
      mediaReadGranted: (granted = false),
    }),
    create_export_playback_session: () => {
      assert.equal(granted, true);
      const sessionId = "session-" + ++serial;
      const expiresAtMs = now + 600000;
      sessions.set(sessionId, expiresAtMs);
      return {
        sessionId,
        mediaSrc: "http://fruitboard-media.localhost/play?session=" + sessionId,
        expiresAtMs,
      };
    },
    stop_export_playback_session: ({ sessionId }) => {
      assert.equal(sessionId, "session-" + serial);
      stopped.push(sessionId);
      return { sessionId, revoked: true };
    },
  };
  const context = {
    document: transport.document,
    location: { hash: "#/project/project" },
    window: {
      __TAURI_INTERNALS__: {
        invoke: async (cmd, { request }) => ({
          schemaVersion: 1,
          status: "ok",
          data: commands[cmd](request),
        }),
      },
    },
    Date: { now: () => now },
    setTimeout: (f, ms) => {
      if (ms > 500000) {
        now += ms;
        f();
      } else timeout = f;
      return f;
    },
    clearTimeout(f) {
      if (timeout === f) timeout = null;
    },
  };
  const ok = await runInNewContext(
    `(${checkPlaybackAuthority.toString()})(${JSON.stringify(kind)})`,
    context,
  ).catch(() => false);
  assert.equal(granted, false);
  return { ok, requests: transport.requests, loads: transport.loads, stopped };
}

test("a different audio node can reuse metadata without a new request", () => {
  let granted = true;
  const transport = audioTransport(() => granted);
  const load = (mode) => {
    const audio = transport.document.createElement("audio");
    let result;
    if (mode) audio.crossOrigin = mode;
    audio.src = "http://fruitboard-media.localhost/play?session=session-1";
    audio.onloadedmetadata = () => (result = true);
    audio.onerror = () => (result = false);
    audio.load();
    return result;
  };
  assert.equal(load(), true);
  granted = false;
  assert.equal(load(), true);
  assert.equal(load("anonymous"), false);
  assert.deepEqual(
    transport.loads.map(({ cached }) => cached),
    [false, true, false],
  );
  assert.deepEqual(
    transport.requests.map(({ outcome }) => outcome),
    ["allowed", "denied"],
  );
});

for (const kind of ["revoked", "expired"]) {
  test(
    "requires rejection and a fresh positive control after " + kind,
    async () => {
      const result = await authority(kind);
      assert.equal(result.ok, true);
      assert.deepEqual(result.requests, [
        { session: "session-1", mode: "no-cors", outcome: "allowed" },
        { session: "session-1", mode: "cors", outcome: "denied" },
        { session: "session-2", mode: "cors", outcome: "allowed" },
      ]);
      assert.deepEqual(result.stopped, ["session-2"]);
      for (const [broken, outcomes] of [
        ["accept-old", ["allowed", "allowed"]],
        ["no-control", ["allowed", "denied", "denied"]],
        ["timeout-old", ["allowed", "timeout"]],
        ["timeout-control", ["allowed", "denied", "timeout"]],
      ]) {
        const failure = await authority(kind, broken);
        assert.equal(failure.ok, false, broken);
        assert.deepEqual(
          failure.requests.map(({ outcome }) => outcome),
          outcomes,
          broken,
        );
        assert.deepEqual(failure.stopped, [], broken);
      }
    },
  );
}
test("a replaced page cannot count as blocked navigation", async () => {
  const location = {
    hash: "#/project/project",
    href: page.url,
    assign(address) {
      this.href = address;
    },
  };
  const context = {
    document: { title: "Project · Fruitboard", getElementById: () => ({}) },
    location,
    setTimeout: (f) => f(),
  };
  const script = `(${checkMediaNavigation.toString()})()`;
  assert.equal(await runInNewContext(script, context), false);
  assert.equal(location.href, "http://fruitboard-media.localhost/play");
  location.href = page.url;
  location.assign = () => {};
  assert.equal(await runInNewContext(script, context), true);
});
