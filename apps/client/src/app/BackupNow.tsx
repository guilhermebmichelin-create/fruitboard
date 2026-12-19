import { useEffect, useRef, useState } from "react";
import type { PlatformPort } from "../platform/contracts";

type BackupState =
  | { readonly kind: "idle" }
  | { readonly kind: "creating" }
  | { readonly kind: "created"; readonly backupFileName: string }
  | { readonly kind: "error" };

export function BackupNow({ platform }: { readonly platform: PlatformPort }) {
  const [state, setState] = useState<BackupState>({ kind: "idle" });
  const mounted = useRef(true);

  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
    };
  }, []);

  const createBackup = async () => {
    if (state.kind === "creating") {
      return;
    }
    setState({ kind: "creating" });
    try {
      const { backupFileName } = await platform.createBackupNow();
      if (mounted.current) {
        setState({ kind: "created", backupFileName });
      }
    } catch {
      if (mounted.current) {
        setState({ kind: "error" });
      }
    }
  };

  return (
    <section
      aria-labelledby="backup-now-title"
      className="preferences-card settings-module"
    >
      <div className="section-heading section-heading--compact">
        <div>
          <h2 id="backup-now-title">database backup</h2>
        </div>
      </div>
      <p className="preference-hint">
        creates a verified copy of the current database in Fruitboard storage.
        the live database is never overwritten.
      </p>
      <button
        className="preference-button"
        disabled={state.kind === "creating"}
        onClick={() => void createBackup()}
        type="button"
      >
        {state.kind === "creating" ? "creating backup\u2026" : "back up now"}
      </button>
      <p
        aria-atomic="true"
        className="preference-message"
        role="status"
        style={
          state.kind !== "creating" && state.kind !== "created"
            ? { position: "absolute", margin: 0 }
            : undefined
        }
      >
        {state.kind === "creating"
          ? "creating backup..."
          : state.kind === "created"
            ? `backup created (${state.backupFileName}).`
            : ""}
      </p>
      <p
        aria-atomic="true"
        className="preference-message preference-message--error"
        role="alert"
        style={
          state.kind !== "error"
            ? { position: "absolute", margin: 0 }
            : undefined
        }
      >
        {state.kind === "error"
          ? "Fruitboard could not create the backup. try again."
          : ""}
      </p>
    </section>
  );
}
