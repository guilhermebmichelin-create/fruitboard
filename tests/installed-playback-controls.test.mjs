import assert from "node:assert/strict";
import test from "node:test";
import { createContext, runInContext } from "node:vm";
import { exercisePlaybackControls } from "../scripts/lib/installed-playback-controls.mjs";

// A small DOM model verifies that the serialized function uses only the
// intended controls. It does not replace the installed WebView playback test.
function createPlaybackPage() {
  const location = { hash: "#/project/synthetic" };
  const state = { granted: false, explained: false, player: null, hint: false };
  const document = { activeElement: null };
  class Element {
    constructor(label, action = () => {}) {
      this.label = label;
      this.action = action;
      this.disabled = false;
      this.textContent = label;
    }
    focus() {
      document.activeElement = this;
    }
    click() {
      this.action();
    }
    getAttribute(name) {
      if (name === "aria-label") return this.label;
      if (name === "href") return "#/preferences";
      throw new Error("unexpected-attribute");
    }
    getClientRects() {
      return [1];
    }
  }
  class Input extends Element {
    get value() {
      return this.storedValue;
    }
    set value(value) {
      this.storedValue = value;
    }
    dispatchEvent(event) {
      if (event.type !== "input") return;
      if (this.kind === "volume")
        state.player.volume = Number(this.value) / 100;
      if (this.kind === "seek")
        state.player.currentTime = (Number(this.value) * 220) / 1000;
    }
  }
  class AudioState {
    constructor() {
      this.paused = true;
      this.volume = 1;
      this.duration = 220;
      this.readyState = 4;
      this.seeking = false;
      this.hasSource = true;
      this.currentTime = 0;
    }
    get currentTime() {
      return (
        this.position + (this.paused ? 0 : (Date.now() - this.startedAt) / 1000)
      );
    }
    set currentTime(value) {
      this.position = value;
      this.startedAt = Date.now();
    }
    get src() {
      throw new Error("media-source-read");
    }
    get currentSrc() {
      throw new Error("media-source-read");
    }
    hasAttribute(name) {
      if (name !== "src") throw new Error("unexpected-attribute");
      return this.hasSource;
    }
    stop() {
      this.position = this.currentTime;
      this.paused = true;
      this.hasSource = false;
    }
  }
  const play = () => {
    if (!state.granted) {
      state.hint = state.explained;
      state.explained = true;
      return;
    }
    state.player = new AudioState();
    state.player.status = "ready";
  };
  const toggle = () => {
    const audio = state.player;
    if (audio.status === "playing") {
      audio.position = audio.currentTime;
      audio.paused = true;
      audio.status = "paused";
    } else {
      audio.startedAt = Date.now();
      audio.paused = false;
      audio.status = "playing";
    }
  };
  const stop = () => {
    state.player.stop();
    state.player = null;
    playElement.focus();
  };
  const playElement = new Element("Play export Phase8.wav", play);
  const open = new Element("open preferences", () => {
    location.hash = "#/preferences";
  });
  const link = new Element("preferences", () => {
    state.player?.stop();
    state.player = null;
    location.hash = "#/preferences";
  });
  const box = new Input("Playback Fixture audio playback allowed", () => {
    state.granted = !state.granted;
    box.checked = state.granted;
    state.saved = true;
  });
  const status = new Element("setting saved.");
  const volume = new Input("volume");
  volume.kind = "volume";
  const seek = new Input("seek");
  seek.kind = "seek";
  const project = () => location.hash.startsWith("#/project/");
  const buttons = () => {
    if (!project()) return [];
    if (state.player) {
      const label =
        state.player.status === "playing"
          ? "Pause playback of Phase8.wav"
          : state.player.status === "paused"
            ? "Resume playback of Phase8.wav"
            : "Play export Phase8.wav";
      return [
        new Element(label, toggle),
        new Element("Stop playback of Phase8.wav", stop),
      ];
    }
    return state.explained && !state.hint && !state.granted
      ? [playElement, open]
      : [playElement];
  };
  document.querySelectorAll = (selector) => {
    if (selector === "button[aria-label]" || selector === "button")
      return buttons();
    if (
      selector ===
      'input[type="checkbox"][aria-label$=" audio playback allowed"]'
    ) {
      return location.hash === "#/preferences" ? [box] : [];
    }
    if (selector === ".preference-message[role=status]")
      return state.saved ? [status] : [];
    if (selector === "a[href]") return [link];
    if (selector === ".export-associations__note") {
      return state.hint
        ? [new Element("Check Allow audio playback in Preferences")]
        : [];
    }
    throw new Error("unexpected-selector");
  };
  document.querySelector = (selector) => {
    if (
      selector === "audio" ||
      selector === 'audio[aria-label="Playback for Phase8.wav"]'
    ) {
      return state.player;
    }
    if (selector === ".export-player") return state.player;
    if (selector === "[data-player-status]") {
      return state.player ? new Element(state.player.status) : null;
    }
    if (selector === '.export-player__volume input[type="range"]')
      return volume;
    if (selector === '.export-player__scrub input[type="range"]') return seek;
    throw new Error("unexpected-selector");
  };
  const context = createContext({
    document,
    location,
    HTMLInputElement: Input,
    Date,
    setTimeout,
    Event: class {
      constructor(type) {
        this.type = type;
      }
    },
    history: {
      back() {
        location.hash = "#/project/synthetic";
      },
    },
  });
  // Preserve the model's event behavior while exposing only the status label.
  const query = document.querySelector;
  document.querySelector = (selector) => {
    const result = query(selector);
    if (selector === "[data-player-status]" && result) {
      result.getAttribute = (name) =>
        name === "data-player-status" ? result.label : null;
    }
    return result;
  };
  return {
    state,
    run(stage) {
      context.stage = stage;
      return runInContext(
        "(" + exercisePlaybackControls.toString() + ")(stage)",
        context,
      );
    },
  };
}

test("serialized controls exercise permission, playback and revocation", async () => {
  const page = createPlaybackPage();
  for (const stage of [
    "permission",
    "play",
    "resume",
    "replay",
    "revoke",
    "denied",
  ]) {
    assert.equal(await page.run(stage), true, stage);
  }
  assert.equal(page.state.granted, false);
  assert.equal(page.state.player, null);
  assert.equal(page.state.hint, true);
});

test("invalid stages fail without changing permissions", async () => {
  const page = createPlaybackPage();
  await assert.rejects(page.run("unknown"), /controls-stage/);
  assert.equal(page.state.granted, false);
});
