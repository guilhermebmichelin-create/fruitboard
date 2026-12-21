import type { ReactNode } from "react";

interface FilterTrayProps {
  readonly activeCount: number;
  readonly children: ReactNode;
  readonly unavailable: ReactNode;
  readonly onReset: () => void;
  readonly onOpen?: () => void;
}

export function FilterTray({
  activeCount,
  children,
  unavailable,
  onReset,
  onOpen,
}: FilterTrayProps) {
  return (
    <details
      className="tool-drawer"
      onToggle={(event) => {
        if (event.target === event.currentTarget && event.currentTarget.open)
          onOpen?.();
      }}
    >
      <summary>
        <svg
          aria-hidden="true"
          width="16"
          height="16"
          viewBox="0 0 20 20"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.5"
        >
          <path d="M1 5h4m4 0h10M1 15h10m4 0h4" />
          <circle cx="7" cy="5" r="2.25" />
          <circle cx="13" cy="15" r="2.25" />
        </svg>
        Filters
        {activeCount > 0 ? (
          <span className="filter-count">
            {activeCount}
            <span className="library-visually-hidden"> active</span>
          </span>
        ) : (
          <svg
            className="filter-chevron"
            aria-hidden="true"
            width="14"
            height="14"
            viewBox="0 0 16 16"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.5"
          >
            <path d="m3 6 5 5 5-5" />
          </svg>
        )}
      </summary>
      <div className="filter-grid">
        {children}
        <div className="filter-footer">
          <details className="inactive-filters">
            <summary>Unavailable filters</summary>
            <p>
              Albums and genres will be available when their data is stored.
            </p>
            <div className="filter-fields">{unavailable}</div>
          </details>
          <button type="button" className="library-button" onClick={onReset}>
            Reset filters
          </button>
        </div>
      </div>
    </details>
  );
}

export function FilterGroup({
  title,
  children,
}: {
  readonly title: string;
  readonly children: ReactNode;
}) {
  return (
    <div role="group" aria-label={title} className="filter-group">
      <span className="filter-group-title">{title}</span>
      <div className="filter-fields">{children}</div>
    </div>
  );
}

export function FavoriteField({
  id,
  checked,
  onChange,
}: {
  readonly id: string;
  readonly checked: boolean;
  readonly onChange: (value: boolean) => void;
}) {
  return (
    <label className="index-field" htmlFor={id}>
      <span aria-hidden="true">Selection</span>
      <span className="favorite-field">
        <input
          id={id}
          aria-label="favorites only"
          type="checkbox"
          checked={checked}
          onChange={(event) => onChange(event.target.checked)}
        />
        favorites only
      </span>
    </label>
  );
}
