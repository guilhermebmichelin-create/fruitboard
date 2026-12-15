import { CircleAlert, FolderOpen, LibraryBig } from "lucide-react";
import { Link } from "react-router";
import { AppIcon } from "./AppIcon";
import { ScanRootsManager } from "./ScanRootsManager";
import { StartupViewPreference } from "./StartupViewPreference";
import type { PlatformPort } from "../platform/contracts";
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
        <p className="eyebrow">Local workspace</p>
        <h2 id="home-state-title">Folder setup and project inspection</h2>
        <p className="home-plane__lead">
          Choose the folders Fruitboard should browse, then scan a folder in
          Library. Open a project to inspect its saved FL Studio details;
          Fruitboard leaves the file unchanged.
        </p>
        <div className="home-plane__grid">
          <div className="home-plane__row">
            <AppIcon icon={FolderOpen} />
            <div>
              <h3>Project folders</h3>
              <p>Add or manage the local folders shown in your Library.</p>
            </div>
          </div>
          <div className="home-plane__row">
            <AppIcon icon={LibraryBig} />
            <div>
              <h3>Saved project details</h3>
              <p>
                Inspect saved metadata and details after scanning; nothing is
                written to the project file.
              </p>
            </div>
          </div>
        </div>
        <div className="home-plane__actions">
          <Link className="inline-action home-plane__primary" to="/library">
            Open Library
          </Link>
          <Link className="shallow-key home-plane__secondary" to="/preferences">
            Manage folders
          </Link>
        </div>
      </section>
    </div>
  );
}

export function PreferencesPage({
  platform,
  boardAdapter,
}: {
  readonly platform: PlatformPort;
  readonly boardAdapter?: BoardAdapter | undefined;
}) {
  return (
    <div className="content-stack preferences-page">
      <StartupViewPreference platform={platform} />
      <ScanRootsManager platform={platform} />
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
        <AppIcon icon={CircleAlert} size="large" />
      </div>
      <p className="eyebrow">Unknown page</p>
      <h2 id="error-state-title">That page is not available</h2>
      <p className="state-panel__description">
        This address does not match a page in Fruitboard. Open Home to return to
        the workspace.
      </p>
      <Link className="inline-action" to="/">
        Open Home
      </Link>
    </section>
  );
}
