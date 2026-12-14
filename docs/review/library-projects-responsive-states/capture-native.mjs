import { spawn, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, readFileSync } from "node:fs";
import { mkdir, rm, writeFile } from "node:fs/promises";
import os from "node:os";
import path from "node:path";
import process from "node:process";
import { setTimeout as delay } from "node:timers/promises";

const outputDirectory = path.resolve(
  "docs/review/library-projects-responsive-states",
);
const executable = path.resolve(
  process.env.FRUITBOARD_EXECUTABLE ?? "target/release/fruitboard-desktop.exe",
);
if (!existsSync(executable)) {
  throw new Error(
    `Built executable not found at ${executable}. Run pnpm build first or set FRUITBOARD_EXECUTABLE.`,
  );
}
const executableBytes = readFileSync(executable);
const executableSha256 = createHash("sha256")
  .update(executableBytes)
  .digest("hex");
const executableSize = executableBytes.length;
const startedAt = new Date().toISOString();
const profileRoot = path.join(
  os.tmpdir(),
  `fruitboard-native-capture-${Date.now()}`,
);
const localAppData = path.join(profileRoot, "LocalAppData");
const appData = path.join(profileRoot, "AppData");
const webViewData = path.join(profileRoot, "WebView2");
const port = 9333 + Math.floor(Math.random() * 400);
await mkdir(outputDirectory, { recursive: true });
await mkdir(localAppData, { recursive: true });
await mkdir(appData, { recursive: true });
await mkdir(webViewData, { recursive: true });

const child = spawn(executable, [], {
  env: {
    ...process.env,
    LOCALAPPDATA: localAppData,
    APPDATA: appData,
    WEBVIEW2_USER_DATA_FOLDER: webViewData,
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}`,
  },
  stdio: "ignore",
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

let socket;
try {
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

  const scenarios = [];
  for (const [name, width, height] of [
    ["runtime-built-library-disabled-wide", 1280, 800],
    ["runtime-built-library-disabled-narrow", 390, 844],
  ]) {
    await send("Emulation.setDeviceMetricsOverride", {
      width,
      height,
      deviceScaleFactor: 1,
      mobile: false,
      screenWidth: width,
      screenHeight: height,
    });
    await evaluate(`location.hash = "#/library"`);
    await waitForExpression(
      `document.querySelector('[data-library-state="disabled"]') !== null`,
    );
    await delay(300);
    const metrics = await send("Page.getLayoutMetrics");
    const windowSize = await evaluate(
      `({ width: window.innerWidth, height: window.innerHeight })`,
    );
    const screenshot = await send("Page.captureScreenshot", {
      format: "png",
      captureBeyondViewport: true,
      clip: {
        x: 0,
        y: 0,
        width: Math.ceil(windowSize.width),
        height: Math.max(
          Math.ceil(windowSize.height),
          Math.ceil(metrics.cssContentSize.height),
        ),
        scale: 1,
      },
    });
    const file = path.join(outputDirectory, `${name}.png`);
    const png = Buffer.from(screenshot.data, "base64");
    await writeFile(file, png);
    const state = await evaluate(`(() => {
      const main = document.querySelector(".main-content");
      return {
        url: location.href,
        title: document.title,
        state:
          document.querySelector("[data-library-state]")?.getAttribute("data-library-state") ??
          null,
        heading:
          document.querySelector("main h2")?.textContent?.trim() ?? null,
        text: document.querySelector("main")?.innerText.slice(0, 500) ?? null,
        reviewAdapter:
          document.querySelector("[data-review-adapter]")?.getAttribute("data-review-adapter") ??
          null,
        harnessBadgeRendered: document.body.textContent.includes("Review harness"),
        documentOverflow:
          document.documentElement.scrollWidth >
          document.documentElement.clientWidth,
        mainOverflow:
          main !== null && main.scrollWidth > main.clientWidth + 1,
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
      state.reviewAdapter === "fake-or-proposed" ||
      state.harnessBadgeRendered
    ) {
      throw new Error(`${name}: review harness rendered in the built app`);
    }
    if (state.state !== "disabled") {
      throw new Error(`${name}: unexpected native state ${state.state}`);
    }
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
        executablePath: path
          .relative(process.cwd(), executable)
          .replaceAll("\\", "/"),
        executableSha256,
        executableSize,
        buildCommand: "pnpm build",
        appUrl: "http://tauri.localhost/#/library",
        debugPort: port,
        isolation:
          "temporary LOCALAPPDATA, APPDATA and WEBVIEW2_USER_DATA_FOLDER",
        scenarios,
      },
      null,
      2,
    )}\n`,
  );
  console.log(
    `PASS built app runtime verification (${executableSha256.slice(0, 12)}…, ${scenarios.length} viewports).`,
  );
} finally {
  try {
    socket?.close();
  } catch {
    // ignore close failures
  }
  if (process.platform === "win32") {
    spawnSync("taskkill", ["/PID", String(child.pid), "/T", "/F"], {
      stdio: "ignore",
    });
  } else {
    child.kill();
  }
  await delay(500);
  try {
    await rm(profileRoot, { recursive: true, force: true });
  } catch {
    // WebView2 can keep short-lived profile locks after exit.
  }
}
