// The NSIS bundle has one different Tauri build marker. Compare both sides
// read-only, including every byte before and after that marker. See the
// installed-library-details-252 evidence for the compiler/installed pair.
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const compilerMarker = Buffer.from("__TAURI_BUNDLE_TYPE_VAR_UNK");
const nsisMarker = Buffer.from("__TAURI_BUNDLE_TYPE_VAR_NSS");

export function isInstalledNsisBuild(built, installed) {
  if (built.length !== installed.length || !built.length) return false;
  const start = built.indexOf(compilerMarker);
  const end = start + compilerMarker.length;
  return (
    start >= 0 &&
    start === built.lastIndexOf(compilerMarker) &&
    installed.subarray(start, end).equals(nsisMarker) &&
    built.subarray(0, start).equals(installed.subarray(0, start)) &&
    built.subarray(end).equals(installed.subarray(end))
  );
}

if (
  process.argv[1] &&
  resolve(process.argv[1]) === fileURLToPath(import.meta.url)
) {
  const digest = (buffer) =>
    createHash("sha256").update(buffer).digest("hex").toUpperCase();
  try {
    const [, , buildPath, installedPath, buildHash, installedHash] =
      process.argv;
    const [built, installed] = await Promise.all([
      readFile(buildPath),
      readFile(installedPath),
    ]);
    if (
      process.argv.length !== 6 ||
      digest(built) !== buildHash ||
      digest(installed) !== installedHash ||
      !isInstalledNsisBuild(built, installed)
    )
      process.exitCode = 1;
  } catch {
    process.exitCode = 1;
  }
}
