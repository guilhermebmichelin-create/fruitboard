import { describe, expect, it } from "vitest";
import {
  LibraryAdapterError,
  MAX_SQLITE_BYTE_SIZE_DECIMAL,
  U64_MAX_DECIMAL,
  byteSizeValidationMessage,
  extractModifiedAtFraction,
  formatByteSizeDecimal,
  groupDecimalDigits,
  validateByteSizeDecimal,
  validateSavedCompactFacts,
} from "./contracts";
import { stripQualifier, stripReadings } from "./projectStripModel";

describe("decimal-string byte sizes", () => {
  it("accepts canonical values up to the SQLite bound", () => {
    expect(validateByteSizeDecimal("0")).toEqual({ ok: true, value: 0n });
    expect(validateByteSizeDecimal("1024")).toEqual({
      ok: true,
      value: 1024n,
    });
    expect(validateByteSizeDecimal(MAX_SQLITE_BYTE_SIZE_DECIMAL)).toEqual({
      ok: true,
      value: 9223372036854775807n,
    });
  });

  it("treats u64::MAX as displayable but above the SQLite bound", () => {
    expect(validateByteSizeDecimal(U64_MAX_DECIMAL)).toEqual({
      ok: false,
      reason: "sqlite_bound",
    });
    expect(formatByteSizeDecimal(U64_MAX_DECIMAL)).toBe(
      "18,446,744,073,709,551,615 bytes",
    );
  });

  it("rejects leading-zero, signed, float, empty, and non-string input", () => {
    for (const invalid of [
      "",
      "007",
      "00",
      "+1",
      "-1",
      "1.5",
      "1e3",
      " 12",
      "12 ",
      "0x10",
    ]) {
      expect(validateByteSizeDecimal(invalid)).toEqual({
        ok: false,
        reason: "format",
      });
    }
    expect(validateByteSizeDecimal(1024)).toEqual({
      ok: false,
      reason: "format",
    });
    expect(validateByteSizeDecimal(null)).toEqual({
      ok: false,
      reason: "format",
    });
  });

  it("rejects overflow above u64 and above the SQLite bound distinctly", () => {
    expect(validateByteSizeDecimal("18446744073709551616")).toEqual({
      ok: false,
      reason: "u64_overflow",
    });
    expect(validateByteSizeDecimal("99999999999999999999999999")).toEqual({
      ok: false,
      reason: "u64_overflow",
    });
    expect(validateByteSizeDecimal("9223372036854775808")).toEqual({
      ok: false,
      reason: "sqlite_bound",
    });
    expect(byteSizeValidationMessage("sqlite_bound")).toMatch(
      /9,223,372,036,854,775,807/,
    );
    expect(byteSizeValidationMessage("u64_overflow")).toMatch(
      /18,446,744,073,709,551,615/,
    );
  });

  it("formats with grouping and no Number() precision loss", () => {
    expect(formatByteSizeDecimal("0")).toBe("0 bytes");
    expect(formatByteSizeDecimal("1024")).toBe("1,024 bytes");
    expect(formatByteSizeDecimal("1048576")).toBe("1,048,576 bytes");
    expect(formatByteSizeDecimal(U64_MAX_DECIMAL)).toBe(
      "18,446,744,073,709,551,615 bytes",
    );
    expect(groupDecimalDigits("1000000")).toBe("1,000,000");
  });

  it("throws a safe internal error for non-canonical display input", () => {
    for (const invalid of ["007", "+1", "-1", "1.5", ""]) {
      try {
        formatByteSizeDecimal(invalid);
        expect.unreachable(`expected ${invalid} to throw`);
      } catch (error) {
        expect(error).toBeInstanceOf(LibraryAdapterError);
        expect((error as LibraryAdapterError).code).toBe("internal");
      }
    }
  });
});

describe("RFC 3339 nanosecond timestamps", () => {
  it("retains the fractional nanoseconds without Date conversion", () => {
    expect(extractModifiedAtFraction("2026-01-02T03:04:05.123456789Z")).toBe(
      "123456789",
    );
    expect(extractModifiedAtFraction("2026-01-02T03:04:05.100Z")).toBe("100");
    expect(extractModifiedAtFraction("2026-01-02T03:04:05Z")).toBe("");
    expect(
      extractModifiedAtFraction("2026-01-02T03:04:05.000000001+00:00"),
    ).toBe("000000001");
  });

  it("rejects malformed timestamps and over-precise fractions", () => {
    expect(extractModifiedAtFraction("not-a-date")).toBeNull();
    expect(extractModifiedAtFraction("2026-01-02")).toBeNull();
    expect(extractModifiedAtFraction("1717386245123456789")).toBeNull();
    expect(
      extractModifiedAtFraction("2026-01-02T03:04:05.1234567890Z"),
    ).toBeNull();
    expect(extractModifiedAtFraction("2024-02-29T23:59:59Z")).toBe("");
    for (const timestamp of [
      "2026-02-29T03:04:05Z",
      "2026-02-30T03:04:05Z",
      "2026-04-31T03:04:05Z",
      "2026-13-01T03:04:05Z",
      "2026-01-01T24:00:00Z",
      "2026-01-01T00:60:00Z",
      "2026-01-01T00:00:60Z",
      "2026-01-01T03:04:05+24:00",
    ]) {
      expect(extractModifiedAtFraction(timestamp)).toBeNull();
    }
  });
});

