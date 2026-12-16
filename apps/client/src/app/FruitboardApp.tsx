import {
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
  type CSSProperties,
  type MouseEvent,
} from "react";
import {
  Link,
  Outlet,
  useLocation,
  useNavigate,
  useNavigationType,
} from "react-router";
import fruitboardMark from "../../../desktop/src-tauri/icons/app-icon.svg";
import type { AppHealth, PlatformPort } from "../platform/contracts";
import { ProjectDetailCorner } from "../project-detail/icons";
import { AppIcon } from "./AppIcon";
import {
  getNavigationItem,
  isNavigationItemCurrent,
  isPluginsView,
  navigationItems,
  normalizePathname,
  type NavigationItem,
} from "./navigation";
import {
  ShellSessionContext,
  createShellSession,
  type NavigationType,
  type PageMeta,
  type ProjectSelection,
  type ShellSession,
  type ShellSessionContextValue,
  type ShellStatusInfo,
} from "./shellSession";
import { useCompactShell } from "./useCompactShell";

// Original shell glyphs drawn on a 24-unit grid with round caps and joins in
// `currentColor`. Each drawing owns its stroke weight (normally 2px), so the
// shared AppIcon wrapper cannot flatten them. See
// docs/design/fruitboard-design-system-reference.md §6.
interface ShellIconProps {
  readonly className?: string | undefined;
  readonly strokeWidth?: number | string | undefined;
  readonly focusable?: number | string | boolean | undefined;
  readonly "aria-hidden"?: boolean | "true" | "false" | undefined;
}

function ShellSvg({
  className,
  strokeWidth,
  children,
}: {
  readonly className?: string | undefined;
  readonly strokeWidth?: number | undefined;
  readonly children: React.ReactNode;
}) {
  return (
    <svg
      aria-hidden="true"
      className={className}
      focusable="false"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={strokeWidth ?? 2}
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      {children}
    </svg>
  );
}

/** Back mark: a left chevron. */
function BackChevronIcon({ className }: ShellIconProps) {
  return (
    <ShellSvg className={className} strokeWidth={2.4}>
      <path d="M14.5 5 8 12l6.5 7" />
    </ShellSvg>
  );
}

/** Setup mark: three horizontal sliders with ring handles. */
function SetupSlidersIcon({ className }: ShellIconProps) {
  return (
    <ShellSvg className={className}>
      <path d="M3 6h5.4" />
      <circle cx="11" cy="6" r="2.6" />
      <path d="M13.6 6H21" />
      <path d="M3 12h9.4" />
      <circle cx="15" cy="12" r="2.6" />
      <path d="M17.6 12H21" />
      <path d="M3 18h2.4" />
      <circle cx="8" cy="18" r="2.6" />
      <path d="M10.6 18H21" />
    </ShellSvg>
  );
}

/** Connecting mark: an open ring that turns while the shell connects. */
function ConnectingArcIcon({ className }: ShellIconProps) {
  return (
    <ShellSvg className={className}>
      <path d="M12 3.5a8.5 8.5 0 1 0 8.5 8.5" />
    </ShellSvg>
  );
}

/** Alert mark: a triangle with a stem and a solid dot. */
function AlertTriangleIcon({ className }: ShellIconProps) {
  return (
    <ShellSvg className={className}>
      <path d="M12 3.5 21 20H3Z" />
      <path d="M12 9.5v4.5" />
      <circle cx="12" cy="16.8" r="1.2" fill="currentColor" stroke="none" />
    </ShellSvg>
  );
}

interface FruitboardAppProps {
  readonly platform: PlatformPort;
  readonly session?: ShellSession;
}

type HealthState =
  | { readonly kind: "loading" }
  | { readonly kind: "ready"; readonly health: AppHealth }
  | { readonly kind: "error" };

