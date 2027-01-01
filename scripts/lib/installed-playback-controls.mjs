// Executed in the isolated installed WebView with a fresh user gesture per
// stage. Keep this function self-contained for Runtime.evaluate transport.
export async function exercisePlaybackControls(stage) {
  const stages = ["permission", "play", "resume", "replay", "revoke", "denied"];
  if (!stages.includes(stage)) throw new Error("controls-stage");

  const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
  const requireCondition = (condition, code) => {
    if (!condition) throw new Error("controls-" + code);
  };
  const waitFor = async (predicate, code, timeout = 25000) => {
    const deadline = Date.now() + timeout;
    do {
      const result = predicate();
      if (result) return result;
      await sleep(100);
    } while (Date.now() < deadline);
    throw new Error("controls-" + code);
  };
  const button = (label) =>
    Array.from(document.querySelectorAll("button[aria-label]")).find(
      (element) => element.getAttribute("aria-label") === label,
    );
  const namedButton = (name) =>
    Array.from(document.querySelectorAll("button")).find(
      (element) => element.textContent.trim().toLowerCase() === name,
    );
  const click = (element, code) => {
    requireCondition(element && !element.disabled, code);
    element.focus();
    element.click();
  };
  const playButton = () => button("Play export Phase8.wav");
  const player = () => document.querySelector(".export-player");
  const status = () =>
    document
      .querySelector("[data-player-status]")
      ?.getAttribute("data-player-status");
  const audio = () =>
    document.querySelector('audio[aria-label="Playback for Phase8.wav"]');
  const projectReady = () =>
    location.hash.startsWith("#/project/") && playButton();
  const noAudio = () => document.querySelector("audio") === null;
  const checkbox = () => {
    const boxes = document.querySelectorAll(
      'input[type="checkbox"][aria-label$=" audio playback allowed"]',
    );
    if (boxes.length !== 1) return null;
    const box = boxes[0];
    return box.getAttribute("aria-label") ===
      "Playback Fixture audio playback allowed" && !box.disabled
      ? box
      : null;
  };
  const backToProject = async () => {
    history.back();
    await waitFor(projectReady, "project-return");
    requireCondition(noAudio(), "return-autoplay");
  };
  const start = async () => {
    await waitFor(projectReady, "play-button");
    requireCondition(noAudio(), "initial-autoplay");
    click(playButton(), "play-click");
    await waitFor(
      () => ["ready", "playing"].includes(status()) && audio(),
      "player-ready",
    );
  };
  const ensurePlaying = async () => {
    await waitFor(() => player() && audio(), "player-present");
    if (status() === "ready" || status() === "paused") {
      click(
        button("Play export Phase8.wav") ??
          button("Resume playback of Phase8.wav"),
        "activate",
      );
    }
    const element = await waitFor(() => {
      const current = audio();
      return (
        status() === "playing" &&
        current &&
        !current.paused &&
        current.readyState >= 2 &&
        current.currentTime > 0.4 &&
        current
      );
    }, "audio-advance");
    requireCondition(
      Number.isFinite(element.duration) && Math.abs(element.duration - 220) < 1,
      "duration",
    );
    return element;
  };
  const setRange = (element, value, code) => {
    requireCondition(element && !element.disabled, code);
    const setter = Object.getOwnPropertyDescriptor(
      HTMLInputElement.prototype,
      "value",
    )?.set;
    requireCondition(setter, code);
    element.focus();
    setter.call(element, String(value));
    element.dispatchEvent(new Event("input", { bubbles: true }));
    element.dispatchEvent(new Event("change", { bubbles: true }));
  };

  try {
    if (stage === "permission") {
      await waitFor(projectReady, "project-ready");
      requireCondition(noAudio(), "initial-autoplay");
      click(playButton(), "permission-play");
      const open = await waitFor(
        () => namedButton("open preferences"),
        "permission-prompt",
      );
      requireCondition(noAudio(), "denial-autoplay");
      click(open, "open-preferences");
      await waitFor(
        () => location.hash.startsWith("#/preferences") && checkbox(),
        "preferences",
      );
      const box = checkbox();
      requireCondition(box && !box.checked, "permission-default");
      click(box, "grant-click");
      await waitFor(() => {
        const current = checkbox();
        return (
          current?.checked &&
          Array.from(
            document.querySelectorAll(".preference-message[role=status]"),
          ).some((message) => message.textContent.trim() === "setting saved.")
        );
      }, "grant-save");
      requireCondition(noAudio(), "preferences-autoplay");
      await backToProject();
    } else if (stage === "play" || stage === "replay") {
      // Playback can be blocked by WebView's autoplay policy after the native
      // mint. The following stage supplies a fresh gesture to the ready player.
      await start();
    } else if (stage === "resume") {
      const element = await ensurePlaying();
      const pause = button("Pause playback of Phase8.wav");
      click(pause, "pause-click");
      await waitFor(() => status() === "paused" && element.paused, "paused");
      const pausedAt = element.currentTime;
      await sleep(400);
      requireCondition(
        Math.abs(element.currentTime - pausedAt) < 0.15,
        "pause-stable",
      );
      click(button("Resume playback of Phase8.wav"), "resume-click");
      await waitFor(
        () =>
          status() === "playing" &&
          !element.paused &&
          element.currentTime > pausedAt + 0.3,
        "resume-advance",
      );
      const volume = document.querySelector(
        '.export-player__volume input[type="range"]',
      );
      setRange(volume, 50, "volume-control");
      await waitFor(
        () => Math.abs(element.volume - 0.5) < 0.01,
        "volume-applied",
      );
      const seek = document.querySelector(
        '.export-player__scrub input[type="range"]',
      );
      setRange(seek, 932, "seek-control");
      await waitFor(
        () =>
          !element.seeking &&
          element.currentTime >= 205 &&
          element.currentTime < 215,
        "seek-beyond-cap",
      );
      const seekTime = element.currentTime;
      await waitFor(
        () => !element.paused && element.currentTime > seekTime + 0.4,
        "seek-advance",
      );
      click(button("Stop playback of Phase8.wav"), "stop-click");
      await waitFor(() => noAudio() && playButton(), "stop-clears");
      requireCondition(
        !element.hasAttribute("src") && element.paused,
        "stop-revokes",
      );
      await waitFor(
        () => document.activeElement === playButton(),
        "stop-focus",
      );
    } else if (stage === "revoke") {
      const element = await ensurePlaying();
      const preferences = Array.from(document.querySelectorAll("a[href]")).find(
        (link) =>
          link.getAttribute("href")?.endsWith("/preferences") &&
          link.getClientRects().length > 0,
      );
      requireCondition(preferences, "preferences-link");
      preferences.focus();
      preferences.click();
      await waitFor(
        () => location.hash.startsWith("#/preferences") && checkbox(),
        "preferences-revoke",
      );
      requireCondition(
        !element.hasAttribute("src") && noAudio(),
        "navigation-stops",
      );
      const box = checkbox();
      requireCondition(box?.checked, "grant-persisted");
      click(box, "revoke-click");
      await waitFor(() => {
        const current = checkbox();
        return (
          current &&
          !current.checked &&
          Array.from(
            document.querySelectorAll(".preference-message[role=status]"),
          ).some((message) => message.textContent.trim() === "setting saved.")
        );
      }, "revoke-save");
      await backToProject();
    } else if (stage === "denied") {
      await waitFor(projectReady, "denied-project");
      requireCondition(noAudio(), "revoked-autoplay");
      click(playButton(), "denied-play");
      await waitFor(
        () =>
          noAudio() &&
          playButton() &&
          Array.from(
            document.querySelectorAll(".export-associations__note"),
          ).some((notice) =>
            notice.textContent.includes(
              "Check Allow audio playback in Preferences",
            ),
          ),
        "revoked-refused",
      );
      requireCondition(playButton() && noAudio(), "association-retained");
    }
    return true;
  } catch (error) {
    if (
      error instanceof Error &&
      /^controls-[a-z0-9-]{1,41}$/.test(error.message)
    )
      throw error;
    throw new Error("controls-" + stage + "-error");
  }
}
