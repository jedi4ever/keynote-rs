# How it works

```text
.key (zip | folder) --package--> entries --+-- presentation.apxl / index.apxl(.gz) --> APXL XML
                                           +-- Index/*.iwa --chunks--> archive stream --> objects
```

1. `iwork_core::package::Package` opens a zip, a zip with a nested `Index.zip`, or a bundle
   folder, and presents one list of entry names relative to the document root.
2. `keynote::Generation` is decided by the root file: `presentation.apxl` (Keynote 1),
   `index.apxl` (Keynote 2-5) or `Index/Document.iwa` (Keynote 6+).
3. For IWA, every `Index/*.iwa` is decompressed (Snappy chunks) and split into archived
   objects (`ArchiveInfo` + payloads); `ObjectStore` indexes them by identifier. Components
   with another codec are listed as opaque, damaged ones with their error.
4. Payloads are read with the schema-less protobuf reader (ADR 0005).
5. Slides: the XML `slide-list` children (Keynote 1-5), or document -> show -> slide tree
   (Keynote 6+), see `docs/format/keynote-iwa.md` and `apxl.md`.
6. Slide text: visible drawables per generation into `TextBlock`s, notes separately
   (ADR 0009, `docs/format/*`).
7. Tables: one model for every generation (ADR 0010, `docs/format/apxl-tables.md`,
   `keynote-iwa.md`).
8. Comments: sticky notes (XML) and type-2014 drawables with authors (IWA).
9. Masters: named master slides and each slide's master, for all generations.
10. Geometry: slide size and object frames in points (ADR 0011).
11. Text styles: paragraphs of runs with resolved character styles (ADR 0012).
12. `make differential` compares slide count, slide text, tables, comments and their places, masters,
    geometry and styles with libetonyek's `.raw` traces.

Limits: every size read from a file is checked against `Limits` before allocating.
