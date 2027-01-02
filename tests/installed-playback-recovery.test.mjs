import assert from "node:assert/strict";
import test from "node:test";
import { runInNewContext } from "node:vm";
import { exercisePlaybackRecovery } from "../scripts/lib/installed-playback-recovery.mjs";

function fixture() {
  const calls = [];
  const root = {
    id: "root-1",
    displayName: "Playback Fixture",
    mode: "localNtfs",
    enabled: true,
    mediaReadGranted: false,
    mediaReadGrantedAtMs: null,
  };
  const row = {
    id: "association-1",
    exportedAudioId: "audio-1",
    projectFileId: "project-1",
    exportDisplayFilename: "Phase8.wav",
    state: "confirmed",
    retired: false,
    ambiguousHardlink: false,
    replacement: null,
    fingerprint: "a".repeat(64),
    presence: "present",
    playbackGate: "confirmed_current",
  };
  const location = { hash: "#/project/project-1" };
  const doc = { activeElement: null };
  let view = "project";
  let rendered = "present";
  let authoritative = true;
  let audio = false;
  let changeOnCheck = false;
  const element = (label, click) => ({
    getAttribute: (name) => (name === "aria-label" ? label : null),
    getClientRects: () => [1],
    focus() {
      doc.activeElement = this;
    },
    click() {
      click?.();
    },
  });
  const remove = element("Remove association Phase8.wav");
  const play = element("Play export Phase8.wav");
  const check = element("Check again for Phase8.wav in this folder", () => {
    calls.push("check");
    row.presence = rendered = "present";
    row.playbackGate = "confirmed_current";
    if (changeOnCheck) row.id = "different";
    doc.activeElement = remove;
  });
  const preferences = {
    ...element("#/preferences", () => {
      view = "preferences";
      location.hash = "#/preferences";
    }),
    getAttribute: () => "#/preferences",
  };
  doc.querySelector = (selector) => {
    if (
      selector === 'input[aria-label="Playback Fixture audio playback allowed"]'
    )
      return view === "preferences" ? {} : null;
    return audio ? {} : null;
  };
  doc.getElementById = () => (view === "project" ? {} : null);
  doc.querySelectorAll = (selector) => {
    if (selector === "a[href]") return view === "project" ? [preferences] : [];
    if (selector === "button[aria-label]")
      return view !== "project"
        ? []
        : rendered === "missing"
          ? [check, remove]
          : [play, remove];
    if (selector === ".export-associations__note")
      return [{ textContent: "This export is missing." }];
    if (selector === '[role="status"]')
      return [
        {
          textContent:
            rendered === "present" && calls.includes("check")
              ? "Phase8.wav is present again. Your association is unchanged."
              : "",
        },
      ];
    return [];
  };
  const window = {
    __TAURI_INTERNALS__: {
      async invoke(command, { request }) {
        calls.push(command);
        assert.equal(request.schemaVersion, 1);
        let data;
        if (command === "list_scan_roots") data = [root];
        else if (command === "list_export_associations") {
          assert.equal(request.projectFileId, "project-1");
          data = { page: { hasMore: false, items: [{ ...row }] } };
        } else if (command === "enumerate_exports") {
          assert.equal(request.rootId, root.id);
          row.presence = "missing";
          row.playbackGate = "subject_unavailable";
          data = {
            rootId: root.id,
            outcome: "complete",
            authoritative,
            missingMarked: 1,
          };
        } else throw new Error("Unexpected command");
        return {
          schemaVersion: 1,
          correlationId: "correlation_" + "a".repeat(32),
          status: "ok",
          data,
        };
      },
    },
  };
  const context = {
    window,
    document: doc,
    location,
    Symbol,
    setTimeout,
    clearTimeout,
    history: {
      back() {
        view = "project";
        location.hash = "#/project/project-1";
        rendered = row.presence;
      },
    },
  };
  const run = (stage) =>
    runInNewContext(
      `(${exercisePlaybackRecovery.toString()})(${JSON.stringify(stage)})`,
      context,
    );
  return {
    run,
    calls,
    root,
    row,
    window,
    location,
    setAudio: (value) => {
      audio = value;
    },
    setAuthoritative: (value) => {
      authoritative = value;
    },
    changeOnCheck: () => {
      changeOnCheck = true;
    },
  };
}

test("checks missing and restored audio through the real commands and UI", async () => {
  const f = fixture();
  assert.equal(await f.run("missing"), true);
  assert.equal(f.row.presence, "missing");
  assert.equal(await f.run("returned"), true);
  assert.equal(f.row.presence, "present");
  assert.equal(f.root.mediaReadGranted, false);
  assert.deepEqual(
    f.calls.filter((x) => x === "enumerate_exports" || x === "check"),
    ["enumerate_exports", "check"],
  );
  assert.equal(Object.getOwnPropertySymbols(f.window).length, 0);
});

test("rejects unsafe state and non-authoritative enumeration", async () => {
  for (const change of [
    (f) => f.setAudio(true),
    (f) => {
      f.root.mediaReadGranted = true;
    },
    (f) => {
      f.root.displayName = "Other";
    },
    (f) => {
      f.row.state = "suggested";
    },
    (f) => f.setAuthoritative(false),
    (f) => {
      f.location.hash = "#/preferences";
    },
  ]) {
    const f = fixture();
    change(f);
    assert.equal(await f.run("missing"), false);
    assert.equal(f.calls.includes("check"), false);
  }
  assert.equal(await fixture().run("unknown"), false);
  assert.equal(await fixture().run("returned"), false);
});

test("refuses to accept a different association after recovery", async () => {
  const f = fixture();
  assert.equal(await f.run("missing"), true);
  f.changeOnCheck();
  assert.equal(await f.run("returned"), false);
  assert.equal(Object.getOwnPropertySymbols(f.window).length, 0);
});
