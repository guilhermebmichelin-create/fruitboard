import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { TimelineSection } from "./TimelineSection";
import { displayBoardStageName } from "./contracts";
import { createFakeBoardAdapter, makeBoardProject } from "./fake";
import type { TimelineEvent } from "./timeline";

/** History sentences resolve through the same display mapping as the
 *  Board page: legacy Portuguese stored names render in English. */
function stageNameOf(stageId: string): string {
  if (stageId === "ws_idea") {
    return displayBoardStageName({ name: "ideia", builtInKey: "idea" });
  }
  if (stageId === "ws_mix") {
    return displayBoardStageName({ name: "mix", builtInKey: "mix" });
  }
  return stageId;
}

function makeEvent(
  overrides: Partial<TimelineEvent> & { id: string },
): TimelineEvent {
  return {
    projectFileId: "song-a",
    eventType: "stage_changed",
    occurredAt: "2026-01-02T00:00:00Z",
    actor: "local_user",
    detail: {
      kind: "stage_changed",
      fromStageId: "ws_idea",
      toStageId: "ws_mix",
    },
    sourceId: null,
    ...overrides,
  };
}

function renderTimeline(options: Parameters<typeof createFakeBoardAdapter>[0]) {
  const adapter = createFakeBoardAdapter({
    projects: [makeBoardProject({ projectFileId: "song-a" })],
    ...options,
  });
  render(
    <TimelineSection
      reader={adapter}
      projectFileId="song-a"
      fileName="song-a.flp"
      stageNameOf={stageNameOf}
    />,
  );
  return adapter;
}

