import {
  Children,
  isValidElement,
  useId,
  useLayoutEffect,
  useRef,
  useState,
  type KeyboardEvent,
  type ReactNode,
  type Ref,
  type RefObject,
} from "react";
import { createPortal } from "react-dom";

type Option = { label: string; value: string; disabled?: boolean | undefined };

function move(items: Option[], start: number, step: number) {
  for (let i = start + step; i >= 0 && i < items.length; i += step) {
    if (!items[i]?.disabled) return i;
  }
  return start;
}

// Keep DOM focus on the trigger. The popup escapes card overflow, but stays
// in the nearest modal's focus boundary when a form is inside a dialog.
function ChoiceList({
  anchor,
  id,
  items,
  active,
  selected,
  multiple,
  onPick,
  onDismiss,
}: {
  anchor: RefObject<HTMLElement | null>;
  id: string;
  items: Option[];
  active: number;
  selected?: string;
  multiple?: readonly string[] | undefined;
  onPick: (i: number) => void;
  onDismiss: () => void;
}) {
  const list = useRef<HTMLDivElement>(null);
  const isSelected = (value: string) =>
    multiple?.length ? multiple.includes(value) : selected === value;
  useLayoutEffect(() => {
    const field = anchor.current;
    const panel = list.current;
    if (!field || !panel) return;
    const viewport = window.visualViewport;
    function place() {
      if (!field || !panel) return;
      const b = field.getBoundingClientRect();
      const x = viewport?.offsetLeft ?? 0,
        y = viewport?.offsetTop ?? 0;
      const w = viewport?.width ?? innerWidth,
        h = viewport?.height ?? innerHeight;
      const below = y + h - b.bottom - 12,
        above = b.top - y - 12;
      const width = Math.min(w - 16, Math.max(198, b.width));
      panel.style.width = width + "px";
      const up = below < Math.min(292, panel.scrollHeight) && above > below;
      panel.style.maxHeight =
        Math.min(320, Math.max(72, up ? above : below)) + "px";
      panel.style.left =
        Math.max(x + 8, Math.min(b.left, x + w - width - 8)) + "px";
      panel.style.top =
        Math.max(
          y + 4,
          Math.min(
            up ? b.top - 5 - panel.offsetHeight : b.bottom + 5,
            y + h - panel.offsetHeight - 4,
          ),
        ) + "px";
      panel.dataset["side"] = up ? "above" : "below";
    }
    function outside(e: Event) {
      if (
        e.target instanceof Node &&
        !panel?.contains(e.target) &&
        !field?.contains(e.target)
      )
        onDismiss();
    }
    function scroll(e: Event) {
      if (e.target instanceof Node && panel?.contains(e.target)) return;
      const rect = field?.getBoundingClientRect();
      if (rect && (rect.bottom <= 0 || rect.top >= innerHeight)) {
        onDismiss();
        return;
      }
      place();
    }
    place();
    document.addEventListener("pointerdown", outside, true);
    document.addEventListener("focusin", outside, true);
    window.addEventListener("scroll", scroll, true);
    window.addEventListener("resize", place);
    viewport?.addEventListener("resize", place);
    viewport?.addEventListener("scroll", place);
    return () => {
      document.removeEventListener("pointerdown", outside, true);
      document.removeEventListener("focusin", outside, true);
      window.removeEventListener("scroll", scroll, true);
      window.removeEventListener("resize", place);
      viewport?.removeEventListener("resize", place);
      viewport?.removeEventListener("scroll", place);
    };
  }, [anchor, onDismiss]);
  useLayoutEffect(() => {
    const panel = list.current;
    const option = panel?.children[active];
    if (panel && option instanceof HTMLElement) {
      if (option.offsetTop < panel.scrollTop)
        panel.scrollTop = option.offsetTop;
      else if (
        option.offsetTop + option.offsetHeight >
        panel.scrollTop + panel.clientHeight
      )
        panel.scrollTop =
          option.offsetTop + option.offsetHeight - panel.clientHeight;
    }
  }, [active]);
  return createPortal(
    <div
      ref={list}
      className="choice-list"
      id={id}
      role="listbox"
      aria-multiselectable={multiple ? true : undefined}
      aria-label={
        anchor.current?.getAttribute("aria-label") ??
        anchor.current?.closest("label")?.querySelector("span")?.textContent ??
        "Options"
      }
      onMouseDown={(e) => e.preventDefault()}
    >
      {items.map((item, i) => (
        <div
          role="option"
          id={id + "-" + i}
          key={item.value}
          data-value={item.value}
          aria-disabled={item.disabled || undefined}
          aria-selected={isSelected(item.value)}
          data-active={active === i || undefined}
          onClick={(event) => {
            event.preventDefault();
            event.stopPropagation();
            if (!item.disabled) onPick(i);
          }}
        >
          <svg
            aria-hidden="true"
            width="15"
            height="15"
            viewBox="0 0 16 16"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.5"
          >
            {isSelected(item.value) ? (
              <path d="m2 8 4 4 8-9" />
            ) : (
              <path d="M5 8h6" />
            )}
          </svg>
          <bdi>{item.label}</bdi>
        </div>
      ))}
    </div>,
    anchor.current?.closest("dialog") ?? document.body,
  );
}

