import { createRoot } from "react-dom/client";
import { MemoryRouter } from "react-router";
import fruitboardMark from "../../../desktop/src-tauri/icons/app-icon.svg";
import type { LibraryScanAdapter, PublishedFileLocation } from "./contracts";
import { ProjectsView, type ProjectStageMembership } from "./ProjectsView";

export interface ProjectsReviewMountInput {
  readonly adapter: LibraryScanAdapter;
  readonly record: PublishedFileLocation;
  readonly stage?: ProjectStageMembership | null;
  readonly sourceEligible?: boolean;
}

/**
 * Synthetic review harness for the unrouted Projects workspace. Production
 * entries never import this module and no product route is created here.
 */
export function mountProjectsReview(
  container: HTMLElement,
  input: ProjectsReviewMountInput,
) {
  const root = createRoot(container);
  root.render(
    <MemoryRouter initialEntries={["/library"]}>
      <div className="app-shell">
        <a className="skip-link" href="#main-content">
          Skip to main content
        </a>
        <header aria-label="Fruitboard workspace" className="brand-block">
          <img alt="" className="brand-mark" src={fruitboardMark} />
          <span className="brand-copy">
            <strong>Fruitboard</strong>
            <span>Local library</span>
          </span>
        </header>
        <nav aria-label="Primary" className="primary-navigation">
          <ul className="primary-navigation__list">
            <li>
              <a className="navigation-link" href="#/">
                <span>Home</span>
              </a>
            </li>
            <li>
              <a
                className="navigation-link navigation-link--active"
                href="#/library"
              >
                <span>Library</span>
              </a>
            </li>
            <li>
              <a className="navigation-link" href="#/board">
                <span>Board</span>
              </a>
            </li>
            <li>
              <a className="navigation-link" href="#/preferences">
                <span>Preferences</span>
              </a>
            </li>
          </ul>
        </nav>
        <aside aria-labelledby="connection-title" className="connection-panel">
          <p className="connection-panel__label" id="connection-title">
            Desktop connection
          </p>
          <div
            aria-label="Desktop connection status"
            className="connection-status"
            role="status"
          >
            <span aria-hidden="true" className="connection-status__dot" />
            <span>Connected</span>
            <span className="connection-status__version">v0.1.0-review</span>
          </div>
        </aside>
        <section aria-labelledby="page-title" className="page-header">
          <div className="page-header__copy">
            <h1 id="page-title">Projects</h1>
            <p>
              Inspect saved details, sections, and safe open actions for one
              project.
            </p>
          </div>
        </section>
        <main className="main-content" id="main-content" tabIndex={-1}>
          <ProjectsView
            adapter={input.adapter}
            record={input.record}
            renderContext="review-harness"
            sourceEligible={input.sourceEligible ?? true}
            stage={input.stage ?? null}
          />
        </main>
      </div>
    </MemoryRouter>,
  );
  return root;
}
