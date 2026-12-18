import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter } from "react-router";
import { afterEach, describe, expect, it, vi } from "vitest";
import { createFakeLibraryScanAdapter } from "../library/fake";
import { LibraryPage } from "../library/LibraryPage";
import type { ScanRoot } from "../platform/contracts";

const source = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const styles = readFileSync(resolve(source, "styles.css"), "utf8");
const treatment = readFileSync(resolve(source, "visual-treatment.css"), "utf8");

const root: ScanRoot = {
  id: "motion-root",
  displayName: "Projects",
  canonicalPath: "C:\\Synthetic\\Projects",
  mode: "localNtfs",
  enabled: true,
  availability: "available",
  lastErrorCode: null,
  mediaReadGranted: false,
  mediaReadGrantedAtMs: null,
};

afterEach(() => vi.unstubAllGlobals());

describe("reduced motion", () => {
  it("keeps the global animation reduction and disables key travel in desktop CSS", () => {
    expect(styles).toMatch(
      /@media \(prefers-reduced-motion: reduce\)\s*\{\s*\*,\s*\*::before,\s*\*::after\s*\{[^}]*scroll-behavior:\s*auto\s*!important;[^}]*animation-duration:\s*0\.01ms\s*!important;[^}]*animation-iteration-count:\s*1\s*!important;[^}]*transition-duration:\s*0\.01ms\s*!important;/,
    );
    expect(treatment).toMatch(
      /@media \(prefers-reduced-motion: reduce\)[\s\S]*?\.library-jumps button[\s\S]*?--prism-y:\s*0\s*!important/,
    );
  });

  it("keeps real scan status and counters updating when the preference changes", async () => {
    // jsdom does not evaluate media queries or paint animations. Simulate the
    // system preference event while exercising the actual Library scan flow.
    let reduced = true;
    const listeners = new Set<(event: MediaQueryListEvent) => void>();
    vi.stubGlobal(
      "matchMedia",
      vi.fn((query: string) => ({
        media: query,
        get matches() {
          return query === "(prefers-reduced-motion: reduce)" && reduced;
        },
        onchange: null,
        addEventListener: (
          _type: string,
          listener: (event: MediaQueryListEvent) => void,
        ) => listeners.add(listener),
        removeEventListener: (
          _type: string,
          listener: (event: MediaQueryListEvent) => void,
        ) => listeners.delete(listener),
        addListener: (listener: (event: MediaQueryListEvent) => void) =>
          listeners.add(listener),
        removeListener: (listener: (event: MediaQueryListEvent) => void) =>
          listeners.delete(listener),
        dispatchEvent: () => true,
      })),
    );
    const adapter = createFakeLibraryScanAdapter({ roots: [root], files: [] });
    render(
      <MemoryRouter>
        <LibraryPage adapter={adapter} />
      </MemoryRouter>,
    );
    const user = userEvent.setup();
    await user.click(
      await screen.findByRole("button", { name: "scan now Projects" }),
    );
    const queued = await screen.findByText("queued");
    expect(queued).toBeTruthy();
    expect(screen.getByText("total work unknown")).toBeTruthy();

    act(() => {
      reduced = false;
      for (const listener of listeners)
        listener({
          matches: false,
          media: "(prefers-reduced-motion: reduce)",
        } as MediaQueryListEvent);
      reduced = true;
      for (const listener of listeners)
        listener({
          matches: true,
          media: "(prefers-reduced-motion: reduce)",
        } as MediaQueryListEvent);
      adapter.advanceRun(root.id);
    });
    await waitFor(() => {
      const progress = document.querySelector<HTMLElement>(
        '[data-scan-progress="running"]',
      );
      expect(progress).not.toBeNull();
      expect(
        within(progress!).getByText("files observed").nextElementSibling
          ?.textContent,
      ).toBe("2");
      expect(
        within(progress!).getByText("directories visited").nextElementSibling
          ?.textContent,
      ).toBe("1");
    });
    await user.click(
      screen.getByRole("button", { name: "cancel scan Projects" }),
    );
    expect(await screen.findByText("cancelled")).toBeTruthy();
  });
});