describe("TimelineSection", () => {
  it("expands collapsed history and lists newest first", async () => {
    renderTimeline({
      timelines: {
        "song-a": [
          makeEvent({
            id: "event-2",
            occurredAt: "2026-01-03T00:00:00Z",
            eventType: "progress_changed",
            detail: {
              kind: "progress_changed",
              fromProgress: null,
              toProgress: 40,
            },
          }),
          makeEvent({ id: "event-1" }),
        ],
      },
    });
    expect(screen.getByRole("button", { name: "show history" })).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "show history" }));
    await waitFor(() => {
      expect(screen.getByText("progress set to 40%")).toBeTruthy();
    });
    const items = screen.getAllByRole("listitem");
    expect(items).toHaveLength(2);
    expect(items[0]?.textContent).toContain("progress set to 40%");
    expect(items[1]?.textContent).toContain("moved from Idea to Mix");
    expect(screen.getByRole("button", { name: "hide history" })).toBeTruthy();
  });

  it("keeps the focused trigger and valid references across reopen", async () => {
    const adapter = renderTimeline({});
    const toggle = screen.getByRole("button", { name: "show history" });
    expect(adapter.calls.getTimeline).toBe(0);
    expect(toggle.getAttribute("aria-controls")).toBeNull();
    toggle.focus();
    fireEvent.click(toggle);
    expect(document.activeElement).toBe(toggle);
    expect(toggle.getAttribute("aria-expanded")).toBe("true");
    const id = toggle.getAttribute("aria-controls") as string;
    expect(document.getElementById(id)).toBeTruthy();
    await screen.findByText("no history yet.");
    fireEvent.click(toggle);
    expect(document.activeElement).toBe(toggle);
    expect(toggle.getAttribute("aria-expanded")).toBe("false");
    expect(toggle.getAttribute("aria-controls")).toBeNull();
    expect(document.getElementById(id)).toBeNull();
    fireEvent.click(toggle);
    expect(toggle.getAttribute("aria-controls")).toBe(id);
    await screen.findByText("no history yet.");
    expect(adapter.calls.getTimeline).toBe(2);
  });

  it("uses distinct targets for simultaneous instances of the same location", async () => {
    const adapter = createFakeBoardAdapter({});
    render(
      <>
        {[1, 2].map((key) => (
          <TimelineSection
            key={key}
            reader={adapter}
            projectFileId="song-a"
            locationId="same"
            fileName="song-a.flp"
            stageNameOf={stageNameOf}
          />
        ))}
      </>,
    );
    const toggles = screen.getAllByRole("button", { name: "show history" });
    expect(adapter.calls.getTimeline).toBe(0);
    toggles.forEach((toggle) => fireEvent.click(toggle));
    const ids = toggles.map((toggle) => toggle.getAttribute("aria-controls"));
    expect(new Set(ids).size).toBe(2);
    ids.forEach((id) =>
      expect(document.getElementById(id as string)).toBeTruthy(),
    );
    await waitFor(() => expect(adapter.calls.getTimeline).toBe(2));
  });

  it("announces a failed older page once and retries to exhaustion", async () => {
    const adapter = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "song-a" })],
      timelinePageSize: 1,
      timelines: {
        "song-a": [
          makeEvent({ id: "2", occurredAt: "2026-01-03T00:00:00Z" }),
          makeEvent({ id: "1" }),
        ],
      },
    });
    let fail = true;
    const reader = {
      ...adapter,
      getTimeline: vi.fn(
        async (...args: Parameters<typeof adapter.getTimeline>) => {
          if (args[1] && fail) {
            fail = false;
            throw new Error("private");
          }
          return adapter.getTimeline(...args);
        },
      ),
    };
    render(
      <TimelineSection
        reader={reader}
        projectFileId="song-a"
        fileName="song-a.flp"
        stageNameOf={stageNameOf}
      />,
    );
    const alert = screen.getByRole("alert");
    const status = screen.getByRole("status");
    expect(alert.textContent).toBe("");
    expect(status.textContent).toBe("");
    fireEvent.click(screen.getByRole("button", { name: "show history" }));
    await screen.findByRole("button", { name: "show older history" });
    fireEvent.click(screen.getByRole("button", { name: "show older history" }));
    await waitFor(() =>
      expect(alert.textContent).toBe("older history could not be loaded."),
    );
    fireEvent.click(screen.getByRole("button", { name: "show older history" }));
    await waitFor(() =>
      expect(
        screen.queryByRole("button", { name: "show older history" }),
      ).toBeNull(),
    );
    expect(alert.textContent).toBe("");
    expect(screen.getAllByRole("listitem")).toHaveLength(2);
  });

  it("shows an empty state when the project has no history", async () => {
    renderTimeline({});
    fireEvent.click(screen.getByRole("button", { name: "show history" }));
    await waitFor(() => {
      expect(screen.getByText("no history yet.")).toBeTruthy();
    });
  });

  it("pages older entries through the keyset cursor", async () => {
    const adapter = renderTimeline({
      timelinePageSize: 1,
      timelines: {
        "song-a": [
          makeEvent({
            id: "event-2",
            occurredAt: "2026-01-03T00:00:00Z",
            eventType: "progress_changed",
            detail: {
              kind: "progress_changed",
              fromProgress: null,
              toProgress: 40,
            },
          }),
          makeEvent({ id: "event-1" }),
        ],
      },
    });
    fireEvent.click(screen.getByRole("button", { name: "show history" }));
    await waitFor(() => {
      expect(screen.getByText("progress set to 40%")).toBeTruthy();
    });
    expect(
      screen.getByRole("button", { name: "show older history" }),
    ).toBeTruthy();
    const older = screen.getByRole("button", { name: "show older history" });
    older.focus();
    fireEvent.click(older);
    await waitFor(() => {
      expect(screen.getByText("moved from Idea to Mix")).toBeTruthy();
    });
    expect(adapter.calls.getTimeline).toBe(2);
    expect(
      screen.queryByRole("button", { name: "show older history" }),
    ).toBeNull();
    await waitFor(() =>
      expect(document.activeElement).toBe(
        screen.getByRole("button", { name: "hide history" }),
      ),
    );
  });

  it("keeps focus on show older history while the next page loads", async () => {
    const adapter = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "song-a" })],
      timelinePageSize: 1,
      timelines: {
        "song-a": [
          makeEvent({
            id: "event-2",
            occurredAt: "2026-01-03T00:00:00Z",
            eventType: "progress_changed",
            detail: {
              kind: "progress_changed",
              fromProgress: null,
              toProgress: 40,
            },
          }),
          makeEvent({ id: "event-1" }),
        ],
      },
    });
    let releaseLoadMore = () => {};
    const loadMoreGate = new Promise<void>((resolve) => {
      releaseLoadMore = resolve;
    });
    let timelineCalls = 0;
    const reader = {
      ...adapter,
      getTimeline: async (
        ...args: Parameters<typeof adapter.getTimeline>
      ) => {
        timelineCalls += 1;
        if (timelineCalls > 1) await loadMoreGate;
        return adapter.getTimeline(...args);
      },
    };
    render(
      <TimelineSection
        reader={reader}
        projectFileId="song-a"
        fileName="song-a.flp"
        stageNameOf={stageNameOf}
      />,
    );
    fireEvent.click(screen.getByRole("button", { name: "show history" }));
    await waitFor(() => {
      expect(screen.getByText("progress set to 40%")).toBeTruthy();
    });
    const older = screen.getByRole("button", { name: "show older history" });
    older.focus();
    fireEvent.click(older);
    await waitFor(() => {
      const loading = screen.getByRole("button", { name: "loading…" });
      expect(loading.getAttribute("aria-disabled")).toBe("true");
      expect(document.activeElement).toBe(loading);
    });
    releaseLoadMore();
    await waitFor(() => {
      expect(screen.getByText("moved from Idea to Mix")).toBeTruthy();
    });
    await waitFor(() =>
      expect(document.activeElement).toBe(
        screen.getByRole("button", { name: "hide history" }),
      ),
    );
  });

  it("retries after a load error without losing the toggle", async () => {
    let fails = true;
    const adapter = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "song-a" })],
    });
    const failing = {
      ...adapter,
      getTimeline: vi.fn(
        async (...args: Parameters<typeof adapter.getTimeline>) => {
          if (fails) throw new Error("private transport detail");
          return adapter.getTimeline(...args);
        },
      ),
    };
    render(
      <TimelineSection
        reader={failing}
        projectFileId="song-a"
        fileName="song-a.flp"
        stageNameOf={stageNameOf}
      />,
    );
    fireEvent.click(screen.getByRole("button", { name: "show history" }));
    await waitFor(() => {
      expect(screen.getByRole("alert").textContent).toContain(
        "history could not be loaded.",
      );
    });
    fails = false;
    fireEvent.click(screen.getByRole("button", { name: "try again" }));
    await waitFor(() => {
      expect(screen.getByText("no history yet.")).toBeTruthy();
    });
  });
});
