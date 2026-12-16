#!/usr/bin/env node
// Phase 7 audio streaming measurement harness (measurement tooling only).
//
// This script generates deterministic synthetic WAV/MP3/FLAC masters and
// variant files, serves them through a local HTTP harness that mirrors the
// issue #506 native media protocol contract (single global session, bounded
// single-range responses, 16 MiB response cap, 4-request concurrency cap,
// fixed errors), and drives the installed Chromium/Edge engine over CDP to
// measure browser request/seek behavior and decoder limits.
//
// It is not the native Tauri protocol handler and it does not change or
// replace application code. Raw output is written outside Git.

import { spawn } from "node:child_process";
import { randomBytes } from "node:crypto";
import { createServer, request as httpRequestFn } from "node:http";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { open } from "node:fs/promises";
import { cpus, freemem, platform, release, totalmem } from "node:os";
import { basename, join, resolve } from "node:path";
import { tmpdir } from "node:os";
import process from "node:process";
import {
  DECODER_VARIANT_FIXTURES,
  MASTER_FIXTURES,
  MAX_MEDIA_FILE_BYTES,
  MAX_RESPONSE_BYTES,
  PROBE_BYTES,
  generateFixtures,
} from "./lib/synthetic-audio-masters.mjs";

const SESSION_TTL_MS = 10 * 60 * 1000;
const MAX_CONCURRENT_REQUESTS = 4;
const FIXED_ERROR_BODY = Buffer.from("Media unavailable.\n");
const RANGE_ERROR_BODY = Buffer.from("Requested range not satisfiable.\n");
const MEDIA_CONTENT_TYPES = {
  wav: "audio/wav",
  mp3: "audio/mpeg",
  flac: "audio/flac",
};

function parseArguments() {
  const result = {
    evidence: null,
    browser: null,
    scenario: "all",
    reuseFixtures: false,
  };
  for (let index = 2; index < process.argv.length; index += 1) {
    const flag = process.argv[index];
    const value = process.argv[index + 1];
    if (flag === "--evidence" && value) {
      result.evidence = resolve(value);
      index += 1;
    } else if (flag === "--browser" && value) {
      result.browser = resolve(value);
      index += 1;
    } else if (flag === "--scenario" && value) {
      result.scenario = value;
      index += 1;
    } else if (flag === "--reuse-fixtures") {
      result.reuseFixtures = true;
    } else {
      throw new Error(`Unknown or incomplete argument: ${flag}`);
    }
  }
  if (!result.evidence) {
    throw new Error(
      "Usage: node scripts/measure-phase7-audio-streaming.mjs --evidence <directory> [--browser <executable>] [--scenario all|streaming|single-stream|decoder|self-check] [--reuse-fixtures]",
    );
  }
  if (
    !["all", "streaming", "single-stream", "decoder", "self-check"].includes(
      result.scenario,
    )
  ) {
    throw new Error("Unsupported --scenario value");
  }
  return result;
}

function findBrowser(explicitPath) {
  if (explicitPath) {
    if (!existsSync(explicitPath)) {
      throw new Error(`Browser executable not found: ${explicitPath}`);
    }
    return explicitPath;
  }
  const candidates = [
    process.env.FRUITBOARD_MEASURE_BROWSER,
    process.env["ProgramFiles(x86)"]
      ? join(
          process.env["ProgramFiles(x86)"],
          "Microsoft",
          "Edge",
          "Application",
          "msedge.exe",
        )
      : null,
    process.env.ProgramFiles
      ? join(
          process.env.ProgramFiles,
          "Microsoft",
          "Edge",
          "Application",
          "msedge.exe",
        )
      : null,
  ].filter(Boolean);
  for (const candidate of candidates) {
    if (existsSync(candidate)) {
      return candidate;
    }
  }
  throw new Error(
    "No Chromium/Edge executable found; pass --browser or set FRUITBOARD_MEASURE_BROWSER.",
  );
}

function getGitCommit() {
  return new Promise((resolvePromise) => {
    const child = spawn("git", ["rev-parse", "HEAD"], {
      stdio: ["ignore", "pipe", "ignore"],
    });
    let output = "";
    child.stdout.setEncoding("utf8");
    child.stdout.on("data", (chunk) => {
      output += chunk;
    });
    child.on("close", () => resolvePromise(output.trim() || null));
    child.on("error", () => resolvePromise(null));
  });
}

function parseMediaRange(header, size) {
  if (size === 0) {
    return null;
  }
  const lowered = header.trim().toLowerCase();
  if (!lowered.startsWith("bytes=")) {
    return null;
  }
  const spec = lowered.slice("bytes=".length);
  if (spec.length === 0 || spec.includes(",") || /[ \t]/u.test(spec)) {
    return null;
  }
  const dash = spec.indexOf("-");
  if (dash < 0) {
    return null;
  }
  const startText = spec.slice(0, dash);
  const endText = spec.slice(dash + 1);
  if (endText.includes("-")) {
    return null;
  }
  const parseDigits = (text) => {
    if (text.length === 0 || !/^[0-9]+$/u.test(text)) {
      return null;
    }
    const value = Number(text);
    return Number.isSafeInteger(value) ? value : null;
  };
  if (startText.length === 0) {
    const suffix = parseDigits(endText);
    if (suffix === null || suffix === 0) {
      return null;
    }
    return { start: Math.max(0, size - suffix), end: size - 1 };
  }
  const start = parseDigits(startText);
  if (start === null || start >= size) {
    return null;
  }
  let end;
  if (endText.length === 0) {
    end = size - 1;
  } else {
    const parsedEnd = parseDigits(endText);
    if (parsedEnd === null) {
      return null;
    }
    end = Math.min(parsedEnd, size - 1);
  }
  if (end < start) {
    return null;
  }
  return { start, end };
}

async function readFileRange(path, start, length) {
  const handle = await open(path, "r");
  try {
    const buffer = Buffer.alloc(length);
    let written = 0;
    while (written < length) {
      const { bytesRead } = await handle.read(
        buffer,
        written,
        length - written,
        start + written,
      );
      if (bytesRead === 0) {
        break;
      }
      written += bytesRead;
    }
    return written === length ? buffer : buffer.subarray(0, written);
  } finally {
    await handle.close();
  }
}

