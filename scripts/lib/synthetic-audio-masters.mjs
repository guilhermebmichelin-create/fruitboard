// Deterministic synthetic audio fixtures for the Phase 7 streaming measurement.
//
// These generators are measurement tooling, not application code. They build
// bitstream-valid WAV PCM, MP3 (MPEG-1/2/2.5 Layer III, plus Layer II controls)
// and FLAC files without third-party binaries so the AU-2/AU-3 measurements are
// reproducible with the pinned Node runtime. No generated audio is committed.

import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";

export const MAX_RESPONSE_BYTES = 16 * 1024 * 1024;
export const PROBE_BYTES = 64 * 1024;
export const MAX_MEDIA_FILE_BYTES = 4 * 1024 * 1024 * 1024;

const TWO_PI = Math.PI * 2;

function writePcmSample(buffer, offset, format, bits, value) {
  if (format === "float") {
    buffer.writeFloatLE(value, offset);
    return;
  }
  const scaled = Math.round(value * (2 ** (bits - 1) - 1));
  if (bits === 8) {
    buffer.writeUInt8(
      Math.max(0, Math.min(255, 128 + Math.round(value * 127))),
      offset,
    );
  } else if (bits === 16) {
    buffer.writeInt16LE(scaled, offset);
  } else if (bits === 24) {
    buffer.writeIntLE(scaled, offset, 3);
  } else if (bits === 32) {
    buffer.writeInt32LE(scaled, offset);
  } else {
    throw new Error(`Unsupported PCM bit depth: ${bits}`);
  }
}

function renderPcm({ sampleRate, channels, bits, frames, format = "pcm" }) {
  const bytesPerSample = bits / 8;
  const buffer = Buffer.alloc(frames * channels * bytesPerSample);
  let offset = 0;
  for (let frame = 0; frame < frames; frame += 1) {
    const base = (TWO_PI * 440 * frame) / sampleRate;
    for (let channel = 0; channel < channels; channel += 1) {
      const value = 0.25 * Math.sin(base + (channel * Math.PI) / 3);
      writePcmSample(buffer, offset, format, bits, value);
      offset += bytesPerSample;
    }
  }
  return buffer;
}

export function renderWav(options = {}) {
  const {
    sampleRate = 44100,
    channels = 2,
    bits = 16,
    seconds = 1,
    format = "pcm",
    extensible = false,
    junkBytes = 0,
    fmtChunkBytes = 16,
    omitDataChunk = false,
    declaredDataBytes = null,
    actualDataBytes = null,
    riffSizeOverride = null,
  } = options;
  const frames = Math.round(sampleRate * seconds);
  const bytesPerSample = bits / 8;
  const pcm = omitDataChunk
    ? Buffer.alloc(0)
    : renderPcm({ sampleRate, channels, bits, frames, format });
  const dataSize = declaredDataBytes ?? pcm.length;
  const actualData =
    actualDataBytes === null ? pcm : pcm.subarray(0, actualDataBytes);
  const blockAlign = channels * bytesPerSample;
  const byteRate = sampleRate * blockAlign;
  const formatTag = extensible ? 0xfffe : format === "float" ? 3 : 1;

  const chunks = [];
  if (junkBytes > 0) {
    const junk = Buffer.alloc(8 + junkBytes + (junkBytes & 1));
    junk.write("JUNK", 0, "ascii");
    junk.writeUInt32LE(junkBytes, 4);
    chunks.push(junk);
  }

  const fmtPayloadSize = extensible ? 40 : Math.max(16, fmtChunkBytes);
  const fmt = Buffer.alloc(8 + fmtPayloadSize + (fmtPayloadSize & 1));
  fmt.write("fmt ", 0, "ascii");
  fmt.writeUInt32LE(fmtPayloadSize, 4);
  fmt.writeUInt16LE(formatTag, 8);
  fmt.writeUInt16LE(channels, 10);
  fmt.writeUInt32LE(sampleRate, 12);
  fmt.writeUInt32LE(byteRate, 16);
  fmt.writeUInt16LE(blockAlign, 20);
  fmt.writeUInt16LE(bits, 22);
  if (extensible) {
    fmt.writeUInt16LE(22, 24);
    fmt.writeUInt16LE(bits, 26);
    fmt.writeUInt32LE(0, 28);
    const pcmSubformat = Buffer.from([
      0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x80, 0x00, 0x00, 0xaa,
      0x00, 0x38, 0x9b, 0x71,
    ]);
    pcmSubformat.copy(fmt, 32);
  }
  chunks.push(fmt);

  if (!omitDataChunk) {
    const data = Buffer.alloc(8 + actualData.length + (actualData.length & 1));
    data.write("data", 0, "ascii");
    data.writeUInt32LE(dataSize, 4);
    actualData.copy(data, 8);
    chunks.push(data);
  }

  const body = Buffer.concat(chunks);
  const riff = Buffer.alloc(12);
  riff.write("RIFF", 0, "ascii");
  riff.writeUInt32LE(riffSizeOverride ?? body.length + 4, 4);
  riff.write("WAVE", 8, "ascii");
  return Buffer.concat([riff, body]);
}

const MP3_VERSION_BITS = { mpeg1: 0b11, mpeg2: 0b10, mpeg25: 0b00 };
const MP3_LAYER_BITS = { 1: 0b11, 2: 0b10, 3: 0b01 };
const MP3_SAMPLE_RATES = {
  mpeg1: [44100, 48000, 32000],
  mpeg2: [22050, 24000, 16000],
  mpeg25: [11025, 12000, 8000],
};
const MP3_L3_BITRATES_MPEG1 = [
  0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 0,
];
const MP3_L3_BITRATES_MPEG2 = [
  0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160, 0,
];
const MP3_L2_BITRATES_MPEG1 = [
  0, 32, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 384, 0,
];