function NativeConnection({ state }: { readonly state: HealthState }) {
  return (
    <div className="connection-panel" data-connection-state={state.kind}>
      {state.kind === "loading" && (
        <div
          aria-label="desktop connection status"
          aria-live="polite"
          className="connection-status"
          data-shell-state="loading"
          role="status"
        >
          <AppIcon icon={ConnectingArcIcon} size="small" />
          <span>connecting...</span>
        </div>
      )}

      {state.kind === "ready" && (
        <div
          aria-label="desktop connection status"
          aria-live="polite"
          className="connection-status"
          role="status"
        >
          <span
            aria-hidden="true"
            className="connection-status__led connection-status__led--ready"
          />
          <span>connected</span>
          <span className="connection-status__version">
            v{state.health.version}
          </span>
        </div>
      )}

      {state.kind === "error" && (
        <div
          aria-label="desktop connection error"
          aria-live="polite"
          className="connection-status connection-status--error"
          data-shell-state="error"
          role="status"
        >
          <AppIcon icon={AlertTriangleIcon} size="small" />
          <span>offline</span>
        </div>
      )}
    </div>
  );
}

function tabStyle(item: NavigationItem): CSSProperties {
  return { "--tab-color": `var(${item.colorToken})` } as CSSProperties;
}

function projectPath(selection: ProjectSelection): string {
  const base = `/project/${encodeURIComponent(selection.projectId)}`;
  return selection.locationId === null
    ? base
    : `${base}?location=${encodeURIComponent(selection.locationId)}`;
}

function PrimaryNavigation({
  compact,
  currentPathname,
  currentSearch,
  selectedProject,
  onTabFocus,
}: {
  readonly compact: boolean;
  readonly currentPathname: string;
  readonly currentSearch: string;
  readonly selectedProject: ProjectSelection | null;
  readonly onTabFocus: (id: string) => void;
}) {
  return (
    <nav
      aria-label="primary"
      className={`primary-navigation ${
        compact ? "primary-navigation--bottom" : "primary-navigation--top"
      }`}
    >
      <ul className="index-tabs">
        {navigationItems.map((item) => {
          if (item.id === "project" && selectedProject === null) {
            const Icon = item.icon;
            return (
              <li key={item.id}>
                <span
                  aria-disabled="true"
                  className="index-tab index-tab--disabled"
                  data-tab={item.id}
                  role="link"
                  style={tabStyle(item)}
                >
                  <span aria-hidden="true" className="index-tab__fin" />
                  <Icon className="index-tab__icon" />
                  <span className="index-tab__copy">
                    <span className="index-tab__name">{item.label}</span>{" "}
                    <span className="index-tab__subtitle">{item.subtitle}</span>{" "}
                    <span className="index-tab__reason">
                      choose a project in library or board
                    </span>
                  </span>
                  <span aria-hidden="true" className="index-tab__target" />
                </span>
              </li>
            );
          }

          const Icon = item.icon;
          const current = isNavigationItemCurrent(
            item,
            currentPathname,
            currentSearch,
          );
          const to =
            item.id === "project" && selectedProject !== null
              ? projectPath(selectedProject)
              : item.path;
          return (
            <li key={item.id}>
              <Link
                aria-current={current ? "page" : undefined}
                className={`index-tab${current ? " index-tab--current" : ""}`}
                data-tab={item.id}
                onFocus={() => onTabFocus(item.id)}
                style={tabStyle(item)}
                to={to}
              >
                <span aria-hidden="true" className="index-tab__fin" />
                <Icon className="index-tab__icon" />
                <span className="index-tab__copy">
                  <span className="index-tab__name">{item.label}</span>{" "}
                  <span className="index-tab__subtitle">{item.subtitle}</span>
                </span>
                <span aria-hidden="true" className="index-tab__target" />
              </Link>
            </li>
          );
        })}
      </ul>
    </nav>
  );
}

function formatLastScan(status: ShellStatusInfo | null): string {
  if (status === null) return "not known yet";
  if (status.state === "loading") return "checking...";
  if (status.state === "unavailable") return "unavailable";
  if (status.lastScanAt === null) return "not scanned yet";
  const date = new Date(status.lastScanAt);
  if (Number.isNaN(date.valueOf())) return "unavailable";
  return `${new Intl.DateTimeFormat("en-US", {
    dateStyle: "medium",
    timeStyle: "short",
    timeZone: "UTC",
  }).format(date)} UTC`;
}

