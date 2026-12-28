export function StageRange({
  start,
  size,
  count,
  move,
}: {
  start: number;
  size: number;
  count: number;
  move: (direction: -1 | 1) => void;
}) {
  return (
    <div
      className="stage-range"
      role="group"
      aria-label="Browse production stages"
    >
      <span className="stage-range__track" aria-hidden="true">
        <span
          style={{
            marginInlineStart: (100 * start) / count + "%",
            width: (100 * size) / count + "%",
          }}
        />
      </span>
      <span aria-live="polite">
        {start + 1}
        {size > 1 ? "–" + (start + size) : ""} of {count}
      </span>
      {([-1, 1] as const).map((direction) => (
        <button
          type="button"
          key={direction}
          aria-label={direction < 0 ? "Previous stages" : "Next stages"}
          disabled={direction < 0 ? start === 0 : start + size >= count}
          onClick={() => move(direction)}
        >
          <svg
            width="18"
            height="18"
            viewBox="0 0 18 18"
            aria-hidden="true"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.5"
          >
            <path d={direction < 0 ? "M11 3 5 9l6 6" : "m7 3 6 6-6 6"} />
          </svg>
        </button>
      ))}
    </div>
  );
}
