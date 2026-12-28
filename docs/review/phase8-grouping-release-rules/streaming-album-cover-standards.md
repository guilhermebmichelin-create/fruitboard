# Streaming album-cover standards for Fruitboard release covers

Status: **Research and recommendation record. No application code, schema, or
migration changes.**

## Owner decision 2026-12-16 (annotation; original record below unchanged)

Source: owner decision 2026-12-16, RL-9a (with LP-8). Full record:
[owner-decisions-20261216](../owner-decisions-20261216.md). This section
annotates; the FC-1..FC-9 profile and sections 7 and 9 below are not
rewritten.

- The release-cover profile FC-1..FC-9 below (exactly 3000x3000, 1:1
  square, JPEG `.jpg` only, RGB/sRGB 24bpp no alpha, no embedded
  ICC/orientation metadata, under 10,000,000 bytes, 300 DPI SHOULD and
  at least 72 DPI MUST if DPI metadata is present, no upscaling, human
  content checklist) is adopted as the ONE shared image-asset policy for
  project artwork AND release covers.
- Reconciliation: the rejection stance in section 7 below ("reject ...
  and refuse to store ... by default") is softened. Cover validation is
  advisory guidance, not an upload block: the app recommends 3000x3000
  as the streaming standard, guides/orients the user, must NOT reject
  other resolutions, and must NOT block adding album art (artwork may
  not be finalized).
- No optional Apple-first 4000x4000 export mention (RL-9a). Guidance-only
  for v1 with no opt-in cover fix/conversion flow now (RL-9b); later
  only on real need under this record's constraints (explicit
  user-confirmed crop, no upscaling, new derived copy, original kept,
  never silently convert).
- Thumbnail/cache behavior and removal-confirmation wording are NOT
  decided; they stay open follow-ups.

