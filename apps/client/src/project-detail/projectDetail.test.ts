import { describe, expect, it } from "vitest";
import { makeBoardProject } from "../board/fake";
import type { BoardStage } from "../board/contracts";
import { boardStageDisplayName } from "../board/contracts";
import {
  aggregatePlugins,
  aggregateSamples,
  orderedVersions,
  presenceSummary,
} from "./projectDetail";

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
    expect(boardStageDisplayName(stages[0]!)).toBe("Idea");
    expect(boardStageDisplayName(stages[1]!)).toBe("Mix");
    expect(boardStageDisplayName(stages[2]!)).toBe("Finalized");
    expect(boardStageDisplayName(stages[3]!)).toBe("Review");
    expect(boardStageDisplayName({ ...stages[2]!, name: "Done deal" })).toBe(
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
    expect(presenceSummary([missing])).toBe("File missing");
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
    expect(samples).toEqual([{ label: "kick.wav", references: 2 }]);
  });
});
