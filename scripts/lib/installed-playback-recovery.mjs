// Runs inside the isolated installed WebView after the synthetic file moves.
// Remember only opaque IDs and the fingerprint between the two evaluations.
export async function exercisePlaybackRecovery(stage) {
  if (stage !== "missing" && stage !== "returned") return false;
  const marker = Symbol.for("fruitboard.installed-playback-recovery");
  const id = (value) =>
    typeof value === "string" && /^[A-Za-z0-9_-]{1,128}$/.test(value);
  const invoke = async (command, fields = {}) => {
    let timer;
    try {
      const response = await Promise.race([
        window.__TAURI_INTERNALS__.invoke(command, {
          request: { schemaVersion: 1, ...fields },
        }),
        new Promise((_, reject) => {
          timer = setTimeout(() => reject(new Error()), 30000);
        }),
      ]);
      if (
        response?.schemaVersion !== 1 ||
        !/^correlation_[0-9a-f]{32}$/.test(response.correlationId) ||
        response.status !== "ok"
      ) {
        throw new Error();
      }
      return response.data;
    } finally {
      clearTimeout(timer);
    }
  };
  const wait = async (test) => {
    for (let attempt = 0; attempt < 250; attempt++) {
      const result = test();
      if (result) return result;
      await new Promise((resolve) => setTimeout(resolve, 100));
    }
    throw new Error();
  };
  const button = (label) =>
    Array.from(document.querySelectorAll("button[aria-label]")).find(
      (element) =>
        element.getAttribute("aria-label") === label &&
        !element.disabled &&
        element.getClientRects().length > 0,
    );
  const noAudio = () => document.querySelector("audio") === null;
  const note = (selector, text) =>
    Array.from(document.querySelectorAll(selector)).some((element) =>
      element.textContent.includes(text),
    );
  try {
    const project = location.hash.match(/^#\/project\/([A-Za-z0-9_-]{1,128})$/);
    if (!project || !noAudio()) return false;
    const originalHash = location.hash;
    const readRoot = async () => {
      const roots = await invoke("list_scan_roots");
      if (
        !Array.isArray(roots) ||
        roots.length !== 1 ||
        !id(roots[0].id) ||
        roots[0].displayName !== "Playback Fixture" ||
        roots[0].mode !== "localNtfs" ||
        roots[0].enabled !== true ||
        roots[0].mediaReadGranted !== false ||
        roots[0].mediaReadGrantedAtMs !== null
      )
        throw new Error();
      return roots[0].id;
    };
    const rootId = await readRoot();
    const readRow = async () => {
      const result = await invoke("list_export_associations", {
        projectFileId: project[1],
        pageSize: 50,
      });
      if (result.page?.hasMore || result.page?.items?.length !== 1)
        throw new Error();
      const [row] = result.page.items;
      if (
        !id(row.id) ||
        !id(row.exportedAudioId) ||
        row.projectFileId !== project[1] ||
        row.exportDisplayFilename !== "Phase8.wav" ||
        row.state !== "confirmed" ||
        row.retired !== false ||
        row.ambiguousHardlink !== false ||
        row.replacement !== null ||
        !/^[a-f0-9]{64}$/.test(row.fingerprint)
      )
        throw new Error();
      return row;
    };
    const identity = (row) => [
      rootId,
      project[1],
      row.id,
      row.exportedAudioId,
      row.fingerprint,
    ];
    const row = await readRow();
    if (stage === "missing") {
      if (
        window[marker] ||
        row.presence !== "present" ||
        row.playbackGate !== "confirmed_current"
      )
        return false;
      const result = await invoke("enumerate_exports", { rootId });
      if (
        result.rootId !== rootId ||
        result.outcome !== "complete" ||
        result.authoritative !== true ||
        !Number.isSafeInteger(result.missingMarked) ||
        result.missingMarked < 1
      )
        return false;
      const missing = await readRow();
      if (
        identity(row).join(":") !== identity(missing).join(":") ||
        missing.presence !== "missing" ||
        missing.playbackGate !== "subject_unavailable"
      )
        return false;
      const preferences = Array.from(document.querySelectorAll("a[href]")).find(
        (link) =>
          link.getAttribute("href")?.endsWith("/preferences") &&
          link.getClientRects().length > 0,
      );
      if (!preferences) return false;
      preferences.focus();
      preferences.click();
      await wait(
        () =>
          location.hash.startsWith("#/preferences") &&
          !document.getElementById("project-detail-exports-title") &&
          document.querySelector(
            'input[aria-label="Playback Fixture audio playback allowed"]',
          ),
      );
      history.back();
      await wait(
        () =>
          location.hash === originalHash &&
          document.getElementById("project-detail-exports-title") &&
          button("Check again for Phase8.wav in this folder"),
      );
      if (
        !noAudio() ||
        (await readRoot()) !== rootId ||
        button("Play export Phase8.wav") ||
        !note(".export-associations__note", "This export is missing.")
      )
        return false;
      Object.defineProperty(window, marker, {
        value: identity(missing),
        configurable: true,
      });
      return true;
    }
    const previous = window[marker];
    if (
      !Array.isArray(previous) ||
      identity(row).join(":") !== previous.join(":") ||
      row.presence !== "missing" ||
      row.playbackGate !== "subject_unavailable"
    )
      return false;
    const check = button("Check again for Phase8.wav in this folder");
    if (!check) return false;
    check.focus();
    check.click();
    const play = await wait(
      () =>
        button("Play export Phase8.wav") &&
        note(
          '[role="status"]',
          "Phase8.wav is present again. Your association is unchanged.",
        ) &&
        button("Remove association Phase8.wav") &&
        document.activeElement === button("Remove association Phase8.wav") &&
        button("Play export Phase8.wav"),
    );
    const restored = await readRow();
    return Boolean(
      play &&
      noAudio() &&
      (await readRoot()) === rootId &&
      location.hash === originalHash &&
      identity(restored).join(":") === previous.join(":") &&
      restored.presence === "present" &&
      restored.playbackGate === "confirmed_current",
    );
  } catch {
    return false;
  } finally {
    if (stage === "returned") delete window[marker];
  }
}
