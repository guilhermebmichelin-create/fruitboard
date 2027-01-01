import { createHash } from "node:crypto";
import {
  lstat,
  mkdtemp,
  readFile,
  readdir,
  realpath,
  rename,
  writeFile,
} from "node:fs/promises";
import { basename, isAbsolute, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { renderWav } from "./lib/synthetic-audio-masters.mjs";
import {
  openInstalledApp,
  installedExpression,
} from "./lib/installed-playback-transport.mjs";
import { preparePlaybackProject } from "./lib/installed-playback-setup.mjs";
import { exercisePlaybackRecovery } from "./lib/installed-playback-recovery.mjs";
import { exercisePlaybackControls } from "./lib/installed-playback-controls.mjs";
import {
  checkPlaybackAuthority,
  checkMediaNavigation,
} from "./lib/installed-playback-authority.mjs";

const digest = (bytes) => createHash("sha256").update(bytes).digest("hex");
async function prepare(directory) {
  if (
    !isAbsolute(directory) ||
    basename(directory) !== "Playback Fixture" ||
    resolve(directory).toLowerCase() !==
      (await realpath(directory)).toLowerCase() ||
    !(await lstat(directory)).isDirectory()
  )
    throw new Error();
  const names = await readdir(directory);
  const project = join(directory, "Phase8.flp");
  const stat = await lstat(project);
  const approved = await readFile(
    new URL("../fixtures/parser-corpus/FIX-FL2026-SAMPLE.flp", import.meta.url),
  );
  if (
    names.length !== 1 ||
    names[0] !== "Phase8.flp" ||
    !stat.isFile() ||
    stat.nlink !== 1 ||
    stat.size !== approved.length ||
    !(await readFile(project)).equals(approved)
  )
    throw new Error();
  const path = join(directory, "Phase8.wav");
  const wave = renderWav({
    channels: 1,
    bits: 16,
    sampleRate: 44100,
    seconds: 220,
  });
  await writeFile(path, wave, { flag: "wx" });
  const expected = digest(wave);
  const verify = async () => {
    const final = await lstat(path);
    if (
      !final.isFile() ||
      final.nlink !== 1 ||
      final.size !== wave.length ||
      digest(await readFile(path)) !== expected ||
      !(await readFile(project)).equals(approved)
    )
      throw new Error();
  };
  // Move only this run's generated WAV outside the watched folder. Renaming
  // it on the same volume preserves the identity used by the association.
  const whileMissing = async (check) => {
    await verify();
    const holding = await mkdtemp(join(directory, "..", "Held-"));
    const held = join(holding, "Phase8.wav");
    await rename(path, held);
    try {
      await check();
    } finally {
      // Never overwrite an unexpected replacement at the original location.
      const occupied = await lstat(path).catch((error) => {
        if (error.code !== "ENOENT") throw error;
        return null;
      });
      if (occupied) throw new Error("occupied");
      await rename(held, path);
      await verify();
    }
  };
  return { verify, whileMissing };
}

// A setup failure crosses the WebView boundary only as an index into
// this list. Never forward an exception, identifier or native payload.
const setupStages = [
  "fixture-path",
  "desktop-health",
  "empty-roots",
  "add-root",
  "start-scan",
  "scan-wait",
  "scan-status",
  "scan-completion",
  "scan-failed",
  "library-publish",
  "enumerate-audio",
  "find-audio",
  "confirm-audio",
  "verify-no-grant",
  "navigate-project",
];

export async function runProbe(app, directory, report, whileMissing) {
  const step = async (name, action, arg, timeout) => {
    report(name);
    const ok = await app.evaluate(
      installedExpression(action, arg, name === "prepare" ? setupStages : []),
      timeout,
      true,
    );
    if (
      name === "prepare" &&
      Number.isSafeInteger(ok) &&
      ok < 0 &&
      ok >= -setupStages.length
    ) {
      report("prepare-" + setupStages[-ok - 1]);
    }
    if (ok !== true) throw new Error("stage");
  };
  await step("prepare", preparePlaybackProject, directory, 120000);
  for (const stage of [
    "permission",
    "play",
    "resume",
    "replay",
    "revoke",
    "denied",
  ]) {
    await step(stage, exercisePlaybackControls, stage, 90000);
  }
  await whileMissing(() =>
    step("missing", exercisePlaybackRecovery, "missing", 60000),
  );
  await step("returned", exercisePlaybackRecovery, "returned", 60000);
  await step("revoked", checkPlaybackAuthority, "revoked", 60000);
  await step("navigation", checkMediaNavigation, null, 10000);
  await step("expired", checkPlaybackAuthority, "expired", 660000);
}
if (
  process.argv[1] &&
  resolve(process.argv[1]) === fileURLToPath(import.meta.url)
) {
  let app;
  let stage = "input";
  try {
    const port = Number(process.argv[2]);
    const directory = process.argv[3];
    if (
      process.platform !== "win32" ||
      process.argv.length !== 4 ||
      !Number.isInteger(port) ||
      port < 1 ||
      port > 65535
    )
      throw new Error();
    const { verify, whileMissing } = await prepare(directory);
    stage = "installed-shell";
    app = await openInstalledApp(port);
    await runProbe(
      app,
      directory,
      (name) => {
        stage = name;
      },
      whileMissing,
    );
    stage = "preservation";
    await verify();
    console.log(JSON.stringify({ playback: "passed" }));
  } catch {
    console.error("Playback check failed at " + stage + ".");
    process.exitCode = 1;
  } finally {
    app?.close();
  }
}
