import { useCallback, useEffect, useRef, useState } from "react";
import {
  PlatformError,
  type PlatformPort,
  type ScanRoot,
} from "../platform/contracts";
import { FolderFrameIcon } from "../library/icons";
import type { LibraryScanAdapter } from "../library/contracts";
import { useFocusAfterCommit } from "./useFocusAfterCommit";

type LoadState =
  | { readonly kind: "loading" }
  | { readonly kind: "error" }
  | { readonly kind: "ready"; readonly roots: readonly ScanRoot[] };

type ActionState =
  | { readonly kind: "idle" }
  | { readonly kind: "working"; readonly action: string }
  | { readonly kind: "notice"; readonly message: string }
  | { readonly kind: "error"; readonly message: string };

type RenameState =
  | { readonly kind: "closed" }
  | { readonly kind: "editing"; readonly id: string; readonly draft: string };

const defaultDisplayName = (path: string): string => {
  const segments = path.split(/[\\/]/).filter((segment) => segment !== "");
  const last = segments[segments.length - 1];
  return last === undefined || last === "" ? "scan root" : last;
};

// Per-folder availability is the last native observation persisted on the
// root, not a live check; "unknown" must not read as reachable or broken.
const availabilityStatus = (availability: ScanRoot["availability"]): string =>
  availability === "available"
    ? "folder available"
    : availability === "unavailable"
      ? "folder unavailable"
      : "folder availability unknown";

const addFailureMessage = (error: unknown): string => {
  if (error instanceof PlatformError && error.code === "conflict") {
    return "that folder is already tracked or overlaps another root.";
  }
  if (error instanceof PlatformError && error.code === "invalid_request") {
    return "that folder could not be used. choose another folder.";
  }
  return "Fruitboard could not add that folder. try again.";
};

