import { Sheet } from "../app/Sheet";
import { PluginModel } from "./PluginModel";
import { Choice } from "../app/Choice";
import { ReadingGuide } from "../app/ReadingGuide";
import { useEffect, useRef, useState } from "react";
import type { LibraryScanAdapter } from "./contracts";
import type {
  InventoryArtifact,
  InventoryClass,
  InventoryFormat,
  InventoryPresence,
  InventoryQuery,
  InventorySnapshot,
} from "./installedPlugins";
import { channelLabel } from "./projectDetails";

const SHOWN_STEP = 20;

function queryFor(format: string, presence: string): InventoryQuery {
  return {
    ...(format === "" ? {} : { format: format as InventoryFormat }),
    ...(presence === "" ? {} : { presence: presence as InventoryPresence }),
  };
}

function Text({ value }: { readonly value: string }) {
  return <bdi>{channelLabel(value)}</bdi>;
}

const REASONS: Readonly<Record<string, string>> = {
  access_denied: "A location could not be accessed.",
  offline_or_recall: "A location was offline or requires a download.",
  reparse_point: "A link was skipped. You can add the real folder directly.",
  cycle_detected: "A repeated location was skipped.",
  unreadable: "A location could not be read.",
  replaced: "A location changed during the refresh.",
  missing_root: "A configured location was unavailable.",
  invalid_root_path: "A location hint could not be resolved.",
  invalid_entry_name: "An entry could not be inspected.",
  root_limit: "The location limit was reached.",
  depth_limit: "The folder depth limit was reached.",
  entry_limit: "The entry limit was reached.",
  artifact_limit: "The inventory limit was reached.",
  path_limit: "The location limit was reached.",
  time_limit: "The refresh time limit was reached.",
  cancelled: "The refresh was cancelled.",
  invalid_budget: "The refresh could not be completed.",
};

