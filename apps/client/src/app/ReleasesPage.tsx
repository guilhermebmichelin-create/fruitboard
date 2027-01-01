import {
  useState,
  useEffect,
  useLayoutEffect,
  useRef,
  useCallback,
  useId,
} from "react";
import { Link, useSearchParams } from "react-router";
import {
  displayBoardStageLabel,
  EMPTY_BOARD_FILTERS,
  isProtectedBoardStage,
  MAX_GENRE_DISPLAY_CHARS,
  MAX_MANUAL_GENRES_PER_PROJECT,
  normalizeManualGenre,
  validateManualGenres,
  type BoardData,
  type BoardAdapter,
  type BoardProject,
  type ProjectGenre,
} from "../board/contracts";
import { customStageStyle } from "../board/stageColor";
import type { ExportAssociationsAdapter } from "../exports/contracts";
import {
  AddIcon,
  BackChevronIcon,
  ForwardChevronIcon,
  MoveDownIcon,
  MoveUpIcon,
  OpenProjectIcon,
  CoverIcon,
  ArchiveIcon,
  ReleasesIcon,
  RejectIcon,
  CheckIcon,
  SearchIcon,
} from "../icons";
import { RecordSleeve } from "./RecordSleeve";
import {
  RELEASE_NOTES_MAX_LENGTH,
  isOwnedCover,
  useAlbums,
  kinds,
  type Album,
} from "./albumSession";
import { readCover } from "./coverCache";
import { Choice } from "./Choice";
import { Sheet } from "./Sheet";
import { TrackRemovalNotice } from "./TrackRemovalNotice";
import { AlbumVersionPicker } from "./AlbumVersionPicker";
import { TrackAudioExports } from "./TrackAudioExports";

type Source = {
  project: BoardProject;
  stage: string;
  ready: boolean;
  archived: boolean;
  color: string;
};
type Library = Map<string, Source>;
type Audio = ExportAssociationsAdapter | undefined;
function sources(active: BoardData, archive: BoardData) {
  const library: Library = new Map();
  for (const data of [active, archive]) {
    const stages = new Map(data.stages.map((s) => [s.id, s]));
    for (const project of data.projects) {
      if (library.has(project.projectFileId)) continue;
      const stage = stages.get(project.stageId);
      library.set(project.projectFileId, {
        project,
        archived: data === archive,
        ready: data === active && !!stage && isProtectedBoardStage(stage),
        stage: stage ? displayBoardStageLabel(stage, data.stages) : "Unknown",
        color: stage
          ? (customStageStyle(stage, data.stages)?.["--stage-color"] ??
            "var(--stage-" +
              (stage.builtInKey === "finished"
                ? "finalized"
                : stage.builtInKey) +
              ")")
          : "var(--muted)",
      });
    }
  }
  return library;
}
function readiness(
  album: Album,
  library: Library | undefined,
): { ready: boolean; label: string } {
  if (!album.tracks.length) return { ready: false, label: "No tracks yet" };
  if (album.trackInfo) {
    const active = album.trackInfo.filter(
      (t) => !t.reasons.includes("Archived"),
    );
    const archived = album.trackInfo.length - active.length;
    if (!active.length) return { ready: false, label: "All tracks archived" };
    const blocked = active.filter((t) => !t.ready).length;
    const status = blocked ? blocked + " not ready" : "Ready";
    return {
      ready: blocked === 0,
      label: archived ? status + " · " + archived + " archived" : status,
    };
  }
  if (!library) return { ready: false, label: "Status unavailable" };
  const rows = album.tracks.map((id) => library.get(id));
  if (rows.some((r) => !r))
    return { ready: false, label: "Project unavailable" };
  const archived = rows.filter((r) => r?.archived).length;
  if (archived)
    return {
      ready: false,
      label:
        archived === rows.length
          ? "All tracks archived"
          : archived + " archived",
    };
  const blocked = rows.filter((r) => !r?.ready).length;
  return {
    ready: blocked === 0,
    label: blocked ? blocked + " unfinished" : "Ready",
  };
}
function Count({ album }: { album: Album }) {
  return (
    <>
      {album.tracks.length} {album.tracks.length === 1 ? "track" : "tracks"}
    </>
  );
}
function Status({
  album,
  library,
}: {
  album: Album;
  library: Library | undefined;
}) {
  const { ready, label } = readiness(album, library);
  return (
    <span className="release-state" data-ready={ready}>
      {ready && <CheckIcon />}
      {label}
    </span>
  );
}

