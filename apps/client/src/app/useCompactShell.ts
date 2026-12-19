import { useEffect, useRef, useState } from "react";
import { useLocation } from "react-router";

const COMPACT_QUERY = "(max-width: 47.999rem)";

function readCompactShell(): boolean {
  if (typeof window === "undefined") return false;
  if (typeof window.matchMedia === "function") {
    return window.matchMedia(COMPACT_QUERY).matches;
  }
  return window.innerWidth <= 767;
}

export function useCompactShell(): boolean {
  const location = useLocation();
  const [compact, setCompact] = useState(readCompactShell);
  const scrollByLocation = useRef(new Map<string, number>());

  useEffect(() => {
    const shell = document.querySelector<HTMLElement>(".app-shell");
    if (shell === null || !compact) return;
    const scrollPositions = scrollByLocation.current;

    shell.scrollTop = scrollPositions.get(location.key) ?? 0;
    const saveScroll = () => scrollPositions.set(location.key, shell.scrollTop);
    shell.addEventListener("scroll", saveScroll, { passive: true });

    return () => {
      shell.removeEventListener("scroll", saveScroll);
      saveScroll();
    };
  }, [compact, location.key]);

  useEffect(() => {
    if (typeof window === "undefined") return;
    let media: MediaQueryList | null = null;
    const update = () => setCompact(readCompactShell());
    if (typeof window.matchMedia === "function") {
      media = window.matchMedia(COMPACT_QUERY);
      media.addEventListener?.("change", update);
    }
    window.addEventListener("resize", update);
    // A native window resize can be delivered to the page late (or not at
    // all) when the window is resized externally, e.g. by the operating
    // system while Project Detail is open. The visual viewport resize is
    // the page-visible viewport changing size, and regaining focus is the
    // next user interaction; re-syncing on both keeps the shell from
    // staying in the wide layout (and clipping the page) until the route
    // happens to remount.
    const viewport = window.visualViewport;
    viewport?.addEventListener?.("resize", update);
    window.addEventListener("focus", update);
    return () => {
      media?.removeEventListener?.("change", update);
      window.removeEventListener("resize", update);
      viewport?.removeEventListener?.("resize", update);
      window.removeEventListener("focus", update);
    };
  }, []);

  return compact;
}
