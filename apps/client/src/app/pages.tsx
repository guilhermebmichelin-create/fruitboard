import { TapeDeck } from "./BlueprintFigures";
import { Link } from "react-router";
import { AlertTriangleIcon } from "../icons";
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

export { HomePage } from "./Workspace";

export function ReleasesPage() {
  return (
    <section
      aria-labelledby="releases-state-title"
      className="state-panel state-panel--empty shell-state-frame projected-frame"
      data-shell-state="empty"
    >
      <ProjectDetailCorner className="projected-frame__corner" />
      <TapeDeck />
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
      <ScanRootsManager libraryAdapter={libraryAdapter} platform={platform} />
      <StartupViewPreference platform={platform} />
      <BackupNow platform={platform} />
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
