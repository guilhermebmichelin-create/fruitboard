import { useId, useLayoutEffect, useRef, useState } from "react";
import { StarIcon, TagIcon } from "../icons";
import {
  normalizeBoardTag,
  type BoardFieldPatch,
  type BoardProject,
} from "./contracts";

type FieldProps = {
  project: BoardProject;
  disabled: boolean;
  onFields: (patch: BoardFieldPatch) => void;
};

export function CardFavorite({ project, disabled, onFields }: FieldProps) {
  return (
    <button
      type="button"
      className="card-flag"
      aria-pressed={project.isFavorite}
      disabled={disabled}
      onClick={() => onFields({ isFavorite: !project.isFavorite })}
      title={project.isFavorite ? "Remove from favorites" : "Mark as favorite"}
      aria-label={
        project.isFavorite
          ? `remove ${project.fileName} from favorites`
          : `mark ${project.fileName} as favorite`
      }
    >
      <svg
        width="20"
        height="20"
        viewBox="0 0 24 24"
        stroke="currentColor"
        strokeWidth="1.65"
        strokeLinejoin="round"
        fill={project.isFavorite ? "currentColor" : "none"}
        aria-hidden="true"
      >
        <path d="M5.5 4.75A1.75 1.75 0 0 1 7.25 3h9.5a1.75 1.75 0 0 1 1.75 1.75V21L12 16.5 5.5 21Z" />
      </svg>
    </button>
  );
}

export function CardRating({ project, disabled, onFields }: FieldProps) {
  const { rating, fileName } = project;
  const first = useRef<HTMLButtonElement>(null);
  return (
    <div
      className="card-rating"
      role="group"
      aria-label={`rating for ${fileName}`}
    >
      <div className="card-stars">
        {[1, 2, 3, 4, 5].map((value) => (
          <button
            key={value}
            ref={value === 1 ? first : undefined}
            type="button"
            className="board-star"
            data-filled={value <= (rating ?? 0) || undefined}
            aria-pressed={rating === value}
            aria-label={`rate ${value} of 5`}
            title={`${value} / 5`}
            disabled={disabled}
            onKeyDown={(event) => {
              const button = event.currentTarget;
              const next =
                event.key === "ArrowLeft"
                  ? button.previousElementSibling
                  : event.key === "ArrowRight"
                    ? button.nextElementSibling
                    : event.key === "Home"
                      ? first.current
                      : event.key === "End"
                        ? button.parentElement?.lastElementChild
                        : null;
              if (next instanceof HTMLButtonElement) {
                event.preventDefault();
                next.focus();
              }
            }}
            onClick={() => onFields({ rating: value })}
          >
            <StarIcon />
          </button>
        ))}
      </div>
      {rating !== null && (
        <button
          type="button"
          className="card-clear"
          disabled={disabled}
          onClick={() => {
            first.current?.focus({ preventScroll: true });
            onFields({ rating: null });
          }}
          title="Clear rating"
          aria-label={`clear rating for ${fileName}`}
        >
          <svg
            aria-hidden="true"
            width="14"
            height="14"
            viewBox="0 0 16 16"
            stroke="currentColor"
            strokeWidth="1.6"
          >
            <path d="M4 4l8 8M12 4l-8 8" />
          </svg>
        </button>
      )}
    </div>
  );
}

export function CardTags({
  project,
  disabled,
  onTags,
}: Omit<FieldProps, "onFields"> & {
  onTags: (tags: string[]) => Promise<boolean>;
}) {
  const id = useId();
  const toggle = useRef<HTMLButtonElement>(null);
  const input = useRef<HTMLInputElement>(null);
  // Project fields are shared across file locations. Keep only unsaved edits
  // locally so a change from another card isn't overwritten by an old snapshot.
  const [removed, setRemoved] = useState<readonly string[] | null>(null);
  const draft =
    removed === null
      ? null
      : project.tags.filter((tag) => !removed.includes(tag));
  const [addition, setAddition] = useState("");
  const [error, setError] = useState("");
  const open = draft !== null;
  useLayoutEffect(() => {
    if (open) input.current?.focus({ preventScroll: true });
  }, [open]);
  function close() {
    setRemoved(null);
    setAddition("");
    setError("");
    toggle.current?.focus({ preventScroll: true });
  }
  async function save() {
    if (draft === null || disabled) return;
    const tags = [
      ...draft,
      ...addition
        .split(",")
        .map((t) => t.trim())
        .filter(Boolean),
    ];
    const seen = new Set<string>();
    for (const tag of tags) {
      const normalized = normalizeBoardTag(tag);
      if (normalized === null || seen.has(normalized)) {
        setError(
          normalized === null
            ? "Use 1 to 40 characters per tag."
            : "Each tag must be unique.",
        );
        return;
      }
      seen.add(normalized);
    }
    if (tags.length > 24) {
      setError("Keep at most 24 tags.");
      return;
    }
    if (await onTags(tags)) {
      setRemoved([]);
      setAddition("");
      setError("");
    }
  }
  return (
    <>
      <button
        type="button"
        className="card-tag-toggle"
        ref={toggle}
        disabled={disabled}
        aria-label={`${open ? "close" : "edit"} tags for ${project.fileName}`}
        title={open ? "Close tag editor" : "Edit tags"}
        aria-expanded={open}
        onClick={() => (open ? close() : setRemoved([]))}
      >
        <TagIcon />
        <span>{open ? "Close" : "Tags"}</span>
      </button>
      {draft !== null && (
        <form
          className="card-tag-editor"
          onSubmit={(event) => {
            event.preventDefault();
            void save();
          }}
          onKeyDown={(event) => {
            if (event.key === "Escape" && !disabled) {
              event.preventDefault();
              close();
            }
          }}
        >
          {draft.length > 0 && (
            <div className="card-chips">
              {draft.map((tag) => (
                <button
                  type="button"
                  key={tag}
                  disabled={disabled}
                  aria-label={`remove tag ${tag}`}
                  onClick={() => {
                    setRemoved((items) => [...(items ?? []), tag]);
                    setError("");
                    input.current?.focus({ preventScroll: true });
                  }}
                >
                  <bdi>{tag}</bdi>
                  <span aria-hidden="true">×</span>
                </button>
              ))}
            </div>
          )}
          <label htmlFor={id}>tags (comma-separated)</label>
          <input
            id={id}
            ref={input}
            type="text"
            value={addition}
            placeholder="Add tags…"
            maxLength={984}
            disabled={disabled}
            aria-invalid={!!error}
            aria-describedby={error ? id + "-error" : undefined}
            onChange={(event) => {
              setAddition(event.target.value);
              setError("");
            }}
          />
          {error && (
            <p id={id + "-error"} role="alert">
              {error}
            </p>
          )}
          <button type="submit" className="library-button" disabled={disabled}>
            save tags
          </button>
        </form>
      )}
    </>
  );
}
