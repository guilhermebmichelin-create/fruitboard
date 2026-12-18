import { spawnSync } from "node:child_process";
import { copyFileSync, mkdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import process from "node:process";
import { fileURLToPath } from "node:url";

import { readToolchainPolicy } from "./lib/toolchain-policy.mjs";

// Stages the real FLP parser executable beside the desktop executable for
// the standard `tauri dev` / `tauri build --no-bundle` lane. The runtime
// resolves the parser as a fixed sibling of the running app executable
// (see packaged_parser.rs), so the installer-only `externalBin` staging in
// prepare-foundation-sidecar.mjs is not sufficient for dev and build runs:
// without this copy the sibling is missing and every parse request fails
// closed. The parser is built with the pinned target triple (mirroring the
// foundation preparer) and copied — never hardlinked — into the profile
// directory Tauri writes the desktop executable to.
const root = fileURLToPath(new URL("../", import.meta.url));
const cargoTargetDirectory = process.env.CARGO_TARGET_DIR
  ? resolve(root, process.env.CARGO_TARGET_DIR)
  : join(root, "target");
const policy = readToolchainPolicy(
  join(root, "tools", "toolchain-policy.json"),
);

const release = process.argv.includes("--release");
const profile = release ? "release" : "debug";
const name = "fruitboard-flp-parser";
const executable = `${name}${process.platform === "win32" ? ".exe" : ""}`;

const cargoArgs = ["build", "--locked", "--package", name];
if (release) {
  cargoArgs.push("--release");
}
cargoArgs.push("--target", policy.windowsRustTarget);

const cargo = spawnSync("cargo", cargoArgs, { cwd: root, stdio: "inherit" });

if (cargo.status !== 0) {
  process.exitCode = cargo.status ?? 1;
} else {
  const source = join(
    cargoTargetDirectory,
    policy.windowsRustTarget,
    profile,
    executable,
  );
  const destination = join(cargoTargetDirectory, profile, executable);
  mkdirSync(dirname(destination), { recursive: true });
  copyFileSync(source, destination);
  console.log(
    `Staged ${executable} beside the desktop executable in ${profile} (${policy.windowsRustTarget}).`,
  );
}
