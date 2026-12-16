#!/usr/bin/env node
// Generate deterministic synthetic WAV/MP3/FLAC masters and decoder-limit
// variants outside Git. Measurement fixture only; writes no application data.

import { writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import process from "node:process";
import { generateFixtures } from "./lib/synthetic-audio-masters.mjs";

function argument(name) {
  const index = process.argv.indexOf(`--${name}`);
  if (index < 0 || index + 1 >= process.argv.length) {
    return null;
  }
  return process.argv[index + 1];
}

const outDir = argument("out");
if (!outDir) {
  console.error(
    "Usage: node scripts/generate-synthetic-audio-masters.mjs --out <directory> [--include all|masters|variants]",
  );
  process.exit(2);
}
const include = argument("include") ?? "all";
if (!["all", "masters", "variants"].includes(include)) {
  console.error("--include must be all, masters, or variants");
  process.exit(2);
}

const absoluteOut = resolve(outDir);
const entries = generateFixtures({
  outDir: absoluteOut,
  include,
  log: (line) => console.log(line),
});
const manifest = {
  generatedBy: "scripts/generate-synthetic-audio-masters.mjs",
  include,
  entryCount: entries.length,
  totalBytes: entries.reduce((sum, entry) => sum + entry.byteSize, 0),
  entries: entries.map(({ path, ...entry }) => entry),
};
writeFileSync(
  join(absoluteOut, "manifest.json"),
  `${JSON.stringify(manifest, null, 2)}\n`,
);
console.log(
  `Wrote ${entries.length} fixtures (${manifest.totalBytes} bytes) and manifest.json to ${absoluteOut}`,
);