export function InstalledPluginsPanel({
  adapter,
}: {
  readonly adapter: LibraryScanAdapter;
}) {
  const [snapshot, setSnapshot] = useState<InventorySnapshot | null>(null);
  const [items, setItems] = useState<readonly InventoryArtifact[]>([]);
  const [nextCursor, setNextCursor] = useState<string | null>(null);
  const [visible, setVisible] = useState(SHOWN_STEP);
  const [format, setFormat] = useState("");
  const [presence, setPresence] = useState("");
  const [revision, setRevision] = useState(0);
  const [loading, setLoading] = useState(true);
  const [paging, setPaging] = useState(false);
  const [operation, setOperation] = useState<string | null>(null);
  const [message, setMessage] = useState("");
  const [confirming, setConfirming] = useState(false);
  const epoch = useRef(0);
  const action = useRef(false);
  const mounted = useRef(true);
  const clearButton = useRef<HTMLButtonElement>(null);
  const cancelClearButton = useRef<HTMLButtonElement>(null);
  const restoreClearFocus = useRef(false);

  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
      epoch.current += 1;
    };
  }, []);

  useEffect(() => {
    const current = ++epoch.current;
    let disposed = false;
    void Promise.resolve().then(async () => {
      if (disposed) return;
      setLoading(true);
      setPaging(false);
      setItems([]);
      setNextCursor(null);
      setVisible(SHOWN_STEP);
      if (!adapter.getInstalledPlugins) {
        setSnapshot(null);
        setLoading(false);
        return;
      }
      try {
        const result = await adapter.getInstalledPlugins(
          queryFor(format, presence),
        );
        if (disposed || current !== epoch.current) return;
        setSnapshot(result);
        setItems(result.artifacts?.items ?? []);
        setNextCursor(result.artifacts?.nextCursor ?? null);
        setLoading(false);
      } catch {
        if (disposed || current !== epoch.current) return;
        setSnapshot(null);
        setLoading(false);
      }
    });
    return () => {
      disposed = true;
    };
  }, [adapter, format, presence, revision]);

  useEffect(() => {
    if (
      !snapshot?.activeRefresh ||
      !adapter.getInstalledPlugins ||
      operation !== null
    )
      return;
    let disposed = false;
    const current = epoch.current;
    const timer = window.setTimeout(() => {
      void adapter.getInstalledPlugins?.(queryFor(format, presence)).then(
        (result) => {
          if (disposed || current !== epoch.current) return;
          if (
            result.activeRefresh === null ||
            result.generation !== snapshot.generation
          ) {
            epoch.current += 1;
            setLoading(true);
            setRevision((value) => value + 1);
          } else {
            setSnapshot(result);
          }
        },
        () => {
          if (!disposed && current === epoch.current)
            setMessage("Refresh status is unavailable. Try again.");
        },
      );
    }, 1000);
    return () => {
      disposed = true;
      window.clearTimeout(timer);
    };
  }, [adapter, format, presence, snapshot, operation]);

  useEffect(() => {
    if (confirming) cancelClearButton.current?.focus();
    else if (
      restoreClearFocus.current &&
      !loading &&
      operation === null &&
      clearButton.current &&
      !clearButton.current.disabled
    ) {
      restoreClearFocus.current = false;
      clearButton.current.focus();
    }
  }, [confirming, loading, operation]);

  function reload() {
    epoch.current += 1;
    setLoading(true);
    setRevision((value) => value + 1);
  }

  async function runAction(
    name: string,
    task: () => Promise<unknown>,
    success: string,
  ) {
    if (action.current) return;
    action.current = true;
    epoch.current += 1;
    setLoading(true);
    setOperation(name);
    setMessage("");
    try {
      await task();
      if (!mounted.current) return;
      setMessage(success);
      reload();
    } catch {
      if (!mounted.current) return;
      setMessage(
        name === "cancel"
          ? "Refresh could not be cancelled. It may already have finished."
          : "The operation could not be completed. Please try again.",
      );
      reload();
    } finally {
      action.current = false;
      if (mounted.current) setOperation(null);
    }
  }

  function cancelConfirmation() {
    restoreClearFocus.current = true;
    setConfirming(false);
  }

  async function showMore() {
    if (paging) return;
    if (visible < items.length) {
      setVisible((value) => value + SHOWN_STEP);
      return;
    }
    if (!nextCursor || !adapter.getInstalledPlugins || !snapshot) return;
    const current = epoch.current;
    setPaging(true);
    try {
      const result = await adapter.getInstalledPlugins({
        ...queryFor(format, presence),
        cursor: nextCursor,
      });
      if (!mounted.current || current !== epoch.current) return;
      if (result.generation !== snapshot.generation || !result.artifacts) {
        setMessage("The inventory changed. Showing the first page again.");
        reload();
        return;
      }
      const existingIds = new Set(items.map((item) => item.id));
      if (
        result.artifacts.nextCursor === nextCursor ||
        items.length + result.artifacts.items.length > 10000 ||
        result.artifacts.items.some((item) => existingIds.has(item.id))
      ) {
        setMessage("The inventory changed. Showing the first page again.");
        reload();
        return;
      }
      setItems((old) => [...old, ...result.artifacts!.items]);
      setNextCursor(result.artifacts.nextCursor);
      setVisible((value) => value + SHOWN_STEP);
    } catch {
      if (mounted.current && current === epoch.current) {
        setMessage(
          "The inventory page could not be read. Showing the first page again.",
        );
        reload();
      }
    } finally {
      if (mounted.current && current === epoch.current) setPaging(false);
    }
  }

  const active = snapshot?.activeRefresh ?? null;
  const unavailable = !loading && snapshot === null;
  const busy = operation !== null;
  return (
    <section
      className="library-results installed-plugins"
      aria-labelledby="installed-plugins-title"
    >
      <h2 id="installed-plugins-title">On this device</h2>
      <ReadingGuide title="File inventory · installation unverified">
        <p>
          Fruitboard lists files and folders. It never loads or tests plugins.
        </p>
        <p>
          Installation is not verified. Refresh checks standard plugin
          locations, VST2 and FL Studio registry hints, CLAP_PATH, and your
          added search folders. Values and paths stay on this device.
        </p>
      </ReadingGuide>
      <div className="installed-plugins__actions">
        <button
          className="library-button library-button--primary"
          type="button"
          disabled={
            unavailable ||
            loading ||
            busy ||
            active !== null ||
            !adapter.refreshInstalledPlugins
          }
          onClick={() => {
            if (adapter.refreshInstalledPlugins)
              void runAction(
                "refresh",
                () => adapter.refreshInstalledPlugins!(),
                "Inventory refresh started.",
              );
          }}
        >
          Refresh inventory
        </button>
        {active !== null && (
          <>
            <button
              className="library-button library-button--secondary"
              type="button"
              disabled={
                busy ||
                active.cancellationRequested ||
                !adapter.cancelInstalledPlugins
              }
              onClick={() => {
                if (adapter.cancelInstalledPlugins)
                  void runAction(
                    "cancel",
                    () => adapter.cancelInstalledPlugins!(active.requestId),
                    "Cancellation requested.",
                  );
              }}
            >
              Cancel refresh
            </button>
            <button
              className="library-button library-button--secondary"
              type="button"
              disabled={busy || loading}
              onClick={reload}
            >
              Check refresh status
            </button>
          </>
        )}
        <button
          className="library-button library-button--secondary"
          type="button"
          disabled={
            unavailable ||
            loading ||
            busy ||
            active !== null ||
            !adapter.addPluginSearchFolder
          }
          onClick={() => {
            if (adapter.addPluginSearchFolder)
              void runAction(
                "folder",
                () => adapter.addPluginSearchFolder!(),
                "Search folder selection finished.",
              );
          }}
        >
          Add search folder
        </button>
        <button
          ref={clearButton}
          className="library-button library-button--secondary"
          type="button"
          disabled={
            unavailable ||
            loading ||
            busy ||
            confirming ||
            !adapter.clearInstalledPlugins
          }
          onClick={() => setConfirming(true)}
        >
          Clear inventory
        </button>
      </div>
      {confirming && (
        <div
          className="installed-plugins__confirmation"
          onKeyDown={(event) => {
            if (event.key === "Escape") {
              event.preventDefault();
              cancelConfirmation();
            }
          }}
        >
          <p>
            Clear inventory and refresh history? Your search folders, plugin
            files and saved references will stay.
          </p>
          <button
            ref={cancelClearButton}
            className="library-button library-button--secondary"
            type="button"
            onClick={cancelConfirmation}
          >
            Cancel
          </button>{" "}
          <button
            className="library-button library-button--secondary"
            type="button"
            onClick={() => {
              restoreClearFocus.current = true;
              setConfirming(false);
              if (adapter.clearInstalledPlugins)
                void runAction(
                  "clear",
                  () => adapter.clearInstalledPlugins!(),
                  "Inventory and refresh history cleared.",
                );
            }}
          >
            Clear inventory
          </button>
        </div>
      )}
      <p role="status" aria-live="polite">
        {message}
        {loading ? " Loading inventory..." : ""}
        {busy ? " Working..." : ""}
      </p>
      {unavailable && (
        <>
          <p>Installed plugin inventory is unavailable on this device.</p>
          <button
            className="library-button library-button--secondary"
            type="button"
            onClick={reload}
          >
            Retry loading inventory
          </button>
        </>
      )}
      {snapshot && (
        <>
          <RefreshSummary snapshot={snapshot} />
          <h3>Search folders</h3>
          {snapshot.roots.filter(
            (root) => root.sourceKind === "user-folder" && root.active,
          ).length === 0 ? (
            <p>No search folders added.</p>
          ) : (
            <ul className="installed-plugins__list">
              {snapshot.roots
                .filter(
                  (root) => root.sourceKind === "user-folder" && root.active,
                )
                .map((root) => (
                  <li key={root.id}>
                    <Text value={root.displayLabel} />{" "}
                    <button
                      className="library-button library-button--secondary"
                      type="button"
                      disabled={
                        busy ||
                        active !== null ||
                        !adapter.removePluginSearchFolder
                      }
                      aria-label={`Remove search folder ${channelLabel(root.displayLabel)}`}
                      onClick={() => {
                        if (adapter.removePluginSearchFolder)
                          void runAction(
                            "folder",
                            () => adapter.removePluginSearchFolder!(root.id),
                            "Search folder removed. Plugin files were not changed.",
                          );
                      }}
                    >
                      Remove
                    </button>
                  </li>
                ))}
            </ul>
          )}
          <div className="installed-plugins__filters">
            <label>
              Format{" "}
              <Choice
                value={format}
                onValueChange={(choice) => {
                  epoch.current += 1;
                  setLoading(true);
                  setFormat(choice);
                }}
              >
                <option value="">All formats</option>
                <option value="vst2">VST2</option>
                <option value="vst3">VST3</option>
                <option value="clap">CLAP</option>
              </Choice>
            </label>
            <label>
              Presence{" "}
              <Choice
                value={presence}
                onValueChange={(choice) => {
                  epoch.current += 1;
                  setLoading(true);
                  setPresence(choice);
                }}
              >
                <option value="">All states</option>
                <option value="present">Present</option>
                <option value="missing">Missing</option>
              </Choice>
            </label>
          </div>
          {!loading && items.length === 0 && (
            <p>No inventory items in this view.</p>
          )}
          {!loading && !busy && (
            <ul className="installed-plugins__list">
              {items.slice(0, visible).map((item) => (
                <ArtifactRow
                  key={item.id}
                  item={item}
                  adapter={adapter}
                  generation={snapshot.generation}
                />
              ))}
            </ul>
          )}
          {(visible < items.length || nextCursor !== null) && (
            <button
              className="library-button library-button--secondary"
              type="button"
              disabled={paging || loading || busy}
              onClick={() => {
                void showMore();
              }}
            >
              {paging ? "Loading..." : "Show more inventory items"}
            </button>
          )}
        </>
      )}
    </section>
  );
}

