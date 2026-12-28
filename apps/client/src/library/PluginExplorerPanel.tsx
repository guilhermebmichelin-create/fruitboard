import { useCallback, useEffect, useId, useState } from "react";
import { Sheet } from "../app/Sheet";
import { PluginModel } from "./PluginModel";
import { ReadingGuide } from "../app/ReadingGuide";
import {
  FolderIcon,
  LibrarySpinesIcon,
  PluginsPlugIcon,
  ProjectFileIcon,
} from "../icons";
import type { LibraryScanAdapter } from "./contracts";
import { channelLabel } from "./projectDetails";
import { ProjectDetailsPanel } from "./ProjectDetailsPanel";
import { DisclosureIcon } from "./icons";
import { PluginField } from "./ProjectPlugins";
import {
  EXPLORER_GAP_COPY,
  type PluginExplorerEntry,
  type PluginExplorerGroup,
  type PluginExplorerResult,
} from "./pluginExplorer";

export function PluginExplorerPanel({
  adapter,
  rootId,
  rootLabel,
  sourceSnapshotId,
  expanded,
  onExpandedChange,
}: {
  readonly adapter: LibraryScanAdapter;
  readonly rootId: string;
  readonly rootLabel: string;
  readonly sourceSnapshotId: string;
  readonly expanded?: boolean | undefined;
  readonly onExpandedChange?: ((next: boolean) => void) | undefined;
}) {
  const instanceId = useId();
  const titleId = `${instanceId}-title`;
  const bodyId = `${instanceId}-body`;
  // Library and the app shell use this legacy ID to focus the Explorer on
  // navigation. Only one instance owns it; labels remain instance-specific.
  const headingRef = useCallback((heading: HTMLHeadingElement | null) => {
    if (heading === null) return;
    if (document.getElementById("plugin-explorer-title") === null) {
      heading.id = "plugin-explorer-title";
    }
    return () => {
      if (heading.id !== "plugin-explorer-title") return;
      const next = Array.from(
        document.querySelectorAll<HTMLHeadingElement>(
          "[data-plugin-explorer-heading]",
        ),
      ).find((candidate) => candidate !== heading);
      if (next !== undefined) next.id = "plugin-explorer-title";
    };
  }, []);
  const [announcement, setAnnouncement] = useState("");
  const [localOpen, setLocalOpen] = useState(false);
  const open = expanded ?? localOpen;
  const setOpen = (next: boolean) => {
    if (onExpandedChange !== undefined) {
      onExpandedChange(next);
      return;
    }
    setLocalOpen(next);
  };
  const [refresh, setRefresh] = useState(0);
  return (
    <section
      className="library-results plugin-explorer"
      aria-labelledby={titleId}
    >
      <div className="library-results__heading">
        <div>
          <h2 tabIndex={-1} ref={headingRef} data-plugin-explorer-heading>
            <span id={titleId}>plugin explorer</span>
          </h2>
          <p className="saved-folder">
            <FolderIcon /> <bdi>{channelLabel(rootLabel)}</bdi>
          </p>
        </div>
        <div className="plugin-explorer__actions">
          {open && (
            <button
              type="button"
              className="library-button library-button--secondary"
              onClick={() => setRefresh(refresh + 1)}
            >
              refresh plugin explorer
            </button>
          )}
          <button
            type="button"
            className="library-button library-button--secondary"
            aria-expanded={open}
            aria-controls={bodyId}
            onClick={() => setOpen(!open)}
          >
            {open ? "close plugin explorer" : "open plugin explorer"}
          </button>
        </div>
      </div>

      <p className="library-visually-hidden" role="status" aria-atomic="true">
        {open ? announcement : ""}
      </p>
      <div className="plugin-explorer__results" id={bodyId} hidden={!open}>
        {open && (
          <>
            <ExplorerResult
              key={`${rootId}:${sourceSnapshotId}:${refresh}`}
              adapter={adapter}
              rootId={rootId}
              announce={setAnnouncement}
            />
          </>
        )}
      </div>
    </section>
  );
}