function id3v2Tag(version, paddingBytes) {
  const size = Math.max(0, paddingBytes);
  const header = Buffer.alloc(10 + size);
  header.write("ID3", 0, "ascii");
  header[3] = version;
  header[4] = 0;
  header[5] = 0;
  header[6] = (size >> 21) & 0x7f;
  header[7] = (size >> 14) & 0x7f;
  header[8] = (size >> 7) & 0x7f;
  header[9] = size & 0x7f;
  return header;
}

export function renderMp3(options = {}) {
  const {
    version = "mpeg1",
    layer = 3,
    sampleRate = 44100,
    bitrateKbps = 320,
    channels = 2,
    seconds = 1,
    id3v2Version = null,
    id3PaddingBytes = 0,
    id3Only = false,
    truncateBytes = null,
  } = options;
  const sampleRates = MP3_SAMPLE_RATES[version];
  const sampleRateIndex = sampleRates.indexOf(sampleRate);
  if (sampleRateIndex < 0) {
    throw new Error(`Unsupported ${version} MP3 sample rate: ${sampleRate}`);
  }
  const bitrateTable =
    layer === 2
      ? MP3_L2_BITRATES_MPEG1
      : version === "mpeg1"
        ? MP3_L3_BITRATES_MPEG1
        : MP3_L3_BITRATES_MPEG2;
  const bitrateIndex = bitrateTable.indexOf(bitrateKbps);
  if (bitrateIndex <= 0 || bitrateIndex >= 15) {
    throw new Error(
      `Unsupported MP3 layer ${layer} ${version} bitrate: ${bitrateKbps}`,
    );
  }
  const samplesPerFrame =
    layer === 1 ? 384 : layer === 2 ? 1152 : version === "mpeg1" ? 1152 : 576;
  const frameBytes = Math.floor(
    ((samplesPerFrame / 8) * bitrateKbps * 1000) / sampleRate,
  );
  const frameCount = Math.ceil((seconds * sampleRate) / samplesPerFrame);
  const frames = Buffer.alloc(frameCount * frameBytes);
  const headerByte1 =
    0xe0 |
    (MP3_VERSION_BITS[version] << 3) |
    (MP3_LAYER_BITS[layer] << 1) |
    0x01;
  const headerByte2 = (bitrateIndex << 4) | (sampleRateIndex << 2);
  const headerByte3 = channels === 1 ? 0xc0 : 0x00;
  for (let frame = 0; frame < frameCount; frame += 1) {
    const offset = frame * frameBytes;
    frames[offset] = 0xff;
    frames[offset + 1] = headerByte1;
    frames[offset + 2] = headerByte2;
    frames[offset + 3] = headerByte3;
  }
  const audio =
    truncateBytes === null ? frames : frames.subarray(0, truncateBytes);
  if (id3v2Version === null) {
    return Buffer.from(audio);
  }
  const tag = id3v2Tag(id3v2Version, id3PaddingBytes);
  return id3Only ? tag : Buffer.concat([tag, audio]);
}

const FLAC_SAMPLE_RATE_CODES = new Map([
  [88200, 1],
  [176400, 2],
  [192000, 3],
  [8000, 4],
  [16000, 5],
  [22050, 6],
  [24000, 7],
  [32000, 8],
  [44100, 9],
  [48000, 10],
  [96000, 11],
]);
const FLAC_BLOCK_SIZE_CODES = new Map([
  [192, 1],
  [576, 2],
  [1152, 3],
  [2304, 4],
  [4608, 5],
  [256, 8],
  [512, 9],
  [1024, 10],
  [2048, 11],
  [4096, 12],
  [8192, 13],
  [16384, 14],
  [32768, 15],
]);
const FLAC_SAMPLE_SIZE_CODES = new Map([
  [8, 1],
  [12, 2],
  [16, 4],
  [20, 5],
  [24, 6],
  [32, 7],
]);

function crc8(bytes) {
  let crc = 0;
  for (const byte of bytes) {
    crc ^= byte;
    for (let bit = 0; bit < 8; bit += 1) {
      crc = crc & 0x80 ? ((crc << 1) ^ 0x07) & 0xff : (crc << 1) & 0xff;
    }
  }
  return crc;
}

function crc16(bytes) {
  let crc = 0;
  for (const byte of bytes) {
    crc ^= byte << 8;
    for (let bit = 0; bit < 8; bit += 1) {
      crc = crc & 0x8000 ? ((crc << 1) ^ 0x8005) & 0xffff : (crc << 1) & 0xffff;
    }
  }
  return crc;
}

function flacSampleRateCode(sampleRate) {
  if (FLAC_SAMPLE_RATE_CODES.has(sampleRate)) {
    return { code: FLAC_SAMPLE_RATE_CODES.get(sampleRate), extra: [] };
  }
  if (sampleRate > 0 && sampleRate <= 65535) {
    return { code: 13, extra: [(sampleRate >> 8) & 0xff, sampleRate & 0xff] };
  }
  if (sampleRate > 0 && sampleRate % 10 === 0 && sampleRate / 10 <= 65535) {
    const value = sampleRate / 10;
    return { code: 14, extra: [(value >> 8) & 0xff, value & 0xff] };
  }
  if (sampleRate > 0 && sampleRate % 1000 === 0 && sampleRate / 1000 <= 255) {
    return { code: 12, extra: [sampleRate / 1000] };
  }
  throw new Error(`Unsupported FLAC sample rate: ${sampleRate}`);
}