class ProtocolHarness {
  constructor() {
    this.allowedOrigins = new Set();
    this.current = null;
    this.generation = 0;
    this.sessionCounter = 0;
    this.inFlight = 0;
    this.peakInFlight = 0;
    this.requests = [];
    this.requestSequence = 0;
    this.phase = "between";
    this.phaseWindows = [];
    this.mediaPort = null;
  }

  addAllowedOrigin(origin) {
    this.allowedOrigins.add(origin);
  }

  setMediaPort(port) {
    this.mediaPort = port;
  }

  beginPhase(name) {
    const startedAt = Date.now();
    this.phase = name;
    const window = { name, startedAt, endedAt: null };
    this.phaseWindows.push(window);
    return window;
  }

  endPhase() {
    const openWindow = [...this.phaseWindows]
      .reverse()
      .find((item) => item.endedAt === null);
    if (openWindow) {
      openWindow.endedAt = Date.now();
    }
    this.phase = "between";
  }

  mintSession(fixture, { tag = null, ttlMs = SESSION_TTL_MS } = {}) {
    this.generation += 1;
    this.sessionCounter += 1;
    const token = randomBytes(32).toString("hex");
    const sessionTag = tag ?? `session-${this.sessionCounter}`;
    const current = {
      token,
      sessionId: `session-${this.sessionCounter}`,
      sessionTag,
      fixture,
      generation: this.generation,
      expiresAtMs: Date.now() + ttlMs,
      ttlMs,
    };
    this.current = current;
    return {
      url: `http://127.0.0.1:${this.mediaPort}/play?token=${token}`,
      sessionId: current.sessionId,
      sessionTag,
      expiresAtMs: current.expiresAtMs,
      generation: current.generation,
    };
  }

  revokeCurrent() {
    this.current = null;
  }

  corsHeaders(origin) {
    if (origin && this.allowedOrigins.has(origin)) {
      return [
        ["Access-Control-Allow-Origin", origin],
        ["Vary", "Origin"],
      ];
    }
    return [];
  }

  sendFixed(res, status, options = {}) {
    const headers = {
      "Content-Type": "text/plain",
      "Cache-Control": "no-store",
      "X-Content-Type-Options": "nosniff",
    };
    if (status === 405) {
      headers.Allow = "GET, HEAD";
    }
    const body = FIXED_ERROR_BODY;
    if (options.contentRange) {
      headers["Content-Range"] = options.contentRange;
    }
    headers["Content-Length"] = String(body.length);
    res.writeHead(status, headers);
    res.end(options.head ? undefined : body);
    return {
      status,
      contentRange: options.contentRange ?? null,
      contentLength: body.length,
      bodyBytes: options.head ? 0 : body.length,
    };
  }

  async handleRequest(request, response) {
    const startedAt = Date.now();
    const method = request.method ?? "";
    const rawUrl = request.url ?? "";
    const requestOrigin = request.headers.origin ?? null;
    const requestRange = request.headers.range ?? null;
    const queryIndex = rawUrl.indexOf("?");
    const pathPart = queryIndex >= 0 ? rawUrl.slice(0, queryIndex) : rawUrl;
    const query = queryIndex >= 0 ? rawUrl.slice(queryIndex + 1) : null;
    const logRecord = {
      seq: (this.requestSequence += 1),
      phase: this.phase,
      startedAt,
      method,
      path: pathPart,
      rangeHeader: requestRange,
      origin: requestOrigin,
      status: null,
      contentRange: null,
      contentLength: null,
      bodyBytes: 0,
      sessionTag: null,
      fixtureId: null,
      durationMs: 0,
      inFlightAtStart: this.inFlight,
      generation: null,
    };

    const finish = (
      record,
      bodyBytes = record.bodyBytes ?? record.contentLength ?? 0,
      headOnly = false,
    ) => {
      logRecord.status = record.status;
      logRecord.contentRange = record.contentRange ?? null;
      logRecord.contentLength = record.contentLength ?? null;
      logRecord.bodyBytes = bodyBytes;
      logRecord.endedAt = Date.now();
      logRecord.durationMs = logRecord.endedAt - startedAt;
      logRecord.headOnly = headOnly;
      this.requests.push(logRecord);
    };

    if (method !== "GET" && method !== "HEAD") {
      finish(this.sendFixed(response, 405));
      return;
    }
    if (pathPart !== "/play") {
      finish(this.sendFixed(response, 404));
      return;
    }
    if (requestOrigin && !this.allowedOrigins.has(requestOrigin)) {
      finish(this.sendFixed(response, 403));
      return;
    }
    if (query === null) {
      finish(this.sendFixed(response, 404));
      return;
    }
    const pairs = query.split("&");
    if (pairs.length !== 1) {
      finish(this.sendFixed(response, 404));
      return;
    }
    const equals = pairs[0].indexOf("=");
    if (equals < 0) {
      finish(this.sendFixed(response, 404));
      return;
    }
    const key = pairs[0].slice(0, equals);
    const token = pairs[0].slice(equals + 1);
    if (key !== "token" || !/^[0-9a-f]{64}$/u.test(token)) {
      finish(this.sendFixed(response, 404));
      return;
    }

    const session = this.current;
    if (!session || session.token !== token) {
      finish(this.sendFixed(response, 404));
      return;
    }
    logRecord.sessionTag = session.sessionTag;
    logRecord.fixtureId = session.fixture.id;
    logRecord.generation = session.generation;
    if (Date.now() >= session.expiresAtMs) {
      this.current = null;
      finish(this.sendFixed(response, 410));
      return;
    }
    if (this.inFlight >= MAX_CONCURRENT_REQUESTS) {
      finish(this.sendFixed(response, 429));
      return;
    }

    this.inFlight += 1;
    this.peakInFlight = Math.max(this.peakInFlight, this.inFlight);
    try {
      if (
        !existsSync(session.fixture.path) ||
        statSync(session.fixture.path).size !== session.fixture.byteSize
      ) {
        this.current = null;
        finish(this.sendFixed(response, 404));
        return;
      }
      const size = session.fixture.byteSize;
      let status;
      let range = null;
      let readLength;
      if (requestRange === null) {
        if (size <= MAX_RESPONSE_BYTES) {
          status = 200;
          readLength = size;
        } else {
          status = 206;
          range = { start: 0, end: MAX_RESPONSE_BYTES - 1 };
          readLength = MAX_RESPONSE_BYTES;
        }
      } else {
        const parsed = parseMediaRange(requestRange, size);
        if (parsed === null) {
          const headers = {
            "Content-Type": "text/plain",
            "Content-Range": `bytes */${size}`,
            "Cache-Control": "no-store",
            "X-Content-Type-Options": "nosniff",
            "Content-Length": String(RANGE_ERROR_BODY.length),
          };
          response.writeHead(416, headers);
          response.end(method === "HEAD" ? undefined : RANGE_ERROR_BODY);
          finish(
            {
              status: 416,
              contentRange: `bytes */${size}`,
              contentLength: RANGE_ERROR_BODY.length,
            },
            RANGE_ERROR_BODY.length,
            method === "HEAD",
          );
          return;
        }
        const span = Math.min(
          parsed.end - parsed.start + 1,
          MAX_RESPONSE_BYTES,
        );
        status = 206;
        range = { start: parsed.start, end: parsed.start + span - 1 };
        readLength = span;
      }
      let body = Buffer.alloc(0);
      if (method !== "HEAD") {
        body = await readFileRange(
          session.fixture.path,
          range ? range.start : 0,
          readLength,
        );
        if (!this.current || this.current.generation !== session.generation) {
          finish(this.sendFixed(response, 404));
          return;
        }
      }
      const sentLength = method === "HEAD" ? readLength : body.length;
      const actualRange = range
        ? { start: range.start, end: range.start + Math.max(0, sentLength - 1) }
        : null;
      const headers = {
        "Content-Type": MEDIA_CONTENT_TYPES[session.fixture.format],
        "Content-Length": String(sentLength),
        "Accept-Ranges": "bytes",
        "Cache-Control": "no-store",
        "X-Content-Type-Options": "nosniff",
      };
      if (actualRange) {
        headers["Content-Range"] =
          `bytes ${actualRange.start}-${actualRange.end}/${size}`;
      }
      for (const [name, value] of this.corsHeaders(
        requestOrigin ?? undefined,
      )) {
        headers[name] = value;
      }
      response.writeHead(status, headers);
      response.end(method === "HEAD" ? undefined : body);
      finish(
        {
          status,
          contentRange: actualRange
            ? `bytes ${actualRange.start}-${actualRange.end}/${size}`
            : null,
          contentLength: sentLength,
        },
        method === "HEAD" ? 0 : body.length,
        method === "HEAD",
      );
    } finally {
      this.inFlight -= 1;
    }
  }
}

