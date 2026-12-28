import type { CSSProperties } from "react";

// Fixed tick divisions like a console fader. The playhead keeps full precision
// independently of the number of tick marks that fit on a card.
export function ProgressScale({ percent }: { percent: number | null }) {
  return (
    <span
      aria-hidden="true"
      className="progress-scale"
      data-unset={percent === null || undefined}
      style={{ "--reading": (percent ?? 0) + "%" } as CSSProperties}
    >
      <span className="scale-ruler" />
      {percent !== null && <span className="scale-index" />}
    </span>
  );
}