function encodeUtf8FrameNumber(value) {
  // Fixed-block FLAC frame numbers carry 7, 11, 16, 21, 26 or 31 bits.
  // Counting groups of six bits misses the narrower leading byte.
  if (!Number.isSafeInteger(value) || value < 0 || value > 0x7fffffff) {
    throw new RangeError("Invalid FLAC frame number");
  }
  if (value < 0x80) {
    return [value];
  }
  let width = 2;
  while (value >= 2 ** (5 * width + 1)) width++;
  const bytes = Array(width).fill(0);
  let remaining = value;
  for (let index = width - 1; index > 0; index--) {
    bytes[index] = 0x80 | (remaining % 64);
    remaining = Math.floor(remaining / 64);
  }
  const lead = [0, 0, 0xc0, 0xe0, 0xf0, 0xf8, 0xfc][width];
  bytes[0] = lead | remaining;
  return bytes;
}

export function renderFlac(options = {}) {
  const {
    sampleRate = 44100,
    channels = 2,
    bits = 16,
    seconds = 1,
    blockSize = 4096,
    bodyMode = "frames",
    streamInfoSampleRate = sampleRate,
    truncateBytes = null,
  } = options;
  const frames = Math.round(sampleRate * seconds);
  const bytesPerSample = bits / 8;
  const pcm = renderPcm({ sampleRate, channels, bits, frames, format: "pcm" });
  // FLAC 8-bit samples are signed; the WAV-style 8-bit generator is unsigned.
  if (bits === 8) {
    for (let index = 0; index < pcm.length; index += 1) {
      pcm[index] = (pcm[index] - 128) & 0xff;
    }
  }
  const md5 = createHash("md5").update(pcm).digest();
  const sampleRateInfo = flacSampleRateCode(sampleRate);
  const sampleSizeCode = FLAC_SAMPLE_SIZE_CODES.get(bits);
  if (sampleSizeCode === undefined) {
    throw new Error(`Unsupported FLAC bit depth: ${bits}`);
  }

  const frameBuffers = [];
  if (bodyMode === "frames") {
    const frameCount = Math.ceil(frames / blockSize);
    for (let frame = 0; frame < frameCount; frame += 1) {
      const startFrame = frame * blockSize;
      const count = Math.min(blockSize, frames - startFrame);
      const blockCode = FLAC_BLOCK_SIZE_CODES.get(count) ?? 7;
      const header = [
        0xff,
        0xf8,
        (blockCode << 4) | sampleRateInfo.code,
        ((channels - 1) << 4) | (sampleSizeCode << 1),
      ];
      header.push(...encodeUtf8FrameNumber(frame));
      if (blockCode === 7) {
        header.push(((count - 1) >> 8) & 0xff, (count - 1) & 0xff);
      } else if (blockCode === 6) {
        header.push((count - 1) & 0xff);
      }
      header.push(...sampleRateInfo.extra);
      const headerBuffer = Buffer.from(header);
      const headerCrc = crc8(headerBuffer);

      const subframeBytes = 1 + count * bytesPerSample;
      const body = Buffer.alloc(channels * subframeBytes);
      for (let channel = 0; channel < channels; channel += 1) {
        const channelOffset = channel * subframeBytes;
        body[channelOffset] = 0x02; // VERBATIM subframe, no wasted bits
        let writeOffset = channelOffset + 1;
        for (let sample = 0; sample < count; sample += 1) {
          const readOffset =
            ((startFrame + sample) * channels + channel) * bytesPerSample;
          if (bits === 8) {
            body.writeInt8(pcm.readInt8(readOffset), writeOffset);
          } else if (bits === 16) {
            body.writeInt16BE(pcm.readInt16LE(readOffset), writeOffset);
          } else if (bits === 24) {
            body.writeIntBE(pcm.readIntLE(readOffset, 3), writeOffset, 3);
          } else {
            body.writeInt32BE(pcm.readInt32LE(readOffset), writeOffset);
          }
          writeOffset += bytesPerSample;
        }
      }
      const prefix = Buffer.concat([
        headerBuffer,
        Buffer.from([headerCrc]),
        body,
      ]);
      const crc = crc16(prefix);
      frameBuffers.push(
        Buffer.concat([prefix, Buffer.from([crc >> 8, crc & 0xff])]),
      );
    }
  } else if (bodyMode === "garbage") {
    frameBuffers.push(Buffer.alloc(4096, 0xa5));
  }

  const minimumFrame = frameBuffers.length
    ? Math.min(...frameBuffers.map((buffer) => buffer.length))
    : 0;
  const maximumFrame = frameBuffers.length
    ? Math.max(...frameBuffers.map((buffer) => buffer.length))
    : 0;
  const blockSizes = [];
  if (bodyMode === "frames") {
    for (let start = 0; start < frames; start += blockSize) {
      blockSizes.push(Math.min(blockSize, frames - start));
    }
  }
  const minimumBlock = blockSizes.length ? Math.min(...blockSizes) : 0;
  const maximumBlock = blockSizes.length ? Math.max(...blockSizes) : 0;

  const streamInfo = Buffer.alloc(34);
  if (streamInfoSampleRate === 0) {
    streamInfo.writeUInt16BE(blockSize, 0);
    streamInfo.writeUInt16BE(blockSize, 2);
    streamInfo.writeUIntBE(minimumFrame, 4, 3);
    streamInfo.writeUIntBE(maximumFrame, 7, 3);
    const packed =
      (BigInt(channels - 1) << 41n) |
      (BigInt(bits - 1) << 36n) |
      BigInt(frames);
    streamInfo.writeUInt32BE(Number(packed >> 32n), 10);
    streamInfo.writeUInt32BE(Number(packed & 0xffffffffn), 14);
  } else {
    streamInfo.writeUInt16BE(minimumBlock, 0);
    streamInfo.writeUInt16BE(maximumBlock, 2);
    streamInfo.writeUIntBE(minimumFrame, 4, 3);
    streamInfo.writeUIntBE(maximumFrame, 7, 3);
    const packed =
      (BigInt(streamInfoSampleRate) << 44n) |
      (BigInt(channels - 1) << 41n) |
      (BigInt(bits - 1) << 36n) |
      BigInt(frames);
    streamInfo.writeUInt32BE(Number(packed >> 32n), 10);
    streamInfo.writeUInt32BE(Number(packed & 0xffffffffn), 14);
  }
  md5.copy(streamInfo, 18);

  const header = Buffer.from([0x66, 0x4c, 0x61, 0x43, 0x80, 0, 0, 34]);
  const file = Buffer.concat([header, streamInfo, ...frameBuffers]);
  return truncateBytes === null ? file : file.subarray(0, truncateBytes);
}

