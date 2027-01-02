// Runs inside the isolated installed app via preparePlaybackProject.toString().
// Keep all helpers inside the function. Only opaque identities cross commands.
// Error codes identify the failed stage and never contain native diagnostics.
export async function preparePlaybackProject(fixtureDirectory) {
  let stage = "fixture-path";
  const require = (condition) => {
    if (!condition) throw new Error();
  };
  const opaque = (value) =>
    typeof value === "string" && /^[A-Za-z0-9_-]{1,128}$/.test(value);
  const fingerprint = (value) =>
    typeof value === "string" && /^[a-f0-9]{64}$/.test(value);
  const pathKey = (value) =>
    typeof value === "string"
      ? value.replaceAll("/", "\\").replace(/\\+$/, "").toLowerCase()
      : "";
  const delay = (milliseconds) =>
    new Promise((resolve) => setTimeout(resolve, milliseconds));
  const invoke = async (command, fields = {}) => {
    let timer;
    try {
      const response = await Promise.race([
        window.__TAURI_INTERNALS__.invoke(command, {
          request: { schemaVersion: 1, ...fields },
        }),
        new Promise((_, reject) => {
          timer = setTimeout(() => reject(new Error()), 30_000);
        }),
      ]);
      require(
        response?.schemaVersion === 1 &&
          /^correlation_[0-9a-f]{32}$/.test(response.correlationId) &&
          response.status === "ok" &&
          Object.hasOwn(response, "data"),
      );
      return response.data;
    } finally {
      clearTimeout(timer);
    }
  };
  const checkRoot = (root, id) =>
    root?.id === id &&
    root.mode === "localNtfs" &&
    root.enabled === true &&
    root.mediaReadGranted === false &&
    root.mediaReadGrantedAtMs === null &&
    pathKey(root.canonicalPath) === pathKey(fixtureDirectory);
  try {
    // Restrict to the dedicated local folder created by the Windows harness.
    // The harness owns and verifies its two synthetic files before invoking us.
    require(
      typeof fixtureDirectory === "string" &&
        /^[A-Za-z]:[\\/]/.test(fixtureDirectory) &&
        !fixtureDirectory
          .slice(2)
          .split(/[\\/]/)
          .some((part) => part === "." || part === "..") &&
        pathKey(fixtureDirectory).endsWith("\\playback fixture"),
    );
    stage = "desktop-health";
    const health = await invoke("get_app_health");
    require(
      health.status === "ok" &&
        health.runtime === "desktop" &&
        health.mediaPlaybackAvailable === true,
    );
    stage = "empty-roots";
    const existing = await invoke("list_scan_roots");
    require(Array.isArray(existing) && existing.length === 0);

    stage = "add-root";
    const root = await invoke("add_scan_root", {
      displayName: "Playback Fixture",
      path: fixtureDirectory,
      mode: "localNtfs",
    });
    require(opaque(root?.id) && checkRoot(root, root.id));
    const rootId = root.id;

    stage = "start-scan";
    const scan = await invoke("scan_now", { rootId });
    require(scan.rootId === rootId && opaque(scan.jobId));
    stage = "scan-wait";
    let completed = false;
    for (let attempt = 0; attempt < 120; attempt++) {
      stage = "scan-status";
      const statuses = await invoke("list_scan_statuses");
      require(Array.isArray(statuses) && statuses.length === 1);
      const matches = statuses.filter((entry) => entry?.root?.id === rootId);
      require(matches.length === 1 && checkRoot(matches[0].root, rootId));
      const status = matches[0];
      if (status.state === "completed") {
        stage = "scan-completion";
        // Arming the watcher for this new, isolated root can enqueue a
        // follow-up before the first poll. Only a matching, successful native
        // publication can supersede the manual job. The next step also
        // requires the actual fixture in this root's published snapshot.
        if (status.jobId !== scan.jobId) {
          const attempt = status.lastFinishedAttempt;
          require(
            opaque(status.jobId) &&
              opaque(status.runId) &&
              status.errorCode === null &&
              attempt?.jobId === status.jobId &&
              attempt.runId === status.runId &&
              attempt.state === "completed" &&
              attempt.errorCode === null &&
              typeof status.lastSuccessfulScanAt === "string" &&
              status.lastSuccessfulScanAt.trim().length > 0,
          );
        }
        completed = true;
        break;
      }
      stage = "scan-failed";
      require(
        status.state === "queued" ||
          status.state === "running" ||
          status.state === "idle",
      );
      stage = "scan-wait";
      await delay(500);
    }
    require(completed);

    stage = "library-publish";
    let projectId = null;
    let cursor = null;
    for (let page = 0; page < 5; page++) {
      const library = await invoke("get_library_page", {
        rootId,
        limit: 200,
        cursor,
        snapshotId: null,
      });
      require(library.rootId === rootId && Array.isArray(library.records));
      const matches = library.records.filter(
        (entry) =>
          entry?.rootId === rootId &&
          entry.fileName?.toLowerCase() === "phase8.flp" &&
          entry.presence === "present",
      );
      require(matches.length <= 1);
      if (matches.length === 1) {
        require(opaque(matches[0].projectFileId));
        projectId = matches[0].projectFileId;
        break;
      }
      if (library.nextCursor === null) break;
      require(
        typeof library.nextCursor === "string" && library.nextCursor !== cursor,
      );
      cursor = library.nextCursor;
    }
    require(projectId !== null);

    stage = "enumerate-audio";
    const enumeration = await invoke("enumerate_exports", { rootId });
    require(
      enumeration.rootId === rootId &&
        enumeration.outcome === "complete" &&
        enumeration.authoritative === true,
    );
    stage = "find-audio";
    let candidate = null;
    cursor = null;
    for (let page = 0; page < 5; page++) {
      const response = await invoke("list_export_candidates", {
        rootId,
        pageSize: 50,
        ...(cursor === null ? {} : { cursor }),
      });
      require(
        response.rootId === rootId && Array.isArray(response.page?.items),
      );
      const matches = response.page.items.filter(
        (entry) =>
          entry?.displayFilename?.toLowerCase() === "phase8.wav" &&
          entry.format === "wav" &&
          entry.presence === "present" &&
          entry.ambiguousHardlink === false,
      );
      require(matches.length <= 1);
      if (matches.length === 1) {
        require(
          candidate === null &&
            opaque(matches[0].exportedAudioId) &&
            fingerprint(matches[0].fingerprint),
        );
        candidate = matches[0];
      }
      if (!response.page.hasMore) {
        require(response.page.nextCursor === null);
        break;
      }
      require(
        typeof response.page.nextCursor === "string" &&
          response.page.nextCursor !== cursor &&
          page < 4,
      );
      cursor = response.page.nextCursor;
    }
    require(candidate !== null);

    stage = "confirm-audio";
    const result = await invoke("associate_export_manually", {
      projectFileId: projectId,
      exportedAudioId: candidate.exportedAudioId,
      expectedFingerprint: candidate.fingerprint,
    });
    const association = result.association;
    require(
      opaque(association?.id) &&
        association.projectFileId === projectId &&
        association.exportedAudioId === candidate.exportedAudioId &&
        association.fingerprint === candidate.fingerprint &&
        association.state === "confirmed" &&
        association.playbackGate === "confirmed_current",
    );

    stage = "verify-no-grant";
    const roots = await invoke("list_scan_roots");
    require(
      Array.isArray(roots) && roots.length === 1 && checkRoot(roots[0], rootId),
    );
    stage = "navigate-project";
    window.location.hash = "/project/" + encodeURIComponent(projectId);
    return true;
  } catch {
    // Fixed stages: fixture-path, desktop-health, empty-roots, add-root,
    // start-scan, scan-status, scan-wait, scan-completion, scan-failed,
    // library-publish, enumerate-audio, find-audio,
    // confirm-audio, verify-no-grant, navigate-project.
    throw new Error(stage);
  }
}