export function ScanRootsManager({
  libraryAdapter,
  platform,
}: {
  readonly libraryAdapter?: LibraryScanAdapter | undefined;
  readonly platform: PlatformPort;
}) {
  const [loadAttempt, setLoadAttempt] = useState(0);
  const [capabilityAttempt, setCapabilityAttempt] = useState(0);
  const [scanningAttempt, setScanningAttempt] = useState(0);
  const [playback, setPlayback] = useState<
    "loading" | "available" | "unavailable" | "unknown"
  >("loading");
  const [scanning, setScanning] = useState<
    "loading" | "available" | "unavailable" | "unknown"
  >("loading");
  const [loadState, setLoadState] = useState<LoadState>({ kind: "loading" });
  const [actionState, setActionState] = useState<ActionState>({ kind: "idle" });
  const [confirmingRemoval, setConfirmingRemoval] = useState<string | null>(
    null,
  );
  const [renameState, setRenameState] = useState<RenameState>({
    kind: "closed",
  });
  const mounted = useRef(true);
  const addButtonReference = useRef<HTMLButtonElement | null>(null);
  const renameInputReference = useRef<HTMLInputElement | null>(null);
  const renameButtonReferences = useRef(new Map<string, HTMLButtonElement>());
  const removeButtonReferences = useRef(new Map<string, HTMLButtonElement>());
  const keepButtonReferences = useRef(new Map<string, HTMLButtonElement>());
  const { requestFocus, prepareFocus } = useFocusAfterCommit();

  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
    };
  }, []);

  const refresh = useCallback(async () => {
    const roots = await platform.listScanRoots();
    if (mounted.current) {
      setLoadState({ kind: "ready", roots });
    }
  }, [platform]);

  useEffect(() => {
    let current = true;
    void platform.listScanRoots().then(
      (roots) => {
        if (current) {
          setLoadState({ kind: "ready", roots });
        }
      },
      () => {
        if (current) {
          setLoadState({ kind: "error" });
        }
      },
    );

    return () => {
      current = false;
    };
  }, [loadAttempt, platform]);

  useEffect(() => {
    let current = true;
    void platform.getAppHealth().then(
      (health) => {
        if (current)
          setPlayback(
            health.mediaPlaybackAvailable === true
              ? "available"
              : health.mediaPlaybackAvailable === false
                ? "unavailable"
                : "unknown",
          );
      },
      () => {
        if (current) setPlayback("unknown");
      },
    );
    return () => {
      current = false;
    };
  }, [platform, capabilityAttempt]);

  // The library adapter reports whether scanning was compiled into this
  // build, separate from its runtime worker health. Without an adapter
  // there is no scanning here (the Library page shows the same state).
  useEffect(() => {
    if (libraryAdapter === undefined) {
      return;
    }
    let current = true;
    void libraryAdapter.getConsoleState().then(
      (state) => {
        if (current) setScanning(state.enabled ? "available" : "unavailable");
      },
      () => {
        if (current) setScanning("unknown");
      },
    );
    return () => {
      current = false;
    };
  }, [libraryAdapter, scanningAttempt]);

  const scanningState = libraryAdapter === undefined ? "unavailable" : scanning;

  const retryScanning = () => {
    setScanning("loading");
    setScanningAttempt((attempt) => attempt + 1);
  };

  const retry = () => {
    setActionState({ kind: "idle" });
    setConfirmingRemoval(null);
    setRenameState({ kind: "closed" });
    setLoadState({ kind: "loading" });
    setLoadAttempt((attempt) => attempt + 1);
  };

  const refreshAfterMutation = async (notice: string | null) => {
    try {
      await refresh();
    } catch {
      if (mounted.current) {
        // The mutation already succeeded: report the stale list honestly
        // instead of claiming nothing changed.
        setActionState({
          kind: "error",
          message:
            "saved, but the list could not be refreshed. reopen preferences to confirm.",
        });
      }
      return;
    }
    if (mounted.current) {
      setActionState(
        notice === null
          ? { kind: "idle" }
          : { kind: "notice", message: notice },
      );
    }
  };

  const addFolder = async () => {
    setActionState({ kind: "working", action: "opening the folder picker…" });
    let picked: string | null;
    try {
      picked = await platform.pickScanRootDirectory();
    } catch {
      if (mounted.current) {
        setActionState({
          kind: "error",
          message: "Fruitboard could not open the folder picker. try again.",
        });
      }
      return;
    }
    if (picked === null) {
      if (mounted.current) {
        setActionState({ kind: "idle" });
      }
      return;
    }
    if (mounted.current) {
      setActionState({ kind: "working", action: "adding the folder…" });
    }
    try {
      await platform.addScanRoot(defaultDisplayName(picked), picked);
    } catch (error) {
      if (mounted.current) {
        setActionState({ kind: "error", message: addFailureMessage(error) });
      }
      return;
    }
    await refreshAfterMutation("folder added.");
  };

  const addFolderFromButton = (button: HTMLButtonElement) => {
    const restoreFocus = prepareFocus();
    void addFolder().finally(() => restoreFocus(() => button));
  };

  const removeRoot = async (id: string) => {
    const restoreFocus = prepareFocus();
    setConfirmingRemoval(null);
    setActionState({ kind: "working", action: "removing the folder…" });
    try {
      await platform.removeScanRoot(id);
    } catch (error) {
      if (
        error instanceof PlatformError &&
        (error.code === "not_found" || error.code === "conflict")
      ) {
        await refreshAfterMutation("folder removed.");
        restoreFocus(() => addButtonReference.current);
        return;
      }
      if (mounted.current) {
        setActionState({
          kind: "error",
          message: "Fruitboard could not remove that folder. try again.",
        });
      }
      return;
    }
    await refreshAfterMutation("folder removed.");
    restoreFocus(() => addButtonReference.current);
  };

  const saveRename = async (id: string, draft: string) => {
    const restoreFocus = prepareFocus();
    const displayName = draft.trim();
    setActionState({ kind: "working", action: "saving the name…" });
    try {
      await platform.updateScanRootDisplayName(id, displayName);
    } catch (error) {
      if (mounted.current) {
        // Keep the editor open with the draft so nothing typed is lost.
        setActionState({
          kind: "error",
          message:
            error instanceof PlatformError && error.code === "not_found"
              ? "that folder is no longer tracked. reopen preferences to confirm."
              : "Fruitboard could not save that name. try again.",
        });
      }
      return;
    }
    if (mounted.current) {
      setRenameState({ kind: "closed" });
    }
    await refreshAfterMutation("name saved.");
    restoreFocus(() => renameButtonReferences.current.get(id) ?? null);
  };

  const toggleEnabled = async (root: ScanRoot, button: HTMLInputElement) => {
    const restoreFocus = prepareFocus();
    setActionState({ kind: "working", action: "saving the setting…" });
    try {
      await platform.setScanRootEnabled(root.id, !root.enabled);
    } catch {
      if (mounted.current) {
        setActionState({
          kind: "error",
          message: "Fruitboard could not save the enabled setting. try again.",
        });
      }
      restoreFocus(() => button);
      return;
    }
    await refreshAfterMutation("setting saved.");
    restoreFocus(() => button);
  };

  // A1: reading audio content needs a separate explicit grant. Scanning a
  // folder never implies it, and existing folders start without it.
  const toggleMediaRead = async (root: ScanRoot, button: HTMLInputElement) => {
    const restoreFocus = prepareFocus();
    setActionState({ kind: "working", action: "saving the setting…" });
    try {
      if (root.mediaReadGranted) {
        await platform.revokeScanRootMediaRead(root.id);
      } else {
        await platform.grantScanRootMediaRead(root.id);
      }
    } catch {
      if (mounted.current) {
        setActionState({
          kind: "error",
          message:
            "Fruitboard could not save the audio playback setting. try again.",
        });
      }
      restoreFocus(() => button);
      return;
    }
    await refreshAfterMutation("setting saved.");
    restoreFocus(() => button);
  };

  const renderContent = () => {
    if (loadState.kind === "loading") {
      return (
        <>
          <h2 id="scan-roots-title">scan roots</h2>
        </>
      );
    }

    if (loadState.kind === "error") {
      return (
        <>
          <h2 id="scan-roots-error-title">folders unavailable</h2>
          <button className="preference-button" onClick={retry} type="button">
            try again
          </button>
        </>
      );
    }

    const busy = actionState.kind === "working";
    const controlName = (root: ScanRoot) =>
      loadState.roots.some(
        (other) =>
          other.id !== root.id && other.displayName === root.displayName,
      )
        ? `${root.displayName} (${root.canonicalPath})`
        : root.displayName;

    return (
      <>
        <div className="section-heading section-heading--compact">
          <div>
            <h2 id="scan-roots-title">scan roots</h2>
          </div>
          <p>
            choose the folders shown in your library. removing a folder keeps
            its files on disk.
          </p>
        </div>

        {loadState.roots.length > 0 && scanningState !== "available" && (
          <div id="scanning-availability" className="preference-hint">
            {scanningState === "unavailable"
              ? "scanning is not enabled in this version of Fruitboard."
              : scanningState === "loading"
                ? "checking scanning availability..."
                : "scanning availability could not be checked."}
            {scanningState === "unknown" && (
              <button
                className="preference-button preference-button--secondary"
                type="button"
                onClick={retryScanning}
              >
                try again
              </button>
            )}
          </div>
        )}

        {loadState.roots.length > 0 && playback !== "available" && (
          <div id="playback-availability" className="preference-hint">
            {playback === "unavailable"
              ? "audio playback is disabled in this build. a version with playback enabled is required to change this setting."
              : playback === "loading"
                ? "checking audio playback availability..."
                : "audio playback availability could not be checked."}
            {playback === "unknown" && (
              <button
                className="preference-button preference-button--secondary"
                type="button"
                onClick={() => {
                  setPlayback("loading");
                  setCapabilityAttempt((attempt) => attempt + 1);
                }}
              >
                try again
              </button>
            )}
          </div>
        )}

        {loadState.roots.length === 0 ? (
          <div className="scan-roots-onboarding">
            <p className="preference-hint" role="status">
              {scanningState === "available" || scanningState === "loading"
                ? "no folders yet. add one, then open library to run its first scan."
                : scanningState === "unavailable"
                  ? "no folders yet. scanning is not enabled in this version of Fruitboard."
                  : "no folders yet. scanning availability could not be checked."}
            </p>
            {scanningState === "unknown" && (
              <button
                className="preference-button preference-button--secondary"
                type="button"
                onClick={retryScanning}
              >
                try again
              </button>
            )}
          </div>
        ) : (
          <ul className="scan-roots-list">
            {loadState.roots.map((root) => (
              <li className="scan-roots-item" key={root.id}>
                <FolderFrameIcon className="scan-roots-item__icon" />
                <div className="scan-roots-item__copy">
                  {renameState.kind === "editing" &&
                  renameState.id === root.id ? (
                    <form
                      className="scan-roots-rename"
                      onSubmit={(event) => {
                        event.preventDefault();
                        void saveRename(root.id, renameState.draft);
                      }}
                    >
                      <label htmlFor={`rename-${root.id}`}>folder name</label>
                      <input
                        disabled={busy}
                        id={`rename-${root.id}`}
                        onChange={(event) => {
                          setRenameState({
                            kind: "editing",
                            id: root.id,
                            draft: event.target.value,
                          });
                        }}
                        onKeyDown={(event) => {
                          if (event.key === "Escape") {
                            setRenameState({ kind: "closed" });
                            setActionState({ kind: "idle" });
                            requestFocus(
                              () =>
                                renameButtonReferences.current.get(root.id) ??
                                null,
                            );
                          }
                        }}
                        ref={renameInputReference}
                        value={renameState.draft}
                      />
                      <div className="scan-roots-item__actions">
                        <button
                          className="preference-button"
                          disabled={busy || renameState.draft.trim() === ""}
                          type="submit"
                        >
                          save name
                        </button>
                        <button
                          className="preference-button preference-button--secondary"
                          disabled={busy}
                          onClick={() => {
                            setRenameState({ kind: "closed" });
                            setActionState({ kind: "idle" });
                            requestFocus(
                              () =>
                                renameButtonReferences.current.get(root.id) ??
                                null,
                            );
                          }}
                          type="button"
                        >
                          cancel
                        </button>
                      </div>
                    </form>
                  ) : (
                    <>
                      <strong>
                        <bdi>{root.displayName}</bdi>
                      </strong>
                      <span className="scan-roots-item__path">
                        <bdi>{root.canonicalPath}</bdi>
                      </span>
                      <span className="scan-roots-item__status">
                        {availabilityStatus(root.availability)}
                      </span>
                      {root.mode === "driveVirtual" && (
                        <span className="scan-roots-item__status">
                          Google Drive virtual drive {"\u00b7"} experimental
                        </span>
                      )}
                      {root.mediaReadGranted && (
                        <span className="scan-roots-item__status">
                          audio playback allowed for this folder
                        </span>
                      )}
                    </>
                  )}
                </div>
                <div className="scan-roots-item__settings">
                  <label className="scan-roots-toggle">
                    <input
                      aria-label={`${controlName(root)} enabled`}
                      checked={root.enabled}
                      aria-describedby={
                        scanningState === "available"
                          ? undefined
                          : "scanning-availability"
                      }
                      disabled={busy || scanningState !== "available"}
                      onChange={(event) =>
                        void toggleEnabled(root, event.currentTarget)
                      }
                      type="checkbox"
                    />
                    enabled
                  </label>
                  <label className="scan-roots-toggle">
                    <input
                      aria-label={`${controlName(root)} audio playback allowed`}
                      checked={root.mediaReadGranted}
                      aria-describedby={
                        !root.mediaReadGranted && playback !== "available"
                          ? "playback-availability"
                          : undefined
                      }
                      disabled={
                        busy ||
                        (!root.mediaReadGranted && playback !== "available")
                      }
                      onChange={(event) =>
                        void toggleMediaRead(root, event.currentTarget)
                      }
                      type="checkbox"
                    />
                    allow audio playback
                  </label>
                  {renameState.kind !== "editing" && (
                    <div className="scan-roots-item__actions">
                      <button
                        aria-label={`rename ${controlName(root)}`}
                        className="preference-button preference-button--secondary"
                        disabled={busy}
                        onClick={() => {
                          setRenameState({
                            kind: "editing",
                            id: root.id,
                            draft: root.displayName,
                          });
                          setActionState({ kind: "idle" });
                          requestFocus(() => renameInputReference.current);
                        }}
                        ref={(element) => {
                          if (element) {
                            renameButtonReferences.current.set(
                              root.id,
                              element,
                            );
                          } else {
                            renameButtonReferences.current.delete(root.id);
                          }
                        }}
                        type="button"
                      >
                        rename
                      </button>
                      {confirmingRemoval === root.id ? (
                        <>
                          <button
                            aria-label={`confirm removal of ${controlName(root)}`}
                            className="preference-button"
                            disabled={busy}
                            onClick={() => void removeRoot(root.id)}
                            type="button"
                          >
                            confirm removal
                          </button>
                          <button
                            aria-label={`keep ${controlName(root)}`}
                            className="preference-button preference-button--secondary"
                            disabled={busy}
                            onClick={() => {
                              setConfirmingRemoval(null);
                              requestFocus(
                                () =>
                                  removeButtonReferences.current.get(root.id) ??
                                  null,
                              );
                            }}
                            ref={(element) => {
                              if (element) {
                                keepButtonReferences.current.set(
                                  root.id,
                                  element,
                                );
                              } else {
                                keepButtonReferences.current.delete(root.id);
                              }
                            }}
                            type="button"
                          >
                            keep
                          </button>
                        </>
                      ) : (
                        <button
                          aria-label={`remove ${controlName(root)}`}
                          className="preference-button preference-button--secondary"
                          disabled={busy}
                          onClick={() => {
                            setConfirmingRemoval(root.id);
                            requestFocus(
                              () =>
                                keepButtonReferences.current.get(root.id) ??
                                null,
                            );
                          }}
                          ref={(element) => {
                            if (element) {
                              removeButtonReferences.current.set(
                                root.id,
                                element,
                              );
                            } else {
                              removeButtonReferences.current.delete(root.id);
                            }
                          }}
                          type="button"
                        >
                          remove
                        </button>
                      )}
                    </div>
                  )}
                </div>
              </li>
            ))}
          </ul>
        )}

        <div className="scan-roots-item__actions">
          <button
            aria-busy={busy}
            className="preference-button"
            disabled={busy}
            onClick={(event) => addFolderFromButton(event.currentTarget)}
            ref={addButtonReference}
            type="button"
          >
            add folder
          </button>
        </div>
      </>
    );
  };

  return (
    <section
      aria-labelledby={
        loadState.kind === "error"
          ? "scan-roots-error-title"
          : "scan-roots-title"
      }
      className={
        loadState.kind === "ready"
          ? "preferences-card settings-module"
          : loadState.kind === "error"
            ? "preferences-card preference-state preference-state--error"
            : "preferences-card preference-state"
      }
    >
      {renderContent()}
      <p
        aria-atomic="true"
        className="preference-message"
        role="status"
        style={
          loadState.kind === "error" ||
          (loadState.kind === "ready" &&
            actionState.kind !== "working" &&
            actionState.kind !== "notice")
            ? { position: "absolute", margin: 0 }
            : undefined
        }
      >
        {loadState.kind === "loading"
          ? "loading your folders..."
          : loadState.kind === "ready" && actionState.kind === "working"
            ? actionState.action
            : loadState.kind === "ready" && actionState.kind === "notice"
              ? actionState.message
              : ""}
      </p>
      <p
        aria-atomic="true"
        className="preference-message preference-message--error"
        role="alert"
        style={
          loadState.kind !== "error" &&
          (loadState.kind !== "ready" || actionState.kind !== "error")
            ? { position: "absolute", margin: 0 }
            : undefined
        }
      >
        {loadState.kind === "error"
          ? "folders unavailable. your folders were not changed."
          : loadState.kind === "ready" && actionState.kind === "error"
            ? actionState.message
            : ""}
      </p>
    </section>
  );
}
