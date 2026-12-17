import { describe, expect, it } from "vitest";
import { makeBoardProject } from "../board/fake";
import type { BoardStage } from "../board/contracts";
import { displayBoardStageName } from "../board/contracts";
import {
  aggregatePlugins,
  aggregateSamples,
  journalExcerpt,
  mergeTimelineFeed,
  orderedVersions,
  presenceSummary,
  sampleDisplay,
  sampleFormLabel,
} from "./projectDetail";
import type { JournalEntry } from "../board/contracts";
import type { TimelineEvent } from "../board/timeline";

const stages: readonly BoardStage[] = [
  {
    id: "ws_idea",
    name: "ideia",
    rankKey: 0,
    builtInKey: "idea",
    isTerminal: false,
  },
  {
    id: "ws_mix",
    name: "mix",
    rankKey: 3,
    builtInKey: "mix",
    isTerminal: false,
  },
  {
    id: "ws_finished",
    name: "finalizada",
    rankKey: 4,
    builtInKey: "finished",
    isTerminal: true,
  },
  {
    id: "ws_custom",
    name: "Review",
    rankKey: 5,
    builtInKey: null,
    isTerminal: false,
  },
];

describe("board stage display names", () => {
  it("maps legacy seeded names to English defaults and preserves renames", () => {
    expect(displayBoardStageName(stages[0]!)).toBe("Idea");
    expect(displayBoardStageName(stages[1]!)).toBe("Mix");
    expect(displayBoardStageName(stages[2]!)).toBe("Finalized");
    expect(displayBoardStageName(stages[3]!)).toBe("Review");
    expect(displayBoardStageName({ ...stages[2]!, name: "Done deal" })).toBe(
      "Done deal",
    );
  });
});