function RailFooter({ status }: { readonly status: ShellStatusInfo | null }) {
  const rootLabel = status?.rootLabel ?? "no root selected";
  const lastScan = formatLastScan(status);
  const state = status?.state ?? "idle";
  return (
    <div className="rail-footer" data-root-state={state}>
      <p className="rail-footer__root">
        <span
          aria-hidden="true"
          className={`rail-footer__led rail-footer__led--${state}`}
        />
        <bdi>{rootLabel}</bdi>
      </p>
      <p className="rail-footer__meta">
        <bdi>{status?.rootDetail ?? "open library to check a folder"}</bdi>
      </p>
      <p className="rail-footer__meta">
        last scan <span className="rail-footer__time">{lastScan}</span>
      </p>
    </div>
  );
}

function sameSelection(
  left: ProjectSelection | null,
  right: ProjectSelection | null,
): boolean {
  if (left === right) return true;
  if (left === null || right === null) return false;
  return (
    left.projectId === right.projectId && left.locationId === right.locationId
  );
}

function sameShellStatus(
  left: ShellStatusInfo | null,
  right: ShellStatusInfo | null,
): boolean {
  if (left === right) return true;
  if (left === null || right === null) return false;
  return (
    left.rootLabel === right.rootLabel &&
    left.rootDetail === right.rootDetail &&
    left.lastScanAt === right.lastScanAt &&
    left.state === right.state
  );
}

function samePageMeta(left: PageMeta | undefined, right: PageMeta): boolean {
  if (left === undefined) return false;
  return (
    left.title === right.title &&
    left.description === right.description &&
    left.status === right.status &&
    left.backLabel === right.backLabel &&
    left.showBack === right.showBack
  );
}