function ExplorerResult({
  adapter,
  rootId,
  announce,
}: {
  readonly adapter: LibraryScanAdapter;
  readonly rootId: string;
  readonly announce: (message: string) => void;
}) {
  const [response, setResponse] = useState<{
    readonly adapter: LibraryScanAdapter;
    readonly data: PluginExplorerResult | null;
  } | null>(null);
  useEffect(() => {
    let disposed = false;
    announce("loading saved plugin references...");
    const pending = Promise.resolve().then(
      () =>
        adapter.getPluginExplorer?.(rootId) ??
        ({ rootId, state: "disabled" } as const),
    );
    void pending.then(
      (data) => {
        if (!disposed) {
          setResponse({ adapter, data });
          announce(
            data.rootId !== rootId
              ? "plugin explorer could not be read. refresh to try again."
              : data.state === "ready"
                ? "plugin explorer updated."
                : data.state === "limited"
                  ? "this folder exceeds the supported explorer query budget. no partial totals or matching lists are shown. choose a smaller scan root."
                  : "plugin explorer is unavailable for this folder or app version. an enabled local folder with saved analysis is required.",
          );
        }
      },
      () => {
        if (!disposed) {
          setResponse({ adapter, data: null });
          announce("plugin explorer could not be read. refresh to try again.");
        }
      },
    );
    return () => {
      disposed = true;
    };
  }, [adapter, rootId, announce]);
  if (
    response === null ||
    response.adapter !== adapter ||
    response.data === null ||
    response.data.rootId !== rootId ||
    response.data.state !== "ready"
  )
    return null;
  return <ReadyExplorer key={rootId} data={response.data} adapter={adapter} />;
}

function ReadyExplorer({
  data,
  adapter,
}: {
  readonly data: Extract<PluginExplorerResult, { state: "ready" }>;
  readonly adapter: LibraryScanAdapter;
}) {
  const [search, setSearch] = useState("");
  const [visible, setVisible] = useState(20);
  const [gapVisible, setGapVisible] = useState(20);
  const term = search.trim().toLowerCase();
  const filtered = data.groups.filter((group) =>
    [group.plugin.name, group.plugin.className, group.plugin.vendor].some(
      (field) => field.value?.toLowerCase().includes(term),
    ),
  );
  const entries = new Map(
    data.entries.map((entry) => [entry.locationId, entry]),
  );
  const current = data.entries.filter(
    (entry) => entry.metadataState === "current",
  ).length;
  const gaps = data.entries.filter(
    (entry) =>
      entry.metadataState !== "current" || entry.unnamedReferenceCount > 0,
  );
  return (
    <>
      <p role="status" className="library-visually-hidden">
        {data.groups.length} exact saved plugin groups across {current} of{" "}
        {data.entries.length} library entries. {data.referenceCount} references,
        including {data.unnamedReferenceCount} without a usable name.
      </p>
      <dl className="plugin-readout" aria-hidden="true">
        <div>
          <dt>
            <PluginsPlugIcon /> Groups
          </dt>
          <dd>{data.groups.length}</dd>
        </div>
        <div>
          <dt>
            <LibrarySpinesIcon /> Current entries
          </dt>
          <dd>
            {current}
            <small> / {data.entries.length}</small>
          </dd>
          <span>
            <i
              style={{
                width: `${(100 * current) / Math.max(1, data.entries.length)}%`,
              }}
            />
          </span>
        </div>
        <div>
          <dt>
            <ProjectFileIcon /> References
          </dt>
          <dd>{data.referenceCount}</dd>
        </div>
        <div>
          <dt>
            <span>?</span> Unnamed
          </dt>
          <dd>{data.unnamedReferenceCount}</dd>
        </div>
      </dl>
      <ReadingGuide title="Saved references · installation unchecked">
        <p>
          only current saved top-level references are included. nested plugins
          may be omitted. plugin installation and availability have not been
          checked.
        </p>
        <p>
          refresh reads saved results. matching counts refer to library file
          entries. copies and repeated references are kept.
        </p>
        <p>
          exact spelling and saved extraction or inference are kept separate.
          control characters are displayed as escape codes. counts describe the
          saved results when this view was read.
        </p>
      </ReadingGuide>
      {data.entries.length === 0 ? (
        <p>no committed library entries in this folder yet.</p>
      ) : (
        <>
          <div className="plugin-query">
            <label className="plugin-explorer__search">
              <span className="library-visually-hidden">
                search saved plugin names, classes or vendors
              </span>
              <input
                type="search"
                placeholder="Search name, class or vendor…"
                maxLength={4095}
                value={search}
                onChange={(event) => {
                  setSearch(event.target.value);
                  setVisible(20);
                }}
              />
            </label>
            <p role="status">
              showing {Math.min(visible, filtered.length)} of {filtered.length}{" "}
              matching groups.
            </p>
          </div>
          {filtered.length === 0 && (
            <p>
              {data.groups.length === 0
                ? "no named plugin references in current saved results. this does not prove these projects use no plugins."
                : "no saved plugin groups match this search."}
            </p>
          )}
          <ul
            className="plugin-explorer__groups"
            aria-label="saved plugin groups"
          >
            {filtered.slice(0, visible).map((group) => (
              <PluginGroup
                key={JSON.stringify(group.plugin)}
                group={group}
                entries={entries}
                adapter={adapter}
                current={current}
                id={data.groups.indexOf(group)}
              />
            ))}
          </ul>
          {filtered.length > visible && (
            <button
              className="library-button library-button--secondary"
              type="button"
              onClick={() => setVisible(visible + 20)}
            >
              show more plugin groups
            </button>
          )}
          <section
            aria-label="plugin analysis coverage"
            className="plugin-explorer__coverage"
          >
            <h3>coverage gaps</h3>
            {gaps.length === 0 ? (
              <p>All entries have current top-level references.</p>
            ) : (
              <>
                <p>
                  {gaps.length}{" "}
                  {gaps.length === 1 ? "entry has" : "entries have"} missing or
                  incomplete plugin information.
                </p>
                <ul>
                  {gaps.slice(0, gapVisible).map((entry) => (
                    <li key={entry.locationId}>
                      <bdi>{channelLabel(entry.relativePath)}</bdi>:{" "}
                      {EXPLORER_GAP_COPY[entry.metadataState]}
                      {entry.unnamedReferenceCount > 0 &&
                        `; ${entry.unnamedReferenceCount} unnamed references`}
                    </li>
                  ))}
                </ul>
                <p>
                  showing {Math.min(gapVisible, gaps.length)} of {gaps.length}{" "}
                  coverage gaps.
                </p>
                {gaps.length > gapVisible && (
                  <button
                    type="button"
                    className="library-button library-button--secondary"
                    onClick={() => setGapVisible(gapVisible + 20)}
                  >
                    show more coverage gaps
                  </button>
                )}
              </>
            )}
          </section>
        </>
      )}
    </>
  );
}

