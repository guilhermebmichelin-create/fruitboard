import { spawn, spawnSync } from "node:child_process";
import { createHash, randomUUID } from "node:crypto";
import { existsSync, readFileSync, realpathSync, statSync } from "node:fs";
import { mkdir, rm, writeFile } from "node:fs/promises";
import os from "node:os";
import path from "node:path";
import process from "node:process";
import { setTimeout as delay } from "node:timers/promises";

const profileRoot = path.join(
  os.tmpdir(),
  `fruitboard-native-capture-${Date.now()}-${randomUUID()}`,
);
const captureDataDirectory = path.join(profileRoot, "FruitboardData");
const expectedDatabasePath = path.join(
  captureDataDirectory,
  "storage",
  "fruitboard.db",
);

function isPathInside(root, candidate) {
  const relative = path.relative(root, candidate);
  return (
    relative !== "" &&
    relative !== ".." &&
    !relative.startsWith(`..${path.sep}`) &&
    !path.isAbsolute(relative)
  );
}

async function runDryIsolationProof() {
  try {
    await mkdir(path.dirname(expectedDatabasePath), { recursive: true });
    await writeFile(expectedDatabasePath, "dry isolation proof marker\n");
    const resolvedProfileRoot = realpathSync.native(profileRoot);
    const resolvedDataDirectory = realpathSync.native(captureDataDirectory);
    const resolvedDatabasePath = realpathSync.native(expectedDatabasePath);
    if (
      !isPathInside(resolvedProfileRoot, resolvedDataDirectory) ||
      !isPathInside(resolvedProfileRoot, resolvedDatabasePath)
    ) {
      throw new Error(
        "Capture database path resolves outside the temp profile.",
      );
    }
    const proof = {
      mode: "dry-isolation",
      resolverEnvironment: "FRUITBOARD_CAPTURE_DATA_DIR",
      resolvedProfileRoot,
      resolvedDataDirectory,
      resolvedDatabasePath,
      insideTempRoot: true,
      markerOnly: true,
      appLaunched: false,
    };
    await new Promise((resolve, reject) => {
      process.stdout.write(`${JSON.stringify(proof, null, 2)}\n`, (error) =>
        error ? reject(error) : resolve(),
      );
    });
  } finally {
    await rm(profileRoot, { recursive: true, force: true });
  }
}

if (process.argv.includes("--dry-isolation")) {
  await runDryIsolationProof();
  process.exit(0);
}

const outputDirectory = path.resolve(
  "docs/review/library-projects-responsive-states",
);
const executable = path.resolve(
  process.env.FRUITBOARD_EXECUTABLE ?? "target/release/fruitboard-desktop.exe",
);
if (!existsSync(executable)) {
  throw new Error(
    `Built executable not found at ${executable}. Run pnpm build or set FRUITBOARD_EXECUTABLE to a scan-console-enabled build.`,
  );
}
const executableBytes = readFileSync(executable);
if (!executableBytes.includes(Buffer.from("FRUITBOARD_CAPTURE_DATA_DIR"))) {
  throw new Error(
    "Built executable lacks capture data-directory isolation support. Rebuild before capture.",
  );
}
const executableSha256 = createHash("sha256")
  .update(executableBytes)
  .digest("hex");