function RefreshSummary({
  snapshot,
}: {
  readonly snapshot: InventorySnapshot;
}) {
  const latest = snapshot.latestRefresh;
  return (
    <div>
      <p aria-atomic="true" role="status">
        {snapshot.activeRefresh === null
          ? ""
          : snapshot.activeRefresh.cancellationRequested
            ? "Cancelling refresh..."
            : "Refreshing inventory..."}
      </p>
      {latest === null ? (
        <p>Never refreshed</p>
      ) : (
        <>
          <p>
            Last refresh:{" "}
            {new Date(latest.completedAtMs).toLocaleString("en-US")} -{" "}
            {latest.outcome}
          </p>
          {latest.outcome !== "complete" && (
            <p>
              The previous inventory was kept.{" "}
              {latest.reasonCode === null ? "" : REASONS[latest.reasonCode]}
            </p>
          )}
          <p>
            Coverage: {latest.counts.rootsScanned} locations scanned,{" "}
            {latest.counts.rootsMissing} missing,{" "}
            {latest.counts.rootsDeduplicated} duplicates,{" "}
            {latest.counts.visitedEntries} entries visited,{" "}
            {latest.counts.candidateArtifacts} candidates and{" "}
            {latest.counts.declaredClasses} declared classes.
          </p>
        </>
      )}
    </div>
  );
}

