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
    const showHistory = screen.getByRole("button", { name: "show history" });
    expect(showHistory.querySelector("svg")?.getAttribute("aria-hidden")).toBe(
      "true",
    );
    expect(showHistory.querySelector("svg")?.getAttribute("focusable")).toBe(
      "false",
    );
    fireEvent.click(showHistory);
    await waitFor(() => {
      expect(screen.getByText("progress set to 40%")).toBeTruthy();
    });
    const items = screen.getAllByRole("listitem");
    expect(items).toHaveLength(2);
    expect(items[0]?.textContent).toContain("progress set to 40%");
    expect(items[1]?.textContent).toContain("moved from Idea to Mix");
    expect(screen.getByRole("button", { name: "hide history" })).toBeTruthy();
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
    fireEvent.click(screen.getByRole("button", { name: "show older history" }));
    await waitFor(() => {
      expect(screen.getByText("moved from Idea to Mix")).toBeTruthy();
    });
    expect(adapter.calls.getTimeline).toBe(2);
    expect(
      screen.queryByRole("button", { name: "show older history" }),
    ).toBeNull();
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