function PluginGroup({
  group,
  entries,
  adapter,
  current,
  id,
}: {
  readonly group: PluginExplorerGroup;
  readonly entries: ReadonlyMap<string, PluginExplorerEntry>;
  readonly adapter: LibraryScanAdapter;
  /** Same-root entries with current saved metadata; the usage denominator. */
  readonly current: number;
  readonly id: number;
}) {
  const groupId = useId();
  const matchesId = `${groupId}-matches`;
  const [open, setOpen] = useState(false);
  const [visible, setVisible] = useState(20);
  const [query, setQuery] = useState("");
  const matches = group.matches.filter((match) =>
    entries
      .get(match.locationId)
      ?.relativePath.toLowerCase()
      .includes(query.trim().toLowerCase()),
  );
  const pluginName = channelLabel(group.plugin.name.value ?? "");
  // Usage is matching entries over current entries (never references):
  // two matching entries with seven references among eight current
  // entries occupy 25%. Search and paging never change the denominator.
  const usagePercent =
    current > 0 ? Math.round((group.matches.length / current) * 100) : 0;
  return (
    <li className="library-record-item plugin-unit">
      <div className="plugin-heading">
        <PluginModel
          name={pluginName}
          identity={JSON.stringify(group.plugin)}
        />
        <div>
          <h3>
            <bdi title={pluginName}>{pluginName}</bdi>
          </h3>
          <p>
            <bdi>
              {group.plugin.vendor.value !== null
                ? channelLabel(group.plugin.vendor.value)
                : group.plugin.className.value &&
                    group.plugin.className.value !== group.plugin.name.value
                  ? channelLabel(group.plugin.className.value)
                  : "Vendor not stored"}
            </bdi>
          </p>
        </div>
      </div>
      {current > 0 && (
        <div className="plugin-group__usage">
          <span
            aria-label={`${pluginName}: ${group.matches.length} of ${current} current entries`}
            className="plugin-usage-bar"
            role="img"
          >
            <span
              aria-hidden="true"
              className={`plugin-usage-bar__fill plugin-usage-bar__fill--${id % 4}`}
              style={{ inlineSize: `${usagePercent}%` }}
            />
          </span>
          <span className="plugin-group__usage-count">
            {group.matches.length} of {current} current entries
          </span>
        </div>
      )}
      <p className="plugin-group__references">
        {group.plugin.name.status === "inferred" && <span>Inferred</span>}
        <strong>
          {group.referenceCount} saved{" "}
          {group.referenceCount === 1 ? "reference" : "references"}
        </strong>
      </p>
      <button
        type="button"
        className="library-button library-button--secondary"
        aria-expanded={open}
        aria-label={`${open ? "hide" : "show"} matching entries for ${pluginName}`}
        aria-controls={matchesId}
        onClick={() => setOpen(!open)}
      >
        Matching entries
        <DisclosureIcon className="library-button__icon" />
      </button>
      <Sheet
        id={matchesId}
        open={open}
        label={"Matching entries for " + pluginName}
        className="plugin-inspector"
        dismiss={() => setOpen(false)}
      >
        {open && (
          <>
            <header>
              <PluginModel
                name={pluginName}
                identity={JSON.stringify(group.plugin)}
              />
              <div>
                <small>Matching entries / {group.matches.length}</small>
                <h3>
                  <bdi>{pluginName}</bdi>
                </h3>
              </div>
              <button
                className="sheet-action"
                type="button"
                onClick={() => setOpen(false)}
              >
                Close
              </button>
            </header>
            <div className="match-tools">
              <details>
                <summary>Saved metadata</summary>
                <dl className="project-details__facts">
                  <PluginField label="name" detail={group.plugin.name} />
                  <PluginField
                    label="saved class"
                    detail={group.plugin.className}
                  />
                  <PluginField label="vendor" detail={group.plugin.vendor} />
                </dl>
              </details>
              {group.matches.length > 5 && (
                <input
                  type="search"
                  aria-label="Filter matching files"
                  placeholder="Find a file or folder…"
                  value={query}
                  onChange={(e) => {
                    setQuery(e.target.value);
                    setVisible(20);
                  }}
                />
              )}
            </div>
            <div aria-hidden="true" className="match-columns">
              <span>File</span>
              <span>Folder</span>
              <span>Refs</span>
              <span />
            </div>
            <ul
              className="plugin-explorer__matches"
              aria-label={`matching entries for ${pluginName}`}
            >
              {matches.slice(0, visible).map((match) => {
                const entry = entries.get(match.locationId);
                const path = channelLabel(entry?.relativePath ?? "");
                const split = Math.max(
                  path.lastIndexOf("/"),
                  path.lastIndexOf("\\"),
                );
                return (
                  entry && (
                    <li key={entry.locationId}>
                      <h4>
                        <bdi title={channelLabel(entry.fileName)}>
                          {channelLabel(entry.fileName)}
                        </bdi>
                      </h4>
                      <bdi className="match-path" title={path}>
                        <span aria-hidden="true">
                          {split > 0 ? path.slice(0, split) : "Root folder"}
                        </span>
                        <span className="library-visually-hidden">{path}</span>
                      </bdi>
                      <span className="match-refs">
                        {match.referenceCount}
                        <span className="library-visually-hidden">
                          {" "}
                          {match.referenceCount === 1
                            ? "saved reference"
                            : "saved references"}
                        </span>
                      </span>
                      <ProjectDetailsPanel
                        adapter={adapter}
                        record={entry}
                        idPrefix={`${groupId}-details`}
                      />
                    </li>
                  )
                );
              })}
            </ul>
            <footer>
              <span role="status">
                {matches.length
                  ? `Showing ${Math.min(visible, matches.length)} of ${matches.length} matching entries`
                  : "No matching files"}
              </span>
            </footer>
            {matches.length > visible && (
              <button
                type="button"
                className="library-button library-button--secondary"
                onClick={() => setVisible(visible + 20)}
              >
                show more matching entries
              </button>
            )}
          </>
        )}
      </Sheet>
    </li>
  );
}