export function FruitboardApp({
  platform,
  session: providedSession,
}: FruitboardAppProps) {
  const [session] = useState(() => providedSession ?? createShellSession());
  const location = useLocation();
  const navigationType = useNavigationType() as NavigationType;
  const navigate = useNavigate();
  const navigation = session.observeLocation(location, navigationType);
  const compact = useCompactShell();
  const route = getNavigationItem(location.pathname, location.search);

  const [healthState, setHealthState] = useState<HealthState>({
    kind: "loading",
  });
  const [healthAttempt, setHealthAttempt] = useState(0);
  const initialSelectedProject = session.projectSelection;
  const [selectedProject, setSelectedProjectState] =
    useState<ProjectSelection | null>(initialSelectedProject);
  const selectedProjectRef = useRef(selectedProject);
  const initialShellStatus = session.shellStatus;
  const [shellStatus, setShellStatusState] = useState<ShellStatusInfo | null>(
    initialShellStatus,
  );
  const shellStatusRef = useRef(shellStatus);
  const [pageMetaState, setPageMetaState] = useState<{
    readonly pathname: string;
    readonly meta: PageMeta;
  } | null>(null);
  const previousKeyRef = useRef<string | null>(null);
  const fallbackNavigationRef = useRef(false);
  const previousCompactRef = useRef(compact);
  const lastFocusedTabRef = useRef<string | null>(null);

  useEffect(() => {
    let active = true;

    void platform.getAppHealth().then(
      (health) => {
        if (active) {
          setHealthState({ kind: "ready", health });
        }
      },
      () => {
        if (active) {
          setHealthState({ kind: "error" });
        }
      },
    );

    return () => {
      active = false;
    };
  }, [healthAttempt, platform]);

  const setSelectedProject = useCallback(
    (selection: ProjectSelection | null) => {
      if (sameSelection(selectedProjectRef.current, selection)) return;
      selectedProjectRef.current = selection;
      session.setProjectSelection(selection);
      setSelectedProjectState(selection);
    },
    [session],
  );

  const setShellStatus = useCallback(
    (status: ShellStatusInfo | null) => {
      if (sameShellStatus(shellStatusRef.current, status)) return;
      shellStatusRef.current = status;
      session.setShellStatus(status);
      setShellStatusState(status);
    },
    [session],
  );

  const setPageMeta = useCallback(
    (meta: PageMeta | null) => {
      setPageMetaState((previous) => {
        if (meta === null) {
          return previous?.pathname === location.pathname ? null : previous;
        }
        if (
          previous?.pathname === location.pathname &&
          samePageMeta(previous.meta, meta)
        ) {
          return previous;
        }
        return { pathname: location.pathname, meta };
      });
    },
    [location.pathname],
  );

  const activePageMeta =
    pageMetaState?.pathname === location.pathname ? pageMetaState.meta : null;
  const headingTitle = activePageMeta?.title ?? route.title;
  const headingDescription = activePageMeta?.description ?? route.description;
  const headingStatus =
    activePageMeta?.status ??
    (route.id === "plugins" ? "saved references" : undefined);

  useEffect(() => {
    document.title = `${headingTitle} · Fruitboard`;
  }, [headingTitle]);

  useEffect(() => {
    const key = navigation.key;
    if (previousKeyRef.current === null) {
      previousKeyRef.current = key;
      return;
    }
    if (previousKeyRef.current === key) return;
    previousKeyRef.current = key;

    const focusRouteHeading = () => {
      const pluginsView =
        route.id === "plugins" &&
        isPluginsView(navigation.pathname, navigation.search);
      const target = pluginsView
        ? (document.getElementById("plugin-explorer-title") ??
          document.getElementById("page-title"))
        : document.getElementById("page-title");
      target?.focus({ preventScroll: true });
    };

    if (navigation.navigationType === "PUSH") {
      const main = document.querySelector<HTMLElement>(".main-content");
      if (main !== null) main.scrollTop = 0;
      if (document.documentElement != null) {
        document.documentElement.scrollTop = 0;
      }
      if (document.body != null) document.body.scrollTop = 0;
      focusRouteHeading();
      return;
    }

    if (navigation.navigationType === "POP") {
      if (session.hasSavedFocusFor(navigation.pathname, navigation.search)) {
        return;
      }
      focusRouteHeading();
      return;
    }

    if (navigation.navigationType === "REPLACE") {
      const isFallback = fallbackNavigationRef.current;
      fallbackNavigationRef.current = false;
      if (!isFallback) return;
      const main = document.querySelector<HTMLElement>(".main-content");
      if (main !== null) main.scrollTop = 0;
      if (document.documentElement != null) {
        document.documentElement.scrollTop = 0;
      }
      if (document.body != null) document.body.scrollTop = 0;
      focusRouteHeading();
    }
  }, [navigation, route.id, session]);

  useEffect(() => {
    if (previousCompactRef.current === compact) return;
    previousCompactRef.current = compact;
    const tab = lastFocusedTabRef.current;
    if (tab === null) return;
    if (
      document.activeElement === document.body ||
      document.activeElement === null
    ) {
      document
        .querySelector<HTMLElement>(`[data-tab="${tab}"]`)
        ?.focus({ preventScroll: true });
    }
  }, [compact]);

  const goBack = useCallback(() => {
    if (session.originForCurrent() !== null) {
      void navigate(-1);
      return;
    }
    if (normalizePathname(location.pathname).startsWith("/project")) {
      fallbackNavigationRef.current = true;
      void navigate("/library", { replace: true });
      return;
    }
    fallbackNavigationRef.current = true;
    void navigate("/", { replace: true });
  }, [location.pathname, navigate, session]);

  const focusMainContent = (event: MouseEvent<HTMLAnchorElement>) => {
    event.preventDefault();
    document.querySelector<HTMLElement>("#main-content")?.focus();
  };

  const homeCurrent = route.id === "home";
  const preferencesCurrent = route.id === "preferences";

  const navigationElement = (
    <PrimaryNavigation
      compact={compact}
      currentPathname={location.pathname}
      currentSearch={location.search}
      onTabFocus={(id) => {
        lastFocusedTabRef.current = id;
      }}
      selectedProject={selectedProject}
    />
  );

  const contextValue = useMemo<ShellSessionContextValue>(
    () => ({
      session,
      navigation,
      selectedProject,
      shellStatus,
      pageMeta: activePageMeta ?? {},
      setPageMeta,
      setSelectedProject,
      setShellStatus,
      goBack,
    }),
    [
      session,
      navigation,
      selectedProject,
      shellStatus,
      activePageMeta,
      setPageMeta,
      setSelectedProject,
      setShellStatus,
      goBack,
    ],
  );

  return (
    <ShellSessionContext.Provider value={contextValue}>
      <div
        className="app-enclosure"
        data-shell-layout={compact ? "compact" : "wide"}
      >
        <div className="app-bezel">
          <a
            className="skip-link"
            href="#main-content"
            onClick={focusMainContent}
          >
            skip to main content
          </a>

          <div className="app-shell">
            <header className="shell-rail">
              <div className="rail-brand">
                <Link
                  aria-current={homeCurrent ? "page" : undefined}
                  aria-label="fruitboard fb-01 home"
                  className={`rail-home-link${homeCurrent ? " rail-key--current" : ""}`}
                  to="/"
                >
                  <img
                    alt=""
                    className="rail-fruit-icon brand-mark"
                    src={fruitboardMark}
                  />{" "}
                  <span className="rail-wordmark">fruitboard</span>{" "}
                  <span className="rail-model">fb-01</span>
                </Link>
                <NativeConnection state={healthState} />
              </div>

              <nav aria-label="workspace" className="rail-keys">
                <ul>
                  <li>
                    <Link
                      aria-current={preferencesCurrent ? "page" : undefined}
                      className={`rail-key${preferencesCurrent ? " rail-key--current" : ""}`}
                      to="/preferences"
                    >
                      <AppIcon icon={SetupSlidersIcon} size="small" />
                      <span>preferences</span>
                    </Link>
                  </li>
                </ul>
              </nav>

              {!compact && <RailFooter status={shellStatus} />}
            </header>

            {!compact && (
              <div key="primary-navigation" className="shell-nav-slot">
                {navigationElement}
              </div>
            )}

            <div key="shell-column" className="shell-column">
              <div className="screen">
                <main
                  aria-labelledby="page-title"
                  className="main-content"
                  id="main-content"
                  tabIndex={-1}
                >
                  <div className="screen-head">
                    <div className="screen-head__leading">
                      {(route.id === "project" ||
                        route.id === "preferences") && (
                        <button
                          className="shallow-key screen-head__back"
                          onClick={goBack}
                          type="button"
                        >
                          <AppIcon icon={BackChevronIcon} size="small" />
                          <span>{activePageMeta?.backLabel ?? "back"}</span>
                        </button>
                      )}
                      <div className="screen-head__copy">
                        <h1 id="page-title" tabIndex={-1}>
                          {headingTitle}
                        </h1>
                        {headingDescription !== "" && (
                          <p className="screen-head__description">
                            {headingDescription}
                          </p>
                        )}
                      </div>
                    </div>
                    {headingStatus !== undefined && (
                      <div className="screen-head__status">
                        <span className="shell-status-tag">
                          {headingStatus}
                        </span>
                      </div>
                    )}
                  </div>
                  {healthState.kind === "error" && (
                    <div className="connection-frame">
                      <div
                        aria-label="desktop connection error"
                        className="shell-state-frame connection-frame__panel projected-frame"
                        role="alert"
                      >
                        <ProjectDetailCorner className="projected-frame__corner" />
                        <h2 id="connection-error-title">
                          connection unavailable
                        </h2>
                        <p className="state-panel__description">
                          Fruitboard could not reach the desktop service. saved
                          local views remain available where supported.
                        </p>
                        <button
                          className="shallow-key"
                          onClick={() => {
                            setHealthState({ kind: "loading" });
                            setHealthAttempt((attempt) => attempt + 1);
                          }}
                          type="button"
                        >
                          try again
                        </button>
                      </div>
                    </div>
                  )}
                  <Outlet />
                </main>
              </div>
            </div>

            {compact && (
              <div
                key="primary-navigation"
                className="shell-nav-slot shell-nav-slot--bottom"
              >
                {navigationElement}
              </div>
            )}
          </div>
        </div>
      </div>
    </ShellSessionContext.Provider>
  );
}