const PAGE_SCRIPT = String.raw`
(() => {
  const round = (value, digits = 3) => {
    if (value === null || value === undefined || !Number.isFinite(value)) return value ?? null;
    const factor = 10 ** digits;
    return Math.round(value * factor) / factor;
  };
  const errorInfo = (audio) =>
    audio && audio.error
      ? { code: audio.error.code, message: audio.error.message }
      : null;
  const bufferRanges = (audio) => {
    const ranges = [];
    if (!audio) return ranges;
    for (let index = 0; index < audio.buffered.length; index += 1) {
      ranges.push([round(audio.buffered.start(index)), round(audio.buffered.end(index))]);
    }
    return ranges;
  };
  const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
  window.__measure = {
    audio: null,
    events: [],
    wait,
    snapshot() {
      const audio = this.audio;
      if (!audio) return null;
      return {
        currentTime: round(audio.currentTime),
        duration: Number.isFinite(audio.duration) ? round(audio.duration) : null,
        paused: audio.paused,
        ended: audio.ended,
        seeking: audio.seeking,
        readyState: audio.readyState,
        networkState: audio.networkState,
        error: errorInfo(audio),
        buffered: bufferRanges(audio),
      };
    },
    cleanup() {
      const audio = this.audio;
      if (!audio) return;
      try {
        audio.pause();
        audio.removeAttribute("src");
        audio.load();
      } catch {}
      audio.remove();
      this.audio = null;
      this.events = [];
    },
    async createAndPlay(url, timeoutMs = 15000) {
      this.cleanup();
      const audio = document.createElement("audio");
      audio.preload = "none";
      const started = performance.now();
      const events = [];
      const record = (name) => {
        events.push({ name, atMs: round(performance.now() - started, 1) });
      };
      const names = [
        "loadedmetadata",
        "loadeddata",
        "canplay",
        "canplaythrough",
        "playing",
        "waiting",
        "seeking",
        "seeked",
        "stalled",
        "suspend",
        "ended",
        "error",
        "abort",
        "pause",
      ];
      for (const name of names) {
        audio.addEventListener(name, () => record(name));
      }
      this.audio = audio;
      this.events = events;
      document.body.appendChild(audio);
      audio.src = url;
      let playRejected = null;
      const playPromise = audio.play().catch((error) => {
        playRejected = { name: error?.name ?? null, message: String(error?.message ?? error) };
      });
      let reachedPlaying = false;
      await new Promise((resolve) => {
        let settled = false;
        const finish = () => {
          if (!settled) {
            settled = true;
            clearTimeout(timer);
            resolve();
          }
        };
        const timer = setTimeout(finish, timeoutMs);
        audio.addEventListener(
          "playing",
          () => {
            reachedPlaying = true;
            finish();
          },
          { once: true },
        );
        audio.addEventListener("error", finish, { once: true });
        audio.addEventListener("ended", finish, { once: true });
      });
      await Promise.race([playPromise, wait(50)]);
      return {
        reachedPlaying,
        playRejected,
        events: events.slice(),
        elapsedMs: round(performance.now() - started, 1),
        ...this.snapshot(),
      };
    },
    async seekTo(target, minAdvance = 0.15, timeoutMs = 8000) {
      const audio = this.audio;
      if (!audio) {
        return { ok: false, reason: "no-audio" };
      }
      const before = this.snapshot();
      const started = performance.now();
      const events = [];
      const mark = (name) => {
        events.push({ name, atMs: round(performance.now() - started, 1) });
      };
      const names = ["seeking", "seeked", "waiting", "playing", "error", "ended", "stalled"];
      const listeners = {};
      for (const name of names) {
        listeners[name] = () => mark(name);
        audio.addEventListener(name, listeners[name]);
      }
      let seekedMs = null;
      let error = errorInfo(audio);
      try {
        await new Promise((resolve) => {
          let settled = false;
          const finish = () => {
            if (!settled) {
              settled = true;
              clearTimeout(timer);
              resolve();
            }
          };
          const timer = setTimeout(finish, timeoutMs);
          const onSeeked = () => {
            seekedMs = round(performance.now() - started, 1);
            finish();
          };
          const onError = () => {
            error = errorInfo(audio);
            finish();
          };
          audio.addEventListener("seeked", onSeeked, { once: true });
          audio.addEventListener("error", onError, { once: true });
          try {
            audio.currentTime = target;
          } catch (assignmentError) {
            error = { code: 0, message: String(assignmentError?.message ?? assignmentError) };
            finish();
          }
        });
        if (audio.error) {
          error = errorInfo(audio);
        }
        let resumedMs = null;
        if (!error && !audio.paused && !audio.ended) {
          const limit = Number.isFinite(audio.duration)
            ? Math.min(target + minAdvance, Math.max(target, audio.duration - 0.05))
            : target + minAdvance;
          const resumeStart = performance.now();
          while (performance.now() - resumeStart < 5000) {
            if (audio.error) {
              error = errorInfo(audio);
              break;
            }
            if (audio.ended || audio.currentTime >= limit) {
              resumedMs = round(performance.now() - started, 1);
              break;
            }
            await wait(25);
          }
        }
        return {
          ok: !error,
          target: round(target),
          seekedMs,
          resumedMs,
          events: events.slice(),
          before,
          after: this.snapshot(),
          error,
        };
      } finally {
        for (const [name, listener] of Object.entries(listeners)) {
          audio.removeEventListener(name, listener);
        }
      }
    },
    async decodeUrl(url) {
      try {
        const response = await fetch(url);
        if (!response.ok) {
          return { ok: false, name: "HttpError", message: "HTTP " + response.status };
        }
        const buffer = await response.arrayBuffer();
        const context = new OfflineAudioContext(2, 48000, 48000);
        const decoded = await context.decodeAudioData(buffer);
        let peak = 0;
        const channelCount = Math.min(decoded.numberOfChannels, 32);
        for (let channel = 0; channel < channelCount; channel += 1) {
          const data = decoded.getChannelData(channel);
          for (let index = 0; index < data.length; index += 1) {
            const value = Math.abs(data[index]);
            if (value > peak) peak = value;
          }
        }
        return {
          ok: true,
          duration: round(decoded.duration, 4),
          length: decoded.length,
          numberOfChannels: decoded.numberOfChannels,
          sampleRate: decoded.sampleRate,
          peak: round(peak, 5),
        };
      } catch (error) {
        return {
          ok: false,
          name: error?.name ?? null,
          message: String(error?.message ?? error),
        };
      }
    },
    async probeElement(url, timeoutMs = 3500) {
      this.cleanup();
      const audio = document.createElement("audio");
      audio.preload = "auto";
      document.body.appendChild(audio);
      this.audio = audio;
      const started = performance.now();
      let loadEvent = "timeout";
      const events = [];
      const record = (name) => events.push({ name, atMs: round(performance.now() - started, 1) });
      audio.addEventListener("loadedmetadata", () => record("loadedmetadata"));
      audio.addEventListener("error", () => record("error"));
      audio.src = url;
      await new Promise((resolve) => {
        let settled = false;
        const finish = (event) => {
          if (!settled) {
            settled = true;
            loadEvent = event;
            clearTimeout(timer);
            resolve();
          }
        };
        const timer = setTimeout(() => finish("timeout"), timeoutMs);
        audio.addEventListener("loadedmetadata", () => finish("loadedmetadata"), { once: true });
        audio.addEventListener("error", () => finish("error"), { once: true });
      });
      const metadata = this.snapshot();
      let playRejected = null;
      if (!metadata?.error) {
        try {
          await Promise.race([audio.play(), wait(1000)]);
          await wait(250);
        } catch (error) {
          playRejected = { name: error?.name ?? null, message: String(error?.message ?? error) };
        }
      }
      const afterPlay = this.snapshot();
      const result = {
        loadEvent,
        metadata,
        playRejected,
        afterPlay,
        events,
        elapsedMs: round(performance.now() - started, 1),
      };
      this.cleanup();
      return result;
    },
  };
})();
`;

