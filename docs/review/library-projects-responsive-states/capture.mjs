import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync } from "node:fs";
import { mkdir, rm, writeFile } from "node:fs/promises";
import os from "node:os";
import path from "node:path";
import { setTimeout as delay } from "node:timers/promises";

const baseUrl = process.env.FRUITBOARD_URL ?? "http://127.0.0.1:1420";
const outputDirectory = path.resolve(
  "docs/review/library-projects-responsive-states",
);
const executable =
  [
    process.env.CHROMIUM_EXECUTABLE,
    process.env.LOCALAPPDATA
      ? path.join(
          process.env.LOCALAPPDATA,
          "ms-playwright/chromium-1234/chrome-win64/chrome.exe",
        )
      : undefined,
    "C:/Program Files/Google/Chrome/Application/chrome.exe",
    "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe",
  ].find((candidate) => candidate && existsSync(candidate)) ?? null;

if (executable === null) {
  throw new Error(
    "Set CHROMIUM_EXECUTABLE to a Chromium or Chrome executable for screenshots.",
  );
}

await mkdir(outputDirectory, { recursive: true });
const profileDirectory = path.join(
  os.tmpdir(),
  `fruitboard-responsive-capture-${Date.now()}`,
);
const port = 9333 + Math.floor(Math.random() * 400);
const chrome = spawn(
  executable,
  [
    "--headless=new",
    `--remote-debugging-port=${port}`,
    `--user-data-dir=${profileDirectory}`,
    "--no-first-run",
    "--no-default-browser-check",
    "--disable-gpu",
    "--disable-extensions",
    "--disable-background-networking",
    "--window-size=1280,800",
    "about:blank",
  ],
  { stdio: "ignore" },
);

async function waitForJson(url, timeoutMs = 15000) {
  const started = Date.now();
  while (Date.now() - started < timeoutMs) {
    try {
      const response = await fetch(url);
      if (response.ok) return await response.json();
    } catch {
      // Chrome is still starting its debug endpoint.
    }
    await delay(100);
  }
  throw new Error(`Timed out waiting for ${url}`);
}

