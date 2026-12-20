import { builtinPlugin } from "./pluginReferences.fixture";
import { describe, expect, it, vi } from "vitest";
import {
  channelLabel,
  formatProjectFact,
  parseProjectDetails,
} from "./projectDetails";
import { createNativeLibraryScanAdapter } from "./native";
import { identity, savedDetails } from "./projectDetails.fixture";

describe("typed project details", () => {
  it("projects only allowed facts and keeps integers exact", () => {
    const details = savedDetails();
    const input = JSON.parse(JSON.stringify(details)) as Record<
      string,
      unknown
    >;
    const result = parseProjectDetails(
      { ...input, rawPrivateExtension: "private" },
      identity,
    );
    expect(result).toEqual(details);
    expect(
      formatProjectFact({
        key: "flStudioTimeSpentMs",
        status: "extracted",
        value: "3661000",
        explanation: null,
      }),
    ).toBe("1 h 1 min 1 s");
    expect(
      formatProjectFact({
        key: "filesystemCreatedAtMs",
        status: "extracted",
        value: "18446744073709551615",
        explanation: null,
      }),
    ).toBe("outside the supported date range");
    expect(formatProjectFact(details.facts[3]!)).toBe(
      "2026-01-02 03:04:05.123 (local)",
    );
  });

  it("accepts duplicate default Sampler labels and preserves an explained older numbered label", () => {
    const details = savedDetails();
    const sampler = details.channels[1]!;
    const current = {
      ...details,
      channels: [1, 2, 3].map((position) => ({ ...sampler, position })),
    };
    expect(parseProjectDetails(current, identity)).toEqual(current);
    const legacy = {
      ...current,
      channels: current.channels.map((channel) => ({
        ...channel,
        name: {
          ...channel.name,
          value:
            channel.position === 1 ? "Sampler" : `Sampler ${channel.position}`,
          explanation:
            "Earlier Fruitboard inferred a numbered Sampler label. Analyze this project again to check it with the corrected naming rule.",
        },
      })),
    };
    expect(parseProjectDetails(legacy, identity)).toEqual(legacy);
    const mixed = {
      ...legacy,
      channels: legacy.channels.map((channel) =>
        channel.position === 3
          ? { ...channel, name: { ...channel.name, value: "Sampler" } }
          : channel,
      ),
    };
    expect(() => parseProjectDetails(mixed, identity)).toThrow("internal");
  });

  it("reads a channel instrument with a corroborating saved plugin name", () => {
    const details = savedDetails();
    const pluginReferences = {
      coverage: "top-level-saved-references" as const,
      items: [builtinPlugin(1, "Fixture Native")],
    };
    const channels = details.channels.map((channel, i) =>
      i === 0
        ? {
            ...channel,
            instrument: { ...channel.instrument, value: "Fixture Native" },
          }
        : channel,
    );
    const expected = { ...details, pluginReferences, channels };
    expect(parseProjectDetails(expected, identity)).toEqual(expected);
  });

  it.each([
    (v: Record<string, unknown>) => {
      v["rootId"] = "different-root";
    },
    (v: Record<string, unknown>) => {
      v["locationId"] = "different-file";
    },
    (v: Record<string, unknown>) => {
      v["outcome"] = "failed";
    },
    (v: Record<string, unknown>) => {
      v["state"] = "disabled";
    },
    (v: Record<string, unknown>) => {
      v["facts"] = [];
    },
  ])("rejects malformed or mismatched responses", (change) => {
    const value = { ...savedDetails() };
    change(value);
    expect(() => parseProjectDetails(value, identity)).toThrow("internal");
  });

  it.each([
    ["baseTempoBpm", "0"],
    ["channelCount", "9007199254740993"],
    ["filesystemCreatedAtMs", "18446744073709551616"],
    ["projectCreatedLocal", "2026-02-30T00:00:00.000"],
    ["playlistPatternNominalSeconds", "Infinity"],
    ["flStudioTimeSpentMs", "01"],
  ])("rejects invalid %s values", (key, value) => {
    const details = savedDetails();
    const facts = details.facts.map((fact) =>
      fact.key === key ? { ...fact, value } : fact,
    );
    expect(() => parseProjectDetails({ ...details, facts }, identity)).toThrow(
      "internal",
    );
  });

  it("requires inference explanation and unavailable fields to have no value", () => {
    const details = savedDetails();
    for (const replacement of [
      { explanation: null },
      { status: "extracted", explanation: null },
      { status: "unavailable" },
    ]) {
      expect(() =>
        parseProjectDetails(
          {
            ...details,
            facts: details.facts.map((f) =>
              f.key === "playlistPatternSpanBars"
                ? { ...f, ...replacement }
                : f,
            ),
          },
          identity,
        ),
      ).toThrow("internal");
    }
  });

  it("selects channel values without retaining paths or arbitrary response extensions", () => {
    const details = savedDetails();
    const result = parseProjectDetails(
      {
        ...details,
        channels: details.channels.map((channel) => ({
          ...channel,
          privatePath: "private",
          name: { ...channel.name, raw: "private" },
        })),
      },
      identity,
    );
    expect(result).toEqual(details);
    expect(channelLabel("")).toBe("empty saved label");
    expect(channelLabel("Lead\n\u202eName")).toBe("Lead\\u000a\\u202eName");
    expect(channelLabel("鼓 / Bass 🎵")).toBe("鼓 / Bass 🎵");
    const empty = {
      ...details,
      facts: details.facts.map((fact) =>
        fact.key === "channelCount" ? { ...fact, value: "0" } : fact,
      ),
      channels: [],
    };
    expect(parseProjectDetails(empty, identity)).toEqual(empty);
  });

  it.each([
    (v: Record<string, unknown>) => {
      v["channels"] = [];
    },
    (v: Record<string, unknown>) => {
      v["channels"] = Array(257).fill(savedDetails().channels[0]);
    },
    (v: Record<string, unknown>) => {
      v["channels"] = savedDetails().channels.map((channel) => ({
        ...channel,
        position: 1,
      }));
    },
    (v: Record<string, unknown>) => {
      v["channels"] = savedDetails().channels.map((channel) => ({
        ...channel,
        name: { ...channel.name, value: "\0" },
      }));
    },
    (v: Record<string, unknown>) => {
      v["channels"] = savedDetails().channels.map((channel) => ({
        ...channel,
        name: { ...channel.name, value: "a".repeat(4096) },
      }));
    },
    (v: Record<string, unknown>) => {
      v["channels"] = savedDetails().channels.map((channel) => ({
        ...channel,
        instrument: {
          status: "extracted",
          value: "Unverified Plugin",
          explanation: null,
        },
      }));
    },
    (v: Record<string, unknown>) => {
      v["channels"] = savedDetails().channels.map((channel) => ({
        ...channel,
        instrument: {
          status: "unsupported",
          value: "3x Osc",
          explanation: "unknown",
        },
      }));
    },
    (v: Record<string, unknown>) => {
      v["channels"] = savedDetails().channels.map((channel) => ({
        ...channel,
        name: { status: "inferred", value: "Sampler 99", explanation: "Guess" },
      }));
    },
    (v: Record<string, unknown>) => {
      v["channels"] = savedDetails().channels.map((channel) => ({
        ...channel,
        instrument: { status: "inferred", value: "Sampler", explanation: null },
      }));
    },
    (v: Record<string, unknown>) => {
      v["facts"] = savedDetails().facts.map((fact) =>
        fact.key === "savedVersion" ? { ...fact, value: "25.1.3.4922" } : fact,
      );
    },
  ])(
    "rejects malformed channel ordering, bounds and identity claims",
    (change) => {
      const value = { ...savedDetails() };
      change(value);
      expect(() => parseProjectDetails(value, identity)).toThrow("internal");
    },
  );

  it("accepts a promoted unverified partial with profile gates and provenance", () => {
    // CB26-B-shaped constructed availability (no genuine save): the native
    // projection of a promoted 26.1.1.5547 partial, with per-field markers
    // and the era warning visible. Structural gates run on the
    // representative profile build, never on the raw version.
    const promoted = () => {
      const base = savedDetails();
      return {
        ...base,
        outcome: "partial" as const,
        warnings: ["unverified_build" as const],
        provenance: {
          state: "unverified-partial" as const,
          savedEra: "FL2026" as const,
          warning: "UNVERIFIED_SAVED_BUILD" as const,
          profileBuild: "26.1.0.5530" as const,
        },
        facts: base.facts.map((fact) => ({
          ...fact,
          value: fact.key === "savedVersion" ? "26.1.1.5547" : fact.value,
          provenance: "partial" as const,
        })),
        channels: base.channels.map((channel) => ({
          ...channel,
          name: { ...channel.name, provenance: "partial" as const },
          instrument: {
            ...channel.instrument,
            provenance:
              channel.instrument.value === null ? "unverified" : "partial",
          },
        })),
        patterns: {
          state: "unavailable" as const,
          reason: "no_stored_patterns" as const,
        },
        sampleReferences: [
          {
            position: 1,
            status: "extracted" as const,
            value: "s.wav",
            provenance: "partial" as const,
          },
          {
            position: 2,
            status: "unavailable" as const,
            value: null,
            provenance: "unverified" as const,
          },
          {
            position: 3,
            status: "extracted" as const,
            value: "s.wav",
            provenance: "partial" as const,
          },
        ],
      };
    };
    const result = parseProjectDetails(promoted(), identity);
    expect(result).toEqual(promoted());
    if (result.state !== "available") throw new Error("expected available");
    expect(result.provenance?.profileBuild).toBe("26.1.0.5530");
    expect(result.warnings).toEqual(["unverified_build"]);
    // Without the signal the same shapes are rejected: the raw version
    // satisfies no qualified-build gate.
    const { provenance: dropped, ...unpromoted } = promoted();
    expect(dropped.state).toBe("unverified-partial");
    expect(() => parseProjectDetails(unpromoted, identity)).toThrow("internal");
    // A tampered signal is rejected, never displayed as verified.
    for (const provenance of [
      { ...promoted().provenance, profileBuild: "25.1.3.4922" },
      { ...promoted().provenance, savedEra: "FL2024_TO_2025" },
      { ...promoted().provenance, warning: "UNVERIFIED_SAVED_BUILD!" },
      { ...promoted().provenance, state: "verified" },
      { ...promoted().provenance, extra: true },
    ]) {
      expect(() =>
        parseProjectDetails({ ...promoted(), provenance }, identity),
      ).toThrow("internal");
    }
    for (const warnings of [
      ["unverified_events", "unverified_build"],
      ["unverified_events", "unverified_build", "unverified_build"],
      ["unverified_events", "unverified_events"],
      ["unverified_build", "unknown_warning"],
      ["unknown_warning"],
      ["unverified_build", "unverified_build", "unverified_build"],
    ]) {
      const value = { ...promoted(), warnings };
      if (
        warnings.length <= 2 &&
        new Set(warnings).size === warnings.length &&
        warnings.every(
          (warning) =>
            warning === "unverified_events" || warning === "unverified_build",
        )
      ) {
        const result = parseProjectDetails(value, identity);
        if (result.state !== "available") throw new Error("expected available");
        expect(result.warnings).toEqual(warnings);
      } else {
        expect(() => parseProjectDetails(value, identity)).toThrow("internal");
      }
    }
    const badField = {
      ...promoted(),
      facts: promoted().facts.map((fact, index) =>
        index === 0 ? { ...fact, provenance: "bogus" } : fact,
      ),
    };
    expect(() => parseProjectDetails(badField, identity)).toThrow("internal");
  });

  it("accepts the native current-details no-warning array", () => {
    // Native Content::Available serializes warnings as an empty array when
    // there are no diagnostics or unverified-build signals.
    const details = { ...savedDetails(), warnings: [] };
    expect(parseProjectDetails(details, identity)).toEqual(details);
  });

  it("limits an explicitly promoted FL21 profile to its five approved fields", () => {
    const offered = {
      ...identity,
      state: "available" as const,
      snapshotId: "12345678-1234-1234-1234-123456789abc",
      outcome: "complete" as const,
      provenance: {
        state: "promoted-profile" as const,
        contract: "era-profile-promotion-v1" as const,
        profileId: "FL21" as const,
        profileVersion: 1 as const,
        savedEra: "FL21_TO_23" as const,
        profileBuild: "21.2.2.3914" as const,
      },
      facts: [
        {
          key: "savedVersion" as const,
          status: "extracted" as const,
          value: "21.2.2.3914",
          explanation: null,
        },
        {
          key: "baseTempoBpm" as const,
          status: "extracted" as const,
          value: "130",
          explanation: null,
        },
        {
          key: "channelCount" as const,
          status: "extracted" as const,
          value: "2",
          explanation: null,
        },
        {
          key: "projectCreatedLocal" as const,
          status: "extracted" as const,
          value: "2026-03-31T12:00:00.000",
          explanation: null,
        },
        {
          key: "filesystemCreatedAtMs" as const,
          status: "extracted" as const,
          value: "1767312000000",
          explanation: null,
        },
        {
          key: "flStudioTimeSpentMs" as const,
          status: "extracted" as const,
          value: "3600000",
          explanation: null,
        },
        {
          key: "playlistPatternEndTick" as const,
          status: "unsupported" as const,
          value: null,
          explanation:
            "Playlist pattern clips are not verified for this saved layout or build.",
        },
        {
          key: "playlistPatternSpanBars" as const,
          status: "unsupported" as const,
          value: null,
          explanation:
            "Playlist pattern clips are not verified for this saved layout or build.",
        },
        {
          key: "playlistPatternNominalSeconds" as const,
          status: "unsupported" as const,
          value: null,
          explanation:
            "Playlist pattern clips are not verified for this saved layout or build.",
        },
      ],
      channels: [
        {
          position: 1,
          name: {
            status: "extracted" as const,
            value: "FIXCH01",
            explanation: null,
          },
          instrument: {
            status: "unsupported" as const,
            value: null,
            explanation:
              "Instrument names are not verified for this saved FL Studio build.",
          },
        },
        {
          position: 2,
          name: {
            status: "unavailable" as const,
            value: null,
            explanation: "No channel label was stored.",
          },
          instrument: {
            status: "unsupported" as const,
            value: null,
            explanation:
              "Instrument names are not verified for this saved FL Studio build.",
          },
        },
      ],
      sampleReferences: [
        {
          position: 1,
          status: "extracted" as const,
          value:
            "C:\\Users\\Public\\Documents\\FruitboardFixtures\\FL21\\sample.wav",
        },
        { position: 2, status: "unavailable" as const, value: null },
      ],
      pluginReferences: {
        coverage: "top-level-saved-references" as const,
        items: [
          {
            position: 1,
            className: { status: "extracted" as const, value: "3x Osc" },
            name: {
              status: "extracted" as const,
              value: "UNAPPROVED FL21 PLUGIN",
            },
            vendor: {
              status: "unavailable" as const,
              value: null,
              reason: "PLUGIN_VENDOR_NOT_STORED" as const,
            },
          },
        ],
      },
    };
    expect(() =>
      parseProjectDetails({ ...offered, provenance: undefined }, identity),
    ).toThrow();
    const displayed = parseProjectDetails(offered, identity);
    if (displayed.state !== "available") throw new Error("expected available");
    expect(displayed.facts.map((fact) => fact.key)).toEqual([
      "savedVersion",
      "baseTempoBpm",
      "channelCount",
    ]);
    expect(displayed.facts[0]?.value).toBe("21.2.2.3914");
    expect(displayed.facts[1]?.value).toBe("130");
    expect(displayed.facts[2]?.value).toBe("2");
    expect(displayed.channels.map((channel) => channel.name.value)).toEqual([
      "FIXCH01",
      null,
    ]);
    expect(displayed.sampleReferences?.[0]?.value).toBe(
      "C:\\Users\\Public\\Documents\\FruitboardFixtures\\FL21\\sample.wav",
    );
    expect(displayed.pluginReferences).toBeUndefined();
    const displayedText = JSON.stringify(displayed);
    for (const forbiddenValue of [
      "2026-03-31T12:00:00.000",
      "1767312000000",
      "3600000",
      "UNAPPROVED FL21 PLUGIN",
    ])
      expect(displayedText).not.toContain(forbiddenValue);
    for (const provenance of [
      { ...offered.provenance, contract: "era-profile-promotion-v2" },
      { ...offered.provenance, profileId: "FL20" },
      { ...offered.provenance, profileVersion: 2 },
      { ...offered.provenance, savedEra: "FL20" },
      { ...offered.provenance, profileBuild: "21.2.3.4004" },
      { ...offered.provenance, warning: "UNVERIFIED_SAVED_BUILD" },
      { ...offered.provenance, extra: true },
    ]) {
      expect(() =>
        parseProjectDetails({ ...offered, provenance }, identity),
      ).toThrow("internal");
    }
    expect(() =>
      parseProjectDetails(
        { ...offered, warnings: ["unverified_build"] },
        identity,
      ),
    ).toThrow("internal");
    expect(() =>
      parseProjectDetails(
        {
          ...offered,
          facts: offered.facts.map((fact, index) =>
            index === 0 ? { ...fact, provenance: "partial" } : fact,
          ),
        },
        identity,
      ),
    ).toThrow("internal");
    expect(() =>
      parseProjectDetails(
        {
          ...offered,
          channels: offered.channels.map((channel, index) =>
            index === 0
              ? { ...channel, name: { ...channel.name, provenance: "partial" } }
              : channel,
          ),
        },
        identity,
      ),
    ).toThrow("internal");
    expect(() =>
      parseProjectDetails(
        {
          ...offered,
          sampleReferences: offered.sampleReferences.map((sample, index) =>
            index === 0 ? { ...sample, provenance: "partial" } : sample,
          ),
        },
        identity,
      ),
    ).toThrow("internal");
  });

  it("invokes a bounded read with IDs and the displayed fingerprint only", async () => {
    const invoke = vi.fn().mockResolvedValue({
      schemaVersion: 1,
      correlationId: `correlation_${"0".repeat(32)}`,
      status: "ok",
      data: savedDetails(),
    });
    const adapter = createNativeLibraryScanAdapter({
      invoke,
      listen: () => () => undefined,
    });
    await expect(
      adapter.getProjectDetails?.({
        ...identity,
        byteSize: "1024",
        modifiedAt: "2026-01-02T00:00:00Z",
      }),
    ).resolves.toEqual(savedDetails());
    expect(invoke).toHaveBeenCalledWith("get_project_details", {
      request: {
        schemaVersion: 1,
        ...identity,
        expectedByteSize: "1024",
        expectedModifiedAt: "2026-01-02T00:00:00Z",
      },
    });
  });
});