const executableSize = executableBytes.length;
const sourceRevision = spawnSync("git", ["rev-parse", "HEAD"], {
  cwd: process.cwd(),
  encoding: "utf8",
  windowsHide: true,
});
if (sourceRevision.status !== 0 || sourceRevision.error) {
  throw new Error(
    "Could not read the source Git revision for capture evidence.",
  );
}
const sourceCommitSha = sourceRevision.stdout.trim();
const platformContractSource = readFileSync(
  path.resolve("apps/client/src/platform/contracts.ts"),
  "utf8",
);
const commandSchemaVersion = platformContractSource.match(
  /NATIVE_COMMAND_SCHEMA_VERSION\s*=\s*(\d+)\s*;/,
);
if (commandSchemaVersion === null) {
  throw new Error("Could not read the native command schema version.");
}
const nativeCommandSchemaVersion = Number(commandSchemaVersion[1]);
const startedAt = new Date().toISOString();
const localAppData = path.join(profileRoot, "LocalAppData");
const appData = path.join(profileRoot, "AppData");
const webViewData = path.join(profileRoot, "WebView2");
const fixtureRoot = path.join(profileRoot, "LibraryRoot");
const port = 9333 + Math.floor(Math.random() * 400);
const rootDisplayName = "Capture Library";
const fixtureFiles = [
  {
    relativePath: "Albums/Amber Current.flp",
    contents: "Fruitboard native capture fixture: Amber Current\n",
  },
  {
    relativePath: "Albums/Glass Orchard.flp",
    contents: "Fruitboard native capture fixture: Glass Orchard\n",
  },
  {
    relativePath: "Sketches/Blue Hour.flp",
    contents: "Fruitboard native capture fixture: Blue Hour\n",
  },
  {
    relativePath: "Sketches/Quiet Geometry.flp",
    contents: "Fruitboard native capture fixture: Quiet Geometry\n",
  },
  {
    relativePath: "Singles/Soft Signals.flp",
    contents: "Fruitboard native capture fixture: Soft Signals\n",
  },
].map((fixture) => {
  const bytes = Buffer.from(fixture.contents, "utf8");
  return {
    relativePath: fixture.relativePath,
    fileName: path.posix.basename(fixture.relativePath),
    bytes,
    evidence: {
      relativePath: fixture.relativePath,
      byteSize: bytes.length,
      sha256: createHash("sha256").update(bytes).digest("hex"),
    },
  };
});

async function waitForJson(url, timeoutMs = 15000) {
  const started = Date.now();
  while (Date.now() - started < timeoutMs) {
    try {
      const response = await fetch(url);
      if (response.ok) return await response.json();
    } catch {
      // WebView2 is still starting its loopback debug endpoint.
    }
    await delay(100);
  }
  throw new Error(`Timed out waiting for ${url}`);
}

function requireNativeData(command, response) {
  if (response?.status !== "ok" || response.data === undefined) {
    const code = response?.error?.code;
    throw new Error(`${command} failed${code ? ` (${code})` : "."}`);
  }
  return response.data;
}

async function waitForCompletedScan(invokeNative, rootId) {
  const started = Date.now();
  while (Date.now() - started < 30000) {
    const statuses = requireNativeData(
      "list_scan_statuses",
      await invokeNative("list_scan_statuses", {
        request: { schemaVersion: nativeCommandSchemaVersion },
      }),
    );
    const status = statuses.find((entry) => entry.root?.id === rootId);
    if (status?.state === "completed") return status;
    if (["cancelled", "failed", "interrupted"].includes(status?.state)) {
      throw new Error(`Seeded Library scan finished as ${status.state}.`);
    }
    await delay(100);
  }
  throw new Error("Timed out waiting for the seeded Library scan to complete.");
}

