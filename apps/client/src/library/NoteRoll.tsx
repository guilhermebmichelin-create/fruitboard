import type { SavedNoteRecord } from "./projectNoteSequences";

// The front plane is time × key. Extrude *away* from that plane by the
// velocity byte so the front edge always starts at the exact saved tick.
const width = 972;
const height = 132;
function slab(w: number, h: number, x: number, y: number) {
  return `M0 0l${x} ${-y}h${w}l${-x} ${y}Z M${w} 0l${x} ${-y}v${h}l${-x} ${y}Z`;
}

export function NoteRoll({
  notes,
  end,
  focus,
  inspect,
  depth,
}: {
  notes: readonly SavedNoteRecord[];
  end: number;
  focus: SavedNoteRecord | null;
  inspect: (note: SavedNoteRecord | null) => void;
  depth: boolean;
}) {
  const keys = notes.map((n) => n.savedKey);
  const high = Math.max(...keys),
    low = Math.min(...keys);
  const rows = Math.max(8, high - low + 3);
  const row = height / rows;
  const middle = (high + low) / 2;
  const x = (tick: number) => (tick / end) * width;
  const y = (key: number) => height / 2 + (middle - key) * row;
  const dx = depth ? 25 : 0,
    dy = depth ? 22 : 0;
  // Keep grid density bounded even for sparse patterns spanning many ticks.
  const step = 96 * Math.max(1, Math.ceil(end / (96 * 12)));
  const ticks = Array.from(
    { length: Math.ceil(end / step) },
    (_, i) => i * step,
  );
  const selected = focus && notes.includes(focus) ? focus : null;
  return (
    <div className="note-roll">
      <svg
        viewBox="-2 -25 1002 162"
        preserveAspectRatio="none"
        role="img"
        aria-label={`${notes.length} saved records, keys ${low}–${high}, timeline 0–${end} ticks`}
      >
        <g className="roll-grid">
          <path d={`M0 0h${width}v${height}H0Z`} />
          {depth && (
            <path className="roll-wall" d={slab(width, height, dx, dy)} />
          )}
          {ticks.map((t) => (
            <path key={t} d={`M${x(t)} ${height}V0l${dx} -${dy}`} />
          ))}
          {Array.from({ length: rows - 1 }, (_, i) => (
            <path key={i} d={`M0 ${(i + 1) * row}h${width}l${dx} -${dy}`} />
          ))}
        </g>
        {focus && (
          <path
            className="roll-cursor"
            d={`M${x(focus.startTick)} ${height + 3}V0l${dx} -${dy}`}
          />
        )}
        {notes.map((note) => {
          const w = x(note.durationTick),
            h = row * 0.74;
          const velocity = note.storedVelocityByte / 128;
          return (
            <g
              key={note.ordinal}
              className="roll-note"
              data-selected={note === selected || undefined}
              transform={`translate(${x(note.startTick)} ${y(note.savedKey) - h / 2})`}
              onPointerEnter={(event) => {
                if (event.pointerType !== "touch") inspect(note);
              }}
              onClick={() => inspect(note)}
            >
              <title>{`Key ${note.savedKey} · start ${note.startTick} · ${note.durationTick} ticks · velocity ${note.storedVelocityByte}`}</title>
              {depth && <path d={slab(w, h, dx * velocity, dy * velocity)} />}
              <rect width={w} height={h} />
            </g>
          );
        })}
      </svg>
      <div className="roll-axis" aria-hidden="true">
        {ticks.slice(1, -1).map((t) => (
          <i key={t} style={{ left: x(t) / 10 + "%" }}>
            {t}
          </i>
        ))}
        <span>0</span>
        <span>{end} ticks</span>
      </div>
    </div>
  );
}
