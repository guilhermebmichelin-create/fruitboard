import { setTimeout as delay } from "node:timers/promises";
import {
  APP_READINESS_TIMEOUT_MS,
  CDP_EVALUATION_TIMEOUT_MS,
  SHELL_READINESS_EXPRESSION,
  WEBVIEW_READINESS_TIMEOUT_MS,
  assessShellReadiness,
  discoverAppTarget,
} from "./webview-probe.mjs";

// This is an isolated installed test. Never follow a redirect, attach to a
// different port, or choose between multiple WebViews on a shared endpoint.
export function ownedTarget(targets, port) {
  if (!Array.isArray(targets)) return [];
  const pages = targets.filter((t) => t?.type === "page");
  if (pages.length !== 1) return [];
  try {
    const [page] = pages;
    const socket = new URL(page.webSocketDebuggerUrl);
    const app = new URL(page.url);
    if (
      app.origin !== "http://tauri.localhost" ||
      app.username ||
      app.password ||
      app.pathname !== "/" ||
      socket.protocol !== "ws:" ||
      !["127.0.0.1", "localhost"].includes(socket.hostname) ||
      socket.port !== String(port) ||
      socket.username ||
      socket.password ||
      socket.search ||
      socket.hash ||
      !/^\/devtools\/page\/[a-z0-9-]+$/i.test(socket.pathname)
    )
      return [];
    socket.hostname = "127.0.0.1";
    return [{ ...page, webSocketDebuggerUrl: socket.href }];
  } catch {
    return [];
  }
}

export async function openInstalledApp(port) {
  const discovery = await discoverAppTarget({
    timeoutMs: WEBVIEW_READINESS_TIMEOUT_MS,
    async listTargets(signal) {
      const response = await fetch(`http://127.0.0.1:${port}/json/list`, {
        signal,
        redirect: "error",
      });
      return response.ok ? ownedTarget(await response.json(), port) : [];
    },
  });
  if (!discovery.ok) throw new Error("target");
  const socket = new WebSocket(discovery.target.webSocketDebuggerUrl);
  let next = 0;
  let waiting;
  function failed() {
    waiting?.(null);
  }
  socket.addEventListener("error", failed);
  socket.addEventListener("close", failed);
  socket.addEventListener("open", () => waiting?.(true), { once: true });
  socket.addEventListener("message", ({ data }) => {
    let reply;
    try {
      reply = JSON.parse(data);
    } catch {
      failed();
      return;
    }
    if (reply.id === next) waiting?.(reply.result);
  });
  // Exactly one call at a time. Never include a DevTools payload in errors.
  function receive(timeout) {
    return new Promise((resolve, reject) => {
      const timer = setTimeout(failed, timeout);
      waiting = (value) => {
        clearTimeout(timer);
        waiting = undefined;
        if (value) resolve(value);
        else reject(new Error("transport"));
      };
    });
  }
  async function evaluate(
    expression,
    timeout = CDP_EVALUATION_TIMEOUT_MS,
    userGesture = false,
  ) {
    const id = ++next;
    socket.send(
      JSON.stringify({
        id,
        method: "Runtime.evaluate",
        params: {
          expression,
          awaitPromise: true,
          returnByValue: true,
          userGesture,
        },
      }),
    );
    const message = await receive(timeout);
    if (message.exceptionDetails || !message.result)
      throw new Error("evaluation");
    return message.result.value;
  }
  try {
    await receive(CDP_EVALUATION_TIMEOUT_MS);
    const deadline = Date.now() + APP_READINESS_TIMEOUT_MS;
    do {
      const snapshot = await evaluate(SHELL_READINESS_EXPRESSION);
      if (assessShellReadiness(snapshot).ok) {
        return { evaluate, close: () => socket.close() };
      }
      await delay(100);
    } while (Date.now() < deadline);
    throw new Error("shell");
  } catch (error) {
    socket.close();
    throw error;
  }
}

// No native response, exception text, source URL or file data is returned.
// Pass the private fixture directory only after re-checking the document.
export function installedExpression(action, argument, stages = []) {
  return `(async () => {
    if (location.origin !== "http://tauri.localhost" || location.pathname !== "/" ||
        typeof window.__TAURI_INTERNALS__?.invoke !== "function") return false;
    try { return await (${action.toString()})(${JSON.stringify(argument)}) === true; }
    catch (error) {
      const index = ${JSON.stringify(stages)}.indexOf(error?.message);
      return index < 0 ? false : -(index + 1);
    }
  })()`;
}
