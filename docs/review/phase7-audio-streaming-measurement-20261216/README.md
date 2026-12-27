# Phase 7 audio streaming measurement - 2026-12-16

Status: **Measured; measurement record only. No application source, acceptance
wording, or numeric budget is changed.** This record supplies the
representative synthetic-master measurements requested for AU-3 after the
owner accepted the one-global-stream and bounded single-range principles on
2026-12-16; final numeric limits remain an owner decision.

**Later owner decision (2026-12-26 11:36 BRT):** Gui reaffirmed the existing
AU-3 streaming policy and A5 numeric limits without changing any value. This
supersedes the pending-limit wording below; the measurements and their scope
remain the historical 2026-12-16 record. See
[owner-decisions-20261226](../owner-decisions-20261226.md).

Related sources: [owner open questions - audio exports, playback and media
(AU-2/AU-3)](../owner-open-questions-20261215.md), [Phase 7 media threat
model](../phase7-media-threat-model/README.md) (accepted 2026-12-15, amendments
A1-A8), [safe local media protocol (#506)](../phase7-media-protocol-506/README.md)
and its [native authority review](../phase7-media-protocol-506/authority-review.md),
[SECURITY audio decoding](../../../SECURITY.md#audio-and-artwork-decoding),
the source implementation at
[`apps/desktop/src-tauri/src/foundation/media_playback.rs`](../../../apps/desktop/src-tauri/src/foundation/media_playback.rs),
and the new measurement scripts
[`scripts/measure-phase7-audio-streaming.mjs`](../../../scripts/measure-phase7-audio-streaming.mjs),
[`scripts/lib/synthetic-audio-masters.mjs`](../../../scripts/lib/synthetic-audio-masters.mjs)
and
[`scripts/generate-synthetic-audio-masters.mjs`](../../../scripts/generate-synthetic-audio-masters.mjs).

Plain summary: Fruitboard's native media gate allows one playing file at a
time and serves it in bounded single-range pieces of at most 16 MiB. We made
representative synthetic WAV, MP3 and FLAC files, served them through a local
harness that mirrors that gate, and drove an installed Chromium/Edge engine to
see what the browser actually asks for and can decode. The browser requests
single ranges, handles the 16 MiB clamp while seeking, and stays well below
the four-request concurrency cap in this measurement - but the browser decoder
also accepts or rejects variants on its own terms, can keep playing bytes it
already buffered after the native ticket is revoked, and cannot be used to
enforce Fruitboard's format, integrity, memory, or revocation rules.

## 1. Result summary

| Item | Recorded value |
| --- | --- |
| Source boundary | `04d6a4c635d5620c72f66703970baeb95d8d6cd5` (current `main`; application source unchanged in this measurement PR) |
| Measurement tooling | Synthetic generator plus local loopback HTTP harness mirroring the #506 `serve` core; not the native Tauri protocol handler; no application code changed |
| Browser engine measured | Microsoft Edge `159.0.4402.55` headless over CDP (`HeadlessChrome/159.0.0.0 ... Edg/159.0.0.0`), same Chromium/Edge 159 engine line as the installed WebView2 runtime `159.0.4402.55` (runtime directory also contains `158.0.4370.61`) |
| Fixtures | 56 generated files, 136,497,113 bytes total: 9 representative masters and 47 decoder-limit variants; no synthetic audio committed to Git |
| Fixture manifest SHA-256 | `fd87a90b07f1cfcd47476c101afdefa5ec88337eddfaa4f0ba073a04a9f12a52` |
| Raw report SHA-256 | `94782b5e40967ffc729101058c3682e90f47b0cfc32a06453df03d56380e023d` |
| Native contract mirrored | 1 global session, 16 MiB response cap, single-range parser, 4 in-flight request cap, 10 min session TTL, 64 KiB probe, 4 GiB file-size cap, fixed error bodies |
| Representative master sizes | 1.83-32.96 MiB; 5 of 9 exceed the 16 MiB response cap |
| Initial playback | 1 request per master, always `Range: bytes=0-` -> `206`; files over the cap returned exactly 16,777,216 bytes; files at or under the cap returned the whole file; time to `playing` 16.9-315.6 ms (first master was a cold-start 315.6 ms; warm masters were 16.9-26.4 ms) |
| Short steady window | 0 additional requests and 0 bytes for all 9 masters during the 800 ms window after `playing` |
| Seeks | 27/27 seeks succeeded (`seeked` event 0.7-29.9 ms; target + 0.15 s reached in 204.5-260.4 ms); 29 range requests total; 10 seeks were served from browser cache with 0 requests; clamped 16 MiB mid-file responses were handled correctly |
| Streaming request shape | All 38 streaming requests were single-range `bytes=N-`, all `206`, all responses <= 16,777,216 bytes, no multi-range, no browser 416/404 during normal playback; 233,979,954 response bytes total across play and seeks |
| Concurrency | Peak in-flight protocol requests 1 across all 151 logged requests (native cap 4 never approached; no 429) |
| Single global session | Revoking/replacing the ticket blocks the next old-token request with fixed `404` (19-byte body); an expired ticket gets fixed `410` (19-byte body); already-buffered audio kept playing with 0 requests (observed 0.814 s and 0.410 s windows), and browser cache served old-URL metadata/bytes to a fresh element without a network request |
| Decoder matrix | 47 variants: 41 native-probe accepted, 35 decoded by `decodeAudioData`; 10 native-accepted variants fail browser decoding; 4 native-rejected WAV variants are decoded by the browser (native is stricter); WAV 32 channels pass / 33 fail (native allows 64); MP3 Layer III passes, Layer II fails; malformed or truncated containers pass native probing and then fail or silently truncate/end in the browser |

## 2. Method and exact evidence

### 2.1 Fixture synthesis

`scripts/lib/synthetic-audio-masters.mjs` generates all fixtures without
third-party audio binaries, using the pinned Node `v24.20.0`:

- WAV: valid RIFF/WAVE PCM (`format` tag 1) sine-wave masters and variants at
  8/16/24/32-bit, mono/stereo/6/8/16/32/33/64 channels and tested sample rates;
  WAV controls add IEEE float tag 3, WAVE_FORMAT_EXTENSIBLE PCM16, a 70 kB
  JUNK chunk before `fmt`, a 5000-byte `fmt` chunk, omitted `data`, zero-length
  `data` and truncated `data`.
- MP3: valid MPEG-1/2/2.5 Layer III frames with exact bitrate/frame sizes and
  duration; side information is zero (valid silent frames). ID3v2.3 controls,
  a Layer II control, a free-format bitrate-index-0 control and a truncated
  frame control are also generated. MP3 audio content is silence, so these
  fixtures stress container/range/decoder behavior rather than audible
  synthesis.
- FLAC: valid FLAC STREAMINFO plus VERBATIM subframe frames (CRC-8 header,
  CRC-16 frame footer, matching MD5) with explicit frame sample-rate codes.
  VERBATIM means FLAC file sizes are PCM-scale and larger than typical
  compressed FLAC masters of the same duration. Controls include header only,
  garbage body, STREAMINFO sample rate 0 and a mid-frame truncation.

The standalone generator shares the fixture library with the measurement script
and produces the same retained fixture set:

```powershell
node scripts/generate-synthetic-audio-masters.mjs --out <evidence-root>/fixtures --include all
```

### 2.2 Harness contract and verification

The local harness serves media from a second loopback origin with the #506
response headers (`Content-Type`, `Content-Length`, `Accept-Ranges: bytes`,
`Cache-Control: no-store`, `X-Content-Type-Options: nosniff`, exact
`Content-Range`, CORS echo only for the page origin) and mirrors the constants
in `media_playback.rs` at the measured source boundary:

| Native contract | Harness/measured behavior |
| --- | --- |
| One active global session; minting replaces prior | Old token request -> fixed 404 (`Media unavailable.\n`, 19 bytes); new token serves normally |
| Session TTL 600,000 ms | Expiry reaction separately exercised with a 1,200 ms harness TTL -> fixed 410 (19 bytes); native 10 min TTL was not waited |
| Response cap 16,777,216 bytes | Open-ended/no-range/oversized ranges clamped to <= 16 MiB with correct `Content-Range`; self-check confirmed exact boundaries |
| Single range only | Harness parser mirrors RFC 9110 single-range rules; multi-range, `start >= size`, invalid ranges -> 416 with `Content-Range: bytes */<size>` and 33-byte body |
| 4 concurrent protocol requests | Peak measured in-flight was 1 across all browser traffic; cap was not approached |
| Bounded probe 64 KiB and file cap 4 GiB | `nativeProbe.accepted` in the manifest mirrors `sniff_wav`/`sniff_mp3`/`sniff_flac` over the first min(64 KiB, size) bytes; all fixtures are below 4 GiB |
| Fixed errors/HEAD/method policy | `404` body 19 bytes, `410` body 19 bytes, `416` body 33 bytes with size, `405` with `Allow: GET, HEAD`; HEAD returns identical headers and empty body |

The 11-case harness self-check (on the 34,560,044-byte WAV master) passed
exactly:

| Case | Method | Request Range | Status | Content-Range | Content-Length | Body bytes | Allow |
| --- | --- | --- | ---: | --- | ---: | ---: | --- |
| HEAD no range | HEAD | `-` | 206 | `bytes 0-16777215/34560044` | 16777216 | 0 | - |
| GET no range | GET | `-` | 206 | `bytes 0-16777215/34560044` | 16777216 | 16777216 | - |
| GET bytes=0- | GET | `bytes=0-` | 206 | `bytes 0-16777215/34560044` | 16777216 | 16777216 | - |
| GET bytes=0-0 | GET | `bytes=0-0` | 206 | `bytes 0-0/34560044` | 1 | 1 | - |
| GET bytes=-100 | GET | `bytes=-100` | 206 | `bytes 34559944-34560043/34560044` | 100 | 100 | - |
| GET bytes beyond first cap | GET | `bytes=16778240-` | 206 | `bytes 16778240-33555455/34560044` | 16777216 | 16777216 | - |
| GET end clamped to EOF then cap | GET | `bytes=0-999999999999` | 206 | `bytes 0-16777215/34560044` | 16777216 | 16777216 | - |
| GET invalid multi-range | GET | `bytes=0-1,3-4` | 416 | `bytes */34560044` | 33 | 33 | - |
| GET invalid start >= size | GET | `bytes=34560044-` | 416 | `bytes */34560044` | 33 | 33 | - |
| GET bad token | GET | `-` | 404 | `-` | 19 | 19 | - |
| POST method | POST | `-` | 405 | `-` | 19 | 19 | GET, HEAD |

The harness is a local HTTP mirror of the native `serve` logic, not the Tauri
custom-scheme handler itself. The browser measurement therefore characterizes
the Chromium/Edge 159 media stack and the documented range/resource contract;
installed Tauri/WebView2 end-to-end evidence remains owned by the Phase 7 exit
gate.

### 2.3 Host, browser and storage profile

| Field | Observed value |
| --- | --- |
| Host | Windows 11 Home Single Language, version 10.0.26300, x64 |
| CPU / RAM | Intel Core i7-10750H, 6 cores / 12 logical processors; 17,041,244,160 bytes total memory |
| Node | `v24.20.0` (pinned repository runtime) |
| Browser | Edge `159.0.4402.55` (`msedge.exe`) headless: `--headless=new --mute-audio --autoplay-policy=no-user-gesture-required` |
| Storage preflight | Read-only preflight passed with 30.00 GiB reserve: 30.17 GiB available, 0.15 GiB estimated output, 30.02 GiB predicted remaining |
| Disk after run | 30.05 GiB free on C: after retaining all fixtures and raw evidence |
| Cache ownership | No Cargo build was run; the preflight cache path was an empty task-owned temporary directory outside the evidence tree |
| Raw evidence location | Retained outside Git under the local evidence root recorded in the task handoff (`phase7-audio-streaming-20261216`); manifest and report are the retained hashed artifacts |

Script hashes for this record:

| File | SHA-256 |
| --- | --- |
| `scripts/lib/synthetic-audio-masters.mjs` | `fa46144836e773728efa875631c20dcb4a86862188447e5e5dbfd8fc411e25ce` |
| `scripts/generate-synthetic-audio-masters.mjs` | `89c0714fcc94fb1b178183dadc211738b8e0fe609f434eb8b9c567f865e21915` |
| `scripts/measure-phase7-audio-streaming.mjs` | `3d730b8884b96c2e01f80ff7dbaf6f2d86e9389fd5c025349118ab1847685da9` |

### 2.4 Measurement command

The final retained report was produced by:

```powershell
node scripts/measure-phase7-audio-streaming.mjs --evidence <evidence-root> --reuse-fixtures
```

The first run used the same command without `--reuse-fixtures`, generating the
fixtures and then measuring; the final run reused the identical manifest while
re-running all browser scenarios. The script writes
`<evidence-root>/report.json` and logs every request with phase, range header,
status, headers of interest, byte counts, timing, and in-flight count.

## 3. Representative synthetic masters

| Fixture | Format / characteristics | Bytes | MiB | SHA-256 |
| --- | --- | ---: | ---: | --- |
| `wav16-44100-stereo-100s.wav` | WAV: 16-bit/44.1 kHz stereo PCM WAV, 100 s, just over the 16 MiB response cap | 17640044 | 16.82 | `b170238fd7ca6a1775e2db2b9592507cdfd400f75358e857ada669a00094b451` |
| `wav24-48000-stereo-20s.wav` | WAV: 24-bit/48 kHz stereo PCM WAV, 20 s, small master under the 16 MiB response cap | 5760044 | 5.49 | `65a41379e276b195de67f652a301461e5b00543f393fced31a9d604872ed43c4` |
| `wav24-96000-stereo-60s.wav` | WAV: 24-bit/96 kHz stereo hi-res PCM WAV, 60 s, about 34.6 MB (over two 16 MiB response caps) | 34560044 | 32.96 | `761cab212b8f19f0cc01ec0b6ab601d439bd66ddcf4e3404c16911c9e92149c4` |
| `mp3-320k-44100-stereo-180s.mp3` | MP3: 320 kbps MPEG-1 Layer III 44.1 kHz stereo MP3, 180 s, under 16 MiB | 7194204 | 6.86 | `d0fbdd8b725b2b7c759e7410cf2cc3dc6830d0809a9e746af515ef8e3bd3957e` |
| `mp3-320k-44100-stereo-450s.mp3` | MP3: 320 kbps MPEG-1 Layer III 44.1 kHz stereo MP3, 450 s, over 16 MiB | 17984988 | 17.15 | `2887a498988d4651ff98191d296ef249842e9be0601eb0c59a9b84a381bbdb4e` |
| `mp3-128k-44100-stereo-120s.mp3` | MP3: 128 kbps MPEG-1 Layer III 44.1 kHz stereo MP3, 120 s, small master | 1915698 | 1.83 | `48feffd8edcfbeba9cd55b34a24d355d5c4f5f293e8801ce01fa23d69d8c25ad` |
| `flac16-44100-stereo-100s.flac` | FLAC: 16-bit/44.1 kHz stereo FLAC (VERBATIM subframes), 100 s, just over 16 MiB | 17651763 | 16.83 | `19a4d9622631fae5abbf3bb73902e2c89119f45b5b49b497895dda7a82436ce9` |
| `flac24-96000-stereo-30s.flac` | FLAC: 24-bit/96 kHz stereo hi-res FLAC (VERBATIM), 30 s, over 16 MiB | 17287658 | 16.49 | `a5ac7473873ea06099bb6deba9bd506d1bb5518fc2ebe8c8178a444f8f685cb5` |
| `flac24-48000-stereo-20s.flac` | FLAC: 24-bit/48 kHz stereo FLAC (VERBATIM), 20 s, under 16 MiB | 5762501 | 5.50 | `83a18051b1c868af2c05f6b4735aa6bd8709e5d42de9afdddc69009b2d1798c6` |

## 4. Streaming behavior measurements

### 4.1 Initial playback and the 800 ms steady window

| Fixture | Size MiB | Time to playing (ms) | Play requests | Range sent | Status | Content-Range returned | Bytes returned | 800 ms steady requests / bytes | Error |
| --- | ---: | ---: | ---: | --- | ---: | --- | ---: | --- | --- |
| `wav16-44100-stereo-100s` | 16.82 | 315.6 | 1 | `bytes=0-` | 206 | `bytes 0-16777215/17640044` | 16777216 | 0 / 0 | none |
| `wav24-48000-stereo-20s` | 5.49 | 16.9 | 1 | `bytes=0-` | 206 | `bytes 0-5760043/5760044` | 5760044 | 0 / 0 | none |
| `wav24-96000-stereo-60s` | 32.96 | 24.5 | 1 | `bytes=0-` | 206 | `bytes 0-16777215/34560044` | 16777216 | 0 / 0 | none |
| `mp3-320k-44100-stereo-180s` | 6.86 | 20.4 | 1 | `bytes=0-` | 206 | `bytes 0-7194203/7194204` | 7194204 | 0 / 0 | none |
| `mp3-320k-44100-stereo-450s` | 17.15 | 18.5 | 1 | `bytes=0-` | 206 | `bytes 0-16777215/17984988` | 16777216 | 0 / 0 | none |
| `mp3-128k-44100-stereo-120s` | 1.83 | 17.1 | 1 | `bytes=0-` | 206 | `bytes 0-1915697/1915698` | 1915698 | 0 / 0 | none |
| `flac16-44100-stereo-100s` | 16.83 | 20.7 | 1 | `bytes=0-` | 206 | `bytes 0-16777215/17651763` | 16777216 | 0 / 0 | none |
| `flac24-96000-stereo-30s` | 16.49 | 26.4 | 1 | `bytes=0-` | 206 | `bytes 0-16777215/17287658` | 16777216 | 0 / 0 | none |
| `flac24-48000-stereo-20s` | 5.50 | 20.4 | 1 | `bytes=0-` | 206 | `bytes 0-5762500/5762501` | 5762501 | 0 / 0 | none |

Observations:

- The browser media element always sent an open-ended single range
  `Range: bytes=0-` on `play()`, not a no-Range request. The harness therefore
  answered `206` in every initial playback.
- For the five masters larger than 16,777,216 bytes, the first response was
  exactly 16,777,216 bytes with `Content-Range: bytes 0-16777215/<size>`:
  wav16-44.1k, wav24-96k, mp3-320k-450s, flac16-44.1k and flac24-96k. No
  further request arrived during the next 800 ms of playback.
- For the four masters at or under 16 MiB, one response delivered the complete
  file (e.g. 7,194,204 bytes for the 180 s MP3, 5,762,501 bytes for the 20 s
  FLAC). One response can therefore contain a whole file under 16 MiB; the
  16 MiB cap is a per-response bound, not a whole-file delivery prohibition.
- All nine initial playbacks reached `playing` with no media error. The first
  master (`wav16-44100-stereo-100s`) was the first browser media pipeline use
  in the run and measured 315.6 ms; the remaining eight measured 16.9-26.4 ms.

### 4.2 Bounded single-range seeks

| Fixture | Seek | Target (s) | Requests | Bytes returned | seeked (ms) | resumed (ms) | currentTime after (s) | Error | Request ranges / responses |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |
| `wav16-44100-stereo-100s` | mid | 50 | 1 | 8825452 | 11.8 | 218.6 | 50.153 | none | `bytes=8814592-` -> 206 [`bytes 8814592-17640043/17640044`] 8825452 B |
| `wav16-44100-stereo-100s` | near-end | 98.5 | 1 | 273004 | 5.4 | 236 | 98.67 | none | `bytes=17367040-` -> 206 [`bytes 17367040-17640043/17640044`] 273004 B |
| `wav16-44100-stereo-100s` | back-quarter | 25 | 1 | 13249132 | 12.2 | 243.1 | 25.178 | none | `bytes=4390912-` -> 206 [`bytes 4390912-17640043/17640044`] 13249132 B |
| `wav24-48000-stereo-20s` | mid | 10 | 0 | 0 | 0.8 | 230.8 | 10.173 | none | served from browser cache |
| `wav24-48000-stereo-20s` | near-end | 18.5 | 1 | 451628 | 4.4 | 236.3 | 18.67 | none | `bytes=5308416-` -> 206 [`bytes 5308416-5760043/5760044`] 451628 B |
| `wav24-48000-stereo-20s` | back-quarter | 5 | 0 | 0 | 0.7 | 230 | 5.161 | none | served from browser cache |
| `wav24-96000-stereo-60s` | mid | 30 | 1 | 16777216 | 15.9 | 221.9 | 30.156 | none | `bytes=17268736-` -> 206 [`bytes 17268736-34045951/34560044`] 16777216 B |
| `wav24-96000-stereo-60s` | near-end | 58.5 | 2 | 1028184 | 7.3 | 238.5 | 58.677 | none | `bytes=33685504-` -> 206 [`bytes 33685504-34560043/34560044`] 874540 B; `bytes=34406400-` -> 206 [`bytes 34406400-34560043/34560044`] 153644 B |
| `wav24-96000-stereo-60s` | back-quarter | 15 | 1 | 16777216 | 12.4 | 219.6 | 15.156 | none | `bytes=8617984-` -> 206 [`bytes 8617984-25395199/34560044`] 16777216 B |
| `mp3-320k-44100-stereo-180s` | mid | 89.928 | 1 | 3622492 | 8.6 | 214 | 90.086 | none | `bytes=3571712-` -> 206 [`bytes 3571712-7194203/7194204`] 3622492 B |
| `mp3-320k-44100-stereo-180s` | near-end | 178.355 | 1 | 83548 | 5.9 | 239.1 | 178.537 | none | `bytes=7110656-` -> 206 [`bytes 7110656-7194203/7194204`] 83548 B |
| `mp3-320k-44100-stereo-180s` | back-quarter | 44.964 | 0 | 0 | 0.8 | 232 | 45.135 | none | served from browser cache |
| `mp3-320k-44100-stereo-450s` | mid | 224.813 | 1 | 9006556 | 11.8 | 218.1 | 224.974 | none | `bytes=8978432-` -> 206 [`bytes 8978432-17984987/17984988`] 9006556 B |
| `mp3-320k-44100-stereo-450s` | near-end | 448.125 | 1 | 93660 | 5.4 | 211.2 | 448.276 | none | `bytes=17891328-` -> 206 [`bytes 17891328-17984987/17984988`] 93660 B |
| `mp3-320k-44100-stereo-450s` | back-quarter | 112.406 | 1 | 13495772 | 10.4 | 238.9 | 112.58 | none | `bytes=4489216-` -> 206 [`bytes 4489216-17984987/17984988`] 13495772 B |
| `mp3-128k-44100-stereo-120s` | mid | 59.866 | 0 | 0 | 0.7 | 230.8 | 60.04 | none | served from browser cache |
| `mp3-128k-44100-stereo-120s` | near-end | 118.231 | 0 | 0 | 1 | 204.5 | 118.391 | none | served from browser cache |
| `mp3-128k-44100-stereo-120s` | back-quarter | 29.933 | 0 | 0 | 0.8 | 233.1 | 30.107 | none | served from browser cache |
| `flac16-44100-stereo-100s` | mid | 50 | 4 | 9003212 | 18.7 | 250.9 | 50.177 | none | `bytes=17629184-` -> 206 [`bytes 17629184-17651762/17651763`] 22579 B; `bytes=17596416-` -> 206 [`bytes 17596416-17651762/17651763`] 55347 B; `bytes=17563648-` -> 206 [`bytes 17563648-17651762/17651763`] 88115 B; `bytes=8814592-` -> 206 [`bytes 8814592-17651762/17651763`] 8837171 B |
| `flac16-44100-stereo-100s` | near-end | 98.5 | 2 | 4599910 | 16.4 | 224.2 | 98.662 | none | `bytes=17367040-` -> 206 [`bytes 17367040-17651762/17651763`] 284723 B; `bytes=13336576-` -> 206 [`bytes 13336576-17651762/17651763`] 4315187 B |
| `flac16-44100-stereo-100s` | back-quarter | 25 | 1 | 13260851 | 13.8 | 219.5 | 25.163 | none | `bytes=4390912-` -> 206 [`bytes 4390912-17651762/17651763`] 13260851 B |
| `flac24-96000-stereo-30s` | mid | 15 | 4 | 8824744 | 19.9 | 252.2 | 15.164 | none | `bytes=17268736-` -> 206 [`bytes 17268736-17287657/17287658`] 18922 B; `bytes=17235968-` -> 206 [`bytes 17235968-17287657/17287658`] 51690 B; `bytes=17203200-` -> 206 [`bytes 17203200-17287657/17287658`] 84458 B; `bytes=8617984-` -> 206 [`bytes 8617984-17287657/17287658`] 8669674 B |
| `flac24-96000-stereo-30s` | near-end | 28.5 | 5 | 10088850 | 29.9 | 260.4 | 28.666 | none | `bytes=16416768-` -> 206 [`bytes 16416768-17287657/17287658`] 870890 B; `bytes=13238272-` -> 206 [`bytes 13238272-17287657/17287658`] 4049386 B; `bytes=14811136-` -> 206 [`bytes 14811136-17287657/17287658`] 2476522 B; `bytes=16023552-` -> 206 [`bytes 16023552-17287657/17287658`] 1264106 B; `bytes=15859712-` -> 206 [`bytes 15859712-17287657/17287658`] 1427946 B |
| `flac24-96000-stereo-30s` | back-quarter | 7.5 | 0 | 0 | 3.9 | 213.3 | 7.66 | none | served from browser cache |
| `flac24-48000-stereo-20s` | mid | 10 | 0 | 0 | 2.4 | 231.8 | 10.162 | none | served from browser cache |
| `flac24-48000-stereo-20s` | near-end | 18.5 | 0 | 0 | 4 | 210 | 18.653 | none | served from browser cache |
| `flac24-48000-stereo-20s` | back-quarter | 5 | 0 | 0 | 2.5 | 234.6 | 5.168 | none | served from browser cache |

Observations:

- All 27 seeks succeeded with no error. `seeked` event latency was 0.7-29.9 ms;
  reaching target + 0.15 s took 204.5-260.4 ms (the measurement poll interval
  is 25 ms, so this includes playback resume, not just network).
- 10 of 27 seeks issued no network request because the target was already in
  browser-cached bytes from an earlier response (for example the small 1.83 MiB
  MP3 and several seeks after full-file responses).
- 29 protocol requests served the 17 seeks that needed network. Every request
  was a single-range open-ended `Range: bytes=N-`; every response was `206` and
  <= 16,777,216 bytes. No browser request used an end offset, suffix range or
  multi-range syntax.
- The 32.96 MiB WAV master exercised the native seek clamp directly:
  - seek to 30 s sent `Range: bytes=17268736-`; the harness returned only
    16,777,216 bytes with `Content-Range: bytes 17268736-34045951/34560044`
    (clamped before EOF) and the browser completed the seek at 30.156 s;
  - seek to 58.5 s used two requests (`bytes=33685504-` 874,540 bytes, then
    `bytes=34406400-` 153,644 bytes);
  - seek back to 15 s sent `Range: bytes=8617984-`; the harness returned the
    16 MiB clamp `bytes 8617984-25395199/34560044` and the seek completed at
    15.156 s.
- FLAC seeks issued extra small tail probes before the main range: up to 4
  requests for a mid seek and 5 requests for a near-end seek on
  `flac24-96000-stereo-30s`; all were sequential single-range requests
  (`Range: bytes=<offset>-`) and all fit the 16 MiB cap. WAV/MP3 seeks used at
  most two requests. This request pattern is chosen by the browser demuxer;
  native serving remains single-range and bounded.
- Some repeated seeks within previously fetched ranges still issued a new
  request (for example `wav16-44100-stereo-100s` back to 25 s requested
  13,249,132 bytes), while others were cached. Browser cache retention and
  eviction are outside native control.

## 5. Single-global-stream behavior

The harness enforces one current session token globally. Measurements used the
small 6.86 MiB MP3 master, the 32.96 MiB WAV master and, for expiry reaction
only, a test-only 1,200 ms harness TTL (native remains 600,000 ms).

| Scenario | Measured behavior |
| --- | --- |
| Revoked while fully buffered (6.86 MiB MP3) | Played with 1 request (`bytes=0-` -> 206, 7,194,204 bytes). Before minting a new session for another file, `currentTime` was 0.475 s (buffered 0-78.643 s). Minting the new session revoked the old token. The old element kept playing through an 800 ms wait to `currentTime` 1.289 s (+0.814 s), `paused: false`, `error: null`, with **0 network requests**. Seeking the revoked element to 50% then sent `bytes=3571712-` -> `404` (19-byte body) and produced `MediaError` code 2, `PipelineStatus::PIPELINE_ERROR_READ: FFmpegDemuxer: data source error`. A fresh `<audio>` element pointed at the revoked URL loaded metadata and duration 179.855 s from browser cache (buffered 0-78.643 s), then requested `bytes=3145728-` -> `404` and failed with `MediaError` code 2. |
| Replaced mid-stream (32.96 MiB WAV) | Initial play 20.9 ms, 1 request `bytes=0-` -> 206 with 16,777,216 bytes. At `currentTime` 0.568 s (buffered 0-14.563 s) a new session was minted for another file, revoking the old token. The old element kept playing through a 400 ms wait to `currentTime` 0.978 s (+0.410 s) with `error: null` and **0 requests**. Seeking to 58.5 s sent `bytes=33685504-` -> `404` (19-byte body) and failed with `MediaError` code 2. A fresh element on the revoked URL loaded cached metadata (duration 60 s, buffered 0-14.563 s) and played to 0.215 s during a 250 ms window with **0 network requests** before cleanup. The replacement session served the 5.5 MiB FLAC in 18.1 ms with 1 request (`bytes=0-` -> 206, full 5,762,501 bytes). |
| Expiry reaction (1,200 ms test TTL) | Playback continued normally after the ticket expired: after waiting 1,600 ms, `currentTime` was 1.579 s, `paused: false`, `error: null`, buffered 0-78.738 s. A request to the expired token (`bytes=3145728-`) got `410` (19-byte body) and `MediaError` code 2 with the same FFmpeg read message. This observes the fixed-410 browser reaction with a shortened TTL; it is not a claim about a real 10-minute expiry wait. |
| Concurrency/resource caps | Across all 151 logged requests, peak in-flight was 1 and no `429` was observed. The native 4-request cap was never exercised by a single media element in this run. All fixed error responses were bounded (19 or 33 bytes) and contained no file path, token, or range text. |

Key single-stream conclusion: native revocation blocks every future request
with fixed errors, but it cannot cancel audio already inside the browser
media cache/decoder. The page must keep stopping/cleaning its `<audio>`
element (as #507 does) and mint fresh tokens for new sessions; native alone
cannot enforce audible stop or purge retained bytes.

## 6. Decoder limits and variant matrix

47 small variants were served through the same harness and tested with both
`OfflineAudioContext.decodeAudioData()` and an `<audio>` media element (load
metadata, attempt `play()`, sample 250 ms, clean up). Counts: 41 variants pass
the native probe mirror, 35 decode in WebAudio; 10 native-accepted variants
fail WebAudio decoding; 4 native-rejected WAV variants decode successfully
(native is stricter). `<audio>` surfaced a MediaError on 10 variants, played
normally on 33, ended without error on 3 truncated/zero-data controls, and
loaded metadata with a null duration but no error on 1 zero-length-data case.

Key decoder findings:

- **WAV channels:** valid PCM WAV worked at 1, 2, 6, 8, 16 and 32 channels.
  **33 channels and 64 channels failed** in both `decodeAudioData` and the
  media element (`MediaError` code 4). Native `sniff_wav` currently accepts up
  to 64 channels, so 33-64 channel PCM files can mint a native session but
  cannot play in this browser engine.
- **WAV formats/rates:** 8/16/24/32-bit PCM worked at tested 8 kHz, 22.05 kHz,
  44.1 kHz, 48 kHz, 96 kHz, 192 kHz, 384 kHz and 768 kHz (the native ceiling);
  800 kHz was rejected by both native probe and decoder. Native rejects while
  the browser accepts: IEEE float32 WAV (tag 3), WAVE_FORMAT_EXTENSIBLE PCM16
  (tag 0xFFFE), a valid `fmt` chunk beyond 70 kB JUNK (outside the 64 KiB
  probe), and a 5000-byte `fmt` chunk (above the 4096 native bound).
- **MP3 variants:** MPEG-1 Layer III (320/128 kbps, 32/44.1/48 kHz, mono and
  stereo), MPEG-2 Layer III (22.05/16 kHz) and MPEG-2.5 Layer III (11.025 kHz)
  all decoded and played. ID3v2.3 tags (4 KiB and 128 KiB) did not prevent
  decoding. A valid MPEG-1 Layer II stream passed the native header check but
  **failed** in the browser (code 4 error); native does not restrict MP3 to
  Layer III. Free-format bitrate index 0 was rejected by both.
- **FLAC variants:** valid FLAC decoded/played at 16/24/32-bit, 22.05/44.1/48/
  96/192/384 kHz, mono/stereo and 8 channels. Native only checks `fLaC` plus
  STREAMINFO length/type: header-only FLAC, garbage body, STREAMINFO sample
  rate 0 and a truncated FLAC all passed native probing. Header-only, garbage
  and sample-rate-0 files failed; sample-rate-0 produced a browser decoder
  message naming a malformed FLAC stream sample rate out of bounds
  (`PipelineStatus::DECODER_ERROR_NOT_SUPPORTED: Could not initialize
  Symphonia audio decoder: malformed stream: flac: stream sample rate out of
  bounds`). A truncated FLAC failed `decodeAudioData` but the `<audio>` element
  reported metadata duration 1 s and ended at 1 s with **no MediaError**.
- **Silent truncation/no-op controls:** truncated WAV data (100 kB declared,
  128 bytes present) played only 0.001 s and ended with no error; truncated
  MP3 (500 bytes) played 0.031 s and ended with no error; zero-length WAV data
  loaded metadata with null duration and ended immediately with duration 0 and
  no error. Native probing cannot distinguish these from playable files.
- **Decoder error surface:** error messages were often empty (MediaError code
  4 with `""`) and browser-internal (e.g. FFmpeg/Symphonia text); native
  receives no structured codec error code.

| Variant | Native probe | `decodeAudioData` | `<audio>` element | Observed boundary |
| --- | --- | --- | --- | --- |
| `wav-8bit-22050-mono-pcm` | accept | OK 1 s, 1 ch, peak 0.25425 | plays (metadata 1 s, currentTime 0.215 s) | PCM 8-bit mono decodes/plays |
| `wav-16bit-44100-stereo-pcm` | accept | OK 1 s, 2 ch, peak 0.251 | plays (metadata 1 s, currentTime 0.231 s) | Baseline PCM16 stereo decodes/plays |
| `wav-24bit-48000-stereo-pcm` | accept | OK 1 s, 2 ch, peak 0.25 | plays (metadata 1 s, currentTime 0.224 s) | PCM24 stereo decodes/plays |
| `wav-32bit-48000-stereo-pcm` | accept | OK 1 s, 2 ch, peak 0.25 | plays (metadata 1 s, currentTime 0.217 s) | PCM32 stereo decodes/plays |
| `wav-16bit-8000-mono-pcm` | accept | OK 1 s, 1 ch, peak 0.25 | plays (metadata 1 s, currentTime 0.219 s) | 8 kHz mono decodes/plays |
| `wav-16bit-192000-stereo-pcm` | accept | OK 0.5 s, 2 ch, peak 0.25002 | plays (metadata 0.5 s, currentTime 0.216 s) | 192 kHz decodes/plays |
| `wav-16bit-384000-stereo-pcm` | accept | OK 0.5 s, 2 ch, peak 0.23929 | plays (metadata 0.5 s, currentTime 0.215 s) | 384 kHz decodes/plays |
| `wav-16bit-768000-stereo-pcm` | accept | OK 0.25 s, 2 ch, peak 0.1659 | plays (metadata 0.25 s, currentTime 0.221 s) | Native ceiling 768 kHz decodes/plays |
| `wav-16bit-800000-mono-pcm` | reject | FAIL EncodingError | FAIL MediaError code 4 | Native rejects; decoder also rejects |
| `wav-16bit-48000-6ch-pcm` | accept | OK 0.5 s, 6 ch, peak 0.25001 | plays (metadata 0.5 s, currentTime 0.208 s) | 6 channels decodes/plays |
| `wav-16bit-48000-8ch-pcm` | accept | OK 0.5 s, 8 ch, peak 0.25001 | plays (metadata 0.5 s, currentTime 0.209 s) | 8 channels decodes/plays |
| `wav-16bit-48000-16ch-pcm` | accept | OK 0.25 s, 16 ch, peak 0.25001 | plays (metadata 0.25 s, currentTime 0.203 s) | 16 channels decodes/plays |
| `wav-16bit-48000-32ch-pcm` | accept | OK 0.25 s, 32 ch, peak 0.25001 | plays (metadata 0.25 s, currentTime 0.203 s) | 32 channels decodes/plays |
| `wav-16bit-48000-33ch-pcm` | accept | FAIL EncodingError | FAIL MediaError code 4 | Native accepts; decoder rejects at 33 channels |
| `wav-16bit-48000-64ch-pcm` | accept | FAIL EncodingError | FAIL MediaError code 4 | Native accepts at ceiling; decoder rejects |
| `wav-float32-48000-stereo` | reject | OK 1 s, 2 ch, peak 0.25 | plays (metadata 1 s, currentTime 0.217 s) | Native rejects non-PCM tag 3; decoder accepts |
| `wav-extensible-pcm16-48000-stereo` | reject | OK 1 s, 2 ch, peak 0.25001 | plays (metadata 1 s, currentTime 0.219 s) | Native rejects tag 0xFFFE; decoder accepts |
| `wav-junk-70k-before-fmt` | reject | OK 0.25 s, 2 ch, peak 0.251 | plays (metadata 0.25 s, currentTime 0.227 s) | Native 64 KiB probe misses fmt; decoder accepts |
| `wav-fmt-chunk-5000-bytes` | reject | OK 0.25 s, 2 ch, peak 0.251 | plays (metadata 0.25 s, currentTime 0.227 s) | Native rejects fmt >4096; decoder accepts |
| `wav-no-data-chunk` | accept | FAIL EncodingError | FAIL MediaError code 4 | Native accepts; decoder rejects |
| `wav-zero-length-data` | accept | FAIL EncodingError | metadata duration null; after play ended=true, error=none | Native accepts; metadata loads, play ends immediately with duration 0 and no error |
| `wav-truncated-data` | accept | OK 0.0007 s, 2 ch, peak 0.26319 | metadata 0.001 s, ended at 0.001 s, no error | Native accepts; decoder plays 0.001 s only, no error |
| `mp3-mpeg1-l3-320k-44100-stereo` | accept | OK 1.0188 s, 2 ch, peak 0 | plays (metadata 1.018 s, currentTime 0.231 s) | Valid MPEG-1 Layer III decodes/plays |
| `mp3-mpeg1-l3-128k-44100-mono` | accept | OK 1.0188 s, 1 ch, peak 0 | plays (metadata 1.016 s, currentTime 0.243 s) | Mono Layer III decodes/plays |
| `mp3-mpeg1-l3-128k-48000-stereo` | accept | OK 1.008 s, 2 ch, peak 0 | plays (metadata 1.008 s, currentTime 0.227 s) | 48 kHz Layer III decodes/plays |
| `mp3-mpeg1-l3-128k-32000-stereo` | accept | OK 1.008 s, 2 ch, peak 0 | plays (metadata 1.008 s, currentTime 0.229 s) | 32 kHz Layer III decodes/plays |
| `mp3-mpeg2-l3-64k-22050-stereo` | accept | OK 1.0188 s, 2 ch, peak 0 | plays (metadata 1.014 s, currentTime 0.237 s) | MPEG-2 Layer III decodes/plays |
| `mp3-mpeg2-l3-64k-16000-mono` | accept | OK 1.008 s, 1 ch, peak 0 | plays (metadata 1.008 s, currentTime 0.222 s) | MPEG-2 Layer III mono decodes/plays |
| `mp3-mpeg25-l3-32k-11025-mono` | accept | OK 1.0449 s, 1 ch, peak 0 | plays (metadata 1.04 s, currentTime 0.235 s) | MPEG-2.5 Layer III decodes/plays |
| `mp3-mpeg1-l3-128k-44100-id3v23-4k` | accept | OK 1.0188 s, 2 ch, peak 0 | plays (metadata 1.016 s, currentTime 0.223 s) | 4 KiB ID3v2.3 tag + frames decodes/plays |
| `mp3-id3v23-only-no-frames` | accept | FAIL EncodingError | FAIL MediaError code 4 | Native accepts ID3 signature; decoder rejects |
| `mp3-mpeg1-l3-128k-44100-id3v23-128k-tag` | accept | OK 1.0188 s, 2 ch, peak 0 | plays (metadata 1.016 s, currentTime 0.229 s) | 128 KiB ID3v2.3 tag + frames decodes/plays |
| `mp3-mpeg1-layer2-192k-44100-stereo` | accept | FAIL EncodingError | FAIL MediaError code 4 | Native accepts Layer II header; decoder rejects |
| `mp3-free-format-bitrate0` | reject | FAIL EncodingError | FAIL MediaError code 4 | Native rejects bitrate index 0; decoder also rejects |
| `mp3-truncated-frame` | accept | OK 0.0261 s, 2 ch, peak 0 | metadata 0.031 s, ended at 0.031 s, no error | Native accepts; decoder plays 0.031 s and ends with no error |
| `flac-16bit-44100-stereo` | accept | OK 1 s, 2 ch, peak 0.251 | plays (metadata 1 s, currentTime 0.23 s) | Valid FLAC16 decodes/plays |
| `flac-24bit-48000-stereo` | accept | OK 1 s, 2 ch, peak 0.25 | plays (metadata 1 s, currentTime 0.213 s) | FLAC24 48 kHz decodes/plays |
| `flac-24bit-96000-stereo` | accept | OK 0.5 s, 2 ch, peak 0.24998 | plays (metadata 0.5 s, currentTime 0.225 s) | FLAC24 96 kHz decodes/plays |
| `flac-16bit-192000-stereo` | accept | OK 0.5 s, 2 ch, peak 0.25002 | plays (metadata 0.5 s, currentTime 0.214 s) | FLAC 192 kHz decodes/plays |
| `flac-16bit-384000-stereo` | accept | OK 0.25 s, 2 ch, peak 0.23929 | plays (metadata 0.25 s, currentTime 0.213 s) | FLAC 384 kHz decodes/plays |
| `flac-32bit-48000-stereo` | accept | OK 0.5 s, 2 ch, peak 0.25 | plays (metadata 0.5 s, currentTime 0.214 s) | FLAC 32-bit decodes/plays |
| `flac-16bit-48000-8ch` | accept | OK 0.5 s, 8 ch, peak 0.25001 | plays (metadata 0.5 s, currentTime 0.205 s) | FLAC 8 channels (spec max) decodes/plays |
| `flac-16bit-22050-mono` | accept | OK 1 s, 1 ch, peak 0.25001 | plays (metadata 1 s, currentTime 0.232 s) | FLAC mono decodes/plays |
| `flac-header-only-no-frames` | accept | FAIL EncodingError | FAIL MediaError code 4 | Native accepts signature; decoder rejects |
| `flac-garbage-body` | accept | FAIL EncodingError | FAIL MediaError code 4 | Native accepts signature; decoder rejects |
| `flac-invalid-streaminfo-samplerate-0` | accept | FAIL EncodingError | metadata duration null; after play ended=false, error=4 | Native accepts signature; decoder reports sample rate out of bounds |
| `flac-truncated-frame` | accept | FAIL EncodingError | metadata 1 s, ended at 1 s, no error | Native accepts; decodeAudioData fails; element reports 1 s and ends with no error |

## 7. What the browser decoder cannot enforce

The browser decoder is not an enforcement point for Fruitboard's policy. It
cannot enforce, and this measurement demonstrates or documents:

1. **Container/frame integrity beyond the bounded native prefix.** The browser
   decoder decides whether the rest of the bytes are valid. Malformed or
   truncated MP3/FLAC/WAV controls pass the native probe and then fail or
   silently play truncated/zero-duration content. Native cannot claim a
   session is playable merely because the header probe passed; the decoder
   fails only after activation, and sometimes with no error at all.
2. **Codec/variant capability as declared by the native allowlist.** Native
   WAV bounds permit 33-64 channels that the decoder rejects; native MP3 sniff
   accepts Layer II headers the decoder rejects; native FLAC signature checks
   accept STREAMINFO values the decoder rejects. Conversely, the browser
   decodes WAV float32/extensible/large-JUNK/large-fmt files that native
   rejects. A playable matrix must be stricter than the native signature sniff
   or accept decode-time failures as explicit outcomes; the decoder will not
   enforce AU-2 limits for native.
3. **Byte/response and memory bounds.** Native controls each response (<= 16
   MiB) and its own in-flight buffer, but it cannot cap the browser's decoded
   audio memory, resampling buffers, media cache, read-ahead, or total bytes
   fetched over a session. The browser decides when to request more ranges,
   how much to buffer and cache, and what to keep after cleanup; `no-store`
   did not prevent in-session reuse of already received media bytes in this
   measurement. No whole-file preload is a client/native design property, not
   something the decoder enforces: a <=16 MiB file arrives whole in one
   response, and a page could fetch ranges beyond the player's intent.
4. **Revocation, expiry and source-change stops.** Native can fail future
   requests (fixed 404/410/416), but cannot silence audio already buffered or
   decoded. The old element played on after token replacement (0.814 s and
   0.410 s measured windows) and a fresh element reused cached bytes with zero
   requests. Stopping sound depends on the renderer/client stopping and
   removing/clearing the `<audio>` element; a failed renderer can leave
   buffered audio playing out.
5. **Range policy and seek behavior.** Native enforces single-range parsing
   and clamps responses it receives, but the browser chooses whether to send
   `Range: bytes=N-`, how many requests to issue, whether to issue FLAC
   tail-probe ranges (up to 5 requests observed for one seek), whether to use
   cache instead of network (10 seeks observed with 0 requests), and how
   accurately a time seek maps to bytes. Native cannot force bounded-end
   requests, prevent repeated/overlapping ranges, or guarantee a particular
   seek latency; it can only keep each served response single-range and
   capped.
6. **Error propagation and retry control.** Browser media errors are generic
   `MediaError` codes/messages (often empty); decoder-internal failures are not
   mapped to native fixed diagnostic codes. Native/client cannot rely on the
   decoder to report why a file failed, and there is no automatic retry
   guarantee from the engine; retry remains an explicit user/client action.
7. **Session lifetime enforcement by the decoder.** The 10-minute native TTL
   (observed with a shortened harness TTL) gates new protocol requests, not
   already buffered playback. Native cannot make the decoder stop at TTL
   expiry; the client's own expiry timer/cleanup must do that.
8. **Native allowlist authority over what the browser can read.** Because the
   browser can fetch any URL the page can construct with a live token, native
   must remain the sole authoritative gate for route/token/origin/range/file
   checks and failure bodies. The browser will happily decode valid content
   that native happens to refuse (four measured WAV cases), and will request
   bytes on its own schedule for files native accepts.

## 8. Boundaries and limitations

- The harness is a loopback HTTP mirror of the #506 `serve` contract, not the
  Tauri custom-scheme `fruitboard-media` handler and not the installed Tauri
  WebView2 embedder. Edge `159.0.4402.55` headless shares the Chromium/Edge 159
  engine line with the installed WebView2 runtime `159.0.4402.55`; installed
  app/protocol evidence remains separate Phase 7 exit work.
- Fixtures are synthetic: WAV sine tones, MP3 valid silent frames, FLAC
  VERBATIM uncompressed PCM. They exercise containers, ranges, seeks and
  decoder limits, not audible quality, compressed-FLAC frame sizes, real-world
  MP3 encoder quirks, or metadata/artwork. No personal audio was used and no
  audio file is committed.
- One measurement run per case on one local Windows host; timings are not a
  statistical performance qualification. The first master includes browser
  cold start (315.6 ms). Browser process memory/private bytes were not
  sampled; only protocol bytes, ranges, timings and media-element state were
  recorded.
- The largest master is 32.96 MiB, chosen to stay inside the 30 GiB free-space
  reserve; files near the 4 GiB ceiling, multi-hour durations, sustained
  multi-cap continuous playback, 4-way browser request concurrency and a real
  10-minute expiry were not run. The 4-request cap was not stressed beyond
  the observed peak of 1.
- This record changes no application source, tests, acceptance wording,
  numeric budget, or threat-model text. When written, final numeric limits
  and any AU-2 codec matrix changes remained the owner's decision. Gui
  reaffirmed the existing AU-3/A5 limits on 2026-12-26; raw evidence is
  retained outside Git with the manifest/report hashes above.
