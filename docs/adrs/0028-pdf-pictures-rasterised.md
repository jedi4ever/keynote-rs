# 0028. PDF pictures are rasterised for browsers

Status: accepted (2026-12-31).

## Context

Keynote stores some pictures as PDF: vector art, pasted diagrams, charts drawn by older
Keynote versions (Keynote 2-4 decks of the public corpus keep them in the package next to
the XML as `imagedDrawable*.pdf`; Keynote 6+ decks would keep them in `Data/`, the public
corpus has none there). Chrome and Firefox do not show a PDF in `<img>`, so those pictures were
missing in every browser-facing output; a slide whose picture is a full-slide PDF showed as
an empty slide. TIFF already had the same problem and goes through one door,
`keynote_render::browser_bytes` / `browser_mime`, used by `kn serve`, `kn html` (folder and
single file), `kn export` and the WebAssembly player.

The `kn` binary is one static file and the web player is `wasm32-unknown-unknown`, so the
rasteriser must be pure Rust, build for wasm, need no system library, and pass `make deny`
(permissive licences only, ADR 0014; no advisory ignores).

## Decision

- **`hayro` 0.10** (pure Rust, MIT OR Apache-2.0, `#![forbid(unsafe_code)]`, CPU rendering
  through `vello_cpu`) renders the first page. Its tree, checked in a scratch crate with
  `cargo generate-lockfile` before adding it, holds only MIT/Apache-2.0/BSD/Zlib/ISC/
  Unicode-3.0 crates (several dual-licensed with 0BSD or Unlicense, which `deny.toml`
  accepts through the MIT side) and no `-sys` crate.
- **Native builds only.** hayro builds for wasm32 unchanged, but it made the web player's
  module four times bigger (below) and the web smoke test's `file://` run, where the module
  is a base64 script, then no longer opened a deck within its 20 s virtual-time budget
  (0 of 4 runs; 4 of 4 with 60 s; with the module as before, 7 of 8 at 20 s on the same
  box, the one failure right after a fresh build). So `hayro` is a dependency for
  `cfg(not(target_arch = "wasm32"))` only, and in the wasm build `browser_bytes` hands a
  PDF over unchanged, as before this ADR: the web player still shows no PDF pictures.
  Moving the dependency back to `[dependencies]` and dropping the `cfg` attributes turns
  them on there.
- **Features.** `default-features = false, features = ["embed-fonts"]`: the 14 standard
  PDF fonts are built in (Foxit fonts from PDFium, BSD-3-Clause), for PDFs that name
  Helvetica or Times without embedding them. `embed-cmaps` (the predefined CJK CMaps,
  about 400 KB) stays off.
- **The door.** On native builds `browser_bytes` sends an entry ending in `.pdf` (any
  case) to `browser_pdf::pdf_to_png`; the PNG it returns is then served as `image/png` by
  `browser_mime`, as for TIFF. `kn media -o DIR --png` writes `NAME.png` for such entries.
- **Size and limits.** Two pixels per PDF point (sharp on high-density screens), scaled
  down so the longest side stays at most 4096 pixels (at most 16.8 million pixels, under
  `MAX_PIXELS` of the TIFF path). A page whose width or height is not a finite number from
  0.5 to 14 400 points (PDF's own limit) is not rendered.
- **Transparency.** The page is drawn on a transparent background and written as 8-bit
  RGBA PNG (`vello_cpu`'s encoder un-premultiplies; a page without any transparent pixel
  is written as RGB), so art without a background lets the slide show through.
- **Failure.** Bytes that do not start with `%PDF`, that do not parse, have no page, or
  render to an empty pixmap pass through unchanged (the browser then shows nothing, as
  before). The rasteriser runs inside `catch_unwind`, so a panic in it on hostile input
  cannot take `kn serve` down; the PDF then also passes through.

## Not covered

- Only the first page. Keynote's PDF pictures are one page; a multi-page PDF shows page 1.
- No CJK predefined CMaps (see above); text in such PDFs may be missing. Embedded fonts
  (Type 1, TrueType, CFF, Type 3) are drawn by hayro; what hayro does not support (for
  example isolated and knockout transparency groups) is drawn as hayro draws it.
- The colour profile is not carried over (sRGB output), as for TIFF.
- A hostile PDF is bounded in pixels, not in time: a page with a huge content stream
  takes as long as hayro needs.
- Media rendered in a fixed raster: zooming far into the viewer shows pixels.

## Consequences

- PDF pictures show in `kn serve`, `kn html` (folder and single file) and exported zips;
  not in the web player (see Native builds only).
- Size is the price. Measured when this was added (x86-64 Linux, release): the stripped `kn`
  binary went from 3.3 MB to 9.8 MB (unstripped 4.0 to 13.0 MB). With hayro the web
  player's wasm module (after `wasm-opt -Oz`) would go from 1.10 MB to 4.43 MB, 0.48 MB to
  1.87 MB gzipped; gated, it is unchanged. The growth is spread over hayro's parts (PDF
  syntax and filters, JPEG, JPEG 2000, JBIG2 and CCITT image decoders, font parsing, colour
  management, the `vello_cpu` rasteriser with its SIMD variants), so no single feature
  switch removes most of it.
- The web player's `THIRD-PARTY-LICENSES.md` is unchanged (hayro is not in it).
- Tests build their PDFs by hand (`iwork_testkit::one_page_pdf`), never from the corpus.
