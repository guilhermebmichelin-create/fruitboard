import type { LibraryErrorCode, ProjectOpenAction } from "./contracts";

/**
 * Safe, per-code messages for the shared open-in-FL-Studio and open-folder
 * actions. Used by the Library details panel and Project Detail header so
 * both surfaces word failures identically.
 */
export function openActionErrorMessage(
  action: ProjectOpenAction,
  code: LibraryErrorCode,
): string {
  switch (code) {
    case "not_found":
      return "The project file was not found. Nothing was deleted; the Library record is kept.";
    case "unsupported":
      return action === "flStudio"
        ? "No application is associated with .flp files. Associate .flp files with FL Studio in Windows Settings, then try again."
        : "Opening the containing folder is not supported here.";
    case "access_denied":
      return "Fruitboard could not verify this file inside its scan root, so nothing was opened.";
    case "conflict":
      return "The file changed since it was scanned. Refresh details before trying again.";
    case "unavailable":
      return "Opening is temporarily unavailable. Try again.";
    default:
      return "Fruitboard could not open this safely. Refresh details before trying again.";
  }
}