type Props = {
  children: ReactNode;
  value?: string | number;
  /** Selected values for a toggle list. The empty option clears the list. */
  multiple?: readonly string[];
  disabled?: boolean;
  id?: string;
  ref?: Ref<HTMLButtonElement>;
  "aria-label"?: string;
  "aria-describedby"?: string;
  onValueChange?: (value: string, trigger: HTMLButtonElement) => void;
};
export function Choice({
  children,
  value,
  multiple,
  disabled,
  onValueChange,
  ref,
  ...props
}: Props) {
  const trigger = useRef<HTMLButtonElement>(null);
  const id = useId();
  const [cursor, setCursor] = useState<number | null>(null);
  const search = useRef({ text: "", time: 0 });
  const items = Children.toArray(children).flatMap((item): Option[] => {
    if (
      !isValidElement<{
        value?: string | number;
        disabled?: boolean;
        children: ReactNode;
      }>(item)
    )
      return [];
    const label = Children.toArray(item.props.children)
      .filter((part) => typeof part === "string" || typeof part === "number")
      .join("");
    return [
      {
        value: String(item.props.value ?? label),
        label,
        disabled: item.props.disabled,
      },
    ];
  });
  const index = Math.max(
    0,
    items.findIndex((item) => item.value === String(value)),
  );
  const open = cursor !== null && !disabled && items.length > 0;
  const active = open && items[cursor] ? cursor : index;
  const selected = items[index];
  function dismiss() {
    setCursor(null);
    search.current.text = "";
  }
  function commit(i: number) {
    const item = items[i];
    const field = trigger.current;
    if (!item || item.disabled || !field) return;
    if (!multiple || item.value === "") dismiss();
    else search.current.text = "";
    field.focus({ preventScroll: true });
    if (multiple || item.value !== selected?.value)
      onValueChange?.(item.value, field);
  }
  function keydown(e: KeyboardEvent<HTMLButtonElement>) {
    const key = e.key;
    if (key === "Tab") {
      dismiss();
      return;
    }
    if (key === "Escape" && !open) return;
    if (key === "ArrowDown" || key === "ArrowUp") {
      setCursor(move(items, active, key === "ArrowUp" ? -1 : 1));
    } else if (key === "Home" || key === "End") {
      setCursor(
        key === "Home" ? move(items, -1, 1) : move(items, items.length, -1),
      );
    } else if (key === "Enter" || key === " ") {
      if (open) commit(active);
      else setCursor(index);
    } else if (key === "Escape") dismiss();
    else if (key.length === 1 && !e.ctrlKey && !e.metaKey && !e.altKey) {
      const now = Date.now();
      const text =
        (now - search.current.time > 650 ? "" : search.current.text) +
        key.toLocaleLowerCase();
      search.current = { time: now, text };
      const found = items.findIndex(
        (item) =>
          !item.disabled && item.label.toLocaleLowerCase().startsWith(text),
      );
      if (found >= 0) setCursor(found);
    } else return;
    e.preventDefault();
    e.stopPropagation();
  }
  return (
    <>
      <button
        {...props}
        type="button"
        role="combobox"
        className="choice"
        disabled={disabled}
        ref={(node) => {
          trigger.current = node;
          if (typeof ref === "function") ref(node);
          else if (ref) ref.current = node;
        }}
        value={selected?.value ?? ""}
        aria-expanded={open}
        aria-controls={open ? id : undefined}
        aria-activedescendant={open ? id + "-" + active : undefined}
        aria-haspopup="listbox"
        onKeyDown={keydown}
        onClick={(e) => {
          e.currentTarget.focus({ preventScroll: true });
          if (open) dismiss();
          else setCursor(index);
        }}
      >
        <bdi>
          {multiple && multiple.length > 1
            ? multiple.length + " selected"
            : selected?.label}
        </bdi>
        <svg
          width="16"
          height="16"
          aria-hidden="true"
          viewBox="0 0 16 16"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.4"
        >
          <path d="m4 6 4-4 4 4m-8 4 4 4 4-4" />
        </svg>
      </button>
      {open && selected && (
        <ChoiceList
          anchor={trigger}
          id={id}
          items={items}
          active={active}
          selected={selected.value}
          multiple={multiple}
          onPick={commit}
          onDismiss={dismiss}
        />
      )}
    </>
  );
}

