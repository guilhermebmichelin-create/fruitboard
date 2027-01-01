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
    evaluate: async (expression, limit, gesture) => {
      assert.ok(expression.includes("http://tauri.localhost"));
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

// Exercise the decisions with a simulated clock. Only the installed run
// waits for a real native session and counts toward the phase review.
async function authority(kind, broken = "") {
  let now = 1,
    granted = false,
    serial = 0;
  const doc = {
    querySelector: () => null,
    createElement: () => ({
      removeAttribute() {
        this.src = null;
      },
      load() {
        if (!this.src) return;
        if (
          broken === "accept-old" ||
          (granted &&
            now < this.src.until &&
            !(broken === "no-control" && serial > 1))
        ) {
          this.duration = 220;
          this.onloadedmetadata();
        } else this.onerror();
      },
    }),
  };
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
    create_export_playback_session: () => ({
      sessionId: ++serial,
      mediaSrc: { until: now + 600000 },
      expiresAtMs: now + 600000,
    }),
    stop_export_playback_session: () => ({ sessionId: serial, revoked: true }),
  };
  const context = {
    document: doc,
    location: { hash: "#/project/project" },
    window: {
      __TAURI_INTERNALS__: {
        invoke: async (cmd) => ({
          schemaVersion: 1,
          status: "ok",
          data: commands[cmd](),
        }),
      },
    },
    Date: { now: () => now },
    setTimeout: (f, ms) => {
      if (ms > 500000) {
        now += ms;
        f();
      }
    },
    clearTimeout() {},
  };
  const ok = await runInNewContext(
    `(${checkPlaybackAuthority.toString()})(${JSON.stringify(kind)})`,
    context,
  );
  assert.equal(granted, false);
  return ok;
}
for (const kind of ["revoked", "expired"])
  test(
    "requires rejection and a fresh positive control after " + kind,
    async () => {
      assert.equal(await authority(kind), true);
      assert.equal(await authority(kind, "accept-old"), false);
      assert.equal(await authority(kind, "no-control"), false);
    },
  );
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
