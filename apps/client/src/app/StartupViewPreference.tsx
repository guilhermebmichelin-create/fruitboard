import {
  useEffect,
  useRef,
  useState,
  type ChangeEvent,
  type FormEvent,
} from "react";
import {
  STARTUP_VIEWS,
  type PlatformPort,
  type StartupView,
} from "../platform/contracts";
import { useFocusAfterCommit } from "./useFocusAfterCommit";

const labels: Readonly<Record<StartupView, string>> = {
  home: "home",
  library: "library",
  board: "board",
  preferences: "preferences",
};

type LoadState =
  | { readonly kind: "loading" }
  | { readonly kind: "error" }
  | {
      readonly kind: "ready";
      readonly saved: StartupView;
      readonly draft: StartupView;
    };

type SaveState = "idle" | "saving" | "saved" | "error";

export function StartupViewPreference({
  platform,
}: {
  readonly platform: PlatformPort;
}) {
  const [loadAttempt, setLoadAttempt] = useState(0);
  const [loadState, setLoadState] = useState<LoadState>({ kind: "loading" });
  const [saveState, setSaveState] = useState<SaveState>("idle");
  const mounted = useRef(true);
  const selectReference = useRef<HTMLSelectElement | null>(null);
  const { prepareFocus } = useFocusAfterCommit();

  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
    };
  }, []);

  useEffect(() => {
    let current = true;
    void platform.getStartupView().then(
      ({ startupView }) => {
        if (current) {
          setLoadState({
            kind: "ready",
            saved: startupView,
            draft: startupView,
          });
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

  const selectView = (event: ChangeEvent<HTMLSelectElement>) => {
    if (loadState.kind !== "ready") {
      return;
    }
    setLoadState({
      ...loadState,
      draft: event.target.value as StartupView,
    });
    setSaveState("idle");
  };

  const save = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (loadState.kind !== "ready" || saveState === "saving") {
      return;
    }

    const restoreFocus = prepareFocus();
    setSaveState("saving");
    try {
      const { startupView } = await platform.setStartupView(loadState.draft);
      if (mounted.current) {
        setLoadState({
          kind: "ready",
          saved: startupView,
          draft: startupView,
        });
        setSaveState("saved");
        restoreFocus(() => selectReference.current);
      }
    } catch {
      if (mounted.current) {
        setSaveState("error");
        restoreFocus(() => selectReference.current);
      }
    }
  };

  const renderContent = () => {
    if (loadState.kind === "loading") {
      return (
        <>
          <h2 id="startup-view-title">startup view</h2>
        </>
      );
    }

    if (loadState.kind === "error") {
      return (
        <>
          <h2 id="startup-view-error-title">startup preference unavailable</h2>
          <button
            className="preference-button"
            onClick={() => {
              setLoadState({ kind: "loading" });
              setSaveState("idle");
              setLoadAttempt((attempt) => attempt + 1);
            }}
            type="button"
          >
            try again
          </button>
        </>
      );
    }

    const changed = loadState.draft !== loadState.saved;

    return (
      <>
        <div className="section-heading section-heading--compact">
          <div>
            <h2 id="startup-view-title">startup view</h2>
          </div>
        </div>

        <form
          aria-busy={saveState === "saving"}
          className="preference-form"
          onSubmit={(event) => void save(event)}
        >
          <div className="preference-field">
            <label htmlFor="startup-view">open Fruitboard on</label>
            <select
              disabled={saveState === "saving"}
              id="startup-view"
              onChange={selectView}
              ref={selectReference}
              value={loadState.draft}
            >
              {STARTUP_VIEWS.map((startupView) => (
                <option key={startupView} value={startupView}>
                  {labels[startupView]}
                </option>
              ))}
            </select>
          </div>

          <button
            className="preference-button"
            disabled={!changed || saveState === "saving"}
            type="submit"
          >
            {saveState === "saving" ? "saving\u2026" : "save preference"}
          </button>
        </form>
        <p className="preference-hint">
          {loadState.saved === "home"
            ? "home is the default startup view."
            : `Fruitboard currently starts on ${labels[loadState.saved]}.`}
        </p>
      </>
    );
  };

  return (
    <section
      aria-labelledby={
        loadState.kind === "error"
          ? "startup-view-error-title"
          : "startup-view-title"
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
            saveState !== "saving" &&
            saveState !== "saved")
            ? { position: "absolute", margin: 0 }
            : undefined
        }
      >
        {loadState.kind === "loading"
          ? "loading your preference..."
          : loadState.kind === "ready" && saveState === "saving"
            ? "saving preference..."
            : loadState.kind === "ready" && saveState === "saved"
              ? "startup view saved."
              : ""}
      </p>
      <p
        aria-atomic="true"
        className="preference-message preference-message--error"
        role="alert"
        style={
          loadState.kind !== "error" &&
          (loadState.kind !== "ready" || saveState !== "error")
            ? { position: "absolute", margin: 0 }
            : undefined
        }
      >
        {loadState.kind === "error"
          ? "startup preference unavailable. your existing preference was not changed."
          : loadState.kind === "ready" && saveState === "error"
            ? "Fruitboard could not save this preference. try again."
            : ""}
      </p>
    </section>
  );
}
