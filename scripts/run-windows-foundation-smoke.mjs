import { spawnSync } from "node:child_process";
import { join } from "node:path";
import process from "node:process";
import { fileURLToPath } from "node:url";

if (process.platform !== "win32") {
  console.error("The foundation packaging smoke is Windows-only.");
  process.exitCode = 1;
} else {
  const environment = Object.fromEntries(
    Object.entries(process.env).filter(
      ([name]) => name.toLowerCase() !== "psmodulepath",
    ),
  );
  const root = fileURLToPath(new URL("../", import.meta.url));
  // Draft integration run only. Exercise playback on the fresh host before
  // the foundation test creates its shared data. Preserve both exit results.
  const options = process.argv.slice(2);
  const withPlayback =
    options.includes("-IncludePlayback") && !options.includes("-AnalysisJobs");
  const playback = withPlayback
    ? spawnSync(
        process.execPath,
        [fileURLToPath(import.meta.url), "-Playback"],
        {
          cwd: root,
          env: environment,
          stdio: "inherit",
        },
      )
    : null;
  const result = spawnSync(
    "powershell.exe",
    [
      "-NoProfile",
      "-ExecutionPolicy",
      "Bypass",
      "-File",
      join(root, "scripts", "windows-foundation-smoke.ps1"),
      ...options.filter((argument) => argument !== "-IncludePlayback"),
    ],
    {
      cwd: root,
      env: environment,
      stdio: "inherit",
    },
  );

  if (result.error) {
    console.error("The Windows PowerShell smoke launcher failed to start.");
    process.exitCode = 1;
  } else {
    process.exitCode = result.status ?? 1;
  }
  if (playback && (playback.error || playback.status !== 0)) {
    process.exitCode = 1;
  }
}