const PAGE_HTML = `<!doctype html>
<html lang="en">
<head><meta charset="utf-8"><title>Fruitboard media measurement</title></head>
<body><script>${PAGE_SCRIPT}</script></body>
</html>`;

function startPageServer(harness) {
  return new Promise((resolvePromise) => {
    const server = createServer((request, response) => {
      if (request.method !== "GET" || request.url !== "/") {
        response.writeHead(404, { "Content-Type": "text/plain" });
        response.end("Not found\n");
        return;
      }
      response.writeHead(200, {
        "Content-Type": "text/html; charset=utf-8",
        "Cache-Control": "no-store",
      });
      response.end(PAGE_HTML);
    });
    server.listen(0, "127.0.0.1", () => {
      const address = server.address();
      const port = typeof address === "object" && address ? address.port : 0;
      const origin = `http://127.0.0.1:${port}`;
      harness.addAllowedOrigin(origin);
      resolvePromise({ server, port, origin });
    });
  });
}

function startMediaServer(harness) {
  return new Promise((resolvePromise) => {
    const server = createServer((request, response) => {
      harness.handleRequest(request, response).catch(() => {
        if (!response.headersSent) {
          response.writeHead(500, { "Content-Type": "text/plain" });
        }
        response.end();
      });
    });
    server.listen(0, "127.0.0.1", () => {
      const address = server.address();
      const port = typeof address === "object" && address ? address.port : 0;
      harness.setMediaPort(port);
      resolvePromise({ server, port });
    });
  });
}

