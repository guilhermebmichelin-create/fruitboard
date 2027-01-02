import assert from "node:assert/strict";
import test from "node:test";
import { renderFlac } from "../scripts/lib/synthetic-audio-masters.mjs";

test("synthetic FLAC fixed-block frame numbers use the required UTF-8 widths", () => {
  // Small blocks reach large frame numbers with only about 2 MiB of PCM.
  const blockSize = 16;
  const sampleRate = 8000;
  const frameCount = 65537;
  const flac = renderFlac({
    blockSize,
    channels: 1,
    bits: 16,
    sampleRate,
    seconds: (frameCount * blockSize) / sampleRate,
  });
  const expected = new Map([
    [0, [0x00]],
    [127, [0x7f]],
    [128, [0xc2, 0x80]],
    [2047, [0xdf, 0xbf]],
    [2048, [0xe0, 0xa0, 0x80]],
    [65535, [0xef, 0xbf, 0xbf]],
    [65536, [0xf0, 0x90, 0x80, 0x80]],
  ]);

  // The generator writes only STREAMINFO before the audio frames. Each
  // frame has a four-byte header, a UTF-8 number, two block-size bytes,
  // CRC-8, a verbatim subframe header, 16-bit samples and CRC-16.
  let offset = 42;
  for (let frame = 0; frame < frameCount; frame++) {
    const width = frame < 128 ? 1 : frame < 2048 ? 2 : frame < 65536 ? 3 : 4;
    if (expected.has(frame)) {
      assert.deepEqual([...flac.subarray(offset, offset + 2)], [0xff, 0xf8]);
      assert.deepEqual(
        [...flac.subarray(offset + 4, offset + 4 + width)],
        expected.get(frame),
        `frame ${frame}`,
      );
    }
    offset += 4 + width + 2 + 1 + 1 + blockSize * 2 + 2;
  }
  assert.equal(offset, flac.length);
});