export const MASTER_FIXTURES = [
  {
    id: "wav16-44100-stereo-100s",
    filename: "wav16-44100-stereo-100s.wav",
    format: "wav",
    description:
      "16-bit/44.1 kHz stereo PCM WAV, 100 s, just over the 16 MiB response cap",
    options: { sampleRate: 44100, channels: 2, bits: 16, seconds: 100 },
  },
  {
    id: "wav24-48000-stereo-20s",
    filename: "wav24-48000-stereo-20s.wav",
    format: "wav",
    description:
      "24-bit/48 kHz stereo PCM WAV, 20 s, small master under the 16 MiB response cap",
    options: { sampleRate: 48000, channels: 2, bits: 24, seconds: 20 },
  },
  {
    id: "wav24-96000-stereo-60s",
    filename: "wav24-96000-stereo-60s.wav",
    format: "wav",
    description:
      "24-bit/96 kHz stereo hi-res PCM WAV, 60 s, about 34.6 MB (over two 16 MiB response caps)",
    options: { sampleRate: 96000, channels: 2, bits: 24, seconds: 60 },
  },
  {
    id: "mp3-320k-44100-stereo-180s",
    filename: "mp3-320k-44100-stereo-180s.mp3",
    format: "mp3",
    description:
      "320 kbps MPEG-1 Layer III 44.1 kHz stereo MP3, 180 s, under 16 MiB",
    options: {
      version: "mpeg1",
      layer: 3,
      sampleRate: 44100,
      bitrateKbps: 320,
      channels: 2,
      seconds: 180,
    },
  },
  {
    id: "mp3-320k-44100-stereo-450s",
    filename: "mp3-320k-44100-stereo-450s.mp3",
    format: "mp3",
    description:
      "320 kbps MPEG-1 Layer III 44.1 kHz stereo MP3, 450 s, over 16 MiB",
    options: {
      version: "mpeg1",
      layer: 3,
      sampleRate: 44100,
      bitrateKbps: 320,
      channels: 2,
      seconds: 450,
    },
  },
  {
    id: "mp3-128k-44100-stereo-120s",
    filename: "mp3-128k-44100-stereo-120s.mp3",
    format: "mp3",
    description:
      "128 kbps MPEG-1 Layer III 44.1 kHz stereo MP3, 120 s, small master",
    options: {
      version: "mpeg1",
      layer: 3,
      sampleRate: 44100,
      bitrateKbps: 128,
      channels: 2,
      seconds: 120,
    },
  },
  {
    id: "flac16-44100-stereo-100s",
    filename: "flac16-44100-stereo-100s.flac",
    format: "flac",
    description:
      "16-bit/44.1 kHz stereo FLAC (VERBATIM subframes), 100 s, just over 16 MiB",
    options: { sampleRate: 44100, channels: 2, bits: 16, seconds: 100 },
  },
  {
    id: "flac24-96000-stereo-30s",
    filename: "flac24-96000-stereo-30s.flac",
    format: "flac",
    description:
      "24-bit/96 kHz stereo hi-res FLAC (VERBATIM), 30 s, over 16 MiB",
    options: { sampleRate: 96000, channels: 2, bits: 24, seconds: 30 },
  },
  {
    id: "flac24-48000-stereo-20s",
    filename: "flac24-48000-stereo-20s.flac",
    format: "flac",
    description: "24-bit/48 kHz stereo FLAC (VERBATIM), 20 s, under 16 MiB",
    options: { sampleRate: 48000, channels: 2, bits: 24, seconds: 20 },
  },
];