function ArtifactRow({
  item,
  adapter,
  generation,
}: {
  readonly item: InventoryArtifact;
  readonly adapter: LibraryScanAdapter;
  readonly generation: number;
}) {
  const [expanded, setExpanded] = useState(false);
  return (
    <li className="installed-plugins__item">
      <div className="plugin-heading">
        <PluginModel name={item.displayLabel} identity={item.id} />
        <strong>
          <Text value={item.displayLabel} />
        </strong>
      </div>
      <div className="inventory-meta">
        <span>
          {item.format.toUpperCase()} -{" "}
          {item.presence === "present" ? "Present" : "Missing"}
        </span>
        {item.verification === "filename_only" && (
          <p>
            Unverified {"\u00b7"}{" "}
            {item.format === "vst3" ? "Metadata unavailable" : "Filename only"}
          </p>
        )}
        {item.verification === "metadata_backed" && (
          <p>Unverified {"\u00b7"} Declared metadata</p>
        )}
        {item.sharedVst3Class && <p>Shared VST3 class</p>}
        {item.vendor !== null && (
          <p>
            Vendor: <Text value={item.vendor} />
          </p>
        )}
        {item.version !== null && (
          <p>
            Version: <Text value={item.version} />
          </p>
        )}
        {item.kind !== "unknown" && <p>Kind: {item.kind}</p>}
      </div>
      {item.classCount > 0 && (
        <>
          <button
            className="library-button library-button--secondary"
            type="button"
            aria-expanded={expanded}
            onClick={() => setExpanded(!expanded)}
          >
            {expanded ? "Hide declared classes" : "Show declared classes"}
          </button>
          {expanded && (
            <Sheet
              label={"Declared classes for " + item.displayLabel}
              dismiss={() => setExpanded(false)}
            >
              <button
                className="sheet-action"
                type="button"
                onClick={() => setExpanded(false)}
              >
                Close
              </button>
              <ClassList
                key={`${item.id}:${generation}`}
                adapter={adapter}
                artifactId={item.id}
                generation={generation}
              />
            </Sheet>
          )}
        </>
      )}
    </li>
  );
}

