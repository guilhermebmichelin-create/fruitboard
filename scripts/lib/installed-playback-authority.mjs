// This function runs inside the isolated WebView. A real session is used
// only as an audio source here. The controller receives a boolean, never
// a capability, address, path, or native response.
export async function checkPlaybackAuthority(kind) {
  if (kind !== "expired" && kind !== "revoked") return false;
  const invoke = async (command, fields = {}) => {
    const envelope = await window.__TAURI_INTERNALS__.invoke(command, {
      request: { schemaVersion: 1, ...fields },
    });
    if (envelope?.status !== "ok" || envelope.schemaVersion !== 1)
      throw new Error("command");
    return envelope.data;
  };
  const project = location.hash.match(/^#\/project\/([a-z0-9_-]{1,128})$/i);
  if (!project || document.querySelector("audio")) return false;
  const roots = await invoke("list_scan_roots");
  if (
    roots.length !== 1 ||
    roots[0].displayName !== "Playback Fixture" ||
    roots[0].mediaReadGranted !== false ||
    roots[0].mode !== "localNtfs"
  )
    return false;
  const root = { scanRootId: roots[0].id };
  const result = await invoke("list_export_associations", {
    projectFileId: project[1],
    pageSize: 50,
  });
  const [row] = result.page.items;
  if (
    result.page.hasMore ||
    result.page.items.length !== 1 ||
    row.projectFileId !== project[1] ||
    row.state !== "confirmed" ||
    row.exportDisplayFilename !== "Phase8.wav" ||
    row.playbackGate !== "confirmed_current"
  )
    return false;
  const create = () =>
    invoke("create_export_playback_session", {
      associationId: row.id,
      expectedFingerprint: row.fingerprint,
    });
  const grant = async () => {
    const value = await invoke("grant_scan_root_media_read", root);
    if (value.scanRootId !== root.scanRootId || value.mediaReadGranted !== true)
      throw new Error("grant");
  };
  const revoke = async () => {
    const value = await invoke("revoke_scan_root_media_read", root);
    if (
      value.scanRootId !== root.scanRootId ||
      value.mediaReadGranted !== false
    )
      throw new Error("revoke");
  };
  // Chromium can reuse metadata across audio elements with the same URL
  // and request mode, even for a no-store response. Use the normal mode
  // before invalidation. Then use anonymous CORS for both the old session
  // and its fresh positive control. A timeout never counts as rejection.
  async function load(session, anonymous = false) {
    const audio = document.createElement("audio");
    if (anonymous) audio.crossOrigin = "anonymous";
    audio.preload = "metadata";
    let timer;
    try {
      return await new Promise((resolve, reject) => {
        timer = setTimeout(() => reject(new Error("timeout")), 10000);
        audio.onloadedmetadata = () => {
          if (Math.abs(audio.duration - 220) < 1) resolve(true);
          else reject(new Error("unexpected-media"));
        };
        audio.onerror = () => resolve(false);
        audio.src = session.mediaSrc;
        audio.load();
      });
    } finally {
      clearTimeout(timer);
      audio.onerror = null;
      audio.onloadedmetadata = null;
      audio.removeAttribute("src");
      audio.load();
    }
  }
  try {
    await grant();
    const started = Date.now();
    const session = await create();
    const lifetime = session.expiresAtMs - started;
    if (
      !Number.isSafeInteger(lifetime) ||
      lifetime < 599000 ||
      lifetime > 610000 ||
      !(await load(session))
    )
      return false;
    if (kind === "revoked") {
      await revoke();
    } else {
      await new Promise((resolve) =>
        setTimeout(
          resolve,
          Math.max(0, session.expiresAtMs - Date.now()) + 1500,
        ),
      );
      if (Date.now() < session.expiresAtMs) return false;
    }
    if (await load(session, true)) return false;
    // A fresh positive control distinguishes a rejected old session from
    // a broken decoder, unreachable device, or removed source.
    if (kind === "revoked") await grant();
    const fresh = await create();
    if (fresh.sessionId === session.sessionId || !(await load(fresh, true)))
      return false;
    const stop = await invoke("stop_export_playback_session", {
      sessionId: fresh.sessionId,
    });
    return stop.revoked === true && stop.sessionId === fresh.sessionId;
  } finally {
    await revoke();
  }
}

export async function checkMediaNavigation() {
  const original = location.href;
  const title = document.title;
  if (
    !location.hash.startsWith("#/project/") ||
    !title.endsWith(" · Fruitboard")
  )
    return false;
  // This deliberately carries NO media session, query, or user data.
  // Even a failed protocol page replacing the shell must fail the check.
  location.assign("http://fruitboard-media.localhost/play");
  await new Promise((resolve) => setTimeout(resolve, 1500));
  return (
    location.href === original &&
    document.title === title &&
    document.getElementById("project-detail-exports-title") !== null
  );
}