export const DECODER_VARIANT_FIXTURES = [
  {
    id: "wav-8bit-22050-mono-pcm",
    filename: "wav-8bit-22050-mono-pcm.wav",
    format: "wav",
    description: "Valid PCM WAV: 8-bit, 22.05 kHz, mono",
    options: { sampleRate: 22050, channels: 1, bits: 8, seconds: 1 },
  },
  {
    id: "wav-16bit-44100-stereo-pcm",
    filename: "wav-16bit-44100-stereo-pcm.wav",
    format: "wav",
    description: "Valid PCM WAV: 16-bit, 44.1 kHz, stereo",
    options: { sampleRate: 44100, channels: 2, bits: 16, seconds: 1 },
  },
  {
    id: "wav-24bit-48000-stereo-pcm",
    filename: "wav-24bit-48000-stereo-pcm.wav",
    format: "wav",
    description: "Valid PCM WAV: 24-bit, 48 kHz, stereo",
    options: { sampleRate: 48000, channels: 2, bits: 24, seconds: 1 },
  },
  {
    id: "wav-32bit-48000-stereo-pcm",
    filename: "wav-32bit-48000-stereo-pcm.wav",
    format: "wav",
    description: "Valid 32-bit integer PCM WAV: 48 kHz, stereo",
    options: { sampleRate: 48000, channels: 2, bits: 32, seconds: 1 },
  },
  {
    id: "wav-16bit-8000-mono-pcm",
    filename: "wav-16bit-8000-mono-pcm.wav",
    format: "wav",
    description: "Valid PCM WAV: 16-bit, 8 kHz, mono",
    options: { sampleRate: 8000, channels: 1, bits: 16, seconds: 1 },
  },
  {
    id: "wav-16bit-192000-stereo-pcm",
    filename: "wav-16bit-192000-stereo-pcm.wav",
    format: "wav",
    description: "Valid PCM WAV: 16-bit, 192 kHz, stereo",
    options: { sampleRate: 192000, channels: 2, bits: 16, seconds: 0.5 },
  },
  {
    id: "wav-16bit-384000-stereo-pcm",
    filename: "wav-16bit-384000-stereo-pcm.wav",
    format: "wav",
    description:
      "Valid PCM WAV: 16-bit, 384 kHz, stereo (native cap allows <=768 kHz)",
    options: { sampleRate: 384000, channels: 2, bits: 16, seconds: 0.5 },
  },
  {
    id: "wav-16bit-768000-stereo-pcm",
    filename: "wav-16bit-768000-stereo-pcm.wav",
    format: "wav",
    description: "Valid PCM WAV at the native 768 kHz ceiling, stereo",
    options: { sampleRate: 768000, channels: 2, bits: 16, seconds: 0.25 },
  },
  {
    id: "wav-16bit-800000-mono-pcm",
    filename: "wav-16bit-800000-mono-pcm.wav",
    format: "wav",
    description:
      "PCM WAV above the native 768 kHz ceiling (native must reject)",
    options: { sampleRate: 800000, channels: 1, bits: 16, seconds: 0.25 },
  },
  {
    id: "wav-16bit-48000-6ch-pcm",
    filename: "wav-16bit-48000-6ch-pcm.wav",
    format: "wav",
    description: "Valid PCM WAV: 16-bit, 48 kHz, 6 channels",
    options: { sampleRate: 48000, channels: 6, bits: 16, seconds: 0.5 },
  },
  {
    id: "wav-16bit-48000-8ch-pcm",
    filename: "wav-16bit-48000-8ch-pcm.wav",
    format: "wav",
    description: "Valid PCM WAV: 16-bit, 48 kHz, 8 channels",
    options: { sampleRate: 48000, channels: 8, bits: 16, seconds: 0.5 },
  },
  {
    id: "wav-16bit-48000-16ch-pcm",
    filename: "wav-16bit-48000-16ch-pcm.wav",
    format: "wav",
    description: "Valid PCM WAV: 16-bit, 48 kHz, 16 channels",
    options: { sampleRate: 48000, channels: 16, bits: 16, seconds: 0.25 },
  },
  {
    id: "wav-16bit-48000-32ch-pcm",
    filename: "wav-16bit-48000-32ch-pcm.wav",
    format: "wav",
    description: "Valid PCM WAV: 16-bit, 48 kHz, 32 channels",
    options: { sampleRate: 48000, channels: 32, bits: 16, seconds: 0.25 },
  },
  {
    id: "wav-16bit-48000-33ch-pcm",
    filename: "wav-16bit-48000-33ch-pcm.wav",
    format: "wav",
    description: "Valid PCM WAV: 16-bit, 48 kHz, 33 channels",
    options: { sampleRate: 48000, channels: 33, bits: 16, seconds: 0.25 },
  },
  {
    id: "wav-16bit-48000-64ch-pcm",
    filename: "wav-16bit-48000-64ch-pcm.wav",
    format: "wav",
    description: "PCM WAV at the native 64-channel ceiling",
    options: { sampleRate: 48000, channels: 64, bits: 16, seconds: 0.25 },
  },
  {
    id: "wav-float32-48000-stereo",
    filename: "wav-float32-48000-stereo.wav",
    format: "wav",
    description:
      "IEEE float WAV (format tag 3): native sniff rejects, decoder may accept",
    options: {
      sampleRate: 48000,
      channels: 2,
      bits: 32,
      seconds: 1,
      format: "float",
    },
  },
  {
    id: "wav-extensible-pcm16-48000-stereo",
    filename: "wav-extensible-pcm16-48000-stereo.wav",
    format: "wav",
    description:
      "WAVE_FORMAT_EXTENSIBLE PCM16: native sniff rejects tag 0xFFFE, decoder may accept",
    options: {
      sampleRate: 48000,
      channels: 2,
      bits: 16,
      seconds: 1,
      extensible: true,
    },
  },
  {
    id: "wav-junk-70k-before-fmt",
    filename: "wav-junk-70k-before-fmt.wav",
    format: "wav",
    description:
      "Valid WAV with 70 kB JUNK chunk before fmt (fmt lies beyond the 64 KiB native probe)",
    options: {
      sampleRate: 44100,
      channels: 2,
      bits: 16,
      seconds: 0.25,
      junkBytes: 70000,
    },
  },
  {
    id: "wav-fmt-chunk-5000-bytes",
    filename: "wav-fmt-chunk-5000-bytes.wav",
    format: "wav",
    description:
      "PCM WAV with a 5000-byte fmt chunk (native rejects fmt >4096)",
    options: {
      sampleRate: 44100,
      channels: 2,
      bits: 16,
      seconds: 0.25,
      fmtChunkBytes: 5000,
    },
  },
  {
    id: "wav-no-data-chunk",
    filename: "wav-no-data-chunk.wav",
    format: "wav",
    description:
      "RIFF/WAVE with a valid fmt chunk but no data chunk (native sniff accepts)",
    options: {
      sampleRate: 44100,
      channels: 2,
      bits: 16,
      seconds: 0.25,
      omitDataChunk: true,
    },
  },
  {
    id: "wav-zero-length-data",
    filename: "wav-zero-length-data.wav",
    format: "wav",
    description:
      "Valid fmt chunk with a zero-length data chunk (native sniff accepts)",
    options: {
      sampleRate: 44100,
      channels: 2,
      bits: 16,
      seconds: 0.25,
      declaredDataBytes: 0,
      actualDataBytes: 0,
    },
  },
  {
    id: "wav-truncated-data",
    filename: "wav-truncated-data.wav",
    format: "wav",
    description:
      "fmt declares 100 kB data but only 128 data bytes exist (native sniff accepts)",
    options: {
      sampleRate: 44100,
      channels: 2,
      bits: 16,
      seconds: 1,
      declaredDataBytes: 100000,
      actualDataBytes: 128,
    },
  },
  {
    id: "mp3-mpeg1-l3-320k-44100-stereo",
    filename: "mp3-mpeg1-l3-320k-44100-stereo.mp3",
    format: "mp3",
    description: "Valid MPEG-1 Layer III, 320 kbps, 44.1 kHz, stereo",
    options: {
      version: "mpeg1",
      layer: 3,
      sampleRate: 44100,
      bitrateKbps: 320,
      channels: 2,
      seconds: 1,
    },
  },
  {
    id: "mp3-mpeg1-l3-128k-44100-mono",
    filename: "mp3-mpeg1-l3-128k-44100-mono.mp3",
    format: "mp3",
    description: "Valid MPEG-1 Layer III, 128 kbps, 44.1 kHz, mono",
    options: {
      version: "mpeg1",
      layer: 3,
      sampleRate: 44100,
      bitrateKbps: 128,
      channels: 1,
      seconds: 1,
    },
  },
  {
    id: "mp3-mpeg1-l3-128k-48000-stereo",
    filename: "mp3-mpeg1-l3-128k-48000-stereo.mp3",
    format: "mp3",
    description: "Valid MPEG-1 Layer III, 128 kbps, 48 kHz, stereo",
    options: {
      version: "mpeg1",
      layer: 3,
      sampleRate: 48000,
      bitrateKbps: 128,
      channels: 2,
      seconds: 1,
    },
  },
  {
    id: "mp3-mpeg1-l3-128k-32000-stereo",
    filename: "mp3-mpeg1-l3-128k-32000-stereo.mp3",
    format: "mp3",
    description: "Valid MPEG-1 Layer III, 128 kbps, 32 kHz, stereo",
    options: {
      version: "mpeg1",
      layer: 3,
      sampleRate: 32000,
      bitrateKbps: 128,
      channels: 2,
      seconds: 1,
    },
  },
  {
    id: "mp3-mpeg2-l3-64k-22050-stereo",
    filename: "mp3-mpeg2-l3-64k-22050-stereo.mp3",
    format: "mp3",
    description: "MPEG-2 Layer III, 64 kbps, 22.05 kHz, stereo",
    options: {
      version: "mpeg2",
      layer: 3,
      sampleRate: 22050,
      bitrateKbps: 64,
      channels: 2,
      seconds: 1,
    },
  },
  {
    id: "mp3-mpeg2-l3-64k-16000-mono",
    filename: "mp3-mpeg2-l3-64k-16000-mono.mp3",
    format: "mp3",
    description: "MPEG-2 Layer III, 64 kbps, 16 kHz, mono",
    options: {
      version: "mpeg2",
      layer: 3,
      sampleRate: 16000,
      bitrateKbps: 64,
      channels: 1,
      seconds: 1,
    },
  },
  {
    id: "mp3-mpeg25-l3-32k-11025-mono",
    filename: "mp3-mpeg25-l3-32k-11025-mono.mp3",
    format: "mp3",
    description: "MPEG-2.5 Layer III, 32 kbps, 11.025 kHz, mono",
    options: {
      version: "mpeg25",
      layer: 3,
      sampleRate: 11025,
      bitrateKbps: 32,
      channels: 1,
      seconds: 1,
    },
  },
  {
    id: "mp3-mpeg1-l3-128k-44100-id3v23-4k",
    filename: "mp3-mpeg1-l3-128k-44100-id3v23-4k.mp3",
    format: "mp3",
    description: "Valid MP3 with a 4 KiB ID3v2.3 padding tag",
    options: {
      version: "mpeg1",
      layer: 3,
      sampleRate: 44100,
      bitrateKbps: 128,
      channels: 2,
      seconds: 1,
      id3v2Version: 3,
      id3PaddingBytes: 4096,
    },
  },
  {
    id: "mp3-id3v23-only-no-frames",
    filename: "mp3-id3v23-only-no-frames.mp3",
    format: "mp3",
    description:
      "ID3v2.3 header plus padding and no audio frames (native sniff accepts ID3)",
    options: { id3v2Version: 3, id3PaddingBytes: 4096, id3Only: true },
  },
  {
    id: "mp3-mpeg1-l3-128k-44100-id3v23-128k-tag",
    filename: "mp3-mpeg1-l3-128k-44100-id3v23-128k-tag.mp3",
    format: "mp3",
    description: "Valid MP3 behind a 128 KiB ID3v2.3 padding tag",
    options: {
      version: "mpeg1",
      layer: 3,
      sampleRate: 44100,
      bitrateKbps: 128,
      channels: 2,
      seconds: 1,
      id3v2Version: 3,
      id3PaddingBytes: 131072,
    },
  },
  {
    id: "mp3-mpeg1-layer2-192k-44100-stereo",
    filename: "mp3-mpeg1-layer2-192k-44100-stereo.mp3",
    format: "mp3",
    description:
      "MPEG-1 Layer II (header accepted by native layer check; decoder support measured)",
    options: {
      version: "mpeg1",
      layer: 2,
      sampleRate: 44100,
      bitrateKbps: 192,
      channels: 2,
      seconds: 1,
    },
  },
  {
    id: "mp3-free-format-bitrate0",
    filename: "mp3-free-format-bitrate0.mp3",
    format: "mp3",
    description: "MP3 frame header with bitrate index 0 (native must reject)",
    options: {
      version: "mpeg1",
      layer: 3,
      sampleRate: 44100,
      bitrateKbps: 128,
      channels: 2,
      seconds: 0.5,
    },
  },
  {
    id: "mp3-truncated-frame",
    filename: "mp3-truncated-frame.mp3",
    format: "mp3",
    description:
      "MP3 truncated mid-frame after a valid frame header (native sniff accepts)",
    options: {
      version: "mpeg1",
      layer: 3,
      sampleRate: 44100,
      bitrateKbps: 128,
      channels: 2,
      seconds: 1,
      truncateBytes: 500,
    },
  },
  {
    id: "flac-16bit-44100-stereo",
    filename: "flac-16bit-44100-stereo.flac",
    format: "flac",
    description: "Valid FLAC: 16-bit, 44.1 kHz, stereo (VERBATIM)",
    options: { sampleRate: 44100, channels: 2, bits: 16, seconds: 1 },
  },
  {
    id: "flac-24bit-48000-stereo",
    filename: "flac-24bit-48000-stereo.flac",
    format: "flac",
    description: "Valid FLAC: 24-bit, 48 kHz, stereo (VERBATIM)",
    options: { sampleRate: 48000, channels: 2, bits: 24, seconds: 1 },
  },
  {
    id: "flac-24bit-96000-stereo",
    filename: "flac-24bit-96000-stereo.flac",
    format: "flac",
    description: "Valid FLAC: 24-bit, 96 kHz, stereo (VERBATIM)",
    options: { sampleRate: 96000, channels: 2, bits: 24, seconds: 0.5 },
  },
  {
    id: "flac-16bit-192000-stereo",
    filename: "flac-16bit-192000-stereo.flac",
    format: "flac",
    description: "Valid FLAC: 16-bit, 192 kHz, stereo",
    options: { sampleRate: 192000, channels: 2, bits: 16, seconds: 0.5 },
  },
  {
    id: "flac-16bit-384000-stereo",
    filename: "flac-16bit-384000-stereo.flac",
    format: "flac",
    description:
      "FLAC: 16-bit, 384 kHz, stereo (encoded with 16-bit tens-of-Hz rate code)",
    options: { sampleRate: 384000, channels: 2, bits: 16, seconds: 0.25 },
  },
  {
    id: "flac-32bit-48000-stereo",
    filename: "flac-32bit-48000-stereo.flac",
    format: "flac",
    description: "Valid FLAC: 32-bit, 48 kHz, stereo (VERBATIM)",
    options: { sampleRate: 48000, channels: 2, bits: 32, seconds: 0.5 },
  },
  {
    id: "flac-16bit-48000-8ch",
    filename: "flac-16bit-48000-8ch.flac",
    format: "flac",
    description: "Valid FLAC: 16-bit, 48 kHz, 8 channels (FLAC maximum)",
    options: { sampleRate: 48000, channels: 8, bits: 16, seconds: 0.5 },
  },
  {
    id: "flac-16bit-22050-mono",
    filename: "flac-16bit-22050-mono.flac",
    format: "flac",
    description: "Valid FLAC: 16-bit, 22.05 kHz, mono",
    options: { sampleRate: 22050, channels: 1, bits: 16, seconds: 1 },
  },
  {
    id: "flac-header-only-no-frames",
    filename: "flac-header-only-no-frames.flac",
    format: "flac",
    description:
      "FLAC signature + STREAMINFO only, no audio frames (native sniff accepts)",
    options: {
      sampleRate: 44100,
      channels: 2,
      bits: 16,
      seconds: 1,
      bodyMode: "none",
    },
  },
  {
    id: "flac-garbage-body",
    filename: "flac-garbage-body.flac",
    format: "flac",
    description:
      "FLAC signature + STREAMINFO followed by garbage bytes (native sniff accepts)",
    options: {
      sampleRate: 44100,
      channels: 2,
      bits: 16,
      seconds: 1,
      bodyMode: "garbage",
    },
  },
  {
    id: "flac-invalid-streaminfo-samplerate-0",
    filename: "flac-invalid-streaminfo-samplerate-0.flac",
    format: "flac",
    description:
      "FLAC signature + STREAMINFO with sample rate 0 (native sniff accepts)",
    options: {
      sampleRate: 44100,
      channels: 2,
      bits: 16,
      seconds: 1,
      streamInfoSampleRate: 0,
    },
  },
  {
    id: "flac-truncated-frame",
    filename: "flac-truncated-frame.flac",
    format: "flac",
    description: "Valid FLAC truncated mid-frame (native sniff accepts)",
    options: {
      sampleRate: 44100,
      channels: 2,
      bits: 16,
      seconds: 1,
      truncateBytes: 4096,
    },
  },
];