class BrowserSession {
  constructor(executablePath, pageOrigin) {
    this.executablePath = executablePath;
    this.pageOrigin = pageOrigin;
    this.child = null;
    this.socket = null;
    this.nextId = 0;
    this.pending = new Map();
    this.userDataDir = null;
    this.browserVersion = null;
  }

  async launch() {
    this.userDataDir = mkdtempSync(join(tmpdir(), "fruitboard-media-measure-"));
    const args = [
      "--headless=new",
      "--disable-gpu",
      "--no-first-run",
      "--no-default-browser-check",
      "--disable-extensions",
      "--disable-background-networking",
      "--disable-component-update",
      "--mute-audio",
      "--autoplay-policy=no-user-gesture-required",
      "--remote-debugging-port=0",
      `--user-data-dir=${this.userDataDir}`,
      "about:blank",
    ];
    this.child = spawn(this.executablePath, args, { stdio: "ignore" });
    const portFile = join(this.userDataDir, "DevToolsActivePort");
    for (
      let attempt = 0;
      attempt < 200 && !existsSync(portFile);
      attempt += 1
    ) {
      await new Promise((resolve) => setTimeout(resolve, 150));
    }
    if (!existsSync(portFile)) {
      throw new Error("Chromium DevToolsActivePort did not appear");
    }
    const [debugPort] = readFileSync(portFile, "utf8").trim().split(/\r?\n/u);
    let target = null;
    for (let attempt = 0; attempt < 50 && !target; attempt += 1) {
      try {
        const response = await fetch(`http://127.0.0.1:${debugPort}/json/list`);
        const targets = await response.json();
        target = targets.find((entry) => entry.type === "page");
      } catch {
        target = null;
      }
      if (!target) {
        await new Promise((resolve) => setTimeout(resolve, 120));
      }
    }
    if (!target) {
      throw new Error("Chromium page target did not appear");
    }
    this.socket = new WebSocket(target.webSocketDebuggerUrl);
    await new Promise((resolve, reject) => {
      const timer = setTimeout(
        () => reject(new Error("CDP connect timeout")),
        15000,
      );
      this.socket.addEventListener("open", () => {
        clearTimeout(timer);
        resolve();
      });
      this.socket.addEventListener("error", () => {
        clearTimeout(timer);
        reject(new Error("CDP connect error"));
      });
    });
    this.socket.addEventListener("message", (event) => {
      const message = JSON.parse(String(event.data));
      const pending = this.pending.get(message.id);
      if (pending) {
        clearTimeout(pending.timer);
        this.pending.delete(message.id);
        pending.resolve(message);
      }
    });
    this.socket.addEventListener("error", () => {
      for (const pending of this.pending.values()) {
        clearTimeout(pending.timer);
        pending.reject(new Error("CDP socket error"));
      }
      this.pending.clear();
    });
    await this.send("Page.enable", {});
    await this.send("Page.navigate", { url: `${this.pageOrigin}/` });
    for (let attempt = 0; attempt < 80; attempt += 1) {
      const href = await this.evaluate("location.href");
      if (href === `${this.pageOrigin}/`) {
        break;
      }
      await new Promise((resolve) => setTimeout(resolve, 100));
    }
    this.browserVersion = await this.evaluate("navigator.userAgent");
  }

  send(method, params, timeoutMs = 30000) {
    return new Promise((resolve, reject) => {
      const id = (this.nextId += 1);
      const timer = setTimeout(() => {
        this.pending.delete(id);
        reject(new Error(`CDP timeout for ${method}`));
      }, timeoutMs);
      this.pending.set(id, { resolve, reject, timer });
      this.socket.send(JSON.stringify({ id, method, params }));
    });
  }

  async evaluate(expression, timeoutMs = 30000) {
    const response = await this.send(
      "Runtime.evaluate",
      { expression, awaitPromise: true, returnByValue: true },
      timeoutMs,
    );
    if (response.error) {
      throw new Error(
        `CDP evaluate error: ${response.error.message ?? JSON.stringify(response.error)}`,
      );
    }
    const details = response.result?.exceptionDetails;
    if (details) {
      throw new Error(
        `Page evaluation failed: ${details.exception?.description ?? details.text ?? "unknown"}`,
      );
    }
    return response.result?.result?.value;
  }

  async close() {
    try {
      if (this.socket) {
        this.socket.close();
      }
    } catch {}
    try {
      if (this.child) {
        this.child.kill();
        await new Promise((resolve) => setTimeout(resolve, 400));
      }
    } catch {}
    if (this.userDataDir) {
      for (let attempt = 0; attempt < 5; attempt += 1) {
        try {
          rmSync(this.userDataDir, { recursive: true, force: true });
          break;
        } catch {
          await new Promise((resolve) => setTimeout(resolve, 300));
        }
      }
    }
  }
}

function requestsForPhase(harness, phaseName) {
  return harness.requests.filter((request) => request.phase === phaseName);
}

function summarizeRequests(requests) {
  const statuses = {};
  for (const request of requests) {
    statuses[request.status] = (statuses[request.status] ?? 0) + 1;
  }
  return {
    count: requests.length,
    bodyBytes: requests.reduce((sum, request) => sum + request.bodyBytes, 0),
    contentBytes: requests.reduce(
      (sum, request) => sum + (request.contentLength ?? 0),
      0,
    ),
    statuses,
    requests,
  };
}