describe("project detail helpers", () => {
  it("summarizes presence for single and multiple locations", () => {
    const present = makeBoardProject({
      projectFileId: "f",
      presence: "present",
    });
    const missing = makeBoardProject({
      projectFileId: "f",
      locationId: "loc-missing",
      presence: "missing",
    });
    expect(presenceSummary([present])).toBe("1 of 1 file present");
    expect(presenceSummary([missing])).toBe("file missing");
    expect(presenceSummary([present, missing])).toBe(
      "1 of 2 locations present",
    );
  });

  it("orders the current version first, then newest modified", () => {
    const current = makeBoardProject({
      projectFileId: "f",
      locationId: "loc-current",
      modifiedAt: "2026-01-01T00:00:00Z",
    });
    const newer = makeBoardProject({
      projectFileId: "f",
      locationId: "loc-newer",
      modifiedAt: "2026-01-03T00:00:00Z",
    });
    const older = makeBoardProject({
      projectFileId: "f",
      locationId: "loc-older",
      modifiedAt: "2026-01-02T00:00:00Z",
    });
    expect(
      orderedVersions([older, current, newer], "loc-current").map(
        (entry) => entry.locationId,
      ),
    ).toEqual(["loc-current", "loc-newer", "loc-older"]);
  });

  it("aggregates plugin and sample references in parser order", () => {
    const plugins = aggregatePlugins({
      coverage: "top-level-saved-references",
      items: [
        {
          position: 1,
          name: { status: "extracted", value: "FLEX" },
          className: { status: "extracted", value: "FLEX" },
          vendor: {
            status: "unavailable",
            value: null,
            reason: "PLUGIN_VENDOR_NOT_STORED",
          },
        },
        {
          position: 2,
          name: { status: "extracted", value: "FLEX" },
          className: { status: "extracted", value: "FLEX" },
          vendor: {
            status: "unavailable",
            value: null,
            reason: "PLUGIN_VENDOR_NOT_STORED",
          },
        },
        {
          position: 3,
          name: { status: "extracted", value: "3x Osc" },
          className: { status: "extracted", value: "3x Osc" },
          vendor: {
            status: "unavailable",
            value: null,
            reason: "PLUGIN_VENDOR_NOT_STORED",
          },
        },
      ],
    });
    expect(plugins).toEqual([
      { label: "FLEX", references: 2 },
      { label: "3x Osc", references: 1 },
    ]);
    const samples = aggregateSamples([
      { position: 1, status: "extracted", value: "kick.wav" },
      { position: 2, status: "unavailable", value: null },
      { position: 3, status: "extracted", value: "kick.wav" },
    ]);
    expect(samples).toEqual([
      {
        label: "kick.wav",
        form: "unknown",
        references: 2,
        positions: [1, 3],
        provenance: [],
      },
    ]);
  });

  it("projects sample references to basename and reference form without paths", () => {
    const absolute = sampleDisplay("C:\\Synthetic\\Music\\Samples\\Kick.wav");
    expect(absolute).toEqual({ label: "Kick.wav", form: "absolute" });
    expect(sampleFormLabel(absolute.form)).toBe("absolute reference");
    const relative = sampleDisplay("..\\Samples\\Vocal Chop.wav");
    expect(relative).toEqual({ label: "Vocal Chop.wav", form: "relative" });
    expect(sampleFormLabel(relative.form)).toBe("relative reference");
    const placeholder = sampleDisplay("%FLStudioData%\\Packs\\Pad.wav");
    expect(placeholder).toEqual({ label: "Pad.wav", form: "unknown" });
    expect(sampleFormLabel(placeholder.form)).toBe("reference, form unknown");
    expect(
      sampleFormLabel(sampleDisplay("data:audio/wav;base64,AA").form),
    ).toBe("data path");
    expect(sampleDisplay("C:\\Synthetic\\Lead\n\u202eKick.wav").label).toBe(
      "Lead\\u000a\\u202eKick.wav",
    );
  });

  it("aggregates samples by basename and form while preserving provenance and positions", () => {
    const groups = aggregateSamples([
      {
        position: 1,
        status: "extracted",
        value: "..\\Samples\\Kick.wav",
        provenance: "partial",
      },
      {
        position: 2,
        status: "extracted",
        value: "C:\\Synthetic\\Kick.wav",
        provenance: "unverified",
      },
      {
        position: 3,
        status: "extracted",
        value: "Samples\\Kick.wav",
      },
    ]);
    expect(groups).toEqual([
      {
        label: "Kick.wav",
        form: "relative",
        references: 2,
        positions: [1, 3],
        provenance: ["partial"],
      },
      {
        label: "Kick.wav",
        form: "absolute",
        references: 1,
        positions: [2],
        provenance: ["unverified"],
      },
    ]);
  });

  it("merges dated journal entries and activity events newest first with stable ties", () => {
    const journals: readonly JournalEntry[] = [
      {
        id: "journal-b",
        projectFileId: "f",
        occurredAtMs: 1000,
        body: "Same instant journal B",
        createdAtMs: 10,
        updatedAtMs: 20,
        deletedAtMs: null,
      },
      {
        id: "journal-a",
        projectFileId: "f",
        occurredAtMs: 1000,
        body: "Same instant journal A",
        createdAtMs: 10,
        updatedAtMs: 10,
        deletedAtMs: null,
      },
      {
        id: "journal-old",
        projectFileId: "f",
        occurredAtMs: 500,
        body: "Older journal",
        createdAtMs: 10,
        updatedAtMs: 10,
        deletedAtMs: null,
      },
      {
        id: "journal-deleted",
        projectFileId: "f",
        occurredAtMs: 3000,
        body: "Deleted journal text must stay out of the timeline",
        createdAtMs: 10,
        updatedAtMs: 10,
        deletedAtMs: 4000,
      },
    ];
    const events: readonly TimelineEvent[] = [
      {
        id: "event-b",
        projectFileId: "f",
        eventType: "stage_changed",
        occurredAt: new Date(1000).toISOString(),
        actor: "local_user",
        detail: {
          kind: "stage_changed",
          fromStageId: "ws_idea",
          toStageId: "ws_mix",
        },
        sourceId: null,
      },
      {
        id: "event-new",
        projectFileId: "f",
        eventType: "discovered",
        occurredAt: new Date(2000).toISOString(),
        actor: "scanner",
        detail: { kind: "discovered" },
        sourceId: null,
      },
    ];
    const merged = mergeTimelineFeed(journals, events);
    expect(merged.map((entry) => `${entry.kind}:${entry.id}`)).toEqual([
      "activity:event-new",
      "journal:journal-b",
      "journal:journal-a",
      "activity:event-b",
      "journal:journal-old",
    ]);
    expect(merged[1]).toMatchObject({
      kind: "journal",
      edited: true,
      occurredAt: new Date(1000).toISOString(),
    });
    expect(journalExcerpt(" Line one.\nLine two. ")).toBe(
      "Line one. Line two.",
    );
    expect(journalExcerpt("0123456789", 5)).toBe("0123…");
  });
});
