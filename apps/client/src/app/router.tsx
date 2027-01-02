import {
  createHashRouter,
  createMemoryRouter,
  type RouteObject,
} from "react-router";
import type { PlatformPort } from "../platform/contracts";
import type {
  LibraryRenderContext,
  LibraryScanAdapter,
} from "../library/contracts";
import type { BoardAdapter } from "../board/contracts";
import type { ExportAssociationsAdapter } from "../exports/contracts";
import { SafeApplicationError } from "./AppErrorBoundary";
import { AlbumProvider } from "./Albums";
import { FruitboardApp } from "./FruitboardApp";
import { createShellSession } from "./shellSession";
import {
  BoardPage,
  HomePage,
  LibraryPage,
  NotFoundPage,
  PreferencesPage,
  ProjectDetailPage,
  ReleasesPage,
} from "./pages";

export function createRoutes(
  platform: PlatformPort,
  libraryAdapter?: LibraryScanAdapter,
  libraryRenderContext: LibraryRenderContext = "native",
  boardAdapter?: BoardAdapter,
  mediaAssociationsAdapter?: ExportAssociationsAdapter,
): RouteObject[] {
  const session = createShellSession();
  // Project playback may inspect availability and folder grants. Keep the
  // write-capable platform methods at the Preferences boundary.
  const playbackAccess: Pick<PlatformPort, "getAppHealth" | "listScanRoots"> = {
    getAppHealth: () => platform.getAppHealth(),
    listScanRoots: () => platform.listScanRoots(),
  };
  return [
    {
      path: "/",
      element: (
        <AlbumProvider store={boardAdapter?.releases}>
          <FruitboardApp platform={platform} session={session} />
        </AlbumProvider>
      ),
      errorElement: <SafeApplicationError />,
      children: [
        { index: true, element: <HomePage adapter={boardAdapter} /> },
        {
          path: "releases",
          element: (
            <ReleasesPage
              adapter={boardAdapter}
              audio={mediaAssociationsAdapter}
            />
          ),
        },
        {
          path: "library",
          element: (
            <LibraryPage
              adapter={libraryAdapter}
              boardAdapter={boardAdapter}
              renderContext={libraryRenderContext}
            />
          ),
        },
        { path: "board", element: <BoardPage adapter={boardAdapter} /> },
        {
          path: "project/:projectId",
          element: (
            <ProjectDetailPage
              boardAdapter={boardAdapter}
              libraryAdapter={libraryAdapter}
              mediaAssociationsAdapter={mediaAssociationsAdapter}
              playbackAccess={playbackAccess}
            />
          ),
        },
        {
          path: "preferences",
          element: (
            <PreferencesPage
              libraryAdapter={libraryAdapter}
              platform={platform}
              boardAdapter={boardAdapter}
            />
          ),
        },
        { path: "*", element: <NotFoundPage /> },
      ],
    },
  ];
}

export function createFruitboardHashRouter(
  platform: PlatformPort,
  libraryAdapter?: LibraryScanAdapter,
  libraryRenderContext: LibraryRenderContext = "native",
  boardAdapter?: BoardAdapter,
  mediaAssociationsAdapter?: ExportAssociationsAdapter,
) {
  return createHashRouter(
    createRoutes(
      platform,
      libraryAdapter,
      libraryRenderContext,
      boardAdapter,
      mediaAssociationsAdapter,
    ),
  );
}

export function createFruitboardMemoryRouter(
  platform: PlatformPort,
  initialEntries: string[] = ["/"],
  libraryAdapter?: LibraryScanAdapter,
  libraryRenderContext: LibraryRenderContext = "native",
  boardAdapter?: BoardAdapter,
  mediaAssociationsAdapter?: ExportAssociationsAdapter,
) {
  return createMemoryRouter(
    createRoutes(
      platform,
      libraryAdapter,
      libraryRenderContext,
      boardAdapter,
      mediaAssociationsAdapter,
    ),
    { initialEntries },
  );
}