async function runStreamingScenario({
  harness,
  browser,
  fixturesById,
  masterEntries,
}) {
  const results = {};
  for (const fixture of masterEntries) {
    const entry = {
      fixtureId: fixture.id,
      format: fixture.format,
      byteSize: fixture.byteSize,
    };
    const session = harness.mintSession(fixture, {
      tag: `master:${fixture.id}`,
    });
    const playPhase = `play:${fixture.id}`;
    harness.beginPhase(playPhase);
    const play = await browser.evaluate(
      `window.__measure.createAndPlay(${JSON.stringify(session.url)}, 15000)`,
      25000,
    );
    harness.endPhase();
    entry.play = play;
    entry.playRequests = summarizeRequests(
      requestsForPhase(harness, playPhase),
    );
    if (!play?.reachedPlaying || !Number.isFinite(play?.duration)) {
      harness.beginPhase(`stop:${fixture.id}`);
      await browser.evaluate("window.__measure.cleanup()");
      harness.endPhase();
      results[fixture.id] = entry;
      continue;
    }
    const steadyPhase = `steady:${fixture.id}`;
    harness.beginPhase(steadyPhase);
    const steadySnapshot = await browser.evaluate(
      "(async () => { await window.__measure.wait(800); return window.__measure.snapshot(); })()",
      5000,
    );
    harness.endPhase();
    entry.steady = {
      snapshot: steadySnapshot,
      requests: summarizeRequests(requestsForPhase(harness, steadyPhase)),
    };

    const duration = play.duration;
    const seekTargets = [
      { name: "mid", target: duration * 0.5 },
      { name: "near-end", target: Math.max(0, duration - 1.5) },
      { name: "back-quarter", target: duration * 0.25 },
    ];
    entry.seeks = {};
    for (const seek of seekTargets) {
      const phaseName = `seek-${seek.name}:${fixture.id}`;
      harness.beginPhase(phaseName);
      const seekResult = await browser.evaluate(
        `window.__measure.seekTo(${JSON.stringify(seek.target)}, 0.15, 8000)`,
        20000,
      );
      harness.endPhase();
      entry.seeks[seek.name] = {
        target: Math.round(seek.target * 1000) / 1000,
        result: seekResult,
        requests: summarizeRequests(requestsForPhase(harness, phaseName)),
      };
    }

    const stopPhase = `stop:${fixture.id}`;
    harness.beginPhase(stopPhase);
    await browser.evaluate("window.__measure.cleanup()");
    harness.endPhase();
    entry.stopRequests = summarizeRequests(
      requestsForPhase(harness, stopPhase),
    );
    results[fixture.id] = entry;
  }
  return results;
}

async function runSingleStreamScenario({ harness, browser, fixturesById }) {
  const results = {};
  const small = fixturesById.get("mp3-320k-44100-stereo-180s");
  const other = fixturesById.get("flac24-48000-stereo-20s");
  const large = fixturesById.get("wav24-96000-stereo-60s");

  // A. Buffered session revocation: a file that fits in one 16 MiB response is
  // already inside the browser media pipeline before the native session is
  // replaced.
  const bufferedSession = harness.mintSession(small, { tag: "buffered-A" });
  const buffered = {
    fixtureId: small.id,
    sessionA: bufferedSession.sessionTag,
  };
  harness.beginPhase("single:buffered-play");
  buffered.play = await browser.evaluate(
    `window.__measure.createAndPlay(${JSON.stringify(bufferedSession.url)}, 15000)`,
    25000,
  );
  harness.endPhase();
  buffered.playRequests = summarizeRequests(
    requestsForPhase(harness, "single:buffered-play"),
  );
  harness.beginPhase("single:buffered-steady");
  buffered.beforeRevocation = await browser.evaluate(
    "(async () => { await window.__measure.wait(500); return window.__measure.snapshot(); })()",
    5000,
  );
  harness.endPhase();
  harness.beginPhase("single:buffered-revoke");
  const bufferedSessionB = harness.mintSession(other, { tag: "buffered-B" });
  buffered.sessionB = bufferedSessionB.sessionTag;
  const currentBeforeWait = harness.current;
  buffered.afterRevocation = await browser.evaluate(
    "(async () => { await window.__measure.wait(800); return window.__measure.snapshot(); })()",
    5000,
  );
  harness.endPhase();
  buffered.requestsAfterRevocation = summarizeRequests(
    requestsForPhase(harness, "single:buffered-revoke"),
  );
  buffered.continuedPlayingAfterRevocation =
    buffered.afterRevocation?.error === null &&
    buffered.afterRevocation?.currentTime >
      (buffered.beforeRevocation?.currentTime ?? 0);
  buffered.sessionStillCurrentAfterWait = harness.current === currentBeforeWait;

  harness.beginPhase("single:buffered-revoked-seek");
  buffered.revokedSeek = await browser.evaluate(
    `window.__measure.seekTo(${JSON.stringify((buffered.play.duration ?? 180) * 0.5)}, 0.15, 5000)`,
    12000,
  );
  harness.endPhase();
  buffered.revokedSeekRequests = summarizeRequests(
    requestsForPhase(harness, "single:buffered-revoked-seek"),
  );
  harness.beginPhase("single:buffered-revoked-element");
  buffered.revokedProbe = await browser.evaluate(
    `window.__measure.probeElement(${JSON.stringify(bufferedSession.url)}, 3000)`,
    12000,
  );
  harness.endPhase();
  buffered.revokedProbeRequests = summarizeRequests(
    requestsForPhase(harness, "single:buffered-revoked-element"),
  );
  await browser.evaluate("window.__measure.cleanup()");
  results.bufferedRevocation = buffered;

  // B. Replacement during a large (over 16 MiB) file: minting B revokes A;
  // any later unbuffered request from A gets the fixed 404 response.
  const largeSession = harness.mintSession(large, { tag: "large-A" });
  const replacement = {
    fixtureId: large.id,
    sessionA: largeSession.sessionTag,
  };
  harness.beginPhase("single:large-play");
  replacement.play = await browser.evaluate(
    `window.__measure.createAndPlay(${JSON.stringify(largeSession.url)}, 15000)`,
    25000,
  );
  harness.endPhase();
  replacement.playRequests = summarizeRequests(
    requestsForPhase(harness, "single:large-play"),
  );
  harness.beginPhase("single:large-steady");
  replacement.beforeRevocation = await browser.evaluate(
    "(async () => { await window.__measure.wait(600); return window.__measure.snapshot(); })()",
    6000,
  );
  harness.endPhase();
  replacement.steadyRequests = summarizeRequests(
    requestsForPhase(harness, "single:large-steady"),
  );
  harness.beginPhase("single:large-replace");
  const largeSessionB = harness.mintSession(other, { tag: "large-B" });
  replacement.sessionB = largeSessionB.sessionTag;
  replacement.afterRevocation = await browser.evaluate(
    "(async () => { await window.__measure.wait(400); return window.__measure.snapshot(); })()",
    5000,
  );
  harness.endPhase();
  replacement.waitAfterRevocationRequests = summarizeRequests(
    requestsForPhase(harness, "single:large-replace"),
  );
  harness.beginPhase("single:large-revoked-seek");
  replacement.revokedSeek = await browser.evaluate(
    `window.__measure.seekTo(${JSON.stringify(Math.max(0, (replacement.play.duration ?? 60) - 1.5))}, 0.15, 6000)`,
    15000,
  );
  harness.endPhase();
  replacement.revokedSeekRequests = summarizeRequests(
    requestsForPhase(harness, "single:large-revoked-seek"),
  );
  await browser.evaluate("window.__measure.cleanup()");
  harness.beginPhase("single:large-revoked-probe");
  replacement.revokedProbe = await browser.evaluate(
    `window.__measure.probeElement(${JSON.stringify(largeSession.url)}, 3000)`,
    12000,
  );
  harness.endPhase();
  replacement.revokedProbeRequests = summarizeRequests(
    requestsForPhase(harness, "single:large-revoked-probe"),
  );
  harness.beginPhase("single:large-new-session-play");
  replacement.newSessionPlay = await browser.evaluate(
    `window.__measure.createAndPlay(${JSON.stringify(largeSessionB.url)}, 12000)`,
    20000,
  );
  harness.endPhase();
  replacement.newSessionRequests = summarizeRequests(
    requestsForPhase(harness, "single:large-new-session-play"),
  );
  await browser.evaluate("window.__measure.cleanup()");
  results.replacementMidStream = replacement;

  // C. Session expiry response (harness uses a short TTL to observe the
  // browser's reaction to the fixed 410 without waiting ten minutes).
  const expiryTtlMs = 1200;
  const expirySession = harness.mintSession(small, {
    tag: "expiry-A",
    ttlMs: expiryTtlMs,
  });
  const expiry = { fixtureId: small.id, harnessTtlMs: expiryTtlMs };
  harness.beginPhase("single:expiry-play");
  expiry.play = await browser.evaluate(
    `window.__measure.createAndPlay(${JSON.stringify(expirySession.url)}, 15000)`,
    25000,
  );
  harness.endPhase();
  harness.beginPhase("single:expiry-wait");
  expiry.afterExpiry = await browser.evaluate(
    `(async () => { await window.__measure.wait(${expiryTtlMs + 400}); return window.__measure.snapshot(); })()`,
    6000,
  );
  harness.endPhase();
  harness.beginPhase("single:expiry-probe");
  expiry.probe = await browser.evaluate(
    `window.__measure.probeElement(${JSON.stringify(expirySession.url)}, 3000)`,
    12000,
  );
  harness.endPhase();
  expiry.probeRequests = summarizeRequests(
    requestsForPhase(harness, "single:expiry-probe"),
  );
  await browser.evaluate("window.__measure.cleanup()");
  results.shortTtlExpiry = expiry;

  return results;
}