function AlbumForm({
  existing,
  save,
  cancel,
}: {
  existing?: Album | undefined;
  save: (album: Album) => void;
  cancel: () => void;
}) {
  const [title, setTitle] = useState(existing?.title ?? "");
  const [notes, setNotes] = useState(existing?.notes ?? "");
  const [kind, setKind] = useState(existing?.kind ?? "album");
  const [error, setError] = useState(false);
  const [notesError, setNotesError] = useState(false);
  const heading = existing ? "Edit album" : "New album";
  const session = useAlbums();
  return (
    <Sheet label={heading} dismiss={cancel}>
      <form
        className="record-form"
        onSubmit={(event) => {
          event.preventDefault();
          if (!title.trim() || [...title.trim()].length > 200) {
            setError(true);
            return;
          }
          // String length counts UTF-16 units, matching the storage bound.
          // The draft stays exactly as typed; only the save is rejected.
          if (notes.length > RELEASE_NOTES_MAX_LENGTH) {
            setNotesError(true);
            return;
          }
          save({
            id: crypto.randomUUID(),
            cover: null,
            tracks: [],
            archived: false,
            ...existing,
            title: title.trim(),
            notes,
            kind,
          });
        }}
      >
        <h2>{heading}</h2>
        <label>
          Title
          <input
            aria-invalid={error}
            value={title}
            onChange={(e) => {
              setTitle(e.target.value);
              setError(false);
            }}
            placeholder="Album title"
          />
        </label>
        {error && (
          <p role="alert">
            {title.trim() ? "Use at most 200 characters." : "Enter a title."}
          </p>
        )}
        <label>
          Type
          <Choice
            aria-label="Release type"
            value={kind}
            onValueChange={(v) => setKind(v as Album["kind"])}
          >
            {Object.entries(kinds).map(([key, label]) => (
              <option key={key} value={key}>
                {label}
              </option>
            ))}
          </Choice>
        </label>
        <label>
          Release notes
          <textarea
            rows={4}
            aria-invalid={notesError}
            value={notes}
            onChange={(e) => {
              const next = e.target.value;
              setNotes(next);
              setNotesError(
                (prev) => prev && next.length > RELEASE_NOTES_MAX_LENGTH,
              );
            }}
          />
          <small>
            {notes.length.toLocaleString("en-US")} /{" "}
            {RELEASE_NOTES_MAX_LENGTH.toLocaleString("en-US")} characters
          </small>
        </label>
        {notesError && (
          <p role="alert">
            {`Release notes can be at most ${RELEASE_NOTES_MAX_LENGTH.toLocaleString("en-US")} characters. Your draft is unchanged — shorten it and save again.`}
          </p>
        )}
        {!session?.native && (
          <small>Drafts and covers stay in this window until reload.</small>
        )}
        {session?.issue === "save" && (
          <p role="alert">
            Could not save the album. Your edits are still here.
          </p>
        )}
        <div className="record-actions">
          <button className="sheet-action" type="button" onClick={cancel}>
            Cancel
          </button>
          <button
            className="library-button library-button--primary"
            type="submit"
            disabled={session?.busy}
          >
            Save album
          </button>
        </div>
      </form>
    </Sheet>
  );
}

export function ReleasesPage({
  adapter,
  audio,
}: {
  adapter?: BoardAdapter | undefined;
  audio?: Audio;
}) {
  const session = useAlbums();
  const [params, setParams] = useSearchParams();
  const [snapshot, setSnapshot] = useState<{
    library: Library;
    partial: boolean;
  }>();
  const [retry, setRetry] = useState(0);
  const [failed, setFailed] = useState(false);
  const [editor, setEditor] = useState<"new" | "edit">();
  const last = useRef<string | null>(null);
  const takeFocus = useCallback(() => {
    const previous = last.current;
    last.current = null;
    return previous;
  }, []);
  const id = params.get("album");
  const album = session?.albums.find((a) => a.id === id);
  const archived = params.get("view") === "archive";
  const search = params.get("q") ?? "";
  const grid = params.get("layout") === "grid";
  const refresh = session?.refresh;
  const loadedOnEntry = useRef(!session?.loading);
  useEffect(() => {
    // Stage changes made on the Board can change native track readiness.
    if (loadedOnEntry.current) refresh?.();
  }, [refresh]);
  useEffect(() => {
    if (!adapter) return;
    let live = true;
    void Promise.all([
      adapter.getBoard(),
      adapter.getBoard({ ...EMPTY_BOARD_FILTERS, archiveScope: "archived" }),
    ]).then(
      ([current, archive]) => {
        if (live) {
          setSnapshot({
            library: sources(current, archive),
            partial: current.truncated || archive.truncated,
          });
          setFailed(false);
        }
      },
      () => {
        if (live) setFailed(true);
      },
    );
    return () => {
      live = false;
    };
  }, [adapter, retry]);
  useLayoutEffect(() => {
    if (id) last.current = id;
  }, [id]);
  function change(values: Record<string, string | null>, replace = true) {
    const next = new URLSearchParams(params);
    for (const [key, v] of Object.entries(values)) {
      if (!v) next.delete(key);
      else next.set(key, v);
    }
    setParams(next, { replace, preventScrollReset: true });
  }
  if (!session || !adapter)
    return (
      <section className="records-empty">
        <h2>release organization is not available yet</h2>
        <Link to="/library">open library</Link>
      </section>
    );
  if (session.loading) return <p role="status">Loading albums…</p>;
  const all = session.albums.filter((a) => a.archived === archived);
  const filtered = all.filter((a) =>
    a.title.toLowerCase().includes(search.toLowerCase().trim()),
  );
  const library = failed ? undefined : snapshot?.library;
  return (
    <section className="record-library" aria-label="Album library">
      {session.issue && !editor && (
        <p role="alert">
          {session.issue === "load"
            ? "Could not load albums."
            : "Album changes could not be confirmed."}{" "}
          <button onClick={session.refresh}>Reload albums</button>
        </p>
      )}
      {failed && (
        <p role="alert">
          Project status unavailable.{" "}
          <button onClick={() => setRetry((r) => r + 1)}>Try again</button>
        </p>
      )}
      {snapshot?.partial && (
        <p>
          Only listed projects are available. Unlisted tracks keep their place.
        </p>
      )}
      {id ? (
        <>
          <button
            className="record-back"
            onClick={() => change({ album: null })}
          >
            <BackChevronIcon />
            All albums
          </button>
          {album ? (
            <AlbumDetail
              key={album.id}
              album={album}
              library={library}
              audio={audio}
              adapter={adapter}
              edit={() => setEditor("edit")}
              archive={() => {
                session.update(album.id, { archived: !album.archived }, () =>
                  change({
                    album: null,
                    view: album.archived ? null : "archive",
                    q: null,
                  }),
                );
              }}
            />
          ) : (
            <h2>Album unavailable in this session</h2>
          )}
        </>
      ) : (
        <>
          <div className="record-toolbar">
            <div className="record-switch">
              {["Active", "Archived"].map((label, i) => (
                <button
                  key={label}
                  aria-pressed={archived === !!i}
                  onClick={() =>
                    change({ view: i ? "archive" : null, q: null })
                  }
                >
                  {label}{" "}
                  <small>
                    {session.albums.filter((a) => a.archived === !!i).length}
                  </small>
                </button>
              ))}
            </div>
            <label className="record-search">
              <SearchIcon />
              <input
                type="search"
                value={search}
                placeholder="Search albums"
                aria-label="Search albums"
                onChange={(e) => change({ q: e.target.value })}
              />
            </label>
            <button
              className="library-button library-button--primary"
              onClick={() => setEditor("new")}
            >
              <AddIcon />
              New album
            </button>
          </div>
          {filtered.length ? (
            <Sleeves
              key={archived + "-" + search}
              albums={filtered}
              library={library}
              grid={grid}
              flip={() => change({ layout: grid ? null : "grid" })}
              focus={takeFocus}
              open={(v) => change({ album: v }, false)}
            />
          ) : (
            <div className="records-empty">
              <ReleasesIcon />
              <h2>
                {search
                  ? "No albums match"
                  : archived
                    ? "No archived albums"
                    : "Your first album"}
              </h2>
              {search ? (
                <button onClick={() => change({ q: null })}>
                  Clear search
                </button>
              ) : (
                !archived && (
                  <>
                    <p>
                      Give your release a title, then choose the projects to
                      include.
                    </p>
                    <button onClick={() => setEditor("new")}>
                      Create album
                    </button>
                  </>
                )
              )}
            </div>
          )}
        </>
      )}
      {!session.native && (
        <p className="draft-warning">
          Session preview · Albums and covers are cleared on reload.
        </p>
      )}
      {editor && (
        <AlbumForm
          existing={editor === "edit" ? album : undefined}
          cancel={() => setEditor(undefined)}
          save={(a) => {
            if (editor === "edit")
              session.update(a.id, a, () => setEditor(undefined));
            else {
              session.add(a, (saved) => {
                change({ album: saved.id, view: null, q: null }, false);
                setEditor(undefined);
              });
            }
          }}
        />
      )}
    </section>
  );
}