function ClassList({
  adapter,
  artifactId,
  generation,
}: {
  readonly adapter: LibraryScanAdapter;
  readonly artifactId: string;
  readonly generation: number;
}) {
  const [classes, setClasses] = useState<readonly InventoryClass[] | null>(
    null,
  );
  const [cursor, setCursor] = useState<string | null>(null);
  const [visible, setVisible] = useState(SHOWN_STEP);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState(false);
  const epoch = useRef(0);
  useEffect(() => {
    const current = ++epoch.current;
    void adapter.getInstalledPlugins?.({ artifactId }).then(
      (result) => {
        if (current !== epoch.current) return;
        if (result.generation !== generation || !result.classes) {
          setError(true);
          return;
        }
        setClasses(result.classes.items);
        setCursor(result.classes.nextCursor);
      },
      () => {
        if (current === epoch.current) setError(true);
      },
    );
    return () => {
      epoch.current += 1;
    };
  }, [adapter, artifactId, generation]);
  async function more() {
    if (!classes || loading) return;
    if (visible < classes.length) {
      setVisible((value) => value + SHOWN_STEP);
      return;
    }
    if (!cursor || !adapter.getInstalledPlugins) return;
    const current = epoch.current;
    setLoading(true);
    try {
      const result = await adapter.getInstalledPlugins({ artifactId, cursor });
      if (current !== epoch.current) return;
      if (result.generation !== generation || !result.classes) {
        setError(true);
        return;
      }
      const existingIds = new Set(classes.map((entry) => entry.id));
      if (
        result.classes.nextCursor === cursor ||
        classes.length + result.classes.items.length > 256 ||
        result.classes.items.some((entry) => existingIds.has(entry.id))
      ) {
        setError(true);
        return;
      }
      setClasses((old) => [...(old ?? []), ...result.classes!.items]);
      setCursor(result.classes.nextCursor);
      setVisible((value) => value + SHOWN_STEP);
    } catch {
      if (current === epoch.current) setError(true);
    } finally {
      if (current === epoch.current) setLoading(false);
    }
  }
  return (
    <>
      <p aria-atomic="true" role="status">
        {!error && classes === null
          ? "Loading declared classes..."
          : loading
            ? "Loading more declared classes..."
            : ""}
      </p>
      <p aria-atomic="true" className="library-inline-error" role="alert">
        {error
          ? "Declared classes could not be read. Close and reopen to try again."
          : ""}
      </p>
      {!error && classes !== null && (
        <>
          <ul>
            {classes.slice(0, visible).map((entry) => (
              <li key={entry.id}>
                {entry.displayName !== null && (
                  <strong>
                    <Text value={entry.displayName} />
                  </strong>
                )}
                <p>
                  Category: <Text value={entry.category} />
                </p>
                {entry.subCategories.map((category, index) => (
                  <p key={index}>
                    Subcategory: <Text value={category} />
                  </p>
                ))}
                {entry.vendor !== null && (
                  <p>
                    Vendor: <Text value={entry.vendor} />
                  </p>
                )}
                {entry.version !== null && (
                  <p>
                    Version: <Text value={entry.version} />
                  </p>
                )}
                {entry.kind !== "unknown" && <p>Kind: {entry.kind}</p>}
              </li>
            ))}
          </ul>
          {(visible < classes.length || cursor !== null) && (
            <button
              className="library-button library-button--secondary"
              type="button"
              disabled={loading}
              onClick={() => {
                void more();
              }}
            >
              Show more declared classes
            </button>
          )}
        </>
      )}
    </>
  );
}