export function TagFilter({
  value,
  onChange,
  tags,
}: {
  value: string;
  onChange: (value: string) => void;
  tags: readonly string[];
}) {
  const field = useRef<HTMLInputElement>(null);
  const id = useId();
  const [cursor, setCursor] = useState<number | null>(null);
  const parts = value.split(",");
  const query = parts.pop()!.trim().toLowerCase();
  const prefix = parts.length ? parts.join(",").trim() + ", " : "";
  const chosen = new Set(parts.map((t) => t.trim().toLowerCase()));
  const options = tags
    .filter(
      (tag) =>
        !chosen.has(tag.toLowerCase()) &&
        tag.toLowerCase().includes(query) &&
        tag.toLowerCase() !== query &&
        (prefix + tag).length <= 160,
    )
    .map((tag) => ({ value: tag, label: tag }));
  const open = cursor !== null && options.length > 0;
  const active = cursor ?? -1;
  function pick(i: number) {
    const option = options[i];
    if (!option) return;
    onChange(prefix + option.value);
    setCursor(null);
    field.current?.focus({ preventScroll: true });
  }
  return (
    <>
      <input
        ref={field}
        id="board-tag-filter"
        type="text"
        placeholder="demo, live"
        maxLength={160}
        role="combobox"
        aria-autocomplete="list"
        autoComplete="off"
        value={value}
        aria-expanded={open}
        aria-controls={open ? id : undefined}
        aria-activedescendant={
          open && options[active] ? id + "-" + active : undefined
        }
        onChange={(e) => {
          onChange(e.target.value);
          setCursor(-1);
        }}
        onClick={() => setCursor(-1)}
        onKeyDown={(e) => {
          if (e.key === "Tab") {
            setCursor(null);
            return;
          }
          if (e.key === "Escape" && open) setCursor(null);
          else if (e.key === "ArrowDown" || e.key === "ArrowUp")
            setCursor(
              Math.min(
                options.length - 1,
                Math.max(0, active + (e.key === "ArrowDown" ? 1 : -1)),
              ),
            );
          else if (open && e.key === "Enter" && active >= 0) pick(active);
          else return;
          e.preventDefault();
          e.stopPropagation();
        }}
      />
      {open && (
        <ChoiceList
          anchor={field}
          id={id}
          items={options}
          active={active}
          onPick={pick}
          onDismiss={() => setCursor(null)}
        />
      )}
    </>
  );
}