function uint32Le(buffer, offset) {
  return (
    (buffer[offset] |
      (buffer[offset + 1] << 8) |
      (buffer[offset + 2] << 16) |
      (buffer[offset + 3] << 24)) >>>
    0
  );
}

function sniffWav(prefix) {
  if (
    prefix.length < 12 ||
    prefix.toString("ascii", 0, 4) !== "RIFF" ||
    prefix.toString("ascii", 8, 12) !== "WAVE"
  ) {
    return false;
  }
  let position = 12;
  for (let chunk = 0; chunk < 64; chunk += 1) {
    if (position + 8 > prefix.length) {
      return false;
    }
    const chunkId = prefix.toString("ascii", position, position + 4);
    const chunkSize = uint32Le(prefix, position + 4);
    if (chunkId === "fmt ") {
      if (chunkSize < 16 || chunkSize > 4096 || position + 24 > prefix.length) {
        return false;
      }
      const fmt = position + 8;
      const audioFormat = prefix.readUInt16LE(fmt);
      const channels = prefix.readUInt16LE(fmt + 2);
      const sampleRate = prefix.readUInt32LE(fmt + 4);
      const byteRate = prefix.readUInt32LE(fmt + 8);
      const blockAlign = prefix.readUInt16LE(fmt + 12);
      const bitsPerSample = prefix.readUInt16LE(fmt + 14);
      if (
        audioFormat !== 1 ||
        channels < 1 ||
        channels > 64 ||
        sampleRate === 0 ||
        sampleRate > 768000 ||
        byteRate === 0 ||
        ![8, 16, 24, 32].includes(bitsPerSample)
      ) {
        return false;
      }
      return blockAlign === channels * (bitsPerSample / 8);
    }
    const next = position + 8 + chunkSize + (chunkSize & 1);
    if (next <= position || !Number.isSafeInteger(next)) {
      return false;
    }
    position = next;
  }
  return false;
}