async function runDecoderScenario({ harness, browser, variantEntries }) {
  const results = {};
  for (const fixture of variantEntries) {
    const session = harness.mintSession(fixture, {
      tag: `variant:${fixture.id}`,
    });
    const phaseName = `decoder:${fixture.id}`;
    harness.beginPhase(phaseName);
    const decode = await browser.evaluate(
      `window.__measure.decodeUrl(${JSON.stringify(session.url)})`,
      15000,
    );
    const element = await browser.evaluate(
      `window.__measure.probeElement(${JSON.stringify(session.url)}, 3500)`,
      15000,
    );
    harness.endPhase();
    results[fixture.id] = {
      fixtureId: fixture.id,
      format: fixture.format,
      description: fixture.description,
      byteSize: fixture.byteSize,
      nativeProbeAccepted: fixture.nativeProbe.accepted,
      decode,
      element,
      requests: summarizeRequests(requestsForPhase(harness, phaseName)),
    };
  }
  return results;
}

function httpRequest({ port, method = "GET", path, headers = {} }) {
  return new Promise((resolve, reject) => {
    const request = httpRequestFn(
      {
        host: "127.0.0.1",
        port,
        method,
        path,
        headers,
      },
      (response) => {
        let bodyBytes = 0;
        response.on("data", (chunk) => {
          bodyBytes += chunk.length;
        });
        response.on("end", () => {
          resolve({
            status: response.statusCode,
            headers: response.headers,
            bodyBytes,
          });
        });
      },
    );
    request.on("error", reject);
    request.end();
  });
}

async function runProtocolSelfCheck({ harness, fixturesById, mediaPort }) {
  const large = fixturesById.get("wav24-96000-stereo-60s");
  const session = harness.mintSession(large, { tag: "self-check" });
  harness.beginPhase("self-check");
  const results = [];
  const token = new URL(session.url).searchParams.get("token");
  const path = `/play?token=${token}`;
  const size = large.byteSize;
  const cases = [
    { name: "HEAD no range", method: "HEAD", path },
    { name: "GET no range", method: "GET", path },
    {
      name: "GET bytes=0-",
      method: "GET",
      path,
      headers: { Range: "bytes=0-" },
    },
    {
      name: "GET bytes=0-0",
      method: "GET",
      path,
      headers: { Range: "bytes=0-0" },
    },
    {
      name: "GET bytes=-100",
      method: "GET",
      path,
      headers: { Range: "bytes=-100" },
    },
    {
      name: "GET bytes beyond first cap",
      method: "GET",
      path,
      headers: { Range: `bytes=${MAX_RESPONSE_BYTES + 1024}-` },
    },
    {
      name: "GET end clamped to EOF then cap",
      method: "GET",
      path,
      headers: { Range: "bytes=0-999999999999" },
    },
    {
      name: "GET invalid multi-range",
      method: "GET",
      path,
      headers: { Range: "bytes=0-1,3-4" },
    },
    {
      name: "GET invalid start >= size",
      method: "GET",
      path,
      headers: { Range: `bytes=${size}-` },
    },
    {
      name: "GET bad token",
      method: "GET",
      path: `/play?token=${"0".repeat(64)}`,
    },
    { name: "POST method", method: "POST", path },
  ];
  for (const item of cases) {
    const response = await httpRequest({
      port: mediaPort,
      method: item.method,
      path: item.path,
      headers: item.headers ?? {},
    });
    results.push({
      name: item.name,
      method: item.method,
      rangeHeader: item.headers?.Range ?? null,
      status: response.status,
      contentRange: response.headers["content-range"] ?? null,
      contentLength: response.headers["content-length"] ?? null,
      allow: response.headers.allow ?? null,
      bodyBytes: response.bodyBytes,
      expectedBodyBytes:
        item.method === "HEAD"
          ? 0
          : response.status === 416
            ? RANGE_ERROR_BODY.length
            : response.headers["content-length"]
              ? Number(response.headers["content-length"])
              : response.bodyBytes,
    });
  }
  harness.endPhase();
  return { fixtureId: large.id, byteSize: size, results };
}