// Own horizontal swipes so momentum at an end stop cannot swallow the next
// tap. The browser still handles vertical scrolling, pinch zoom and wheels.
function useSleeveDrag(
  rail: React.RefObject<HTMLDivElement | null>,
  grid: boolean,
) {
  const drag = useRef<{
    pointer: number;
    x: number;
    y: number;
    left: number;
    active: boolean;
  } | null>(null);
  const suppressClick = useRef(false);

  useEffect(() => {
    const el = rail.current;
    if (!el || grid) return;
    // Cancel the browser's fling only once this rail owns the gesture.
    // React's delegated touchmove listener is passive.
    function preventFling(event: TouchEvent) {
      if (
        event.cancelable &&
        event.touches.length === 1 &&
        drag.current?.active
      )
        event.preventDefault();
    }
    el.addEventListener("touchmove", preventFling, { passive: false });
    return () => el.removeEventListener("touchmove", preventFling);
  }, [rail, grid]);

  function finish(event: React.PointerEvent<HTMLDivElement>) {
    const start = drag.current;
    const el = event.currentTarget;
    if (!start || start.pointer !== event.pointerId) return;
    drag.current = null;
    if (!start.active) return;
    const first = el.children[0],
      second = el.children[1];
    const distance = el.scrollLeft - start.left;
    delete el.dataset["dragging"];
    if (!first || !second) return;
    const step =
      second.getBoundingClientRect().left - first.getBoundingClientRect().left;
    if (step <= 0) return;
    const offset =
      Math.abs(distance) > Math.min(48, step / 4)
        ? Math.sign(distance) *
          Math.max(1, Math.round(Math.abs(distance) / step))
        : 0;
    el.scrollTo({ left: (Math.round(start.left / step) + offset) * step });
  }

  return {
    onPointerDown(event: React.PointerEvent<HTMLDivElement>) {
      if (!event.isPrimary || event.button !== 0) return;
      suppressClick.current = false;
      const el = event.currentTarget;
      if (grid || el.scrollWidth <= el.clientWidth || event.target === el)
        return;
      drag.current = {
        pointer: event.pointerId,
        x: event.clientX,
        y: event.clientY,
        left: el.scrollLeft,
        active: false,
      };
    },
    onPointerMove(event: React.PointerEvent<HTMLDivElement>) {
      const start = drag.current;
      if (!start || start.pointer !== event.pointerId) return;
      if (event.pointerType === "mouse" && event.buttons === 0) {
        finish(event);
        return;
      }
      const dx = event.clientX - start.x;
      const el = event.currentTarget;
      if (!start.active) {
        if (Math.abs(dx) < 8) return;
        if (Math.abs(event.clientY - start.y) > Math.abs(dx)) {
          drag.current = null;
          return;
        }
        start.active = true;
        suppressClick.current = true;
        el.setPointerCapture(event.pointerId);
        el.dataset["dragging"] = "true";
      }
      el.scrollLeft = start.left - dx;
    },
    onPointerUp: finish,
    onPointerCancel: finish,
    onLostPointerCapture(event: React.PointerEvent<HTMLDivElement>) {
      if (event.target === event.currentTarget) finish(event);
    },
    onClickCapture(event: React.MouseEvent<HTMLDivElement>) {
      if (suppressClick.current && event.detail > 0) event.stopPropagation();
    },
  };
}

