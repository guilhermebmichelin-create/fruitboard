import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import {
  LibraryAdapterError,
  type LibraryErrorCode,
  type LibraryScanAdapter,
  type ProjectOpenAction,
  type PublishedFileLocation,
} from "./contracts";
import {
  getFlStudioVersionAdapter,
  type FlStudioVersionList,
} from "./flStudioVersions";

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
    "the project file is missing, so it cannot be opened. the library record is kept until a later scan finds the file again.",
  ineligible:
    "open actions are available when this project comes from an enabled scan root.",
  unavailable: "open actions are unavailable in this version of Fruitboard.",
} as const;

type SourceIdentity = {
  readonly sourceKey: string;
  readonly generation: number;
};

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
  const [storedSourceIdentity, setStoredSourceIdentity] =
    useState<SourceIdentity>(() => ({ sourceKey, generation: 0 }));
  const sourceIdentity = useMemo(
    () =>
      storedSourceIdentity.sourceKey === sourceKey
        ? storedSourceIdentity
        : {
            sourceKey,
            generation: storedSourceIdentity.generation + 1,
          },
    [sourceKey, storedSourceIdentity],
  );
  if (storedSourceIdentity !== sourceIdentity) {
    setStoredSourceIdentity(sourceIdentity);
  }
  // Open-action outcomes are fenced by the same source key as the details
  // read: a changed row never inherits an earlier action's message.
  const [loadedOpenAction, setLoadedOpenAction] = useState<{
    readonly sourceIdentity: SourceIdentity;
    readonly value: OpenActionState;
  }>({ sourceIdentity, value: { kind: "idle" } });
  const openActionState: OpenActionState =
    loadedOpenAction.sourceIdentity === sourceIdentity
      ? loadedOpenAction.value
      : { kind: "idle" };
  const openBusy = useRef<SourceIdentity | null>(null);
  const openActive = useRef(true);
  const sourceIdentityRef = useRef(sourceIdentity);
  useEffect(() => {
    openActive.current = true;
    return () => {
      openActive.current = false;
    };
  }, []);
  useLayoutEffect(() => {
    sourceIdentityRef.current = sourceIdentity;
    if (openBusy.current !== sourceIdentity) openBusy.current = null;
  }, [sourceIdentity]);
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
  const [versionPickerState, setVersionPickerState] = useState<{
    readonly sourceIdentity: SourceIdentity;
    readonly versions: FlStudioVersionList;
  } | null>(null);
  const versionPicker =
    versionPickerState?.sourceIdentity === sourceIdentity
      ? versionPickerState.versions
      : null;
  const versionPickerOpen = versionPicker !== null;
  const submitOpenAction = async (action: ProjectOpenAction) => {
    if (openBusy.current === sourceIdentity || openDisabledReason !== null)
      return;
    openBusy.current = sourceIdentity;
    setLoadedOpenAction({
      sourceIdentity,
      value: { kind: "pending", action },
    });
    // Only the Library identity/fingerprint crosses the boundary; native
    // code resolves and revalidates the stored path itself.
    const requestRecord = { rootId, locationId, byteSize, modifiedAt };
    let waitingForChoice = false;
    try {
      const versionAdapter =
        action === "flStudio" ? getFlStudioVersionAdapter(adapter) : undefined;
      let versionList: FlStudioVersionList | undefined;
      if (versionAdapter !== undefined) {
        try {
          versionList = await versionAdapter.getFlStudioVersions();
        } catch {
          // Keep the current .flp association as the compatibility fallback.
        }
      }
      if (!openActive.current || sourceIdentityRef.current !== sourceIdentity)
        return;
      if (versionList !== undefined && versionList.versions.length > 1) {
        setVersionPickerState({ sourceIdentity, versions: versionList });
        setLoadedOpenAction({ sourceIdentity, value: { kind: "idle" } });
        waitingForChoice = true;
        return;
      }
      const onlyVersion =
        versionList?.versions.length === 1
          ? versionList.versions[0]
          : undefined;
      const result =
        action === "flStudio" &&
        versionAdapter !== undefined &&
        onlyVersion !== undefined
          ? await versionAdapter.openInFlStudioVersion(
              requestRecord,
              onlyVersion.id,
            )
          : action === "flStudio"
            ? await adapter.openInFlStudio?.(requestRecord)
            : await adapter.openContainingFolder?.(requestRecord);
      if (!openActive.current || sourceIdentityRef.current !== sourceIdentity)
        return;
      setLoadedOpenAction({
        sourceIdentity,
        value:
          result?.action === action
            ? { kind: "done", action }
            : { kind: "error", action, code: "internal" },
      });
    } catch (error) {
      if (!openActive.current || sourceIdentityRef.current !== sourceIdentity)
        return;
      setLoadedOpenAction({
        sourceIdentity,
        value: {
          kind: "error",
          action,
          code: error instanceof LibraryAdapterError ? error.code : "internal",
        },
      });
    } finally {
      if (!waitingForChoice && openBusy.current === sourceIdentity) {
        openBusy.current = null;
      }
    }
  };
  const chooseFlStudioVersion = async (versionId: string) => {
    const versionAdapter = getFlStudioVersionAdapter(adapter);
    if (
      versionPicker === null ||
      versionAdapter === undefined ||
      !versionPicker.versions.some((version) => version.id === versionId)
    ) {
      return;
    }
    const requestRecord = { rootId, locationId, byteSize, modifiedAt };
    setVersionPickerState(null);
    setLoadedOpenAction({
      sourceIdentity,
      value: { kind: "pending", action: "flStudio" },
    });
    try {
      const result = await versionAdapter.openInFlStudioVersion(
        requestRecord,
        versionId,
      );
      if (!openActive.current || sourceIdentityRef.current !== sourceIdentity)
        return;
      setLoadedOpenAction({
        sourceIdentity,
        value:
          result.action === "flStudio"
            ? { kind: "done", action: "flStudio" }
            : { kind: "error", action: "flStudio", code: "internal" },
      });
    } catch (error) {
      if (!openActive.current || sourceIdentityRef.current !== sourceIdentity)
        return;
      setLoadedOpenAction({
        sourceIdentity,
        value: {
          kind: "error",
          action: "flStudio",
          code: error instanceof LibraryAdapterError ? error.code : "internal",
        },
      });
    } finally {
      if (openBusy.current === sourceIdentity) openBusy.current = null;
    }
  };
  const cancelFlStudioVersionPicker = () => {
    if (!versionPickerOpen) return;
    setVersionPickerState(null);
    setLoadedOpenAction({ sourceIdentity, value: { kind: "idle" } });
    if (openBusy.current === sourceIdentity) openBusy.current = null;
  };
  return {
    openDisabledReason,
    openActionState,
    openPending: openPending || versionPickerOpen,
    flStudioVersionPicker: versionPicker,
    chooseFlStudioVersion,
    cancelFlStudioVersionPicker,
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
      return "the project file was not found. nothing was deleted; the library record is kept.";
    case "unsupported":
      return action === "flStudio"
        ? "no application is associated with .flp files. associate .flp files with FL Studio in Windows Settings, then try again."
        : "opening the containing folder is not supported here.";
    case "access_denied":
      return "Fruitboard could not verify this file inside its scan root, so nothing was opened.";
    case "conflict":
      return "the file changed since it was scanned. refresh details before trying again.";
    case "unavailable":
      return "opening is temporarily unavailable. try again.";
    default:
      return "Fruitboard could not open this safely. refresh details before trying again.";
  }
}
