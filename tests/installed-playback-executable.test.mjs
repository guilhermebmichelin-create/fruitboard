import assert from "node:assert/strict";
import test from "node:test";
import { isInstalledNsisBuild } from "../scripts/lib/installed-playback-executable.mjs";

test("the installed executable may differ only in the exact Tauri NSIS marker", () => {
  const sample = (kind) =>
    Buffer.from("MZ\x00__TAURI_BUNDLE_TYPE_VAR_" + kind + "\x00tail");
  const before = sample("UNK");
  const after = sample("NSS");
  assert.ok(isInstalledNsisBuild(before, after));
  for (const other of [
    sample("MSI"),
    before,
    after.subarray(0, -1),
    Buffer.alloc(0),
  ]) {
    assert.equal(isInstalledNsisBuild(before, other), false);
  }
  for (const position of [0, 5, after.length - 1]) {
    const changed = Buffer.from(after);
    changed[position] ^= 1;
    assert.equal(isInstalledNsisBuild(before, changed), false);
  }
  assert.equal(
    isInstalledNsisBuild(Buffer.from("UNK"), Buffer.from("NSS")),
    false,
  );
  assert.equal(
    isInstalledNsisBuild(
      Buffer.concat([before, before]),
      Buffer.concat([after, before]),
    ),
    false,
  );
  assert.deepEqual(before, sample("UNK"));
  assert.deepEqual(after, sample("NSS"));
});