function Sleeves({
  albums,
  library,
  grid,
  flip,
  open,
  focus,
}: {
  albums: Album[];
  library: Library | undefined;
  grid: boolean;
  flip: () => void;
  open: (v: string) => void;
  focus: () => string | null;
}) {
  const rail = useRef<HTMLDivElement>(null);
  const dragHandlers = useSleeveDrag(rail, grid);
  const [range, setRange] = useState({ first: 0, last: 0 });
  function measure() {
    const el = rail.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    const visible = Array.from(el.children).flatMap((c, i) => {
      const r = c.getBoundingClientRect();
      return r.left >= rect.left - 2 && r.right <= rect.right + 2 ? [i] : [];
    });
    if (visible.length)
      setRange({ first: visible[0]!, last: visible[visible.length - 1]! });
  }
  useLayoutEffect(() => {
    const el = rail.current!;
    const previous = focus();
    const index = Array.from(el.children).findIndex(
      (child) => child.getAttribute("data-album") === previous,
    );
    if (index >= 0) {
      const button = el.children[index] as HTMLButtonElement;
      button.focus({ preventScroll: true });
      button.scrollIntoView?.({ block: "nearest", inline: "nearest" });
    }
    if (typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(measure);
    observer.observe(el);
    return () => observer.disconnect();
  }, [grid, focus]);
  function slide(delta: number) {
    const el = rail.current!;
    const index = delta > 0 ? range.last + 1 : range.first - 1;
    el.children[index]?.scrollIntoView({ block: "nearest", inline: "nearest" });
  }
  return (
    <div className="shelf">
      <div className="record-actions">
        <h2>Collection</h2>
        <button onClick={flip} className="layout-choice">
          {grid ? "Carousel" : "Grid"}
        </button>
        {!grid && (
          <>
            <small>
              {range.first + 1}–{range.last + 1} / {albums.length}
            </small>
            <button
              aria-label="Previous album"
              disabled={!range.first}
              onClick={() => slide(-1)}
            >
              <BackChevronIcon />
            </button>
            <button
              aria-label="Next album"
              disabled={range.last === albums.length - 1}
              onClick={() => slide(1)}
            >
              <ForwardChevronIcon />
            </button>
          </>
        )}
      </div>
      <div
        className={grid ? "album-rail album-grid" : "album-rail"}
        ref={rail}
        {...dragHandlers}
        onScroll={measure}
        onKeyDown={(e) => {
          const el = rail.current!;
          const index = Array.from(el.children).indexOf(e.target as Element);
          const next =
            e.key === "ArrowRight"
              ? index + 1
              : e.key === "ArrowLeft"
                ? index - 1
                : e.key === "Home"
                  ? 0
                  : e.key === "End"
                    ? albums.length - 1
                    : null;
          if (next === null) return;
          e.preventDefault();
          (el.children[next] as HTMLElement | undefined)?.focus();
        }}
      >
        {albums.map((a) => (
          <button
            className="album-card"
            data-album={a.id}
            key={a.id}
            onClick={() => open(a.id)}
          >
            <span className="album-square">
              <RecordSleeve album={a} />
            </span>
            <strong>
              <bdi>{a.title}</bdi>
            </strong>
            <span className="album-caption">
              <span>
                {kinds[a.kind]} · <Count album={a} />
              </span>
              <Status album={a} library={library} />
            </span>
          </button>
        ))}
      </div>
    </div>
  );
}

/** Advisory backend findings, shown as plain non-blocking text. */
const COVER_WARNING_COPY: Record<string, string> = {
  cover_not_square: "The cover is not square.",
  cover_below_recommended_size:
    "The cover is below the recommended size of 3000 × 3000 px.",
  cover_format_not_jpeg: "JPEG is recommended for covers.",
  cover_has_alpha: "The cover has transparency (alpha).",
  cover_above_recommended_byte_size:
    "The cover is larger than the recommended 10 MB.",
};
function coverWarningText(code: string): string {
  return (
    COVER_WARNING_COPY[code] ??
    code.replace(/^cover_/, "").replaceAll("_", " ") + "."
  );
}
const COVER_MEDIA_LABEL = { jpeg: "JPEG", png: "PNG", webp: "WebP" } as const;

function CoverPicker({ album }: { album: Album }) {
  const { update, busy, native, pickReleaseCover, removeReleaseCover } =
    useAlbums()!;
  const file = useRef<HTMLInputElement>(null);
  const [status, setStatus] = useState<
    "loading" | "error" | "unsupported" | "large" | "confirm"
  >();
  const cover = album.cover;
  // Native stores own the dialog and the bytes; preview/no-store sessions
  // keep the file-input + readCover flow unchanged.
  const nativeCovers = !!(native && pickReleaseCover && removeReleaseCover);
  async function pick() {
    if (!pickReleaseCover) return;
    setStatus("loading");
    try {
      // Null means the dialog was cancelled: keep the current cover.
      await pickReleaseCover(album.id);
      setStatus(undefined);
    } catch (error) {
      const code = (error as { code?: unknown }).code;
      setStatus(
        code === "unsupported"
          ? "unsupported"
          : code === "resource_limit"
            ? "large"
            : "error",
      );
    }
  }
  async function remove() {
    if (!removeReleaseCover) return;
    setStatus("loading");
    try {
      await removeReleaseCover(album.id);
      setStatus(undefined);
    } catch {
      setStatus("error");
    }
  }
  return (
    <div className="cover-picker">
      <div className="record-actions">
        {!nativeCovers && (
          <input
            ref={file}
            type="file"
            hidden
            accept="image/jpeg,image/png,image/webp"
            aria-label="Album cover"
            onChange={(e) => {
              const selected = e.target.files?.[0];
              e.target.value = "";
              if (!selected) return;
              setStatus("loading");
              void readCover(selected).then(
                (next) => {
                  update(album.id, { cover: next });
                  setStatus(undefined);
                },
                () => setStatus("error"),
              );
            }}
          />
        )}
        <button
          disabled={busy || status === "loading"}
          onClick={() => (nativeCovers ? void pick() : file.current?.click())}
        >
          <CoverIcon />
          {status === "loading"
            ? nativeCovers
              ? "Choosing…"
              : "Reading…"
            : cover
              ? "Replace cover"
              : "Add cover"}
        </button>
        {cover &&
          (status === "confirm" ? (
            <>
              <p>
                Remove this cover from this album? The original file and other
                albums will stay unchanged.
              </p>
              <button
                onClick={() => {
                  if (nativeCovers) void remove();
                  else {
                    update(album.id, { cover: null });
                    setStatus(undefined);
                  }
                }}
              >
                Confirm removal
              </button>
              <button onClick={() => setStatus(undefined)}>Cancel</button>
            </>
          ) : (
            <button
              disabled={busy || status === "loading"}
              onClick={() => setStatus("confirm")}
            >
              Remove cover
            </button>
          ))}
      </div>
      {status === "error" && (
        <p role="alert">
          {nativeCovers
            ? "Could not change the cover. Your previous cover is unchanged."
            : "Cannot read this cover. Choose a JPG, PNG or WebP up to 25 MB, 36 megapixels and 12,000 px per side."}
        </p>
      )}
      {status === "unsupported" && (
        <p role="alert">
          This cover format is not supported. Choose a JPG, PNG or WebP image.
          Your previous cover is unchanged.
        </p>
      )}
      {status === "large" && (
        <p role="alert">
          This cover is too large. Covers can be at most 64 MiB, 16,384 px per
          side and 48 megapixels. Your previous cover is unchanged.
        </p>
      )}
      {cover && "url" in cover && (
        <p>
          <bdi>{cover.name}</bdi> · {cover.width} × {cover.height}
          {native && " · Stored on this device. Keep your original for backup."}
        </p>
      )}
      {isOwnedCover(cover) && (
        <>
          <p>
            {cover.widthPx} × {cover.heightPx} ·{" "}
            {COVER_MEDIA_LABEL[cover.mediaType]}
          </p>
          {cover.warnings.map((warning) => (
            <p key={warning}>{coverWarningText(warning)}</p>
          ))}
        </>
      )}
      {nativeCovers ? (
        <p>
          Covers can be at most 64 MiB, 16,384 px per side and 48 megapixels, in
          JPG, PNG or WebP.
        </p>
      ) : (
        (!cover || "url" in cover) && (
          <p>
            Recommended for release · 3000 × 3000 px JPEG, sRGB, under 10 MB.
          </p>
        )
      )}
    </div>
  );
}
function AudioStatus({ audio, id }: { audio: Audio; id: string }) {
  const [label, setLabel] = useState(audio ? "Checking" : "Unknown");
  useEffect(() => {
    if (!audio) return;
    let live = true;
    void audio.listProjectAssociations(id, null).then(
      (page) => {
        if (live)
          setLabel(
            page.items.some(
              (x) =>
                x.projectFileId === id &&
                x.state === "confirmed" &&
                x.playbackGate === "confirmed_current",
            )
              ? "Confirmed"
              : page.hasMore
                ? "Unknown"
                : "None confirmed",
          );
      },
      () => {
        if (live) setLabel("Unknown");
      },
    );
    return () => {
      live = false;
    };
  }, [audio, id]);
  return <>{label}</>;
}
function genreLabel(genre: ProjectGenre | undefined): string {
  if (!genre) return "—";
  if (genre.effectiveGenres.length) return genre.effectiveGenres.join(", ");
  return genre.fileGenreStatus === "confirmed-empty" ? "No genre set" : "—";
}

/**
 * Genre cell for one track: effective genre (file wins while present,
 * manual returns when absent), file tags beside it, and an inline manual
 * editor. Draft errors never change the saved values shown in the cell.
 */
function TrackGenre({
  adapter,
  projectId,
  name,
  genre,
  tags,
  locked,
  saved,
}: {
  adapter: BoardAdapter;
  projectId: string;
  name: string;
  genre: ProjectGenre | undefined;
  tags: readonly string[];
  locked: boolean;
  saved: (genre: ProjectGenre) => void;
}) {
  const [open, setOpen] = useState(false);
  const [draft, setDraft] = useState<readonly string[]>([]);
  const [input, setInput] = useState("");
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const canEdit = !locked && !!adapter.setManualGenres;
  function begin() {
    setDraft(genre?.manualGenres ?? []);
    setInput("");
    setError("");
    setOpen(true);
  }
  function add() {
    const display = normalizeManualGenre(input);
    if (display === null) {
      setError(
        `Manual genres use 1 to ${MAX_GENRE_DISPLAY_CHARS} characters with no control characters. Your previous genres are unchanged.`,
      );
      return;
    }
    if (draft.some((entry) => entry.toLowerCase() === display.toLowerCase())) {
      setError(
        `${display} is already in the manual genres. Your previous genres are unchanged.`,
      );
      return;
    }
    if (draft.length >= MAX_MANUAL_GENRES_PER_PROJECT) {
      setError(
        `Keep at most ${MAX_MANUAL_GENRES_PER_PROJECT} manual genres. Your previous genres are unchanged.`,
      );
      return;
    }
    setDraft([...draft, display]);
    setInput("");
    setError("");
  }
  async function save() {
    if (!adapter.setManualGenres) return;
    const problem = validateManualGenres(draft);
    if (problem) {
      setError(`Manual genres: ${problem} Your previous genres are unchanged.`);
      return;
    }
    setBusy(true);
    try {
      const manual = await adapter.setManualGenres(projectId, draft);
      let updated: ProjectGenre;
      try {
        updated = await adapter.getProjectGenre!(projectId);
      } catch {
        const fileWins = genre?.fileGenreStatus === "present";
        updated = {
          projectId,
          fileGenreStatus: genre?.fileGenreStatus ?? "unknown",
          fileGenre: genre?.fileGenre ?? null,
          manualGenres: manual,
          effectiveSource: fileWins
            ? "file"
            : manual.length
              ? "manual"
              : "none",
          effectiveGenres: fileWins ? [genre.fileGenre!] : [...manual],
        };
      }
      saved(updated);
      setOpen(false);
    } catch {
      setError(
        "Could not save the manual genres. Your previous genres are unchanged.",
      );
    } finally {
      setBusy(false);
    }
  }
  return (
    <>
      <span data-heading="Genre" className="track-genre">
        <span>{genreLabel(genre)}</span>
        {tags.length > 0 && <small>{tags.join(" · ")}</small>}
        {canEdit && !open && (
          <button aria-label={"Edit manual genres for " + name} onClick={begin}>
            Edit genres
          </button>
        )}
      </span>
      {open && (
        <div className="track-genre-editor">
          <p>
            The genre saved in the FLP file wins while it is present. Manual
            genres return when the file has no genre.
          </p>
          {draft.length > 0 && (
            <div className="genre-choices">
              {draft.map((entry) => (
                <span key={entry}>
                  {entry}
                  <button
                    aria-label={"Remove genre " + entry}
                    disabled={busy}
                    onClick={() =>
                      setDraft(draft.filter((item) => item !== entry))
                    }
                  >
                    Remove
                  </button>
                </span>
              ))}
            </div>
          )}
          <label>
            Manual genre
            <input
              aria-label={"Manual genre for " + name}
              value={input}
              disabled={busy}
              onChange={(e) => setInput(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter") {
                  e.preventDefault();
                  add();
                }
              }}
            />
          </label>
          <button type="button" disabled={busy} onClick={add}>
            Add genre
          </button>
          {error && <p role="alert">{error}</p>}
          <div className="record-actions">
            <button
              type="button"
              disabled={busy}
              onClick={() => setOpen(false)}
            >
              Cancel
            </button>
            <button
              type="button"
              className="library-button library-button--primary"
              disabled={busy}
              aria-label={"Save manual genres for " + name}
              onClick={() => void save()}
            >
              Save genres
            </button>
          </div>
        </div>
      )}
    </>
  );
}