async function main() {
  const options = parseArguments();
  const browserPath = findBrowser(options.browser);
  const evidenceDir = options.evidence;
  mkdirSync(evidenceDir, { recursive: true });
  const fixturesDir = join(evidenceDir, "fixtures");
  let manifestEntries;
  if (options.reuseFixtures && existsSync(join(fixturesDir, "manifest.json"))) {
    const manifest = JSON.parse(
      readFileSync(join(fixturesDir, "manifest.json"), "utf8"),
    );
    manifestEntries = manifest.entries.map((entry) => ({
      ...entry,
      path: join(fixturesDir, entry.filename),
    }));
  } else {
    console.log("Generating synthetic fixtures...");
    manifestEntries = generateFixtures({
      outDir: fixturesDir,
      include: "all",
      log: (line) => console.log(`  ${line}`),
    });
    const manifest = {
      generatedBy: "scripts/measure-phase7-audio-streaming.mjs",
      entryCount: manifestEntries.length,
      totalBytes: manifestEntries.reduce(
        (sum, entry) => sum + entry.byteSize,
        0,
      ),
      entries: manifestEntries.map(({ path, ...entry }) => entry),
    };
    writeFileSync(
      join(fixturesDir, "manifest.json"),
      `${JSON.stringify(manifest, null, 2)}\n`,
    );
  }
  const fixturesById = new Map(
    manifestEntries.map((entry) => [entry.id, entry]),
  );
  const masterEntries = MASTER_FIXTURES.map((fixture) =>
    fixturesById.get(fixture.id),
  ).filter(Boolean);
  const variantEntries = DECODER_VARIANT_FIXTURES.map((fixture) =>
    fixturesById.get(fixture.id),
  ).filter(Boolean);

  const harness = new ProtocolHarness();
  const pageServer = await startPageServer(harness);
  const mediaServer = await startMediaServer(harness);
  const browser = new BrowserSession(browserPath, pageServer.origin);
  const report = {
    schema: "phase7-audio-streaming-measurement-v1",
    generatedAt: new Date().toISOString(),
    scenario: options.scenario,
    sourceCommit: await getGitCommit(),
    runtime: {
      node: process.version,
      platform: platform(),
      release: release(),
      cpuModel: cpus()[0]?.model ?? null,
      totalMemoryBytes: totalmem(),
      freeMemoryBytesAtStart: freemem(),
    },
    browser: {
      executable: basename(browserPath),
      userAgent: null,
      launchFlags: [
        "--headless=new",
        "--mute-audio",
        "--autoplay-policy=no-user-gesture-required",
      ],
    },
    harnessContract: {
      responseCapBytes: MAX_RESPONSE_BYTES,
      concurrentRequestCap: MAX_CONCURRENT_REQUESTS,
      sessionTtlMs: SESSION_TTL_MS,
      maxMediaFileBytes: MAX_MEDIA_FILE_BYTES,
      probeBytes: PROBE_BYTES,
      schemeOriginNote:
        "Local loopback HTTP harness mirrors the #506 serve/core contract; it is not the native Tauri protocol handler.",
    },
    fixtures: manifestEntries.map(({ path, ...entry }) => entry),
  };

  try {
    await browser.launch();
    report.browser.userAgent = browser.browserVersion;
    console.log(`Browser: ${browser.browserVersion}`);
    report.peakInFlightRequests = 0;

    if (options.scenario === "all" || options.scenario === "streaming") {
      console.log("Measuring representative master streaming and seeks...");
      report.streaming = await runStreamingScenario({
        harness,
        browser,
        fixturesById,
        masterEntries,
      });
    }
    if (options.scenario === "all" || options.scenario === "single-stream") {
      console.log(
        "Measuring single-global-stream replacement and revocation...",
      );
      report.singleGlobalStream = await runSingleStreamScenario({
        harness,
        browser,
        fixturesById,
      });
    }
    if (options.scenario === "all" || options.scenario === "decoder") {
      console.log("Measuring decoder-limit variant matrix...");
      report.decoderLimits = await runDecoderScenario({
        harness,
        browser,
        variantEntries,
      });
    }
    if (options.scenario === "all" || options.scenario === "self-check") {
      console.log("Checking harness range contract...");
      report.protocolSelfCheck = await runProtocolSelfCheck({
        harness,
        fixturesById,
        mediaPort: mediaServer.port,
      });
    }
    report.peakInFlightRequests = harness.peakInFlight;
    report.requestCount = harness.requests.length;
    report.requests = harness.requests;
    report.phaseWindows = harness.phaseWindows;
    const reportPath = join(evidenceDir, "report.json");
    writeFileSync(reportPath, `${JSON.stringify(report, null, 2)}\n`);
    console.log(`Wrote report: ${reportPath}`);
    console.log(
      `Requests logged: ${harness.requests.length}; peak in-flight: ${harness.peakInFlight}`,
    );
  } finally {
    await browser.close();
    pageServer.server.close();
    mediaServer.server.close();
  }
}

main().catch((error) => {
  console.error(
    error instanceof Error ? (error.stack ?? error.message) : error,
  );
  process.exitCode = 1;
});
