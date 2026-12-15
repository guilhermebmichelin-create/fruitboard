import { useEffect, useState } from "react";

const COMPACT_QUERY = "(max-width: 47.999rem)";

function readCompactShell(): boolean {
  if (typeof window === "undefined") return false;
  if (typeof window.matchMedia === "function") {
    return window.matchMedia(COMPACT_QUERY).matches;
  }
  return window.innerWidth <= 767;
}

export function useCompactShell(): boolean {
  const [compact, setCompact] = useState(readCompactShell);

  useEffect(() => {
    if (typeof window === "undefined") return;
    let media: MediaQueryList | null = null;
    const update = () => setCompact(readCompactShell());
    if (typeof window.matchMedia === "function") {
      media = window.matchMedia(COMPACT_QUERY);
      media.addEventListener?.("change", update);
    }
    window.addEventListener("resize", update);
    return () => {
      media?.removeEventListener?.("change", update);
      window.removeEventListener("resize", update);
    };
  }, []);

  return compact;
}
