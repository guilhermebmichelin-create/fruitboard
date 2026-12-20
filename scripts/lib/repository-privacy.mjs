import { createHash } from "node:crypto";
import { extname } from "node:path";

const blockedTrackedExtensions = new Set([
  ".aif",
  ".aiff",
  ".bak",
  ".db",
  ".flac",
  ".flm",
  ".flp",
  ".fst",
  ".key",
  ".log",
  ".m4a",
  ".mp3",
  ".ogg",
  ".p12",
  ".pem",
  ".pfx",
  ".sqlite",
  ".sqlite3",
  ".wav",
  ".wave",
]);

// SQLite companion suffixes are part of the extension (for example .db-wal),
// so the ordinary database extension block does not cover them.
const sqliteCompanionSuffix = /\.(?:db|sqlite3?)-(?:wal|shm|journal)$/iu;

// Only these separately approved public parser fixtures bypass the FLP block.
// Both the exact repository path and SHA-256 must match.
const approvedFlpFixtureHashes = new Map([
  // FL21 21.2.2.3914 sanitized owner-existing derivative approved 2026-12-19.
  [
    "fixtures/parser-corpus/FIX-FL21-3914.flp",
    "900bfdd3642073d657bd29e1f423ce0276f89e0419c0d8099c8f315a1c0b816b",
  ],
  // Installed-build controls approved on 2026-12-14 (#399).
  [
    "fixtures/parser-corpus/FB4922-B.flp",
    "45b7961b67ee00af762816ba649d5a6b96895f69c492edfd6b6d83a38372a7ff",
  ],
  [
    "fixtures/parser-corpus/FB4922-N.flp",
    "3b272586187541f9f7c6d87833b290f23c4f1a8eec239325925d247278b58e79",
  ],
  [
    "fixtures/parser-corpus/FB4922-S.flp",
    "c444573d8bb3481310727e813add46bd09a74038c8cdc79f5b7466c18ea81c7e",
  ],
  [
    "fixtures/parser-corpus/FB4922-T.flp",
    "b57601444a8826694256b4f2b23b1e7047dbd7189ca9878c225b7913ccbb1e9e",
  ],
  [
    "fixtures/parser-corpus/FB5530-B.flp",
    "b67a7df28d3e88f075204bc99793f3d0c6e70b1620ef14f0495950eaafc7cad8",
  ],
  [
    "fixtures/parser-corpus/FB5530-Mixer.flp",
    "cb0902bb8575320c19dcc90ac6c0f7832f8214dc975f2ae395dee447c7ee2d88",
  ],
  [
    "fixtures/parser-corpus/FB5530-N.flp",
    "77e0cee2964d823e75d7374386b9c22cfd1967dd055a1b17ee3cfdaa05b09b86",
  ],
  [
    "fixtures/parser-corpus/FB5530-Notes.flp",
    "494927a99b95c2bc9aad5e80a14b0d600731f64b83ecfceeac568f39d477f2db",
  ],
  [
    "fixtures/parser-corpus/FB5530-Plugin.flp",
    "65cf26d030893e9639082d6f468cb34b93ef8f84ba75b3486ff94f2e6f6ef59a",
  ],
  [
    "fixtures/parser-corpus/FB5530-S.flp",
    "34f6750b89f948e7b3e911717c272121748384d365be37a1dc68d0a011c2ff0c",
  ],
  [
    "fixtures/parser-corpus/FB5530-T.flp",
    "7c074d0ba669484c7a8e2c60d7a8ba3569ac5203454c958c255d264c636f6a54",
  ],
  // F46-F48: exact reorder/removal controls approved on 2026-11-16 (#417).
  [
    "fixtures/parser-corpus/FIX-FL2026-AUTO-REORDERED.flp",
    "d184654f1243dfbfedf643f00e561d79dafc15eb9a3f9e01a4c0a84a88f5c58d",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-AUTO-4POINT-ONLY.flp",
    "ed0f990f1b9ec31731c50111c84491bd1e4db4f2a8e8a3c4737de7381d1b9e14",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-AUTO-REMOVED.flp",
    "99411e15d5004a24e0566fb9562a748797df749e1ed146a3950a241f3c043c0b",
  ],
  // F43-F45: exact object/minimum-point examples approved on 2026-11-15 (#415).
  [
    "fixtures/parser-corpus/FIX-FL2026-AUTO-MOVED.flp",
    "10a12a7b942844b461eeebcae8295855910abe4c0d8c985132adef01ac087f29",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-AUTO-TWO-OBJECTS.flp",
    "7df2d97b49f1381ef56fa531aa8670206d6c62bcbddec5d7d9ea41a26b17447f",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-AUTO-1POINT.flp",
    "095db65915329afe4b9f94a5d65e73663d7b27e127177c846ee5da24c55dc442",
  ],
  // F39-F42: exact automation differentials approved on 2026-11-14 (#413).
  [
    "fixtures/parser-corpus/FIX-FL2026-AUTO-2POINT.flp",
    "4d8d08360702daa0620f55c309fbec671919b6160db36244d795add565b393d0",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-AUTO-4POINT.flp",
    "415d194563f9a01823483c91c9830e0162471b4a4cf14d1e17006cc524450a52",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-AUTO-REPEATED.flp",
    "3711c9052417a1f7866027256d75f428b00f25cbf2570e29afccd7416fd6197e",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-AUTO-UNPLACED.flp",
    "0af2da3f0dcc80c5380a7e75838ac905819a6504f7a6f55faa5939d92ec5e6b0",
  ],
  // F31-F38: exact eight-case pilot bytes approved on 2026-11-01 (#381).
  [
    "fixtures/parser-corpus/FIX-FL2026-NOTE-PITCH-CONFOUNDED.flp",
    "f72207679b7518a739d65163141bd470caa83ee25200bfe32d6290b898210cb6",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-NOTE-START-ONE-STEP.flp",
    "0d74ae39b6cc9e2ca23f87b1ce46806c523fff21667f28f98941dabf0057df4b",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-NOTE-LENGTH-ONE-STEP.flp",
    "57a48ce6ea21cb70e3ca99f57b292fe826df17c69c0d027ff62306b037ddcfbd",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-NOTE-VELOCITY-FULL.flp",
    "cd7c1c4f929ec32107dd2e97e165557f064692a0fcafe025075f57cbcdff34b8",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-NOTE-MELODY.flp",
    "d01540b83525332a8b89aaa7bd416e20200858bbf5f0547f16bcc5235e5c4fe3",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-NOTE-CHORD.flp",
    "cf5ab8853645b916ab806ff8c8a3592003733fee9e54482bb7625ae8cdc668bc",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-NOTE-DUPLICATE-ATTEMPT.flp",
    "464ea6830018f8e8f5c5f48df6823b66907c8bcbeaa993c3e038038770599c70",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-NOTE-CHANNEL-DELETED.flp",
    "e9984dc071cf5c9ee03a02c15632972a088863bf2bffdf3a1759aa8797805625",
  ],
  // F24-F30: exact saved-note candidates approved on 2026-10-31 (#366).
  [
    "fixtures/parser-corpus/FIX-FL2026-NOTE-BASELINE.flp",
    "92e718add58c185804f16131cc904717d0ec799f59152d82de341093275e81f7",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-NOTE-PITCH.flp",
    "5ad6cbc8c28f397f02d4416f45ee516bbca5cc8dee032e33fe4cd876e186e198",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-NOTE-POSITION.flp",
    "eebb2999708934f95c24f56f22a576b2c93455bfc174365c9b63e6197b92e37c",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-NOTE-DURATION.flp",
    "3657fa249c6403abe2260119b91cfea41ad4546ef7de6110187802db351c5711",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-NOTE-VELOCITY.flp",
    "d6bea7000b7956c293ce92204e53434cb27565cf97e042a91c8f972339f9919b",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-NOTE-CHANNEL-SECOND.flp",
    "e270a072e28dca060b96239ee9180d93154bfe59b3fc38f1cec03558161fa727",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-NOTE-CHANNEL-REORDERED.flp",
    "81a4f8e3c2942b3c3f5fdadf2b58cf0f38cd677f792d80598beb108843e8d071",
  ],
  [
    "fixtures/parser-corpus/FIX-BASE-MIN.flp",
    "d3caba4e6e1a2cd47074b7b6e0f115d9d896e6da2e95705baff0777ef06b30ae",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2024-A.flp",
    "02ed4f6fc4e3f471a7f0619ac31e64049eb34d9eaccc4b6bded15300b5644b72",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2024-B.flp",
    "347aedcb7cc503a3f166bca2fa8e6c03099fc18de958e70a9cd2834c73a9fed7",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2025-MIN.flp",
    "745f3cbb7ec095b8e03ab010ad6463c90e2c3616d4d671b868ef6fdbc9fe5fc5",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2025-MULTISAMPLER.flp",
    "2216b6d131360c0cafb20d2bee2ab82c0217e21303c3a1260c5c8f4a7cd42eeb",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-MIN.flp",
    "e0471d55032b7dfaa8bbcd496c487147149b9ce18e0b250882cc6f67f47480ee",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-SAMPLE.flp",
    "dc11a613e34f2ec4918addf1ec2562d6a2c75ebc8c322f56bcb42d280e607b39",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-PATTERNS.flp",
    "227b44e0a409e067f59d0e21da7c187537e242e45c48ad015e9396aadc005c2a",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-3XOSC.flp",
    "d4acf044b447ff578a59070c2020aeacf5a473de2ce97821e8d2dc25a5904ec5",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-MULTISAMPLER.flp",
    "d9f09c8f61293ce1ea95ee925af0bdb67b4978668cc273966e553cc6f2e5a71e",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-AUTOMATION.flp",
    "23b764e4220fc5e48ffbd4a99c602bda092c032ef35b9b2d5b785250b622cf7f",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-NOTES.flp",
    "be58afee914e10ab95f73f55405d8ea72f607430016a4264ecd1d5a488ef041f",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-NAMED-EMPTY.flp",
    "32cee5af3969d61c54f6bb6703fc1f3406be509d33a81e57b571d1c83cf7f78b",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-MIXER-DEFAULT.flp",
    "d66225e0b36a39ed27e2473d7ad51b410e1f2f6b5ec21009ebf8a011b86126c3",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-MIXER-NAMES.flp",
    "e33f61af1eb21c0f7081c2511c48bf2fe417ad2d5e0c8c76d67dba056eb1758c",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-MIXER-DUPLICATE.flp",
    "4a4992de859cc0e7718697d3b046ccf657865bbf9ecd925aefe03a0535c6ed2d",
  ],
  [
    "fixtures/parser-corpus/FIX-FL2026-MIXER-SPECIAL.flp",
    "557d081a935ea2fe71859d4166018577528fac2f762c55865ea2d3549c4d3046",
  ],
  [
    "fixtures/parser-corpus/FIX-RB-TRUNC.flp",
    "38837f28cf0723434b9a089decc617af8e0069e19b12bd8d6d4cee612e59a9cd",
  ],
  [
    "fixtures/parser-corpus/FIX-RB-UNKNOWN.flp",
    "06c5b2c4cc6c2f2b647cb40bb745d2c2f5d92293aa36daab6e05b62d0ab0e9f6",
  ],
  [
    "fixtures/parser-corpus/FIX-RB-MALFORM.flp",
    "561fd951e783bcb111980f33ee287a5da928ea2f3770d97fced01823deedbb45",
  ],
  [
    "fixtures/parser-corpus/FIX-RB-LIMIT.flp",
    "950fb8dbd33b090d5f78c9b3c635a4cc316a3aa36d4fd1d44913674addefa743",
  ],
]);

