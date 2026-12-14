import { useEffect, useRef, useState } from "react";
import {
  LibraryAdapterError,
  type LibraryErrorCode,
  type LibraryScanAdapter,
  type ProjectOpenAction,
  type PublishedFileLocation,
} from "./contracts";

export type OpenActionState =
  | { readonly kind: "idle" }
  | { readonly kind: "pending"; readonly action: ProjectOpenAction }
  | { readonly kind: "done"; readonly action: ProjectOpenAction }
  | {
      readonly kind: "error";
      readonly action: ProjectOpenAction;
      readonly code: LibraryErrorCode;
    };

export type OpenDisabledReason =
  "missing" | "ineligible" | "unavailable" | null;

export const OPEN_DISABLED_COPY = {
  missing:
    "The project file is missing, so it cannot be opened. The Library record is kept until a later scan finds the file again.",
  ineligible:
    "Open actions are available when this project comes from an enabled scan root.",
  unavailable: "Open actions are unavailable in this version of Fruitboard.",
} as const;

export function useProjectOpenActions({
  adapter,
  record,
  sourceEligible,
}: {
  readonly adapter: LibraryScanAdapter;
  readonly record: PublishedFileLocation;
  readonly sourceEligible: boolean;
}) {
  const { rootId, locationId, byteSize, modifiedAt, presence } = record;
  const sourceKey = JSON.stringify([
    rootId,
    locationId,
    byteSize,
    modifiedAt,
    presence,
    sourceEligible,
  ]);
  // Open-action outcomes are fenced by the same source key as the details
  // read: a changed row never inherits an earlier action's message.
  const [loadedOpenAction, setLoadedOpenAction] = useState<{
    readonly sourceKey: string;
    readonly value: OpenActionState;
  }>({ sourceKey: "", value: { kind: "idle" } });
  const openActionState: OpenActionState =
    loadedOpenAction.sourceKey === sourceKey
      ? loadedOpenAction.value
      : { kind: "idle" };
  const openBusy = useRef(false);
  const openActive = useRef(true);
  useEffect(() => {
    openActive.current = true;
    return () => {
      openActive.current = false;
    };
  }, []);
  const openMethodMissing =
    adapter.openInFlStudio === undefined ||
    adapter.openContainingFolder === undefined;
  const openDisabledReason: OpenDisabledReason =
    presence === "missing"
      ? "missing"
      : !sourceEligible
        ? "ineligible"
        : openMethodMissing
          ? "unavailable"
          : null;
  const openPending = openActionState.kind === "pending";
  const submitOpenAction = async (action: ProjectOpenAction) => {
    if (openBusy.current || openDisabledReason !== null) return;
    openBusy.current = true;
    setLoadedOpenAction({
      sourceKey,
      value: { kind: "pending", action },
    });
    // Only the Library identity/fingerprint crosses the boundary; native
    // code resolves and revalidates the stored path itself.
    const requestRecord = { rootId, locationId, byteSize, modifiedAt };
    try {
      const result =
        action === "flStudio"
          ? await adapter.openInFlStudio?.(requestRecord)
          : await adapter.openContainingFolder?.(requestRecord);
      if (!openActive.current) return;
      setLoadedOpenAction({
        sourceKey,
        value:
          result?.action === action
            ? { kind: "done", action }
            : { kind: "error", action, code: "internal" },
      });
    } catch (error) {
      if (!openActive.current) return;
      setLoadedOpenAction({
        sourceKey,
        value: {
          kind: "error",
          action,
          code: error instanceof LibraryAdapterError ? error.code : "internal",
        },
      });
    } finally {
      openBusy.current = false;
    }
  };
  return {
    openDisabledReason,
    openActionState,
    openPending,
    submitOpenAction,
  };
}

export type ProjectOpenActionsController = ReturnType<
  typeof useProjectOpenActions
>;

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
