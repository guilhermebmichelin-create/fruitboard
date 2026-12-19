import { Link } from "react-router";
import {
  AlertTriangleIcon,
  FolderIcon,
  LibrarySpinesIcon,
  ReleasesIcon,
} from "../icons";
import { AppIcon } from "./AppIcon";
import { BackupNow } from "./BackupNow";
import { ScanRootsManager } from "./ScanRootsManager";
import { StartupViewPreference } from "./StartupViewPreference";
import type { PlatformPort } from "../platform/contracts";
import type { LibraryScanAdapter } from "../library/contracts";
import type { BoardAdapter } from "../board/contracts";
import { BoardSettings } from "../board/BoardSettings";
import { ProjectDetailCorner } from "../project-detail/icons";
export { LibraryPage } from "../library/LibraryPage";
export { BoardPage } from "../board/BoardPage";
export { ProjectDetailPage } from "../project-detail/ProjectDetailPage";

export function HomePage() {
  return (
    <div className="content-stack workspace-home">
      <section
        aria-labelledby="home-state-title"
        className="home-plane projected-frame"
        data-shell-state="initial"
      >
        <ProjectDetailCorner className="projected-frame__corner" />
        <p className="eyebrow">local workspace</p>
        <h2 id="home-state-title">folder setup and project inspection</h2>
        <p className="home-plane__lead">
          choose the folders Fruitboard should browse, then scan a folder in
          library. open a project to inspect its saved FL Studio details;
          Fruitboard leaves the file unchanged.
        </p>
        <div className="home-plane__grid">
          <div className="home-plane__row">
            <AppIcon icon={FolderIcon} />
            <div>
              <h3>project folders</h3>
              <p>add or manage the local folders shown in your library.</p>
            </div>
          </div>
          <div className="home-plane__row">
            <AppIcon icon={LibrarySpinesIcon} />
            <div>
              <h3>saved project details</h3>
              <p>
                inspect saved metadata and details after scanning; nothing is
                written to the project file.
              </p>
            </div>
          </div>
        </div>
        <div className="home-plane__actions">
          <Link className="inline-action home-plane__primary" to="/library">
            open library
          </Link>
          <Link className="shallow-key home-plane__secondary" to="/preferences">
            manage folders
          </Link>
        </div>
      </section>
    </div>
  );
}

export function ReleasesPage() {
  return (
    <section
      aria-labelledby="releases-state-title"
      className="state-panel state-panel--empty shell-state-frame projected-frame"
      data-shell-state="empty"
    >
      <ProjectDetailCorner className="projected-frame__corner" />
      <div className="state-panel__icon">
        <AppIcon icon={ReleasesIcon} size="large" />
      </div>
      <p className="eyebrow">releases</p>
      <h2 id="releases-state-title">
        release organization is not available yet
      </h2>
      <p className="state-panel__description">
        Album and release details are not stored in Fruitboard yet. Browse saved
        projects in the Library.
      </p>
      <Link className="inline-action" to="/library">
        open library
      </Link>
    </section>
  );
}

export function PreferencesPage({
  libraryAdapter,
  platform,
  boardAdapter,
}: {
  readonly libraryAdapter?: LibraryScanAdapter | undefined;
  readonly platform: PlatformPort;
  readonly boardAdapter?: BoardAdapter | undefined;
}) {
  return (
    <div className="content-stack preferences-page">
      <StartupViewPreference platform={platform} />
      <BackupNow platform={platform} />
      <ScanRootsManager libraryAdapter={libraryAdapter} platform={platform} />
      <BoardSettings adapter={boardAdapter} />
    </div>
  );
}

export function NotFoundPage() {
  return (
    <section
      aria-labelledby="error-state-title"
      className="state-panel state-panel--error shell-state-frame projected-frame"
      data-shell-state="error"
    >
      <ProjectDetailCorner className="projected-frame__corner" />
      <div className="state-panel__icon">
        <AppIcon icon={AlertTriangleIcon} size="large" />
      </div>
      <p className="eyebrow">unknown page</p>
      <h2 id="error-state-title">that page is not available</h2>
      <p className="state-panel__description">
        this address does not match a page in Fruitboard. open home to return to
        the workspace.
      </p>
      <Link className="inline-action" to="/">
        open home
      </Link>
    </section>
  );
}