function sniffMp3(prefix) {
  if (prefix.subarray(0, 3).toString("ascii") === "ID3") {
    return prefix.length >= 10 && prefix[3] >= 2 && prefix[3] <= 4;
  }
  if (prefix.length < 4) {
    return false;
  }
  const [, second, third] = prefix;
  if (prefix[0] !== 0xff || (second & 0xe0) !== 0xe0) {
    return false;
  }
  const versionBits = (second >> 3) & 0x3;
  const layerBits = (second >> 1) & 0x3;
  const bitrateIndex = (third >> 4) & 0xf;
  const sampleIndex = (third >> 2) & 0x3;
  return (
    versionBits !== 0b01 &&
    layerBits !== 0b00 &&
    bitrateIndex !== 0 &&
    bitrateIndex !== 0xf &&
    sampleIndex !== 0b11
  );
}

function sniffFlac(prefix) {
  return (
    prefix.length >= 8 &&
    prefix.toString("ascii", 0, 4) === "fLaC" &&
    (prefix[4] & 0x7f) === 0 &&
    ((prefix[5] << 16) | (prefix[6] << 8) | prefix[7]) === 34
  );
}

export function sniffContainer(prefix, format) {
  if (format === "wav") {
    return sniffWav(prefix);
  }
  if (format === "mp3") {
    return sniffMp3(prefix);
  }
  if (format === "flac") {
    return sniffFlac(prefix);
  }
  return false;
}