function AlbumDetail({
  album,
  library,
  audio,
  adapter,
  edit,
  archive,
}: {
  album: Album;
  library: Library | undefined;
  audio: Audio;
  adapter: BoardAdapter;
  edit: () => void;
  archive: () => void;
}) {
  const { update, songs, busy, native, issue } = useAlbums()!;
  const [adding, setAdding] = useState(false);
  const [message, announce] = useState("");
  const list = useRef<HTMLOListElement>(null);
  const addButton = useRef<HTMLButtonElement>(null);
  const audioControl = useRef<HTMLInputElement>(null);
  const restoreAudioFocus = useRef(false);
  const audioHelpId = useId();
  const { tracks } = album;
  const locked = album.archived;
  // A disabled input can lose focus while the native write is in progress.
  // Return it only if the user has not moved to another control.
  useEffect(() => {
    if (busy || !restoreAudioFocus.current) return;
    restoreAudioFocus.current = false;
    if (
      document.activeElement === document.body ||
      document.activeElement === audioControl.current
    ) {
      audioControl.current?.focus();
    }
  }, [busy, issue, album.requiresAudio]);
  // Effective genre per logical project, fetched once and cached for this
  // album view; a failed read stays unknown ("—") rather than empty.
  const [genres, setGenres] = useState<ReadonlyMap<string, ProjectGenre>>(
    new Map(),
  );
  const genreRequests = useRef<{
    adapter: BoardAdapter;
    revisions: Map<string, number>;
  }>({ adapter, revisions: new Map() });
  const genreViewActive = useRef(true);
  useEffect(() => {
    genreViewActive.current = true;
    return () => {
      genreViewActive.current = false;
    };
  }, []);
  const readGenre = useCallback(
    (projectId: string, refresh = false) => {
      if (!adapter.getProjectGenre) return;
      const requests = genreRequests.current;
      if (requests.adapter !== adapter) return;
      const previous = requests.revisions.get(projectId);
      if (previous !== undefined && !refresh) return;
      const revision = (previous ?? -1) + 1;
      requests.revisions.set(projectId, revision);
      void adapter.getProjectGenre(projectId).then(
        (genre) => {
          if (
            genreViewActive.current &&
            genreRequests.current === requests &&
            requests.revisions.get(projectId) === revision
          )
            setGenres((prev) => new Map(prev).set(projectId, genre));
        },
        () => {},
      );
    },
    [adapter],
  );
  const refreshGenre = useCallback(
    (projectId: string) => {
      // A previous file's genre is no longer authoritative while reading.
      setGenres((prev) => {
        const next = new Map(prev);
        next.delete(projectId);
        return next;
      });
      readGenre(projectId, true);
    },
    [readGenre],
  );
  const genreKeys = tracks
    .map((id, index) => album.trackInfo?.[index]?.projectId ?? id)
    .join("\n");
  useEffect(() => {
    if (genreRequests.current.adapter !== adapter)
      genreRequests.current = { adapter, revisions: new Map() };
    for (const projectId of genreKeys.split("\n").filter(Boolean)) {
      readGenre(projectId);
    }
  }, [adapter, genreKeys, readGenre]);
  const removalSession = useAlbums()!;
  const undoButton = useRef<HTMLButtonElement>(null);
  const restoredTrack = useRef<string | null>(null);
  const removal = removalSession.removals.get(album.id);
  useLayoutEffect(() => {
    const target = restoredTrack.current;
    if (target === null) return;
    // Resolve the restored project in the committed list. A frame scheduled
    // by the save callback can still see the row that followed it.
    const index = tracks.findIndex(
      (id, i) => (album.trackInfo?.[i]?.projectId ?? id) === target,
    );
    if (index < 0) return;
    restoredTrack.current = null;
    if (
      document.activeElement === document.body ||
      document.activeElement === undoButton.current
    ) {
      const row = list.current?.children.item(index) as
        HTMLElement | null | undefined;
      (row ?? addButton.current)?.focus();
    }
  }, [tracks, album.trackInfo]);
  function place(index: number, delta: number, trackName?: string) {
    const next = tracks.slice();
    const [id] = next.splice(index, 1);
    const end = index + delta;
    if (delta) next.splice(end, 0, id!);
    const name = trackName ?? library?.get(id!)?.project.fileName ?? "Track";
    if (!delta) {
      removalSession.removeTrack(album.id, id!, name, () => {
        announce(
          removalSession.canUndoRemoval
            ? ""
            : name + " removed from this album",
        );
        requestAnimationFrame(() => {
          if (
            document.activeElement !== document.body &&
            document.activeElement !== undoButton.current
          )
            return;
          if (
            removalSession.canUndoRemoval &&
            (!removalSession.native || album.trackInfo?.[index])
          ) {
            undoButton.current?.focus();
            return;
          }
          const row = list.current?.children.item(
            Math.min(index, next.length - 1),
          ) as HTMLElement | null | undefined;
          (undoButton.current ?? row ?? addButton.current)?.focus();
        });
      });
      return;
    }
    update(album.id, { tracks: next }, () => {
      announce(
        name + " moved to position " + (end + 1) + " of " + tracks.length,
      );
      requestAnimationFrame(() => {
        const row = list.current?.children[Math.min(end, next.length - 1)] as
          HTMLElement | undefined;
        (row ?? addButton.current)?.focus();
      });
    });
  }
  return (
    <article className="release-detail">
      <div className="release-head">
        <div className="release-art">
          <RecordSleeve album={album} />
        </div>
        <div className="release-data">
          <div className="album-caption">
            <span>
              {locked ? "Archived · " : ""}
              {kinds[album.kind]} · <Count album={album} />
            </span>
            <Status album={album} library={library} />
          </div>
          <h2>
            <bdi>{album.title}</bdi>
          </h2>
          {album.notes && <p className="release-notes">{album.notes}</p>}
          <div className="record-actions">
            {!locked && (
              <button disabled={busy} onClick={edit}>
                Edit album
              </button>
            )}
            <button disabled={busy} onClick={archive}>
              <ArchiveIcon />
              {locked ? "Restore album" : "Archive album"}
            </button>
          </div>
          {!locked && <CoverPicker album={album} />}
        </div>
      </div>
      <div className="track-head">
        <div>
          <h3>Tracklist</h3>
          {native && typeof album.requiresAudio === "boolean" ? (
            <>
              <label className="release-audio-requirement">
                <input
                  ref={audioControl}
                  type="checkbox"
                  checked={album.requiresAudio}
                  disabled={busy || locked}
                  aria-describedby={audioHelpId}
                  onChange={(event) => {
                    const requiresAudio = event.currentTarget.checked;
                    restoreAudioFocus.current =
                      document.activeElement === event.currentTarget;
                    announce("");
                    update(album.id, { requiresAudio }, () =>
                      announce(
                        requiresAudio
                          ? "Audio is required for this album."
                          : "Audio is optional for this album.",
                      ),
                    );
                  }}
                />
                Require audio for this album
              </label>
              <p id={audioHelpId}>
                Active tracks need Finalized status and an available source.
                Available confirmed or suggested exports count as audio.
              </p>
            </>
          ) : (
            <p>
              Every track must be Finalized.{" "}
              {album.requiresAudio
                ? "Each track needs an audio export."
                : "Audio is optional."}
            </p>
          )}
        </div>
        {!locked && (
          <button
            ref={addButton}
            className="library-button library-button--primary"
            disabled={!library || busy}
            onClick={() => setAdding(true)}
          >
            <AddIcon />
            Add tracks
          </button>
        )}
      </div>
      <p role="status" className="library-visually-hidden">
        {message}
      </p>
      {removal && !locked && (
        <TrackRemovalNotice
          removal={removal}
          undoButton={undoButton}
          restored={(_saved, position) => {
            announce(
              removal.name +
                " restored to " +
                album.title +
                " at position " +
                position +
                ".",
            );
            restoredTrack.current = removal.projectId;
          }}
          dismissed={() =>
            requestAnimationFrame(() => addButton.current?.focus())
          }
        />
      )}
      {!tracks.length ? (
        <p className="records-empty">
          {locked
            ? "No tracks in this archived album."
            : "No tracks yet. Add a project to start the sequence."}
        </p>
      ) : (
        <>
          <div className="track-labels" aria-hidden="true">
            <span>No.</span>
            <span>Song</span>
            <span>Album version</span>
            <span>Stage</span>
            <span>Genre</span>
            <span>Audio</span>
            <span>Readiness</span>
            <span />
          </div>
          <ol className="tracklist" ref={list}>
            {tracks.map((id, index) => {
              const item = library?.get(id);
              const song = songs.get(id);
              const name =
                song?.title ??
                item?.project.fileName.replace(/\.flp$/i, "") ??
                "Unavailable project";
              const info = album.trackInfo?.[index];
              const versions = info?.versions ??
                song?.versions.map((v) => v.id) ?? [id];
              const versionOptions = versions.map((fileId) => ({
                id: fileId,
                name: info
                  ? (library?.get(fileId)?.project.fileName ??
                    song?.versions.find((v) => v.id === fileId)?.name)
                  : (song?.versions.find((v) => v.id === fileId)?.name ??
                    library?.get(fileId)?.project.fileName),
              }));
              const path =
                "/project/" +
                encodeURIComponent(id) +
                (item
                  ? "?location=" + encodeURIComponent(item.project.locationId)
                  : "");
              return (
                <li
                  key={info?.projectId ?? song?.versions[0]?.id ?? id}
                  tabIndex={-1}
                >
                  <span className="track-index">
                    {String(index + 1).padStart(2, "0")}
                  </span>
                  <Link
                    className="song"
                    to={path}
                    title={"Open project " + name}
                  >
                    <bdi>{name}</bdi>
                    <OpenProjectIcon />
                  </Link>
                  <AlbumVersionPicker
                    albumId={album.id}
                    index={index}
                    name={name}
                    projectId={info?.projectId}
                    versions={versionOptions}
                    selected={info ? info.selected : id}
                    locked={locked || !!info?.archived}
                    changed={(label, trackName) =>
                      announce(
                        trackName + " album version changed to " + label + ".",
                      )
                    }
                  />
                  <span
                    data-heading="Stage"
                    className="track-stage"
                    style={{ color: item?.color }}
                  >
                    {item?.stage ?? "Unknown"}
                  </span>
                  <TrackGenre
                    adapter={adapter}
                    projectId={info?.projectId ?? id}
                    name={name}
                    genre={genres.get(info?.projectId ?? id)}
                    tags={item?.project.tags ?? []}
                    locked={locked}
                    saved={(genre) =>
                      setGenres((prev) =>
                        new Map(prev).set(genre.projectId, genre),
                      )
                    }
                  />
                  {info && removalSession.listReleaseTrackAudio ? (
                    <TrackAudioExports
                      album={album}
                      projectId={info.projectId}
                      trackName={name}
                      trackNumber={index + 1}
                      versions={versionOptions}
                      load={removalSession.listReleaseTrackAudio}
                      status={info.audio}
                      currentChanged={refreshGenre}
                    />
                  ) : (
                    <span data-heading="Audio">
                      {info ? (
                        info.audio
                      ) : (
                        <AudioStatus audio={audio} id={id} />
                      )}
                    </span>
                  )}
                  <span
                    data-heading="Readiness"
                    data-ready={info?.ready ?? item?.ready}
                  >
                    {info
                      ? info.ready
                        ? "Ready"
                        : info.reasons.join(" · ")
                      : !item
                        ? "Unavailable"
                        : item.archived
                          ? "Archived"
                          : item.ready
                            ? "Ready"
                            : "Needs Finalized"}
                  </span>
                  {!locked && (
                    <div className="record-actions">
                      <button
                        aria-label={"Move " + name + " up"}
                        title="Move up"
                        disabled={busy || index === 0}
                        onClick={() => place(index, -1)}
                      >
                        <MoveUpIcon />
                      </button>
                      <button
                        aria-label={"Move " + name + " down"}
                        title="Move down"
                        disabled={busy || index === tracks.length - 1}
                        onClick={() => place(index, 1)}
                      >
                        <MoveDownIcon />
                      </button>
                      <button
                        aria-label={"Remove " + name + " from album"}
                        title="Remove from album only"
                        disabled={busy}
                        onClick={() => place(index, 0, name)}
                      >
                        <RejectIcon />
                      </button>
                    </div>
                  )}
                </li>
              );
            })}
          </ol>
        </>
      )}
      {adding && library && (
        <TrackPicker
          album={album}
          library={library}
          dismiss={() => setAdding(false)}
          added={(name) => announce(name + " added to album")}
        />
      )}
    </article>
  );
}
function TrackPicker({
  album,
  library,
  dismiss,
  added,
}: {
  album: Album;
  library: Library;
  dismiss: () => void;
  added: (name: string) => void;
}) {
  const { member, update, songs, busy, issue } = useAlbums()!;
  const [query, setQuery] = useState("");
  const available = [...library.values()].filter(
    (s) =>
      !s.archived &&
      (
        s.project.relativePath +
        " " +
        (songs.get(s.project.projectFileId)?.title ?? "")
      )
        .toLowerCase()
        .includes(query.trim().toLowerCase()),
  );
  return (
    <Sheet label="Add tracks" dismiss={dismiss} className="track-picker">
      <div className="track-head">
        <h2>Add tracks</h2>
        {issue === "save" && (
          <p role="alert">
            Could not add this track. Reload the album to check its current
            tracks.
          </p>
        )}
        <button className="sheet-action" onClick={dismiss}>
          Done
        </button>
      </div>
      <p>
        Choose project files to append to <bdi>{album.title}</bdi>.
      </p>
      <input
        type="search"
        placeholder="Find a project"
        aria-label="Find a project"
        value={query}
        onChange={(e) => setQuery(e.target.value)}
      />
      <ul>
        {available.map(({ project, stage, color }) => {
          const id = project.projectFileId;
          const exists = member(album, id);
          return (
            <li key={id}>
              <div>
                <bdi>{project.fileName}</bdi>
                <small>
                  <bdi>
                    {project.rootDisplayName} / {project.relativePath}
                  </bdi>
                </small>
              </div>
              <span style={{ color }}>{stage}</span>
              <button
                className="sheet-action"
                aria-label={(exists ? "Added " : "Add ") + project.fileName}
                disabled={busy || !!exists}
                onClick={() => {
                  update(album.id, { tracks: [...album.tracks, id] }, () =>
                    added(project.fileName),
                  );
                }}
              >
                {exists ? "Added" : "Add"}
              </button>
            </li>
          );
        })}
      </ul>
      {!available.length && <p>No matching projects.</p>}
    </Sheet>
  );
}