let ws;
try {
  await waitForJson(`http://127.0.0.1:${port}/json/version`);
  const targets = await waitForJson(`http://127.0.0.1:${port}/json/list`);
  const target = targets.find((entry) => entry.type === "page");
  if (!target) throw new Error("No page target from Chromium.");
  ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((resolve, reject) => {
    ws.addEventListener("open", resolve, { once: true });
    ws.addEventListener("error", reject, { once: true });
  });

  let nextId = 1;
  const pending = new Map();
  const eventWaiters = new Map();
  ws.addEventListener("message", (event) => {
    const message = JSON.parse(String(event.data));
    if (message.id !== undefined) {
      const waiter = pending.get(message.id);
      if (!waiter) return;
      pending.delete(message.id);
      if (message.error) waiter.reject(new Error(message.error.message));
      else waiter.resolve(message.result);
      return;
    }
    const waiters = eventWaiters.get(message.method);
    if (waiters && waiters.length > 0) {
      eventWaiters.set(message.method, []);
      for (const resolve of waiters) resolve(message.params);
    }
  });
  const send = (method, params = {}) =>
    new Promise((resolve, reject) => {
      const id = nextId++;
      pending.set(id, { resolve, reject });
      ws.send(JSON.stringify({ id, method, params }));
    });
  const waitForEvent = (method, timeoutMs = 15000) =>
    new Promise((resolve, reject) => {
      const timer = setTimeout(
        () => reject(new Error(`Timed out waiting for ${method}`)),
        timeoutMs,
      );
      const wrapped = (params) => {
        clearTimeout(timer);
        resolve(params);
      };
      eventWaiters.set(method, [...(eventWaiters.get(method) ?? []), wrapped]);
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
          "Runtime evaluation failed.",
      );
    }
    return result.result?.value;
  };
  const setViewport = async (width, height) => {
    await send("Emulation.setDeviceMetricsOverride", {
      width,
      height,
      deviceScaleFactor: 1,
      mobile: false,
      screenWidth: width,
      screenHeight: height,
    });
  };
  const openBlankApp = async (width, height) => {
    await setViewport(width, height);
    const loaded = waitForEvent("Page.loadEventFired");
    await send("Page.navigate", { url: baseUrl });
    await loaded;
    await evaluate(`(() => {
      document.querySelector("#root")?.remove();
      const container = document.createElement("div");
      container.id = "root";
      document.body.append(container);
      location.hash = "";
      return true;
    })()`);
  };
  const waitForValue = async (
    expression,
    predicate,
    timeoutMs = 15000,
    description = expression,
  ) => {
    const started = Date.now();
    while (Date.now() - started < timeoutMs) {
      if (predicate(await evaluate(expression))) return;
      await delay(80);
    }
    const debug = await evaluate(`({
      text: document.body.innerText.slice(0, 1200),
      root: document.querySelector("#root")?.innerHTML.slice(0, 600) ?? null,
      hash: location.hash,
    })`);
    throw new Error(
      `Timed out waiting for ${description}\n${JSON.stringify(debug, null, 2)}`,
    );
  };
  const waitForExpression = (expression, timeoutMs = 15000) =>
    waitForValue(expression, Boolean, timeoutMs);
  const waitForText = (text) =>
    waitForValue(
      `Array.from(document.querySelectorAll("body *"), (node) => node.textContent?.trim() ?? "")`,
      (texts) => texts.includes(text),
      15000,
      `text ${JSON.stringify(text)}`,
    );
  const waitForSelector = (selector) =>
    waitForExpression(
      `document.querySelector(${JSON.stringify(selector)}) !== null`,
    );
  const clickAccessibleButton = async (label) => {
    const clicked = await evaluate(`(() => {
      const button = Array.from(document.querySelectorAll("button")).find(
        (candidate) => candidate.getAttribute("aria-label") === ${JSON.stringify(label)},
      );
      if (!(button instanceof HTMLButtonElement)) return false;
      button.click();
      return true;
    })()`);
    if (!clicked) throw new Error(`Button not found: ${label}`);
  };
  const expandProjectSection = async (label) => {
    const clicked = await evaluate(`(() => {
      const summary = Array.from(document.querySelectorAll("summary")).find(
        (candidate) => candidate.querySelector("strong")?.textContent === ${JSON.stringify(label)},
      );
      if (!(summary instanceof HTMLElement)) return false;
      summary.click();
      return true;
    })()`);
    if (!clicked) throw new Error(`Section not found: ${label}`);
  };
  const scrollToSelector = async (selector) => {
    await evaluate(`(() => {
      const node = document.querySelector(${JSON.stringify(selector)});
      if (node instanceof HTMLElement) node.scrollIntoView({ block: "start" });
      return true;
    })()`);
    await delay(120);
  };
  const capture = async (name) => {
    const metrics = await send("Page.getLayoutMetrics");
    const windowSize = await evaluate(
      `({ width: window.innerWidth, height: window.innerHeight })`,
    );
    const width = Math.ceil(windowSize.width);
    const height = Math.max(
      Math.ceil(windowSize.height),
      Math.ceil(metrics.cssContentSize.height),
    );
    const screenshot = await send("Page.captureScreenshot", {
      format: "png",
      captureBeyondViewport: true,
      clip: { x: 0, y: 0, width, height, scale: 1 },
    });
    const file = path.join(outputDirectory, `${name}.png`);
    const png = Buffer.from(screenshot.data, "base64");
    await writeFile(file, png);
    const sha256 = createHash("sha256").update(png).digest("hex");
    const state = await evaluate(`(() => {
      const main = document.querySelector(".main-content");
      const documentOverflow =
        document.documentElement.scrollWidth >
        document.documentElement.clientWidth;
      const mainOverflow =
        main !== null && main.scrollWidth > main.clientWidth + 1;
      return {
        url: location.hash || location.pathname,
        state:
          document.querySelector("[data-library-state]")?.getAttribute("data-library-state") ??
          document.querySelector("[data-projects-state]")?.getAttribute("data-projects-state") ??
          null,
        reviewAdapter:
          document.querySelector("[data-review-adapter]")?.getAttribute("data-review-adapter") ??
          null,
        overflow: documentOverflow || mainOverflow,
        documentOverflow,
        mainOverflow,
        scrollWidth: Math.max(
          document.documentElement.scrollWidth,
          document.body.scrollWidth,
        ),
        mainScrollWidth: main?.scrollWidth ?? null,
        mainClientWidth: main?.clientWidth ?? null,
        innerWidth: document.documentElement.clientWidth,
        viewportWidth: window.innerWidth,
        focus:
          document.activeElement?.getAttribute("aria-label") ||
          document.activeElement?.textContent?.trim() ||
          document.activeElement?.tagName ||
          null,
        heading:
          document.querySelector("main h2")?.textContent?.trim() ??
          document.querySelector("main h1")?.textContent?.trim() ??
          null,
      };
    })()`);
    if (state.overflow) {
      const offenders = await evaluate(`(() => {
        const width = document.documentElement.clientWidth;
        return Array.from(document.querySelectorAll("body *"))
          .map((node) => ({
            node,
            rect: node.getBoundingClientRect(),
          }))
          .filter(
            ({ node, rect }) =>
              rect.right > width + 0.5 ||
              rect.left < -0.5 ||
              node.scrollWidth > node.clientWidth + 1,
          )
          .slice(0, 12)
          .map(({ node, rect }) => ({
            tag: node.tagName,
            className: node.getAttribute("class"),
            ariaLabel: node.getAttribute("aria-label"),
            text: node.textContent?.trim().slice(0, 60),
            left: Math.round(rect.left),
            right: Math.round(rect.right),
            width: Math.round(rect.width),
            clientWidth: node.clientWidth,
            scrollWidth: node.scrollWidth,
            overflowX: getComputedStyle(node).overflowX,
            whiteSpace: getComputedStyle(node).whiteSpace,
          }))
          .concat([
            {
              scrollWidth: document.documentElement.scrollWidth,
              bodyScrollWidth: document.body.scrollWidth,
              innerWidth,
              clientWidth: document.documentElement.clientWidth,
              bodyWidth: Math.round(document.body.getBoundingClientRect().width),
              rootWidth: Math.round(document.querySelector("#root").getBoundingClientRect().width),
            },
          ]);
      })()`);
      throw new Error(
        `${name}: horizontal overflow (document ${state.scrollWidth}/${state.innerWidth}, main ${state.mainScrollWidth}/${state.mainClientWidth})\n${JSON.stringify(offenders, null, 2)}`,
      );
    }
    return { name, viewport: [width, height], sha256, ...state };
  };

  await send("Page.enable");
  await send("Runtime.enable");

  const recordsSource = `
    const records = [
      {
        locationId: "location-glass",
        rootId: rootA.id,
        rootDisplayName: rootA.displayName,
        rootCanonicalPath: rootA.canonicalPath,
        fileName: "Glass take 7.flp",
        relativePath: "Arrangement\\\\Glass take 7.flp",
        byteSize: "4833280",
        modifiedAt: "2026-12-14T14:08:00.000Z",
        presence: "present",
      },
      {
        locationId: "location-missing",
        rootId: rootA.id,
        rootDisplayName: rootA.displayName,
        rootCanonicalPath: rootA.canonicalPath,
        fileName: "Night sketch.flp",
        relativePath: "Archive\\\\Night sketch.flp",
        byteSize: "16384",
        modifiedAt: "2026-12-11T09:22:00.000Z",
        presence: "missing",
      },
      {
        locationId: "location-long",
        rootId: rootA.id,
        rootDisplayName: rootA.displayName,
        rootCanonicalPath: rootA.canonicalPath,
        fileName: "Long arrangement name \u202Egnp.02\u202C.flp",
        relativePath: "Ideas\\\\Long arrangement name.flp",
        byteSize: "1048576",
        modifiedAt: "2026-12-09T18:20:00.000Z",
        presence: "present",
      },
      {
        locationId: "location-strings",
        rootId: rootA.id,
        rootDisplayName: rootA.displayName,
        rootCanonicalPath: rootA.canonicalPath,
        fileName: "Strings and pads.flp",
        relativePath: "Sessions\\\\Strings and pads.flp",
        byteSize: "204800",
        modifiedAt: "2026-12-08T11:05:00.000Z",
        presence: "present",
      },
      {
        locationId: "location-vocal",
        rootId: rootA.id,
        rootDisplayName: rootA.displayName,
        rootCanonicalPath: rootA.canonicalPath,
        fileName: "Vocal comp.flp",
        relativePath: "Sessions\\\\Vocal comp.flp",
        byteSize: "81920",
        modifiedAt: "2026-12-07T16:45:00.000Z",
        presence: "present",
      },
    ];
  `;

  const mountLibrary = async (mode, width, height) => {
    await openBlankApp(width, height);
    await evaluate(`(async () => {
      const { createFakePlatform } = await import("/src/platform/fake.ts");
      const { createFakeLibraryScanAdapter } = await import("/src/library/fake.ts");
      const { mountFruitboard } = await import("/src/mount.tsx");
      const fixture = await import("/src/library/projectDetails.fixture.ts");
      const platform = createFakePlatform();
      const rootA = await platform.addScanRoot("Projects", "C:\\\\Synthetic\\\\Music\\\\Projects");
      const rootB = await platform.addScanRoot("Archive", "D:\\\\Synthetic\\\\Archive");
      ${recordsSource}
      const mode = ${JSON.stringify(mode)};
      let adapter;
      let mountAdapter;
      if (mode === "loading") {
        const base = createFakeLibraryScanAdapter({ roots: [rootA], files: records });
        adapter = {
          ...base,
          getConsoleState: () => Promise.resolve({ enabled: true, runtimeAvailable: true }),
          getLibraryPage: () => new Promise(() => {}),
          listScanStatuses: () => new Promise(() => {}),
        };
        mountAdapter = adapter;
      } else if (mode === "empty") {
        adapter = createFakeLibraryScanAdapter();
        mountAdapter = adapter;
      } else if (mode === "error") {
        adapter = createFakeLibraryScanAdapter({ roots: [rootA], files: records });
        adapter.setPageError("unavailable");
        mountAdapter = adapter;
      } else if (mode === "offline-missing") {
        adapter = createFakeLibraryScanAdapter({
          roots: [rootA],
          files: records,
          projectDetails: {
            "location-missing": {
              ...fixture.savedDetails(),
              rootId: rootA.id,
              locationId: "location-missing",
            },
          },
        });
        adapter.completeScan(rootA.id);
        mountAdapter = adapter;
      } else if (mode === "offline-live") {
        const base = createFakeLibraryScanAdapter({ roots: [rootA], files: records });
        adapter = {
          ...base,
          subscribe(listener, onStateChange) {
            onStateChange?.("unavailable");
            return () => {};
          },
        };
        adapter.completeScan(rootA.id);
        mountAdapter = adapter;
      } else if (mode === "offline-stopped") {
        const base = createFakeLibraryScanAdapter({ roots: [rootA], files: records });
        adapter = {
          ...base,
          getConsoleState: () =>
            Promise.resolve({ enabled: true, runtimeAvailable: false }),
        };
        adapter.completeScan(rootA.id);
        mountAdapter = adapter;
      } else if (mode === "offline-disabled") {
        adapter = createFakeLibraryScanAdapter({
          roots: [rootA],
          files: records,
          consoleEnabled: false,
        });
        mountAdapter = adapter;
      } else if (mode === "offline-noadapter") {
        adapter = undefined;
        mountAdapter = undefined;
      } else {
        adapter = createFakeLibraryScanAdapter({
          roots: [rootA, rootB],
          files: records,
          projectDetails: {
            "location-glass": {
              ...fixture.savedDetails(),
              rootId: rootA.id,
              locationId: "location-glass",
            },
          },
        });
        adapter.completeScan(rootA.id);
        adapter.completeScan(rootB.id);
        mountAdapter = adapter;
      }
      window.__reviewAdapter = adapter;
      location.hash = "/library";
      mountFruitboard(document.querySelector("#root"), platform, mountAdapter, undefined, {
        libraryRenderContext: "review-harness",
      });
      return true;
    })()`);
  };

  const mountProjects = async (mode, width, height, options = {}) => {
    await openBlankApp(width, height);
    await evaluate(`(async () => {
      const { createFakeLibraryScanAdapter } = await import("/src/library/fake.ts");
      const { mountProjectsReview } = await import("/src/library/ProjectsReviewHarness.tsx");
      const fixture = await import("/src/library/projectDetails.fixture.ts");
      const identity = fixture.identity;
      const record = {
        ...identity,
        rootDisplayName: "Projects",
        rootCanonicalPath: "C:\\\\Synthetic\\\\Music\\\\Projects",
        fileName: "Glass take 7.flp",
        relativePath: "Arrangement\\\\Glass take 7.flp",
        byteSize: "4833280",
        modifiedAt: "2026-12-14T14:08:00.000Z",
        presence: ${JSON.stringify(options.presence ?? "present")},
      };
      const mode = ${JSON.stringify(mode)};
      let adapter;
      if (mode === "loading") {
        adapter = {
          ...createFakeLibraryScanAdapter(),
          getProjectDetails: () => new Promise(() => {}),
        };
      } else if (mode === "empty") {
        adapter = {
          ...createFakeLibraryScanAdapter(),
          getProjectDetails: () =>
            Promise.resolve({
              ...identity,
              state: "no_current",
              analysis: { state: "not_current", attempts: null, reason: null },
            }),
        };
      } else if (mode === "error") {
        adapter = {
          ...createFakeLibraryScanAdapter(),
          getProjectDetails: () => Promise.reject(new Error("synthetic read failure")),
        };
      } else if (mode === "offline-older") {
        adapter = createFakeLibraryScanAdapter();
        delete adapter.getProjectDetails;
        delete adapter.openInFlStudio;
        delete adapter.openContainingFolder;
      } else if (mode === "offline-changed") {
        adapter = createFakeLibraryScanAdapter({
          projectDetails: {
            [record.locationId]: {
              ...fixture.savedDetails(),
              analysis: {
                state: "stale",
                attempts: 1,
                reason: "source_changed",
              },
            },
          },
        });
      } else {
        adapter = createFakeLibraryScanAdapter({
          projectDetails: { [record.locationId]: fixture.savedDetails() },
        });
      }
      mountProjectsReview(document.querySelector("#root"), {
        adapter,
        record,
        stage: ${JSON.stringify(options.stage ?? { builtInKey: "arrangement" })},
        sourceEligible: ${JSON.stringify(options.sourceEligible ?? true)},
      });
      return true;
    })()`);
  };

  const scenarios = [];
  const run = async (name, prepare, readyExpression, action) => {
    if (process.env.ONLY_SCENARIO && !name.includes(process.env.ONLY_SCENARIO))
      return;
    const { mode, width, height, options } = prepare;
    if (prepare.kind === "library") await mountLibrary(mode, width, height);
    else await mountProjects(mode, width, height, prepare);
    await waitForExpression(prepare.readyExpression ?? readyExpression);
    if (action) await action();
    if (prepare.textScale) {
      await evaluate(
        `document.documentElement.style.fontSize = "${prepare.textScale}px"; true`,
      );
      await delay(100);
    }
    await delay(120);
    const evidence = await capture(name);
    scenarios.push(evidence);
    console.log(
      `captured ${name} [${evidence.viewport.join("x")}] state=${evidence.state}`,
    );
  };

  const libraryModes = {
    populated: `document.querySelector('[data-library-state="populated"]') && document.querySelector('[data-library-state="populated"]').textContent.includes("Glass take 7.flp")`,
    loading: `document.querySelector('[data-library-state="loading"]')`,
    empty: `document.querySelector('[data-library-state="empty"]') && document.body.textContent.includes("No committed files yet")`,
    error: `document.querySelector('[data-library-state="error"]') && document.body.textContent.includes("Library results unavailable")`,
    "offline-missing": `document.querySelector('[data-presence="missing"]')`,
    "offline-live": `document.body.textContent.includes("Live scan updates are not connected")`,
    "offline-stopped": `document.body.textContent.includes("Scanning has stopped in this session")`,
    "offline-disabled": `document.querySelector('[data-library-state="disabled"]') && document.body.textContent.includes("Library scanning is not enabled in this build")`,
    "offline-noadapter": `document.body.textContent.includes("Library scanning is not enabled")`,
  };

  for (const [name, mode, width, height, options] of [
    ["library-populated-wide", "populated", 1280, 800, {}],
    ["library-populated-1100", "populated", 1100, 800, {}],
    ["library-populated-narrow", "populated", 390, 844, {}],
    ["library-populated-320", "populated", 320, 844, {}],
    [
      "library-populated-expanded-wide",
      "populated",
      1280,
      800,
      {
        action: async () => {
          await clickAccessibleButton("Project details Glass take 7.flp");
          await waitForText("Saved project details");
          await waitForText("120 BPM");
          await scrollToSelector(".project-details__body");
        },
      },
    ],
    [
      "library-populated-expanded-narrow",
      "populated",
      390,
      844,
      {
        action: async () => {
          await clickAccessibleButton("Project details Glass take 7.flp");
          await waitForText("Saved project details");
          await waitForText("120 BPM");
        },
      },
    ],
    ["library-populated-narrow-200", "populated", 390, 844, { textScale: 32 }],
    ["library-loading-wide", "loading", 1280, 800, {}],
    ["library-loading-narrow", "loading", 390, 844, {}],
    ["library-empty-wide", "empty", 1280, 800, {}],
    ["library-empty-narrow", "empty", 390, 844, {}],
    ["library-error-wide", "error", 1280, 800, {}],
    ["library-error-narrow", "error", 390, 844, {}],
    [
      "library-offline-missing-wide",
      "offline-missing",
      1280,
      800,
      {
        action: async () => {
          await clickAccessibleButton("Project details Night sketch.flp");
          await waitForText(
            "The project file is missing, so it cannot be opened. The Library record is kept until a later scan finds the file again.",
          );
          await scrollToSelector(".project-details__body");
        },
      },
    ],
    [
      "library-offline-missing-narrow",
      "offline-missing",
      390,
      844,
      {
        action: async () => {
          await clickAccessibleButton("Project details Night sketch.flp");
          await waitForText(
            "The project file is missing, so it cannot be opened. The Library record is kept until a later scan finds the file again.",
          );
        },
      },
    ],
    [
      "library-offline-live-wide",
      "offline-live",
      1280,
      800,
      {
        action: async () => {
          await scrollToSelector(".library-scan-panel");
        },
      },
    ],
    [
      "library-offline-stopped-wide",
      "offline-stopped",
      1280,
      800,
      {
        action: async () => {
          await scrollToSelector(".library-scan-panel");
        },
      },
    ],
    ["library-offline-disabled-wide", "offline-disabled", 1280, 800, {}],
    ["library-offline-noadapter-wide", "offline-noadapter", 1280, 800, {}],
  ]) {
    await run(
      name,
      { kind: "library", mode, width, height, ...options },
      libraryModes[mode],
      options.action,
    );
  }

  const projectsModes = {
    populated: `document.querySelector('[data-projects-state="populated"]') && document.body.textContent.includes("120 BPM")`,
    loading: `document.querySelector('[data-projects-state="loading"]')`,
    empty: `document.querySelector('[data-projects-state="empty"]')`,
    error: `document.querySelector('[data-projects-state="error"]')`,
    "offline-missing": `document.querySelector('[data-projects-state="offline"]') && document.querySelector(".library-presence--missing")`,
    "offline-older": `document.querySelector('[data-projects-state="offline"]') && document.body.textContent.includes("Open actions are unavailable in this version of Fruitboard.")`,
    "offline-changed": `document.querySelector('[data-projects-state="offline"]') && document.body.textContent.includes("File changed")`,
  };

  for (const [name, mode, width, height, options] of [
    ["projects-populated-wide", "populated", 1280, 800, {}],
    ["projects-populated-1100", "populated", 1100, 800, {}],
    ["projects-populated-narrow", "populated", 390, 844, {}],
    ["projects-populated-320", "populated", 320, 844, {}],
    [
      "projects-populated-expanded-wide",
      "populated",
      1280,
      800,
      {
        action: async () => {
          await expandProjectSection("Project timeline");
          await expandProjectSection("Channels and instruments");
          await waitForText("Fixture Synth A");
          await scrollToSelector(".project-sections");
        },
      },
    ],
    [
      "projects-populated-expanded-narrow",
      "populated",
      390,
      844,
      {
        action: async () => {
          await expandProjectSection("Project timeline");
          await waitForText("Project created");
        },
      },
    ],
    ["projects-populated-narrow-200", "populated", 390, 844, { textScale: 32 }],
    ["projects-loading-wide", "loading", 1280, 800, {}],
    ["projects-loading-narrow", "loading", 390, 844, {}],
    ["projects-empty-wide", "empty", 1280, 800, {}],
    ["projects-empty-narrow", "empty", 390, 844, {}],
    ["projects-error-wide", "error", 1280, 800, {}],
    ["projects-error-narrow", "error", 390, 844, {}],
    [
      "projects-offline-missing-wide",
      "populated",
      1280,
      800,
      { presence: "missing" },
    ],
    [
      "projects-offline-missing-narrow",
      "populated",
      390,
      844,
      { presence: "missing" },
    ],
    [
      "projects-offline-disabled-root-wide",
      "populated",
      1280,
      800,
      {
        sourceEligible: false,
        readyExpression: `document.querySelector('[data-projects-state="offline"]') && document.body.textContent.includes("Open actions are available when this project comes from an enabled scan root.")`,
      },
    ],
    ["projects-offline-older-wide", "offline-older", 1280, 800, {}],
    ["projects-offline-changed-wide", "offline-changed", 1280, 800, {}],
  ]) {
    const effectiveMode =
      mode === "populated" && options.presence === "missing"
        ? "offline-missing"
        : mode === "populated" && options.sourceEligible === false
          ? "populated"
          : mode;
    await run(
      name,
      { kind: "projects", mode, width, height, ...options },
      projectsModes[effectiveMode] ??
        projectsModes[
          options.presence === "missing" ? "offline-missing" : "populated"
        ],
      options.action,
    );
  }

  const duplicateHashes = new Map();
  for (const scenario of scenarios) {
    const previous = duplicateHashes.get(scenario.sha256);
    if (previous !== undefined) {
      throw new Error(
        `${scenario.name} is byte-identical to ${previous} (${scenario.sha256})`,
      );
    }
    duplicateHashes.set(scenario.sha256, scenario.name);
  }

  const breakpointChecks = [];
  if (!process.env.ONLY_SCENARIO) {
    const gridCount = `(selector) => {
      const value = getComputedStyle(document.querySelector(selector)).gridTemplateColumns;
      return value.split(/\\s+/).filter((track) => track && track !== "none").length;
    }`;
    for (const width of [1057, 1056, 769, 768, 767, 577, 576, 390, 320]) {
      await mountLibrary("populated", width, 800);
      await waitForExpression(libraryModes.populated);
      await clickAccessibleButton("Project details Glass take 7.flp");
      await waitForText("120 BPM");
      const measured = await evaluate(`(() => {
        const gridCount = ${gridCount};
        const paginationLabel = document.querySelector(".library-pagination > span");
        return {
          shellColumns: gridCount(".app-shell"),
          toolbarColumns: gridCount(".library-controls"),
          recordColumns: gridCount(".library-record-item article"),
          scanFactColumns: gridCount(".library-scan-facts"),
          readoutColumns: gridCount(".project-readouts"),
          paginationOrder: paginationLabel
            ? getComputedStyle(paginationLabel).order
            : null,
          paginationFlexBasis: paginationLabel
            ? getComputedStyle(paginationLabel).flexBasis
            : null,
          detailsButtonMinHeight: getComputedStyle(
            document.querySelector(".library-record-item .project-details > button"),
          ).minBlockSize,
          fileIconDisplay: getComputedStyle(
            document.querySelector(".library-file__icon"),
          ).display,
        };
      })()`);
      const narrowShell = width <= 768;
      const expected = {
        shellColumns: narrowShell ? 1 : 2,
        toolbarColumns: narrowShell ? 1 : width <= 1056 ? 2 : 4,
        recordColumns: narrowShell ? 1 : width <= 1056 ? 2 : 4,
        scanFactColumns: narrowShell ? 2 : 3,
        paginationOrder: width <= 576 ? "-1" : "0",
        paginationFlexBasis: width <= 576 ? "100%" : "auto",
        detailsButtonMinHeight: narrowShell ? "48px" : "40px",
      };
      for (const [key, value] of Object.entries(expected)) {
        if (measured[key] !== value) {
          throw new Error(
            `Library breakpoint ${width}px: ${key} expected ${JSON.stringify(value)}, measured ${JSON.stringify(measured[key])}`,
          );
        }
      }
      if (!(measured.readoutColumns >= 1)) {
        throw new Error(`Library ${width}px readouts did not render.`);
      }
      breakpointChecks.push({ view: "library", width, ...measured });
    }
    for (const width of [1057, 1056, 768, 767, 390]) {
      await mountProjects("populated", width, 800, {
        stage: { builtInKey: "arrangement" },
      });
      await waitForExpression(projectsModes.populated);
      const measured = await evaluate(`(() => {
        const gridCount = ${gridCount};
        return {
          shellColumns: gridCount(".app-shell"),
          headerColumns: gridCount(".projects-header"),
          summaryColumns: gridCount(".projects-summary"),
          sketchToken: getComputedStyle(document.documentElement)
            .getPropertyValue("--color-library-stage-sketch")
            .trim(),
          openButtonMinHeight: getComputedStyle(
            document.querySelector(".projects-action-bar .library-button"),
          ).minBlockSize,
        };
      })()`);
      const narrowShell = width <= 768;
      const expected = {
        shellColumns: narrowShell ? 1 : 2,
        headerColumns: width > 1056 ? 2 : 1,
        summaryColumns: narrowShell ? 1 : width <= 1056 ? 2 : 3,
        sketchToken: "#2e62d6",
        openButtonMinHeight: narrowShell ? "48px" : "40px",
      };
      for (const [key, value] of Object.entries(expected)) {
        if (measured[key] !== value) {
          throw new Error(
            `Projects breakpoint ${width}px: ${key} expected ${JSON.stringify(value)}, measured ${JSON.stringify(measured[key])}`,
          );
        }
      }
      breakpointChecks.push({ view: "projects", width, ...measured });
    }
    console.log(
      `PASS ${breakpointChecks.length} breakpoint measurements across 66rem, 48rem, and 36rem steps.`,
    );
  }

  const scopeChecks = [];
  if (!process.env.ONLY_SCENARIO) {
    await openBlankApp(1280, 800);
    await evaluate(`(async () => {
      const { createFakePlatform } = await import("/src/platform/fake.ts");
      const { createFakeBoardAdapter, makeBoardProject } = await import("/src/board/fake.ts");
      const { mountFruitboard } = await import("/src/mount.tsx");
      const platform = createFakePlatform();
      const project = makeBoardProject({
        projectFileId: "scope-check-project",
        fileName: "Scope check.flp",
      });
      const board = createFakeBoardAdapter({
        projects: [project],
        totalProjects: 1,
        counts: [
          { stageId: "ws_idea", totalCount: 1 },
          { stageId: "ws_sketch", totalCount: 0 },
          { stageId: "ws_arrangement", totalCount: 0 },
          { stageId: "ws_mix", totalCount: 0 },
          { stageId: "ws_finished", totalCount: 0 },
        ],
      });
      location.hash = "/board";
      mountFruitboard(document.querySelector("#root"), platform, undefined, board);
      return true;
    })()`);
    await waitForSelector(".board-card__action");
    const boardStyle = await evaluate(`(() => {
      const action = document.querySelector(".board-card__action");
      const style = getComputedStyle(action);
      return {
        boardState: document.querySelector("[data-board-state]")?.getAttribute("data-board-state") ?? null,
        borderRadius: style.borderRadius,
        minHeight: style.minHeight,
        fontWeight: style.fontWeight,
        paddingInline: style.paddingInline,
      };
    })()`);
    if (
      boardStyle.borderRadius === "3px" ||
      boardStyle.minHeight !== "48px" ||
      boardStyle.fontWeight !== "600"
    ) {
      throw new Error(
        `Board button styling changed by Library/Projects CSS: ${JSON.stringify(boardStyle)}`,
      );
    }
    scopeChecks.push({ view: "board", ...boardStyle });
    console.log(
      `PASS Board scope check (${boardStyle.borderRadius}, ${boardStyle.minHeight}, weight ${boardStyle.fontWeight}).`,
    );
  }

  await writeFile(
    path.join(outputDirectory, "evidence.json"),
    `${JSON.stringify(
      {
        generatedAt: new Date().toISOString(),
        baseUrl,
        scenarios,
        breakpointChecks,
        scopeChecks,
      },
      null,
      2,
    )}\n`,
  );
  console.log(
    `PASS ${scenarios.length} rendered state screenshots with no horizontal overflow.`,
  );
} finally {
  try {
    ws?.close();
  } catch {
    // ignore
  }
  chrome.kill();
  await delay(300);
  try {
    await rm(profileDirectory, { recursive: true, force: true });
  } catch {
    // Chromium can keep short-lived profile locks after exiting.
  }
}
