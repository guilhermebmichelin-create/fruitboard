import { StrictMode, useEffect, useRef, useState } from "react";
import { RouterProvider } from "react-router/dom";
import type { PlatformPort, StartupView } from "../platform/contracts";
import type {
  LibraryRenderContext,
  LibraryScanAdapter,
} from "../library/contracts";
import type { BoardAdapter } from "../board/contracts";
import type { ExportAssociationsAdapter } from "../exports/contracts";
import { createFruitboardHashRouter } from "./router";
import { Instrument } from "./Instrument";
import { ProjectDetailCorner } from "../project-detail/icons";

const startupPaths: Readonly<Record<StartupView, string>> = {
  home: "/",
  library: "/library",
  board: "/board",
  preferences: "/preferences",
};

type StartupState =
  | { readonly kind: "loading" }
  | { readonly kind: "error" }
  | { readonly kind: "ready"; readonly startupView: StartupView | null };

const hasExplicitRoute = () =>
  window.location.hash !== "" && window.location.hash !== "#";

function ReadyFruitboard({
  onError,
  platform,
  libraryAdapter,
  boardAdapter,
  mediaAssociationsAdapter,
  libraryRenderContext,
  startupView,
}: {
  readonly onError: () => undefined;
  readonly platform: PlatformPort;
  readonly libraryAdapter: LibraryScanAdapter | undefined;
  readonly boardAdapter: BoardAdapter | undefined;
  readonly mediaAssociationsAdapter: ExportAssociationsAdapter | undefined;
  readonly libraryRenderContext: LibraryRenderContext;
  readonly startupView: StartupView | null;
}) {
  const [router] = useState(() =>
    createFruitboardHashRouter(
      platform,
      libraryAdapter,
      libraryRenderContext,
      boardAdapter,
      mediaAssociationsAdapter,
    ),
  );

  useEffect(() => {
    if (startupView !== null && !hasExplicitRoute()) {
      void router.navigate(startupPaths[startupView], { replace: true });
    }
  }, [router, startupView]);

  return (
    <StrictMode>
      <RouterProvider onError={onError} router={router} />
    </StrictMode>
  );
}

export function StartupRouter({
  onError,
  platform,
  libraryAdapter,
  boardAdapter,
  mediaAssociationsAdapter,
  libraryRenderContext = "native",
}: {
  readonly onError: () => undefined;
  readonly platform: PlatformPort;
  readonly libraryAdapter?: LibraryScanAdapter | undefined;
  readonly boardAdapter?: BoardAdapter | undefined;
  readonly mediaAssociationsAdapter?: ExportAssociationsAdapter | undefined;
  readonly libraryRenderContext?: LibraryRenderContext;
}) {
  const [loadPreference] = useState(() => !hasExplicitRoute());
  const [attempt, setAttempt] = useState(0);
  const [state, setState] = useState<StartupState>(() =>
    loadPreference ? { kind: "loading" } : { kind: "ready", startupView: null },
  );
  const errorHeadingRef = useRef<HTMLHeadingElement>(null);

  useEffect(() => {
    if (state.kind === "error") {
      errorHeadingRef.current?.focus();
    }
  }, [state.kind]);

  useEffect(() => {
    if (!loadPreference) {
      return;
    }

    let current = true;
    void platform.getStartupView().then(
      ({ startupView }) => {
        if (current) {
          setState({ kind: "ready", startupView });
        }
      },
      () => {
        if (current) {
          setState({ kind: "error" });
        }
      },
    );

    return () => {
      current = false;
    };
  }, [attempt, loadPreference, platform]);

  if (state.kind === "ready") {
    return (
      <ReadyFruitboard
        onError={onError}
        libraryAdapter={libraryAdapter}
        boardAdapter={boardAdapter}
        mediaAssociationsAdapter={mediaAssociationsAdapter}
        libraryRenderContext={libraryRenderContext}
        platform={platform}
        startupView={state.startupView}
      />
    );
  }

  if (state.kind === "error") {
    return (
      <main aria-labelledby="startup-error-title" className="startup-gate">
        <section
          aria-labelledby="startup-error-title"
          className="startup-gate__panel startup-gate__panel--error shell-state-frame projected-frame"
        >
          <ProjectDetailCorner className="projected-frame__corner" />
          <Instrument />
          <p className="eyebrow">startup preference</p>
          <h1
            aria-describedby="startup-error-description"
            id="startup-error-title"
            ref={errorHeadingRef}
            tabIndex={-1}
          >
            startup preference unavailable
          </h1>
          <p id="startup-error-description">
            Fruitboard could not read your preferred page. your saved data was
            not changed.
          </p>
          <div className="startup-gate__actions">
            <button
              className="inline-action inline-action--primary"
              onClick={() => {
                setState({ kind: "loading" });
                setAttempt((value) => value + 1);
              }}
              type="button"
            >
              try again
            </button>
            <button
              className="shallow-key startup-gate__secondary"
              onClick={() => setState({ kind: "ready", startupView: "home" })}
              type="button"
            >
              open home
            </button>
          </div>
        </section>
      </main>
    );
  }

  return (
    <main
      aria-busy="true"
      aria-labelledby="startup-loading-title"
      className="startup-gate"
    >
      <section
        aria-labelledby="startup-loading-title"
        className="startup-gate__panel shell-state-frame projected-frame"
      >
        <ProjectDetailCorner className="projected-frame__corner" />
        <p className="eyebrow">local preference</p>
        <h1 id="startup-loading-title" tabIndex={-1}>
          opening Fruitboard
        </h1>
        <p aria-live="polite" role="status">
          loading your startup view…
        </p>
      </section>
    </main>
  );
}
