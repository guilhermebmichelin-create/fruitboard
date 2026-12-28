import { Choice } from "../app/Choice";
import { kinds, type Album } from "../app/albumSession";
import { ReleasesIcon } from "../icons";

type Props = {
  albums: readonly Album[];
  selected: readonly string[];
  toggle: (id: string) => void;
};

function options(albums: readonly Album[]) {
  const seen = new Map<string, number>();
  return [...albums]
    .sort((a, b) => a.title.localeCompare(b.title))
    .map((a) => {
      const title = a.title + " · " + kinds[a.kind];
      const n = (seen.get(title) ?? 0) + 1;
      seen.set(title, n);
      return { id: a.id, label: n === 1 ? title : title + " (" + n + ")" };
    });
}

export function AlbumPicker({ albums, selected, toggle }: Props) {
  return (
    <label className="index-field album-picker" htmlFor="board-album-filter">
      <span>
        <ReleasesIcon /> Release / album
      </span>
      <Choice
        id="board-album-filter"
        value={selected[0] ?? ""}
        multiple={selected}
        onValueChange={toggle}
      >
        <option value="">All albums</option>
        {options(albums).map(({ id, label }) => (
          <option
            key={id}
            value={id}
            disabled={selected.length >= 64 && !selected.includes(id)}
          >
            {label}
          </option>
        ))}
        {!albums.length && (
          <option disabled>Create an album in Releases</option>
        )}
      </Choice>
    </label>
  );
}

export function AlbumSelection({
  albums,
  selected,
  toggle,
  mode,
  setMode,
}: Props & {
  mode: "and" | "or";
  setMode: (mode: "and" | "or") => void;
}) {
  return (
    <div className="album-selection">
      <div className="desk-switch" role="group" aria-label="Match albums">
        <button
          type="button"
          aria-pressed={mode === "and"}
          onClick={() => setMode("and")}
        >
          Match all
        </button>
        <button
          type="button"
          aria-pressed={mode === "or"}
          onClick={() => setMode("or")}
        >
          Match any
        </button>
      </div>
      {options(albums)
        .filter(({ id }) => selected.includes(id))
        .map(({ id, label }) => (
          <button
            className="album-chip"
            type="button"
            key={id}
            aria-label={"Remove " + label + " filter"}
            title={label}
            onClick={() => {
              document
                .getElementById("board-album-filter")
                ?.focus({ preventScroll: true });
              toggle(id);
            }}
          >
            <bdi>{label}</bdi>
            <svg
              width="14"
              height="14"
              aria-hidden="true"
              viewBox="0 0 16 16"
              stroke="currentColor"
              strokeWidth="1.5"
            >
              <path d="m4 4 8 8m0-8-8 8" />
            </svg>
          </button>
        ))}
    </div>
  );
}