export function renderFixture(fixture) {
  if (fixture.id === "mp3-free-format-bitrate0") {
    // One valid-looking MPEG-1 Layer III frame header, then zeroed body, with
    // the bitrate-index nibble changed to 0 (free format).
    const base = renderMp3({
      version: "mpeg1",
      layer: 3,
      sampleRate: 44100,
      bitrateKbps: 128,
      channels: 2,
      seconds: 0.5,
    });
    const modified = Buffer.from(base);
    for (let offset = 0; offset + 4 <= modified.length; offset += 417) {
      modified[offset + 2] &= 0x0f;
    }
    return modified;
  }
  if (fixture.format === "wav") {
    return renderWav(fixture.options);
  }
  if (fixture.format === "mp3") {
    return renderMp3(fixture.options);
  }
  if (fixture.format === "flac") {
    return renderFlac(fixture.options);
  }
  throw new Error(`Unknown fixture format: ${fixture.format}`);
}

export function generateFixtures({ outDir, include = "all", log = () => {} }) {
  mkdirSync(outDir, { recursive: true });
  const definitions =
    include === "masters"
      ? MASTER_FIXTURES
      : include === "variants"
        ? DECODER_VARIANT_FIXTURES
        : [...MASTER_FIXTURES, ...DECODER_VARIANT_FIXTURES];
  const entries = [];
  for (const fixture of definitions) {
    const buffer = renderFixture(fixture);
    const path = join(outDir, fixture.filename);
    writeFileSync(path, buffer);
    const prefix = buffer.subarray(0, Math.min(PROBE_BYTES, buffer.length));
    const nativeAccepted = sniffContainer(prefix, fixture.format);
    const entry = {
      id: fixture.id,
      filename: fixture.filename,
      path,
      format: fixture.format,
      description: fixture.description,
      byteSize: buffer.length,
      sha256: createHash("sha256").update(buffer).digest("hex"),
      nativeProbe: {
        accepted: nativeAccepted,
        checkedBytes: prefix.length,
        mirrorOf:
          "apps/desktop/src-tauri/src/foundation/media_playback.rs sniff_* (source boundary 04d6a4c6)",
      },
    };
    entries.push(entry);
    log(
      `${fixture.id}: ${buffer.length} bytes, nativeProbe=${nativeAccepted ? "accept" : "reject"}`,
    );
  }
  return entries;
}

export function hashFile(path) {
  return createHash("sha256").update(readFileSync(path)).digest("hex");
}

export function fixtureFileSize(path) {
  return statSync(path).size;
}