Date checked: **15 December 2026**. All source pages listed in
[section 10](#10-sources-and-check-dates) were checked on this date.

This document records the album-cover requirements published by Spotify, Apple
Music, TIDAL, Deezer, Amazon Music, and YouTube Music, plus the distributor
help pages that control independent delivery where a service does not publish
its own requirements. It then defines the strictest common denominator
Fruitboard should enforce for a release cover and recommends what the
application does with a non-conforming image.

It extends the owner decision P8-D12 recorded in the
[Phase 8 grouping and release rules prep document](README.md#10-owner-decisions-2026-12-15):
album cover and notes are release-scoped and separate from project artwork.
The owner decision recorded on 15 December 2026 also requires that the
application copies the chosen cover into its own storage and that the cover
must match the streaming services' standard cover format exactly so the user
can release the album with the cover already correctly formatted.

## 1. Scope and limits of this research

- The comparison covers release cover art only (album, EP, single, compilation
  front cover). It does not cover artist profile images, banners, Canvas,
  video thumbnails, podcast artwork, or motion artwork.
- Services publish different amounts of detail. Spotify, Apple, Deezer, and
  YouTube publish cover-art pages; Amazon Music's Music Central Content
  Delivery Guide File Transfer page publishes artwork format, color-space,
  resolution, and file-size requirements for providers [S17]; TIDAL's public
  support article describes changing a cover but publishes no numeric technical
  specification. The public Amazon Music pages checked do not publish an
  aspect ratio or cover-specific content list [S9] [S10] [S17]. Those gaps are
  recorded explicitly rather than filled with invented values.
- Where a service does not publish a value, the document uses the
  distributor help pages named in the task: DistroKid, TuneCore, CD Baby, and
  Amuse. Distributor limits are delivery-route limits, not statements by the
  service.
- All values are quoted as published. No value is inferred unless the
  inference is labelled as a recommendation or as Fruitboard validation logic.
- The notes say "checked 2026-12-15" next to source IDs. The source table in
  section 10 carries the full URL and date for every source ID.

## 2. Per-service comparison

| Service | Minimum resolution | Recommended resolution / accepted range | Aspect ratio | Accepted formats | Color space | Maximum file size | Published content rules |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **Spotify** | 640 px on each side [S1] | Highest resolution available; accepted range 640 px to 10000 px wide and tall [S1]. Spotify does not publish a numeric "3000 x 3000" recommendation on its cover-art page. | 1:1 [S1] | TIFF, PNG, or JPG using lossless encoding [S1] | sRGB, 24 bits per pixel, color profiles applied directly; no embedded color profiles or orientation metadata; no upscaling [S1] | Not published on the Spotify cover-art page [S1] | No cover-specific content rules on the cover-art page [S1]. Spotify platform rules prohibit infringing and illegal content generally [S2]. Distributor content rules in section 5 apply in practice. |
| **Apple Music** | Provider delivery: 1400 x 1400 [S3] [S4]. Artist-facing page: at least 4000 x 4000 [S5]. | Provider delivery: 3000 x 3000 or larger recommended [S3]; Apple Video and Audio Asset Guide: 3000 x 3000 recommended, 1400 x 1400 minimum [S4]. Artist-facing page: at least 4000 x 4000 [S5]. | 1:1 square [S3] [S4] [S5] | Provider delivery: JPEG (`.jpg`) or PNG (`.png`), 100% quality [S3] [S4]. Artist-facing page also lists GIF [S5]. | RGB (screen standard); CMYK not accepted; do not upscale [S4] | Not published on the cited Apple pages [S3] [S4] [S5] | Original art preferred; no misleading art (for example, an artist who does not perform on the album); no advertising or marketing, competitor references, URLs, logos, or dates for future releases [S3]. Artist-facing list: only relevant text such as artist name, release title, and exact song/album title; no blurry, pixelated, tilted, or cropped images unless intended; no social handles, email, website, logos, prices, brands, dates, barcodes, pornography, unlicensed images, physical/digital packaging references, or Parental Advisory logo on a non-explicit release [S5]. |
| **TIDAL** | Not published by TIDAL in its public Upload support article [S6]. Distributor route applies: see section 3. | Not published by TIDAL in its public Upload support article [S6]. Distributor route applies: see section 3. | Not published by TIDAL in its public Upload support article [S6]. Distributors require 1:1 square: see section 3. | Not published by TIDAL in its public Upload support article [S6]. Distributor route applies: see section 3. | Not published by TIDAL in its public Upload support article [S6]. Distributors require RGB: see section 3. | Not published by TIDAL in its public Upload support article [S6]. Distributor route applies: see section 3. | TIDAL's public Upload article publishes no cover-specific content rules [S6]. Distributor content rules in section 5 apply in practice. |
| **Deezer** | Independent artists: artwork minimum 3000 x 3000 [S7]. Label delivery: minimum 500 x 500 [S8]. | Independent artists: minimum 3000 x 3000, no separate recommended size published [S7]. Label delivery: between 500 x 500 and 4096 x 4096 [S8]. | Not explicitly stated in the cited Deezer articles [S7] [S8]. Distributors require 1:1 square: see section 3. | PNG or JPEG only [S8]. | Not published in the cited Deezer articles [S7] [S8]. Distributors require RGB: see section 3. | Label delivery: up to 32 MB [S8]. Independent-artist page does not publish a file-size limit [S7]. | No cover-specific content rules in the cited Deezer articles [S7] [S8]. Distributor content rules in section 5 apply in practice. |
| **Amazon Music** | 1000 x 1000 minimum [S17] | Minimum 1000 x 1000 and maximum 3200 x 3200 [S17]. No separate recommended size is published on the File Transfer page [S17]. | Not published on the Amazon Music pages checked [S9] [S10] [S17]. Distributors require 1:1 square: see section 3. | JPEG only, with `.jpg` extension; do not use `.jpeg` [S17]. The Resources page also instructs providers to use `FrontCoverImage` and `"JPEG"` as Image Codec Type with `.jpg` extension [S9]. | RGB; CMYK is not acceptable [S17]. | No more than 10485760 bytes (10240 KB or 10 MB) [S17]. | No cover-specific content rules on the Amazon Music pages checked [S9] [S10] [S17]. Distributor content rules in section 5 apply in practice. |
| **YouTube Music** | Recommended minimum 1400 x 1400 at 300 DPI for album artwork delivered by music label/distributor partners [S11] | Recommended minimum 1400 x 1400 at 300 DPI; maximum 4098 x 4098 [S11]. No separate higher "recommended" value is published on that page. | 1:1 (height to width ratio 1:1) [S11] | PNG or JPEG [S11] | Not published in the cited YouTube help page [S11]. Distributors require RGB: see section 3. | Not published in the cited YouTube help page [S11]. Distributor route applies: see section 3. | No cover-specific content rules in the cited YouTube help page [S11]. Distributor content rules in section 5 apply in practice. |

Notes on the service table:

- YouTube's album-artwork rules apply to label and distributor partners using
  YouTube Studio Content Manager and the YouTube DDEX feed with ERN 3.6 or
  later [S11]. Independent users normally deliver through a distributor.
- Amazon Music's public FAQ states that content on Amazon Music is delivered
  by a record label or distributor [S10]. The Music Central Content Delivery
  Guide File Transfer page publishes the artwork requirements: JPEG with
  `.jpg` extension, RGB only (CMYK is not acceptable), 1000 x 1000 to
  3200 x 3200 pixels, and at most 10485760 bytes (10240 KB or 10 MB) [S17].
  The Resources page specifies `FrontCoverImage` and JPEG encoding [S9]. The
  public Amazon Music pages checked do not publish an aspect ratio or
  cover-specific content rules [S9] [S10] [S17].
- TIDAL's public Upload article says only that an upload receives generated
  cover artwork and that the user can select their own artwork through
  "Change Cover"; it publishes no dimensions, format, color mode, or file-size
  limit [S6].

## 3. Distributor comparison (delivery route)

These help pages are the practical upload rules for independent artists and
the fallback specification where a service does not publish directly.

| Distributor | Minimum resolution | Recommended resolution / accepted range | Aspect ratio | Accepted formats | Color space | Maximum file size | Published content rules |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **DistroKid** | 1000 x 1000 [S12] | Ideally perfectly square and 3000 x 3000 [S12]. Smaller or rectangular art is automatically adjusted by DistroKid, with a warning that the result may not match intent [S12]. | Perfectly square required/ideal [S12]; rectangular uploads may be auto-adjusted [S12]. | `.jpg` only ("should be in the `.jpg` file format") [S12] | RGB; CMYK or Grayscale can trigger an error and must be re-saved in RGB [S12] | Not published [S12] | One image file, no multiple "pages" [S12]. Streaming services reject: websites/URLs, QR codes, X page names, blurry/pixelated/rotated/poor-quality images, unlicensed/stock photography, prices, streaming-service logos (such as iTunes or Spotify), social-media logos (such as X, Instagram, TikTok), nudity, gross content, and references to physical media such as CD or Compact Disc [S12]. Do not reuse the same artwork for multiple releases; duplicate art may be rejected [S12]. |
| **TuneCore** | 1600 x 1600 [S13] | At least 1600 x 1600 and no larger than 3000 x 3000; iTunes recommends 3000 x 3000 [S13]. | Perfect square [S13] | JPG, PNG, or GIF [S13] | Best-quality RGB color mode, including black-and-white images [S13] | Smaller than 10 MB [S13] | At least 72 DPI, 300 DPI is better [S13]. Only text stating the artist name and release title exactly as entered in TuneCore, or image only with no text [S13]. Do not include: extra text outside release title and artist name; mismatching artwork text and artist/title metadata; email addresses, URLs, or other contact information; pricing information; stickers from scanned physical CDs; anything suggesting a physical or digital product such as CD, DVD, or Digital Exclusive; cut-off, blurry, or compressed-into-one-corner artwork with white space; anything saying iTunes or referencing a digital store name or logo; copyrighted images without rights [S13]. |
| **CD Baby** | 3000 x 3000 [S14] | Minimum 3,000 x 3,000; only a file-size cap applies as an upper bound, not a pixel cap; both sides of the original image must be at least 3000 pixels for the built-in crop tool to accept an upload [S14]. | Square 1:1 [S14]. Rectangular images can be cropped to square with CD Baby's built-in tool if both sides are at least 3000 px; enlarging a smaller image is discouraged [S14]. | JPG or PNG [S14] | RGB [S14] | Under 36 MB [S14] | Artist names, release titles, and version information on the cover must match release submission spelling/formatting; performing artists displayed must be appropriately credited; "featuring"/"feat."/"with" artists must be credited as featured on at least one track; production credits allowed under listed conditions; cover art must use a single language matching the release language [S14]. Not allowed: URLs, email addresses, phone numbers, social handles/symbols/platform logos, pricing, merchandise or unrelated advertising, promises of extra content, UPC barcodes or QR codes, references to physical formats such as CDs or vinyl, "Digital Exclusive"/"Digital Version" descriptions, unauthorized digital-platform exclusivity claims, unlicensed copyrighted images, pornographic imagery, graphic violence or gore, scans/photographs of physical CD packaging, blurry/pixelated/stretched/low-quality images, and the word "new" or other time-sensitive promotional references [S14]. |
| **Amuse** | 1400 x 1400 [S15] | Minimum 1400 x 1400; maximum 6000 x 6000 [S15]. Amuse's upload guide also lists 3000 x 3000 as recommended [S16]. | Perfect square 1:1 [S15] | PNG or JPEG [S15] | Not published in the Amuse artwork guidelines [S15] | Not published in the Amuse artwork guidelines [S15] | Do not include: websites, social-media handles or contact information; brand names, third-party logos or advertising; watermarks including artwork-creation service logos; store names, special offers or promotional messages; barcodes or QR codes; references to physical or digital products such as CD logos or vinyl packaging; years or dates; nudity, sexually explicit content or violent imagery; unlicensed copyrighted images; age-restriction logos such as R [S15]. Parental Advisory or Explicit Content logo allowed only if at least one track is marked explicit [S15]. Text, if present, must match release metadata exactly and is limited to permitted primary/featured/producer/artwork-creator credits, label name, and release title under the conditions listed [S15]. No blurry/pixelated images or text/logos, unintentional borders, poorly cropped or stretched images, or incorrectly rotated/tilted images; do not enlarge a small image [S15]. |

## 4. What differs and what conflicts

| Topic | Finding |
| --- | --- |
| Pixel-size convergence | 3000 x 3000 is the common target named across the distributor pages: DistroKid calls it ideal [S12], TuneCore recommends 3000 and caps at 3000 [S13], CD Baby requires at least 3000 [S14], and Deezer's independent-artist page requires at least 3000 [S7]. Apple's provider delivery guide recommends 3000 x 3000 [S3] [S4]. YouTube accepts 3000 x 3000 inside its 1400 to 4098 range [S11]. Spotify accepts 3000 x 3000 inside its 640 to 10000 range [S1]. Amazon Music accepts 3000 x 3000 inside its 1000 to 3200 range [S17]. |
| Apple conflict | Apple Music for Artists tells artists to use at least 4000 x 4000 [S5], while Apple's provider delivery page and asset guide allow a 1400 minimum and recommend 3000 or larger [S3] [S4]. TuneCore rejects art larger than 3000 x 3000 [S13]. A single 4000 x 4000 file therefore cannot satisfy both Apple's artist-facing page and TuneCore's upload cap. The provider delivery specification is the one used by distributors to deliver to Apple; for provider delivery and distributor upload routes, 3000 x 3000 is the common size that fits every published delivery-route range, but it does not satisfy the Apple Music for Artists 4000 x 4000 artist-facing recommendation [S5]. |
| Format conflict | DistroKid requires `.jpg` [S12]. TuneCore accepts JPG, PNG, or GIF [S13]. CD Baby accepts JPG or PNG [S14]. Amuse accepts PNG or JPEG [S15]. Spotify accepts TIFF, PNG, or JPG [S1]. Apple accepts JPEG or PNG (artist page also GIF) [S3] [S4] [S5]. Deezer accepts PNG or JPEG [S8]. YouTube accepts PNG or JPEG [S11]. Amazon Music requires JPEG with `.jpg` extension and says not to use `.jpeg` [S17]; the Resources page also instructs JPEG for `FrontCoverImage` [S9]. JPEG (`.jpg`) is the only format accepted by every listed route. |
| File-size limits | Amazon Music caps artwork at 10485760 bytes (10240 KB or 10 MB) [S17]; TuneCore requires under 10 MB [S13]; CD Baby requires under 36 MB [S14]; Deezer's label-delivery article allows up to 32 MB [S8]. The other pages checked do not publish a cover-art byte cap. TuneCore's under-10-MB limit is the tightest if 10 MB is read as 10,000,000 bytes, and Amazon Music's 10,485,760-byte cap is the tightest explicitly numbered cap; the Fruitboard 10,000,000-byte rule satisfies both readings. |
| Text rules | None of the sources checked publishes a percentage or area threshold for "text-heavy" artwork. The actual rule is narrower: text is restricted to permitted information (artist name, release title, exact matching metadata, and in some distributor rules credited contributors) and promotional/extra text is prohibited [S5] [S13] [S14] [S15] [S16]. |
| Color space | Spotify is the most specific: sRGB, 24 bits per pixel, color profiles applied directly, no embedded color profiles, and no orientation metadata [S1]. Apple requires RGB and rejects CMYK [S4]. Amazon Music requires RGB and says CMYK is not acceptable [S17]. DistroKid, TuneCore, and CD Baby require RGB [S12] [S13] [S14]. Deezer, TIDAL, and YouTube do not publish a color-space rule on the pages checked; distributor RGB rules apply [S8] [S11] [S6]. |

## 5. Common content rules across the sources

Every source that publishes content rules converges on the following
list. The rule is cited to the sources that state it; a service or distributor
that does not publish its own list is covered by the distributor rules on the
delivery route.

| Rule | Sources stating it |
| --- | --- |
| Only permitted text is allowed: artist name, release title, and text that exactly matches the release metadata; TuneCore allows artist name and release title or no text [S13]; CD Baby requires names/titles/version information to match release details [S14]; Amuse lists allowed credits and requires exact metadata spelling [S15]; Apple permits relevant artist/release/song information [S5]. | [S5] [S13] [S14] [S15] [S16] |
| No websites, URLs, email addresses, phone numbers, social-media handles, or contact information. | [S5] [S12] [S13] [S14] [S15] |
| No QR codes, UPC barcodes, or social-media logos/symbols. | [S12] [S14] [S15] |
| No streaming-store names, store logos (for example iTunes or Spotify), brand names, third-party logos, or advertising. | [S3] [S5] [S12] [S13] [S14] [S15] |
| No pricing, special offers, promotional messages, "new"/time-sensitive wording, or promises of extra content. | [S5] [S13] [S14] [S15] |
| No references to physical or digital formats or packaging (CD, DVD, vinyl, "Digital Exclusive", "Digital Version") or screenshots/photos of physical packaging with stickers. | [S5] [S12] [S13] [S14] [S15] |
| No dates or years for future releases, and no future-release dates. | [S3] [S5] [S15] |
| No blurry, pixelated, stretched, rotated, tilted, misaligned, carried-border, poorly cropped, or otherwise poor-quality images; do not upscale a smaller image. | [S1] [S4] [S5] [S12] [S13] [S14] [S15] |
| No nudity, sexually explicit content, graphic violence or gore, or other prohibited/illegal content. | [S2] [S5] [S12] [S14] [S15] |
| No copyrighted images or stock photography without distribution rights/permission. | [S12] [S13] [S14] [S15] |
| Do not mislead listeners (for example, depict or reference an artist who does not perform on the album) or use generic cover art. | [S3] [S5] |
| Do not reuse the same artwork for multiple releases; duplicate album art may be rejected. | [S12] |
| Parental Advisory / Explicit Content logo only when the release is explicit; no R/age-restriction movie logos. | [S5] [S15] [S16] |
| Cover text language must match release language (CD Baby rule). | [S14] |
| Artwork must be one image file, not multiple pages. | [S12] |

## 6. Strictest common denominator for Fruitboard release covers

### 6.1 Normative release-cover profile

Fruitboard should treat the following as the **release-cover validation
profile**. A file is accepted as a release cover only when every MUST rule
passes.

| Rule | Requirement | Reason and evidence |
| --- | --- | --- |
| **FC-1 Dimensions** | **MUST be exactly 3000 x 3000 pixels.** | This is the only size inside the intersection of the published provider-delivery and distributor upload ranges, excluding the Apple Music for Artists 4000 x 4000 artist-facing recommendation [S5] that conflicts with TuneCore's 3000 maximum as explained in section 6.3: CD Baby minimum 3000 [S14], Deezer independent minimum 3000 [S7], TuneCore maximum 3000 [S13], Amazon Music range 1000 to 3200 [S17], Amuse range 1400 to 6000 [S15], YouTube maximum 4098 and recommended minimum 1400 [S11], Spotify range 640 to 10000 [S1], Apple provider delivery recommended 3000 with a 1400 minimum [S3] [S4], and TIDAL carrying distributor rules. The exact size satisfies every published delivery-route range; larger files can fail TuneCore and Amazon Music, and smaller files fail CD Baby, Deezer independent, and the Apple/YouTube recommended targets. |
| **FC-2 Aspect ratio** | **MUST be 1:1 square** (follows from FC-1). | Spotify requires 1:1 [S1]; Apple requires square [S3] [S4] [S5]; YouTube requires 1:1 [S11]; DistroKid, TuneCore, CD Baby, and Amuse require a perfect square [S12] [S13] [S14] [S15]. |
| **FC-3 Format** | **MUST be JPEG with `.jpg` extension; do not use `.jpeg`.** | Amazon Music requires JPEG with `.jpg` extension and explicitly says not to use `.jpeg` [S17]; DistroKid accepts only `.jpg` [S12]; the Amazon Music Resources page instructs JPEG for `FrontCoverImage` [S9]. JPEG is accepted by every service/distributor listed; PNG is accepted by most routes but not DistroKid [S12] or Amazon Music's delivery requirement [S17]. Apple asks for 100% quality JPEG or PNG [S3] [S4]. |
| **FC-4 Color** | **MUST be RGB/sRGB, 8 bits per channel (24 bits per pixel), no alpha channel.** Convert pixels to sRGB and do not rely on CMYK, grayscale mode, or transparency. | Spotify requires sRGB, 24 bits per pixel, color profiles applied directly [S1]; Apple requires RGB and rejects CMYK [S4]; Amazon Music requires RGB and says CMYK is not acceptable [S17]; DistroKid, TuneCore, and CD Baby require RGB [S12] [S13] [S14]. TuneCore requires RGB even for black-and-white images [S13]. |
| **FC-5 Embedded metadata** | **MUST NOT contain an embedded ICC color profile or orientation metadata.** | Spotify states that embedded color profiles and orientation metadata are not supported [S1]. The pixels must already be in sRGB; strip EXIF orientation and embedded profiles on export. |
| **FC-6 File size** | **MUST be smaller than 10,000,000 bytes (conservatively below 10 MB).** | Amazon Music caps artwork at 10485760 bytes (10240 KB or 10 MB) [S17]; TuneCore requires smaller than 10 MB [S13]; CD Baby requires under 36 MB [S14]; Deezer label delivery allows up to 32 MB [S8]. Ten megabyte is the tightest published cap; because TuneCore does not define whether "10 MB" means decimal or binary megabytes, enforcing strictly fewer than 10,000,000 bytes satisfies both TuneCore's wording and Amazon Music's explicitly numbered 10,485,760-byte cap. |
| **FC-7 Resolution metadata** | **SHOULD carry 300 DPI metadata; MUST be at least 72 DPI if DPI metadata is present.** | TuneCore requires at least 72 DPI and says 300 DPI is better [S13]; YouTube recommends 1400 x 1400 at 300 DPI [S11]. Pixel dimensions remain the binding requirement; DPI metadata alone does not create detail. |
| **FC-8 No upscaling** | **MUST NOT enlarge a smaller source image to reach 3000 x 3000.** | Spotify says do not upscale [S1]; Apple says do not increase the size of a smaller image and rejects excessively blurry/pixelated images [S4]; CD Baby and Amuse warn that enlarging a smaller image reduces quality [S14] [S15]. |
| **FC-9 Content checklist** | **MUST pass the human content review in section 6.2 before the release is marked ready.** | Technical validation cannot detect logos, URLs, social handles, text/metadata mismatches, copyright issues, or misleading imagery. Those rules are published by Apple and the distributors [S3] [S5] [S12] [S13] [S14] [S15]. |

### 6.2 Human content-review checklist

The application should present this list next to the cover and require the
user to confirm it. These items cannot be proven by an image decoder alone.

- Only permitted text appears: artist name and release title exactly as
  entered in the release metadata, and any credited names allowed by the
  chosen distributor; no extra promotional text [S5] [S13] [S14] [S15].
- No URLs, QR codes, barcodes, social-media handles or logos, contact
  information, prices, store names/logos, brand names, or advertising
  [S3] [S5] [S12] [S13] [S14] [S15].
- No references to physical/digital formats or packaging, no future-release
  dates or years, and no time-sensitive promotional words such as "new"
  [S3] [S5] [S12] [S13] [S14] [S15].
- Image is sharp and clearly composed at thumbnail size, with no unintended
  borders, rotation, tilt, stretching, or crop [S4] [S5] [S12] [S13] [S14] [S15].
- No nudity, sexually explicit content, graphic violence, or illegal content
  [S2] [S5] [S12] [S14] [S15].
- The user owns or has written permission for all artwork and likenesses
  [S5] [S12] [S13] [S14] [S15].
- The artwork is not misleading, does not imply an uncredited performing
  artist, and is not reused from another release [S3] [S5] [S12].
- If a Parental Advisory or Explicit Content mark is present, the release is
  marked explicit; no movie age-rating logos [S5] [S15] [S16].
- Cover text is in the same language as the release metadata [S14].

### 6.3 Why 3000 x 3000 is chosen over 4000 x 4000

Apple Music for Artists asks for at least 4000 x 4000 [S5]. That is a real
Apple artist-facing recommendation and must not be hidden from the user.
However:

1. Apple's provider delivery specification, used by distributors, recommends
   3000 x 3000 or larger with a 1400 x 1400 minimum [S3] [S4].
2. TuneCore rejects covers larger than 3000 x 3000 [S13].
3. CD Baby and Deezer require at least 3000 x 3000 [S14] [S7].
4. Amazon Music accepts only 1000 x 1000 to 3200 x 3200 [S17].
5. YouTube rejects anything above 4098 x 4098 [S11].

Therefore no single file can satisfy both the Apple artist-facing 4000 px
minimum and TuneCore's 3000 px maximum. 3000 x 3000 is the only portable
release-cover size that satisfies every published provider-delivery and
distributor upload range in this research (excluding the Apple Music for
Artists 4000 x 4000 artist-facing recommendation [S5]). If the owner later
wants an Apple-first export, Fruitboard should
treat that as a separate optional export derived from the same artwork, not
as the default stored release cover, and should warn that TuneCore rejects
it.

## 7. Recommendation for a non-conforming image

The owner decision requires the stored cover to match the streaming standard
exactly. The application should therefore **reject a non-conforming image
non-destructively and refuse to store it as a release cover by default**,
rather than silently resizing, cropping, upscaling, or accepting it with only
a warning.

Recommended behavior:

1. **Validate before copying.** When the user picks a file, validate the
   deterministic technical rules FC-1 through FC-8 before copying anything
   into managed release-cover storage. Leave the source file untouched.
2. **Reject with specific, actionable reasons.** Show each failed rule in
   plain language, for example: "Image is 4096 x 4096; Fruitboard release
   covers must be exactly 3000 x 3000 because one of the major distributors
   rejects larger files." Do not use a generic "invalid image" message.
3. **Do not auto-resize, auto-crop, or upscale.** Automatic cropping can cut
   artwork or text; automatic upscaling violates Spotify and Apple guidance
   [S1] [S4]; automatic conversion can silently change what the user intended.
   A warning-only path that stores a non-conforming cover would contradict the
   owner's exact-format requirement.
4. **Offer an explicit fix option only as a separate user action.** If the
   product later adds a fix flow, it must be opt-in and must:
   - create a new derived copy rather than overwrite the user's original;
   - never upscale a smaller source (FC-8) [S1] [S4];
   - require the user to confirm any crop rectangle interactively, because
     cropping changes the artwork; and
   - write the validated copy as the release cover, keeping the original
     separately identified as the source image (not as a cover), if the user
     chooses to keep it in the library.
5. **Run the human checklist after technical validation.** Technical checks
   can pass an image that still contains a URL, a logo, or mismatched text;
   the user must confirm the content checklist in section 6.2 before the
   release can show the cover as release-ready [S3] [S5] [S12] [S13] [S14] [S15].
6. **Report unsupported checks honestly.** The application should not claim
   to verify copyright ownership, misleading imagery, or every text/metadata
   match automatically. Those remain user attestations with a visible
   checklist.

Comparison of options:

| Option | Result | Recommendation |
| --- | --- | --- |
| Reject non-conforming file, keep source untouched, show exact failed rules | Stored cover always conforms; no silent artwork mutation; user can fix in their editor and re-pick | **Recommended.** Matches the exact-format owner decision and preservation rules. |
| Warn but store/use the file | Cover can fail distributor or store review; contradicts the exact-format requirement | Not recommended. |
| Auto-resize or auto-crop | Can upscale (forbidden by Spotify/Apple guidance), crop text/art, or silently alter the artwork; distributor auto-adjust warnings show the risk [S12] | Not recommended as default. |
| Auto-convert to conforming copy | Better than storing bad art, but still silent mutation and can hide crop/color decisions | Not recommended as automatic behavior. |
| Keep original plus validated copy, explicit conversion | Preserves original and produces a conforming release asset, but adds storage and a conversion UI; must never upscale or crop without confirmation | Acceptable only as an explicit optional fix flow; the default pick action should remain reject-with-guidance. |

## 8. What Fruitboard can validate automatically

| Check | Automatic? | Notes |
| --- | --- | --- |
| File is decodable JPEG and extension is `.jpg` | Yes | FC-3. Also reject mismatched/malformed files; Amazon Music says not to use `.jpeg` [S17]. |
| Pixel width and height are exactly 3000 x 3000 | Yes | FC-1 and FC-2. |
| Color model is RGB/sRGB 8 bits per channel, no alpha | Yes | FC-4. Reject CMYK, grayscale, indexed, or alpha-bearing images; Amazon Music and Apple reject CMYK [S4] [S17]; convert only in an explicit opt-in fix flow. |
| No embedded ICC profile and no EXIF orientation tag | Yes | FC-5; Spotify does not support embedded profiles or orientation metadata [S1]. |
| Byte size is below 10,000,000 bytes | Yes | FC-6; TuneCore under 10 MB [S13] and Amazon Music at most 10,485,760 bytes [S17]. |
| DPI metadata is at least 72 (warn if below 300) | Yes, when metadata is present | FC-7; TuneCore and YouTube recommendations [S11] [S13]. |
| Source was not upscaled | Partly | The app cannot prove provenance from a single file. It can warn when the picked file is below 3000 px (rejected by FC-1) or flag low-detail images heuristically; do not claim certainty. |
| Content rules (URLs, logos, text metadata match, copyright, misleading art, explicitness) | No reliable automatic check | Present the checklist in section 6.2 and record the user's confirmation. |

## 9. Open questions and values not verified

- **Spotify numeric recommended size:** Spotify's cover-art page says "the
  highest resolution available" and accepts 640 to 10000 px [S1]; it does not
  publish a 3000 x 3000 recommendation. The 3000 figure for Spotify comes from
  distributor guidance, not from Spotify's own page.
- **Spotify maximum file size:** not published on the cover-art page checked
  [S1].
- **Apple maximum file size:** not published on the cited Apple pages
  [S3] [S4] [S5]. Apple's artist page recommends at least 4000 x 4000 [S5],
  conflicting with provider delivery guidance and TuneCore's 3000 cap
  [S3] [S4] [S13].
- **TIDAL:** its public Upload support article publishes no pixel dimensions,
  format, color space, file-size limit, or content rules [S6]. The values in
  this document for TIDAL come from distributor rules; TIDAL-specific values
  beyond the public article were not verified from a primary TIDAL source.
- **Amazon Music:** Amazon Music's Music Central Content Delivery Guide File
  Transfer page publishes artwork requirements: JPEG with `.jpg` extension
  (not `.jpeg`), RGB with CMYK not acceptable, 1000 x 1000 minimum and
  3200 x 3200 maximum, and at most 10485760 bytes (10240 KB or 10 MB) [S17].
  The public Amazon Music pages checked do not publish an aspect ratio or
  cover-specific content rules [S9] [S10] [S17]; distributor values supply the
  square aspect ratio and content rules.
- **Deezer color space, aspect ratio, recommended size, and content rules:**
  not stated in the cited Deezer articles [S7] [S8]. Its label-delivery
  article gives a 500 to 4096 px range and 32 MB cap [S8], while the
  independent-artist article gives a 3000 x 3000 minimum [S7]; the articles do
  not state whether those are the same ingestion pipeline.
- **YouTube Music color space, maximum file size, and content rules:** not
  published on the cited YouTube help page [S11].
- **Amuse color space and maximum file size:** not published in the Amuse
  artwork guidelines checked [S15].
- **DistroKid maximum file size and DPI:** not published on the DistroKid
  artwork article checked [S12].
- **"Text-heavy" limit:** no source checked publishes a numeric limit on the
  amount of text. The enforceable rule is the permitted-text list in
  section 5 and section 6.2, not a percentage threshold.
- **Owner decision needed later:** whether Fruitboard should also offer an
  optional Apple-first 4000 x 4000 export, given that TuneCore rejects it and
  Apple's own pages disagree on 1400/3000 versus 4000. This document
  recommends keeping 3000 x 3000 as the stored release cover and not adding a
  second export until requested.

## 10. Sources and check dates

All sources were checked on **15 December 2026**.

| ID | Publisher | Source | URL | Date checked |
| --- | --- | --- | --- | --- |
| S1 | Spotify for Artists | Cover art requirements | <https://support.spotify.com/us/artists/article/cover-art-requirements/> | 2026-12-15 |
| S2 | Spotify for Artists | Prohibited content | <https://support.spotify.com/us/artists/article/prohibited-content/> | 2026-12-15 |
| S3 | Apple Music Provider Support | Digital packaging for music (Artwork) | <https://itunespartner.apple.com/music/support/5215-digital-packaging-music> | 2026-12-15 |
| S4 | Apple | Apple Video and Audio Asset Guide, Music Album Cover Art Profile | <https://help.apple.com/itc/videoaudioassetguide/en.lproj/static.html> | 2026-12-15 |
| S5 | Apple Music for Artists | Album cover art on Apple Music | <https://artists.apple.com/support/1120-cover-art> | 2026-12-15 |
| S6 | TIDAL Support | Tidal Upload | <https://support.tidal.com/hc/en-us/articles/26542012438673-Tidal-Upload> | 2026-12-15 |
| S7 | Deezer for Creators | How To Add Your Own Independent Music To Deezer | <https://creatorsupport.deezer.com/hc/en-us/articles/5927556644125-How-To-Add-Your-Own-Independent-Music-To-Deezer> | 2026-12-15 |
| S8 | Deezer for Creators | How To Add Music To Deezer Through A Label | <https://creatorsupport.deezer.com/hc/en-us/articles/5928712530077-How-To-Add-Music-To-Deezer-Through-A-Label> | 2026-12-15 |
| S9 | Amazon Music Music Central | Content Delivery Guide: Resources (Artwork Reference) | <https://musiccentral.amazon.com/help/content-delivery-guide/resources> | 2026-12-15 |
| S10 | Amazon Music for Artists | FAQs | <https://artists.amazonmusic.com/faqs> | 2026-12-15 |
| S11 | YouTube Help | File format for resources (Album artwork) | <https://support.google.com/youtube/answer/3506725?hl=en> | 2026-12-15 |
| S12 | DistroKid Help Center | What Are the Requirements for Album Artwork? | <https://support.distrokid.com/hc/en-us/articles/360013534334-What-Are-the-Requirements-for-Album-Artwork> | 2026-12-15 |
| S13 | TuneCore Support | What are TuneCore's cover art formatting requirements? | <https://support.tunecore.com/hc/en-us/articles/115006685728-What-are-TuneCore-s-cover-art-formatting-requirements> | 2026-12-15 |
| S14 | CD Baby Help Center | What are the cover art requirements for my release? | <https://support.cdbaby.com/hc/en-us/articles/360037660592-What-are-the-cover-art-requirements-for-my-release> | 2026-12-15 |
| S15 | Amuse Support | Artwork Guidelines | <https://support.amuse.io/en/articles/107739-what-is-important-when-it-comes-to-artwork> | 2026-12-15 |
| S16 | Amuse Support | Upload Music to Amuse: A Step-by-Step Guide (Cover Art) | <https://support.amuse.io/en/articles/107727-upload-music-to-amuse-a-step-by-step-guide> | 2026-12-15 |
| S17 | Amazon Music Music Central | Content Delivery Guide: File Transfer (Acceptable Asset Formats - Artwork) | <https://musiccentral.amazon.com/help/content-delivery-guide/file-transfer> | 2026-12-15 |
