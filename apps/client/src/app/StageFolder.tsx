import type { CSSProperties, ReactNode, PointerEvent } from "react";

// The drawer is modelled in rem. All panels and folders share one orthographic
// camera. Slots run along +Z, towards the handle.
const pitch = 6.875;
export function FolderDrawer({
  count,
  children,
}: {
  count: number;
  children: ReactNode;
}) {
  const depth = (count - 1) * pitch + 4.75;
  function orbit(event: PointerEvent<HTMLDivElement>) {
    if (event.pointerType !== "mouse") return;
    const el = event.currentTarget;
    const rect = el.getBoundingClientRect();
    el.style.setProperty(
      "--orbit",
      String((event.clientX - rect.left) / rect.width - 0.5),
    );
  }
  return (
    <div
      className="file-tray"
      style={{ "--depth": depth + "rem" } as CSSProperties}
      onPointerMove={orbit}
      onPointerLeave={(e) => e.currentTarget.style.removeProperty("--orbit")}
    >
      <div className="folder-stack">
        <span className="drawer-floor" aria-hidden="true" />
        <span className="drawer-back" aria-hidden="true" />
        <span className="drawer-wall drawer-left" aria-hidden="true" />
        <span className="drawer-rail drawer-left" aria-hidden="true" />
        {children}
        <span className="drawer-wall drawer-right" aria-hidden="true" />
        <span className="drawer-rail drawer-right" aria-hidden="true" />
        <span className="drawer-rim" aria-hidden="true" />
        <span className="drawer-front" aria-hidden="true" />
        <span className="drawer-pull-top" aria-hidden="true" />
        <span className="drawer-pull-end" aria-hidden="true" />
        <span className="drawer-pull" aria-hidden="true" />
      </div>
    </div>
  );
}
type Props = {
  stage: {
    label: string;
    builtInKey: string | null;
    style: CSSProperties | undefined;
    count: number;
  };
  index: number;
  offset: number;
  total: number;
  selected: boolean;
  onSelect: () => void;
};

export function StageFolder({
  stage,
  index,
  offset,
  total,
  selected,
  onSelect,
}: Props) {
  const slot = index % 3;
  const left = slot * 88;
  return (
    <div
      className="drawer-file"
      data-stage={stage.builtInKey}
      style={
        {
          ...stage.style,
          "--slot": 1.25 + index * pitch + "rem",
          "--tab-left": left / 3.6 + "%",
        } as CSSProperties
      }
    >
      <button
        className="stage-folder"
        type="button"
        data-stage={stage.builtInKey}
        aria-pressed={selected}
        title={stage.label}
        onClick={onSelect}
      >
        <span className="stage-unit">
          <svg
            className="folder-shape"
            aria-hidden="true"
            viewBox="0 0 360 130"
            preserveAspectRatio="none"
          >
            <path
              className="folder-back"
              d={`M1 44Q1 36 9 36H${left + 10}q5 0 8 -6l10 -23q2 -6 8 -6h112q6 0 8 6l10 23q3 6 8 6H351Q359 36 359 44V129H1Z`}
            />
          </svg>
          <span className="stage-tab">
            <span className="folder-index" aria-hidden="true">
              {String(offset + index + 1).padStart(2, "0")}
            </span>
            <bdi>{stage.label}</bdi>
          </span>
          <span className="library-visually-hidden">
            {stage.count} {stage.count === 1 ? "project" : "projects"}
          </span>
        </span>
      </button>
      <span className="folder-sheets" aria-hidden="true" />
      <span className="folder-strip" aria-hidden="true">
        <span className="folder-meter" aria-hidden="true">
          <span
            style={{ width: (total ? (100 * stage.count) / total : 0) + "%" }}
          />
        </span>
        <span className="folder-count">{stage.count}</span>
      </span>
    </div>
  );
}
