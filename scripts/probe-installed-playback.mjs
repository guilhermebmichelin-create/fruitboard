import { createHash } from "node:crypto";
import {
  lstat,
  readFile,
  readdir,
  realpath,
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
  return async () => {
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
}

export async function runProbe(app, directory, report) {
  const step = async (name, action, arg, timeout) => {
    report(name);
    const ok = await app.evaluate(
      installedExpression(action, arg),
      timeout,
      true,
    );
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
    const verify = await prepare(directory);
    stage = "installed-shell";
    app = await openInstalledApp(port);
    await runProbe(app, directory, (name) => {
      stage = name;
    });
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