describe("saved compact facts projection", () => {
  it("accepts extracted values with their statuses and drops unknowns", () => {
    expect(
      validateSavedCompactFacts({
        baseTempoBpm: 140,
        baseTempoStatus: "extracted",
        channelCount: 12,
        patternCount: 7,
        patternsStatus: "extracted",
        mixerInsertCount: 16,
        mixerStatus: "extracted",
        snapshotOutcome: "partial",
        provenanceState: "unverified-partial",
        somethingElse: true,
      }),
    ).toEqual({
      baseTempoBpm: 140,
      baseTempoStatus: "extracted",
      channelCount: 12,
      patternCount: 7,
      patternsStatus: "extracted",
      mixerInsertCount: 16,
      mixerStatus: "extracted",
      snapshotOutcome: "partial",
      provenanceState: "unverified-partial",
    });
  });

  it("accepts explicit promoted-profile compact facts without an unverified label", () => {
    const facts = validateSavedCompactFacts({
      baseTempoBpm: 130,
      baseTempoStatus: "extracted",
      channelCount: 10,
      patternCount: 7,
      patternsStatus: "extracted",
      mixerInsertCount: 16,
      mixerStatus: "extracted",
      snapshotOutcome: "complete",
      provenanceState: "promoted-profile",
    })!;
    expect(facts).toEqual({
      baseTempoBpm: 130,
      baseTempoStatus: "extracted",
      channelCount: 10,
      snapshotOutcome: "complete",
      provenanceState: "promoted-profile",
    });
    expect(stripQualifier(facts)).toBeUndefined();
    expect(
      validateSavedCompactFacts({ provenanceState: "verified" }),
    ).toBeNull();
  });

  it("accepts unavailable and unsupported statuses without values", () => {
    expect(
      validateSavedCompactFacts({
        baseTempoStatus: "unavailable",
        patternsStatus: "unsupported",
        mixerStatus: "unavailable",
      }),
    ).toEqual({
      baseTempoStatus: "unavailable",
      patternsStatus: "unsupported",
      mixerStatus: "unavailable",
    });
  });

  it("rejects malformed supplied data instead of guessing", () => {
    for (const invalid of [
      null,
      [],
      "facts",
      { baseTempoBpm: 140 },
      { baseTempoStatus: "extracted" },
      { baseTempoBpm: 140, baseTempoStatus: "unavailable" },
      { baseTempoBpm: 0, baseTempoStatus: "extracted" },
      { baseTempoBpm: 1000, baseTempoStatus: "extracted" },
      { channelCount: -1 },
      { channelCount: 257 },
      { channelCount: 1.5 },
      { patternCount: 7 },
      { patternCount: 7, patternsStatus: "guessed" },
      { mixerInsertCount: "16", mixerStatus: "extracted" },
      { snapshotOutcome: "done" },
      { provenanceState: "verified" },
    ]) {
      expect(validateSavedCompactFacts(invalid)).toBeNull();
    }
  });

  it("reads the same readings in all three hosts with honest seals", () => {
    const facts = validateSavedCompactFacts({
      baseTempoBpm: 140,
      baseTempoStatus: "extracted",
      channelCount: 12,
      patternCount: 7,
      patternsStatus: "extracted",
      mixerInsertCount: 16,
      mixerStatus: "extracted",
      snapshotOutcome: "partial",
      provenanceState: "unverified-partial",
    })!;
    const readings = stripReadings(facts, 128);
    expect(readings.map((item) => [item.label, item.value, item.seal])).toEqual(
      [
        ["base tempo", 140, "extracted"],
        ["channels", 12, "extracted"],
        ["patterns", 7, "extracted"],
        ["mixer inserts", 16, "extracted"],
      ],
    );
    expect(stripQualifier(facts)).toBe("partial coverage · unverified build");
  });

  it("preserves partial coverage without the unverified-build qualifier", () => {
    const facts = validateSavedCompactFacts({
      baseTempoBpm: 140,
      baseTempoStatus: "extracted",
      channelCount: 12,
      patternsStatus: "unavailable",
      snapshotOutcome: "partial",
    })!;
    // The strip as a whole says coverage was partial, while fields that
    // were genuinely extracted keep their extracted seals.
    expect(stripQualifier(facts)).toBe("partial coverage");
    expect(stripReadings(facts).map((item) => item.seal)).toEqual([
      "extracted",
      "extracted",
      "unverified",
      "unverified",
    ]);
    const complete = validateSavedCompactFacts({
      baseTempoBpm: 140,
      baseTempoStatus: "extracted",
      snapshotOutcome: "complete",
    })!;
    expect(stripQualifier(complete)).toBeUndefined();
  });

  it("never upgrades unverified evidence or absent facts to a value", () => {
    const facts = validateSavedCompactFacts({
      baseTempoStatus: "unavailable",
      patternsStatus: "unsupported",
    })!;
    const readings = stripReadings(facts, 128);
    expect(readings[0]).toMatchObject({
      value: null,
      seal: "unverified",
      statusWord: "unavailable",
    });
    expect(readings[1]).toMatchObject({ value: null, seal: "unverified" });
    expect(readings[2]).toMatchObject({
      value: null,
      seal: "unverified",
      statusWord: "unsupported",
    });
    // Without any projection, Board's legacy saved bpm still reads, and
    // everything else stays unverified rather than becoming zero.
    const legacy = stripReadings(undefined, 128);
    expect(legacy[0]).toMatchObject({ value: 128, seal: "extracted" });
    expect(legacy[1]).toMatchObject({ value: null, seal: "unverified" });
    expect(stripReadings(undefined, null)[0]).toMatchObject({
      value: null,
      seal: "unverified",
    });
    expect(stripQualifier(undefined)).toBeUndefined();
  });
});