// These older saves use the documented FLP event framing. The 2026 fixtures
// have newer opaque events, so only their raw path scan can be applied here.
const inspectableFlpFixtures = new Set([
  "fixtures/parser-corpus/FIX-FL21-3914.flp",
  "fixtures/parser-corpus/FB4922-B.flp",
  "fixtures/parser-corpus/FB4922-N.flp",
  "fixtures/parser-corpus/FB4922-S.flp",
  "fixtures/parser-corpus/FB4922-T.flp",
  "fixtures/parser-corpus/FIX-BASE-MIN.flp",
  "fixtures/parser-corpus/FIX-FL2024-A.flp",
  "fixtures/parser-corpus/FIX-FL2024-B.flp",
  "fixtures/parser-corpus/FIX-FL2025-MIN.flp",
  "fixtures/parser-corpus/FIX-FL2025-MULTISAMPLER.flp",
]);

const nonPersonalHomeNames = new Set([
  "artist",
  "example",
  "person",
  "producer",
  "public",
]);

const secretPatterns = [
  {
    name: "private-key",
    pattern: /-----BEGIN (?:[A-Z0-9]+ )?PRIVATE KEY-----/gu,
  },
  {
    name: "github-token",
    pattern:
      /\b(?:gh[pousr]_[A-Za-z0-9]{30,}|github_pat_[A-Za-z0-9_]{40,})\b/gu,
  },
  {
    name: "npm-token",
    pattern: /\bnpm_[A-Za-z0-9]{30,}\b/gu,
  },
  {
    name: "aws-access-key",
    pattern: /\b(?:AKIA|ASIA)[A-Z0-9]{16}\b/gu,
  },
  {
    name: "google-api-key",
    pattern: /\bAIza[A-Za-z0-9_-]{35}\b/gu,
  },
  {
    name: "slack-token",
    pattern: /\bxox[baprs]-[A-Za-z0-9-]{20,}\b/gu,
  },
  {
    name: "assigned-secret",
    pattern:
      /\b(?:access[_-]?token|refresh[_-]?token|client[_-]?secret|api[_-]?key|password)\b\s*[=:]\s*["']?[A-Za-z0-9_./+=-]{20,}["']?/giu,
  },
];

const homePathPatterns = [
  /[A-Za-z]:[\\/]+(?:Users|Documents and Settings)[\\/]+([^\\/"'<>|:\r\n]+?)[\\/]+/giu,
  /\/(?:Users|home)\/([^/"'<>|:\r\n]+?)\//gu,
];

const lineAt = (text, index) => text.slice(0, index).split("\n").length;

export function inspectTrackedPath(path, sha256 = null) {
  const normalizedPath = path.replaceAll("\\", "/");
  const basename = normalizedPath.slice(normalizedPath.lastIndexOf("/") + 1);
  const extension = extname(basename).toLowerCase();
  const violations = [];

  if (extension === ".flp" && approvedFlpFixtureHashes.has(normalizedPath)) {
    if (
      sha256?.toLowerCase() !== approvedFlpFixtureHashes.get(normalizedPath)
    ) {
      violations.push({
        line: null,
        message: "approved fixture bytes differ from pinned SHA-256",
        path,
        rule: "fixture-hash-mismatch",
      });
    }
  } else if (blockedTrackedExtensions.has(extension)) {
    violations.push({
      line: null,
      message: `tracked private/generated ${extension} file`,
      path,
      rule: "blocked-extension",
    });
  }

  if (sqliteCompanionSuffix.test(basename)) {
    violations.push({
      line: null,
      message: "tracked private/generated SQLite companion file",
      path,
      rule: "sqlite-companion",
    });
  }

  if (basename.startsWith(".env") && basename !== ".env.example") {
    violations.push({
      line: null,
      message: "tracked environment file",
      path,
      rule: "environment-file",
    });
  }

  return violations;
}

export function inspectTrackedText(path, text) {
  const violations = [];
  // Frozen, owner-approved prose lists account, home, email and image checks
  // separated by slashes.
  // That phrase resembles a Unix home path. Admit only this exact text/hash,
  // leaving credential checks and all other path matches intact.
  const approvedObjectExpectationProse =
    path.replaceAll("\\", "/") ===
      "fixtures/parser-corpus/automation-object-expectations.json" &&
    createHash("sha256").update(text).digest("hex") ===
      "c206b82e18abdaf11aa8fbc32c3a695e603824bd0c69f4b84421f43f4bc6dfd7";

  for (const { name, pattern } of secretPatterns) {
    pattern.lastIndex = 0;
    for (const match of text.matchAll(pattern)) {
      violations.push({
        line: lineAt(text, match.index ?? 0),
        message: "high-confidence credential material",
        path,
        rule: name,
      });
    }
  }

  for (const pattern of homePathPatterns) {
    pattern.lastIndex = 0;
    for (const match of text.matchAll(pattern)) {
      if (
        approvedObjectExpectationProse &&
        match[0] === "/home/" + "email, RIFF/"
      )
        continue;
      const homeName = match[1]?.trim().toLowerCase();
      if (homeName && !nonPersonalHomeNames.has(homeName)) {
        violations.push({
          line: lineAt(text, match.index ?? 0),
          message: "non-synthetic personal home path",
          path,
          rule: "personal-home-path",
        });
      }
    }
  }

  return violations;
}

export function inspectApprovedFixtureBinary(path, bytes) {
  const normalizedPath = path.replaceAll("\\", "/");
  if (!approvedFlpFixtureHashes.has(normalizedPath)) return [];

  const violations = [];
  const report = (rule, message) =>
    violations.push({ line: null, message, path, rule });

  // Decode complete code units only. Node 24.20.0 on the validation host
  // crashes on an odd-length UTF-16 slice of the approved F29 save. Explicit
  // even ranges preserve both alignments and omit only an incomplete unit.
  const utf16 = (offset) => {
    const length = Math.max(0, bytes.length - offset);
    const end = offset + length - (length % 2);
    return length < 2 ? "" : bytes.toString("utf16le", offset, end);
  };
  // Search single-byte text and both UTF-16LE alignments in the binary stream.
  for (const text of [bytes.toString("latin1"), utf16(0), utf16(1)]) {
    const homePath = /[A-Za-z]:[\\/]+Users[\\/]+([^\\/\x00:]+)[\\/]+/giu;
    for (const match of text.matchAll(homePath)) {
      if (match[1].toLowerCase() !== "public") {
        report(
          "fixture-personal-home-path",
          "non-Public home path in fixture bytes",
        );
        break;
      }
    }
    if (violations.some(({ rule }) => rule === "fixture-personal-home-path"))
      break;
  }

  if (!inspectableFlpFixtures.has(normalizedPath)) return violations;
  const malformed = () =>
    report("fixture-event-framing", "fixture event stream is not bounded");
  if (
    bytes.length < 22 ||
    bytes.toString("ascii", 0, 4) !== "FLhd" ||
    bytes.toString("ascii", 14, 18) !== "FLdt" ||
    bytes.readUInt32LE(18) !== bytes.length - 22
  ) {
    malformed();
    return violations;
  }

  let cursor = 22;
  while (cursor < bytes.length) {
    const id = bytes[cursor++];
    let size = 0;
    if (id < 64) size = 1;
    else if (id < 128) size = 2;
    else if (id < 192) size = 4;
    else {
      let shift = 0;
      while (true) {
        if (cursor >= bytes.length || shift > 28) {
          malformed();
          return violations;
        }
        const octet = bytes[cursor++];
        size += (octet & 0x7f) * 2 ** shift;
        if (octet < 0x80) break;
        shift += 7;
      }
    }
    if (size > bytes.length - cursor) {
      malformed();
      return violations;
    }
    if (id === 200) {
      report(
        "fixture-registration-metadata",
        "registration event in fixture bytes",
      );
    }
    cursor += size;
  }
  return violations;
}

export function inspectRepositoryEntries(entries) {
  return entries
    .flatMap(({ path, text, sha256, bytes }) => [
      ...inspectTrackedPath(path, sha256),
      ...(text === null ? [] : inspectTrackedText(path, text)),
      ...(bytes ? inspectApprovedFixtureBinary(path, bytes) : []),
    ])
    .sort(
      (left, right) =>
        left.path.localeCompare(right.path) ||
        (left.line ?? 0) - (right.line ?? 0) ||
        left.rule.localeCompare(right.rule),
    );
}

export function formatPrivacyViolation(violation) {
  const sensitivePathRule = new Set([
    "blocked-extension",
    "sqlite-companion",
    "environment-file",
    "fixture-hash-mismatch",
  ]).has(violation.rule);
  const displayPath = sensitivePathRule
    ? `repository-path-sha256:${createHash("sha256")
        .update(violation.path)
        .digest("hex")
        .slice(0, 12)}`
    : violation.path;
  const location = violation.line
    ? `${displayPath}:${violation.line}`
    : displayPath;

  return `${location}: ${violation.message} [${violation.rule}]`;
}
