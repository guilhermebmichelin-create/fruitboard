import { describe, expect, it } from "vitest";
import { BoardAdapterError, displayBoardStageName } from "./contracts";
import {
  describeTimelineEvent,
  parseTimelineCursor,
  parseTimelineEvent,
  parseTimelinePage,
  timelineCursorFor,
} from "./timeline";

/** Seeded lanes mirroring the native defaults: legacy Portuguese stored
 *  names with stable built-in keys. */
const STAGES = [
  { name: "ideia", builtInKey: "idea" },
  { name: "esboço", builtInKey: "sketch" },
  { name: "arranjo", builtInKey: "arrangement" },
  { name: "mix", builtInKey: "mix" },
  { name: "finalizada", builtInKey: "finished" },
];
const STAGE_IDS = [
  "ws_idea",
  "ws_sketch",
  "ws_arrangement",
  "ws_mix",
  "ws_finished",
];

function stageNameOf(stageId: string): string {
  const index = STAGE_IDS.indexOf(stageId);
  if (index === -1) {
    return stageId;
  }
  const stage = STAGES[index];
  if (stage === undefined) {
    return stageId;
  }
  return displayBoardStageName(stage);
}

function makeEvent(overrides: Record<string, unknown> = {}) {
  return {
    id: "event-1",
    projectFileId: "file-1",
    eventType: "stage_changed",
    occurredAt: "2026-01-02T00:00:00Z",
    actor: "local_user",
    detail: { fromStageId: "ws_idea", toStageId: "ws_mix" },
    sourceId: null,
    ...overrides,
  };
}

describe("timeline contracts", () => {
  it("parses every event type with its detail shape", () => {
    expect(parseTimelineEvent(makeEvent()).detail).toEqual({
      kind: "stage_changed",
      fromStageId: "ws_idea",
      toStageId: "ws_mix",
    });
    expect(
      parseTimelineEvent(
        makeEvent({
          eventType: "progress_changed",
          detail: { fromProgress: null, toProgress: 40 },
        }),
      ).detail,
    ).toEqual({
      kind: "progress_changed",
      fromProgress: null,
      toProgress: 40,
    });
    for (const eventType of ["discovered", "scan_missing", "scan_restored"]) {
      const parsed = parseTimelineEvent(
        makeEvent({ eventType, actor: "scanner", detail: {} }),
      );
      expect(parsed.detail).toEqual({ kind: eventType });
    }
  });

  it("rejects malformed events, pages, and cursors", () => {
    expect(() => parseTimelineEvent(makeEvent({ id: "" }))).toThrow(
      BoardAdapterError,
    );
    expect(() =>
      parseTimelineEvent(makeEvent({ eventType: "journal_entry" })),
    ).toThrow(BoardAdapterError);
    expect(() =>
      parseTimelineEvent(makeEvent({ occurredAt: "not a date" })),
    ).toThrow(BoardAdapterError);
    expect(() => parseTimelineEvent(makeEvent({ actor: "sync" }))).toThrow(
      BoardAdapterError,
    );
    expect(() =>
      parseTimelineEvent(
        makeEvent({
          eventType: "progress_changed",
          detail: { fromProgress: 0, toProgress: 101 },
        }),
      ),
    ).toThrow(BoardAdapterError);
    expect(() =>
      parseTimelineEvent(
        makeEvent({
          detail: { fromStageId: "ws_idea" },
        }),
      ),
    ).toThrow(BoardAdapterError);
    expect(() =>
      parseTimelinePage({ events: [], totalCount: 0, hasMore: "no" }),
    ).toThrow(BoardAdapterError);
    expect(() =>
      parseTimelinePage({
        events: [makeEvent()],
        totalCount: 0,
        hasMore: false,
      }),
    ).toThrow(BoardAdapterError);
    expect(() =>
      parseTimelineCursor({ occurredAtMs: "0", id: "event-1" }),
    ).toThrow(BoardAdapterError);
    expect(() =>
      parseTimelineCursor({ occurredAtMs: "007", id: "event-1" }),
    ).toThrow(BoardAdapterError);
    expect(() =>
      parseTimelineCursor({ occurredAtMs: "abc", id: "event-1" }),
    ).toThrow(BoardAdapterError);
  });

  it("builds a keyset cursor from the last visible entry", () => {
    const event = parseTimelineEvent(makeEvent());
    expect(timelineCursorFor(event)).toEqual({
      occurredAtMs: String(Date.parse("2026-01-02T00:00:00Z")),
      id: "event-1",
    });
  });

  it("shows English names for legacy seeded lanes only", () => {
    expect(displayBoardStageName({ name: "ideia", builtInKey: "idea" })).toBe(
      "Idea",
    );
    expect(
      displayBoardStageName({ name: "esboço", builtInKey: "sketch" }),
    ).toBe("Sketch");
    expect(
      displayBoardStageName({ name: "arranjo", builtInKey: "arrangement" }),
    ).toBe("Arrangement");
    expect(displayBoardStageName({ name: "mix", builtInKey: "mix" })).toBe(
      "Mix",
    );
    expect(
      displayBoardStageName({ name: "finalizada", builtInKey: "finished" }),
    ).toBe("Finalized");
    // Custom stages keep their stored names.
    expect(displayBoardStageName({ name: "revisão", builtInKey: null })).toBe(
      "revisão",
    );
    // Renamed seeds keep the user's wording: the key alone never renames.
    expect(displayBoardStageName({ name: "mixagem", builtInKey: "mix" })).toBe(
      "mixagem",
    );
    // Unknown keys fall back to the stored name.
    expect(displayBoardStageName({ name: "limbo", builtInKey: "limbo" })).toBe(
      "limbo",
    );
  });

  it("describes every entry as one neutral sentence", () => {
    expect(
      describeTimelineEvent(parseTimelineEvent(makeEvent()), stageNameOf),
    ).toBe("Moved from Idea to Mix");
    expect(
      describeTimelineEvent(
        parseTimelineEvent(
          makeEvent({
            eventType: "progress_changed",
            detail: { fromProgress: null, toProgress: 40 },
          }),
        ),
        stageNameOf,
      ),
    ).toBe("Progress set to 40%");
    expect(
      describeTimelineEvent(
        parseTimelineEvent(
          makeEvent({
            eventType: "progress_changed",
            detail: { fromProgress: 40, toProgress: 60 },
          }),
        ),
        stageNameOf,
      ),
    ).toBe("Progress changed from 40% to 60%");
    expect(
      describeTimelineEvent(
        parseTimelineEvent(
          makeEvent({ eventType: "discovered", actor: "scanner", detail: {} }),
        ),
        stageNameOf,
      ),
    ).toBe("Discovered by scan");
    expect(
      describeTimelineEvent(
        parseTimelineEvent(
          makeEvent({
            eventType: "scan_missing",
            actor: "scanner",
            detail: {},
          }),
        ),
        stageNameOf,
      ),
    ).toBe("File went missing during scan");
    expect(
      describeTimelineEvent(
        parseTimelineEvent(
          makeEvent({
            eventType: "scan_restored",
            actor: "scanner",
            detail: {},
          }),
        ),
        stageNameOf,
      ),
    ).toBe("File reappeared during scan");
    // Unknown lanes fall back to their stable IDs instead of hiding history.
    expect(
      describeTimelineEvent(
        parseTimelineEvent(
          makeEvent({
            detail: { fromStageId: "ws_gone", toStageId: "ws_mix" },
          }),
        ),
        stageNameOf,
      ),
    ).toBe("Moved from ws_gone to Mix");
  });
});