let child;
let socket;
try {
  await mkdir(outputDirectory, { recursive: true });
  await mkdir(localAppData, { recursive: true });
  await mkdir(appData, { recursive: true });
  await mkdir(webViewData, { recursive: true });
  await mkdir(captureDataDirectory, { recursive: true });
  const resolvedProfileRoot = realpathSync.native(profileRoot);
  const resolvedCaptureDataDirectory =
    realpathSync.native(captureDataDirectory);
  const plannedDatabasePath = path.join(
    resolvedCaptureDataDirectory,
    "storage",
    "fruitboard.db",
  );
  if (
    !isPathInside(resolvedProfileRoot, resolvedCaptureDataDirectory) ||
    !isPathInside(resolvedProfileRoot, plannedDatabasePath)
  ) {
    throw new Error("Capture data directory is outside the temporary profile.");
  }
  for (const fixture of fixtureFiles) {
    const filePath = path.join(fixtureRoot, ...fixture.relativePath.split("/"));
    await mkdir(path.dirname(filePath), { recursive: true });
    await writeFile(filePath, fixture.bytes);
  }
  child = spawn(executable, [], {
    env: {
      ...process.env,
      LOCALAPPDATA: localAppData,
      APPDATA: appData,
      WEBVIEW2_USER_DATA_FOLDER: webViewData,
      WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}`,
      FRUITBOARD_CAPTURE_DATA_DIR: captureDataDirectory,
    },
    stdio: "ignore",
  });

  await waitForJson(`http://127.0.0.1:${port}/json/version`);
  let target = null;
  for (let attempt = 0; attempt < 150 && target === null; attempt += 1) {
    const targets = await waitForJson(`http://127.0.0.1:${port}/json/list`);
    target =
      targets.find(
        (entry) =>
          entry.type === "page" &&
          entry.url.startsWith("http://tauri.localhost/"),
      ) ?? null;
    if (target === null) await delay(100);
  }
  if (target === null) {
    throw new Error("Native app renderer target was not found.");
  }
  socket = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((resolve, reject) => {
    socket.addEventListener("open", resolve, { once: true });
    socket.addEventListener("error", reject, { once: true });
  });
  let nextId = 1;
  const pending = new Map();
  socket.addEventListener("message", (event) => {
    const message = JSON.parse(String(event.data));
    if (message.id === undefined) return;
    const call = pending.get(message.id);
    if (!call) return;
    pending.delete(message.id);
    if (message.error) call.reject(new Error(message.error.message));
    else call.resolve(message.result);
  });
  const send = (method, params = {}) =>
    new Promise((resolve, reject) => {
      const id = nextId++;
      pending.set(id, { resolve, reject });
      socket.send(JSON.stringify({ id, method, params }));
    });
  const evaluate = async (expression) => {
    const result = await send("Runtime.evaluate", {
      expression,
      awaitPromise: true,
      returnByValue: true,
    });
    if (result.exceptionDetails) {
      throw new Error(
        result.exceptionDetails.exception?.description ??
          result.exceptionDetails.text ??
          "Native renderer evaluation failed.",
      );
    }
    return result.result?.value;
  };
  const invokeNative = (command, args) =>
    evaluate(`(() => {
      const invoke = window.__TAURI_INTERNALS__?.invoke;
      if (typeof invoke !== "function") {
        throw new Error("Tauri native command bridge is unavailable.");
      }
      return invoke(${JSON.stringify(command)}, ${JSON.stringify(args)});
    })()`);
  const waitForExpression = async (expression, timeoutMs = 15000) => {
    const started = Date.now();
    while (Date.now() - started < timeoutMs) {
      if (await evaluate(`Boolean(${expression})`)) return;
      await delay(100);
    }
    throw new Error(`Timed out waiting for ${expression}`);
  };
  await send("Page.enable");
  await send("Runtime.enable");
  await waitForExpression(
    `document.querySelector("#main-content") !== null`,
    20000,
  );

  if (!existsSync(expectedDatabasePath)) {
    throw new Error(
      "Native app did not create its database in the temporary capture profile.",
    );
  }
  const resolvedDatabasePath = realpathSync.native(expectedDatabasePath);
  const databaseFile = statSync(expectedDatabasePath);
  if (
    !databaseFile.isFile() ||
    databaseFile.nlink > 1 ||
    !isPathInside(resolvedProfileRoot, resolvedDatabasePath)
  ) {
    throw new Error(
      "Resolved native database path escaped the temporary capture profile.",
    );
  }
  console.log("verified native database path inside temporary capture profile");

  const consoleState = requireNativeData(
    "get_scan_console_state",
    await invokeNative("get_scan_console_state", {
      request: { schemaVersion: nativeCommandSchemaVersion },
    }),
  );
  if (!consoleState.enabled || !consoleState.runtimeAvailable) {
    throw new Error(
      "Native capture requires a scan-console-enabled build with an available scanner.",
    );
  }

  const seededRoot = requireNativeData(
    "add_scan_root",
    await invokeNative("add_scan_root", {
      request: {
        schemaVersion: nativeCommandSchemaVersion,
        displayName: rootDisplayName,
        path: fixtureRoot,
      },
    }),
  );
  if (
    typeof seededRoot.id !== "string" ||
    seededRoot.displayName !== rootDisplayName ||
    typeof seededRoot.canonicalPath !== "string"
  ) {
    throw new Error("Native app did not accept the temporary capture root.");
  }

  const scanStart = requireNativeData(
    "scan_now",
    await invokeNative("scan_now", {
      request: {
        schemaVersion: nativeCommandSchemaVersion,
        rootId: seededRoot.id,
      },
    }),
  );
  if (
    scanStart.rootId !== seededRoot.id ||
    !["queued", "already_queued", "already_running"].includes(scanStart.outcome)
  ) {
    throw new Error("Native app did not start the temporary Library scan.");
  }
  const scanStatus = await waitForCompletedScan(invokeNative, seededRoot.id);
  if ((scanStatus.counters?.filesObserved ?? 0) < fixtureFiles.length) {
    throw new Error("The completed scan did not observe every seeded file.");
  }
  const libraryPage = requireNativeData(
    "get_library_page",
    await invokeNative("get_library_page", {
      request: {
        schemaVersion: nativeCommandSchemaVersion,
        rootId: seededRoot.id,
        limit: 50,
        cursor: null,
        snapshotId: null,
      },
    }),
  );
  const persistedFileNames = libraryPage.records.map(
    (record) => record.fileName,
  );
  const expectedFileNames = fixtureFiles.map((fixture) => fixture.fileName);
  if (
    libraryPage.rootId !== seededRoot.id ||
    libraryPage.records.length !== fixtureFiles.length ||
    libraryPage.records.some(
      (record) =>
        record.rootId !== seededRoot.id || record.presence !== "present",
    ) ||
    expectedFileNames.some((fileName) => !persistedFileNames.includes(fileName))
  ) {
    throw new Error(
      "The committed native Library page is missing seeded files.",
    );
  }

  await evaluate(`location.hash = "#/library"`);
  const populatedExpression = `(() => {
    const page = document.querySelector('.library-page[data-library-state="populated"]');
    const rows = document.querySelectorAll('[aria-label="committed library file locations"] > li');
    const text = page?.innerText ?? "";
    return page !== null && rows.length >= ${fixtureFiles.length} &&
      ${JSON.stringify(expectedFileNames)}.every((fileName) => text.includes(fileName));
  })()`;
  await waitForExpression(populatedExpression, 30000);

  const redactTemporaryRootPath = async () => {
    const redactions = await evaluate(`(() => {
      const needle = ${JSON.stringify(seededRoot.canonicalPath)};
      const replacement = "[temporary capture root]";
      let count = 0;
      const replacePath = (value) => {
        if (!value.includes(needle)) return value;
        count += 1;
        return value.split(needle).join(replacement);
      };
      const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
      let node = walker.nextNode();
      while (node) {
        node.nodeValue = replacePath(node.nodeValue ?? "");
        node = walker.nextNode();
      }
      for (const element of document.querySelectorAll("*")) {
        for (const attribute of Array.from(element.attributes)) {
          const value = replacePath(attribute.value);
          if (value !== attribute.value) element.setAttribute(attribute.name, value);
        }
      }
      return count;
    })()`);
    const profilePathLeaked = await evaluate(
      `document.body.innerText.toLowerCase().includes(${JSON.stringify(profileRoot.toLowerCase())})`,
    );
    if (profilePathLeaked) {
      throw new Error(
        "Temporary profile path remained visible after redaction.",
      );
    }
    return redactions;
  };
  let pathRedactions = 0;

  const scenarios = [];
  for (const [name, width, height] of [
    ["runtime-built-library-populated-wide", 1280, 800],
    ["runtime-built-library-populated-narrow", 400, 844],
  ]) {
    await send("Emulation.setDeviceMetricsOverride", {
      width,
      height,
      deviceScaleFactor: 1,
      mobile: false,
      screenWidth: width,
      screenHeight: height,
    });
    await delay(150);
    await waitForExpression(populatedExpression);
    pathRedactions += await redactTemporaryRootPath();
    const windowSize = await evaluate(
      `({ width: window.innerWidth, height: window.innerHeight })`,
    );
    const state = await evaluate(`(() => {
      const main = document.querySelector(".main-content");
      const library = document.querySelector(".library-page");
      const rows = document.querySelectorAll('[aria-label="committed library file locations"] > li');
      return {
        url: location.href,
        title: document.title,
        state: library?.getAttribute("data-library-state") ?? null,
        heading: document.querySelector("#library-list-title")?.textContent?.trim() ?? null,
        colorScheme: getComputedStyle(document.documentElement).colorScheme,
        rowCount: rows.length,
        reviewAdapter: library?.getAttribute("data-review-adapter") ?? null,
        harnessBadgeRendered: document.body.textContent.includes("Review harness"),
        documentOverflow:
          document.documentElement.scrollWidth > document.documentElement.clientWidth,
        mainOverflow: main !== null && main.scrollWidth > main.clientWidth + 1,
        mainScrollWidth: main?.scrollWidth ?? null,
        mainClientWidth: main?.clientWidth ?? null,
        scrollWidth: document.documentElement.scrollWidth,
        clientWidth: document.documentElement.clientWidth,
      };
    })()`);
    if (state.documentOverflow || state.mainOverflow) {
      throw new Error(`${name}: native renderer horizontal overflow`);
    }
    if (
      state.reviewAdapter !== "native" ||
      state.harnessBadgeRendered ||
      state.state !== "populated" ||
      state.colorScheme !== "dark" ||
      state.rowCount < fixtureFiles.length
    ) {
      throw new Error(`${name}: unexpected native Library state`);
    }
    pathRedactions += await redactTemporaryRootPath();
    const screenshot = await send("Page.captureScreenshot", {
      format: "png",
      captureBeyondViewport: true,
      clip: {
        x: 0,
        y: 0,
        width: Math.ceil(windowSize.width),
        height: Math.ceil(windowSize.height),
        scale: 1,
      },
    });
    const file = path.join(outputDirectory, `${name}.png`);
    const png = Buffer.from(screenshot.data, "base64");
    await writeFile(file, png);
    scenarios.push({
      name,
      viewport: [width, height],
      sha256: createHash("sha256").update(png).digest("hex"),
      ...state,
    });
    console.log(`captured ${name} [${width}x${height}] url=${state.url}`);
  }

  await writeFile(
    path.join(outputDirectory, "runtime-built-evidence.json"),
    `${JSON.stringify(
      {
        generatedAt: new Date().toISOString(),
        startedAt,
        sourceCommitSha,
        executablePath: path
          .relative(process.cwd(), executable)
          .replaceAll("\\", "/"),
        executableSha256,
        executableSize,
        buildCommand: "pnpm build",
        requiredBuildFeatures: ["scan-console"],
        appUrl: "http://tauri.localhost/#/library",
        debugPort: port,
        isolation:
          "temporary LOCALAPPDATA, APPDATA, WEBVIEW2_USER_DATA_FOLDER, and FRUITBOARD_CAPTURE_DATA_DIR; profile cleanup attempted after app exit",
        seed: {
          rootDisplayName,
          rootPathRedacted: true,
          databasePathInsideTemp: true,
          fixtureFileCount: fixtureFiles.length,
          fixtureFiles: fixtureFiles.map((fixture) => fixture.evidence),
          completedScan: {
            state: scanStatus.state,
            runId: scanStatus.runId,
            filesObserved: scanStatus.counters.filesObserved,
            directoriesVisited: scanStatus.counters.directoriesVisited,
            totalFiles: scanStatus.counters.totalFiles,
            lastSuccessfulScanAt: scanStatus.lastSuccessfulScanAt,
          },
          committedLibraryRecords: libraryPage.records.map((record) => ({
            fileName: record.fileName,
            relativePath: record.relativePath,
            byteSize: record.byteSize,
            presence: record.presence,
          })),
          pathRedactions,
        },
        scenarios,
      },
      null,
      2,
    )}\n`,
  );
  console.log(
    "PASS populated native Library capture (" +
      sourceCommitSha.slice(0, 12) +
      "..., " +
      fixtureFiles.length +
      " seeded files, " +
      scenarios.length +
      " viewports).",
  );
} finally {
  try {
    socket?.close();
  } catch {
    // ignore close failures
  }
  if (child?.pid && process.platform === "win32") {
    spawnSync("taskkill", ["/PID", String(child.pid), "/T", "/F"], {
      stdio: "ignore",
      windowsHide: true,
    });
  } else if (child) {
    child.kill();
  }
  await delay(500);
  try {
    await rm(profileRoot, { recursive: true, force: true });
  } catch {
    // WebView2 can keep short-lived profile locks after exit.
  }
}
