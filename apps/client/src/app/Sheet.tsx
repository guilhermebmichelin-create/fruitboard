import { useLayoutEffect, useRef, type ReactNode } from "react";

export function Sheet({
  label,
  children,
  dismiss,
  className = "",
  id,
  open = true,
}: {
  label: string;
  children: ReactNode;
  dismiss: () => void;
  className?: string;
  id?: string;
  open?: boolean;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  useLayoutEffect(() => {
    const el = ref.current!;
    if (!open) return;
    if (typeof el.showModal === "function") el.showModal();
    else el.setAttribute("open", "");
    return () => {
      if (el.open) {
        if (typeof el.close === "function") el.close();
        else el.removeAttribute("open");
      }
    };
  }, [open]);
  return (
    <dialog
      ref={ref}
      id={id}
      hidden={!open}
      className={"studio-sheet " + className}
      aria-label={label}
      aria-modal="true"
      onCancel={(e) => {
        e.preventDefault();
        dismiss();
      }}
    >
      {children}
    </dialog>
  );
}
