# Format notes

Facts about the Keynote file formats, each with its source. Sources:

- **cupertino**: den-frie-vilje/cupertino-files `FORMAT.md` (MIT), the IWA format spec.
- **obriensp**: obriensp/iWorkFileFormat `Docs/index.md` (MIT, 2013).
- **TN2067**: Apple Technical Note TN2067, Keynote 1.x XML file format (APXL schema).
- **corpus**: checked on the libetonyek-test corpus (ADR 0003), with the file count.

| File | Covers |
| --- | --- |
| [package.md](package.md) | containers per generation, root files |
| [iwa.md](iwa.md) | Snappy chunks, archive stream, object identifiers |
| [keynote-iwa.md](keynote-iwa.md) | Keynote 6+ document, show and slide tree |
| [apxl.md](apxl.md) | Keynote 1 to 5 XML slide list |
| [apxl1.md](apxl1.md) | Keynote 1 objects, styles, bullets, backgrounds, tables |
- [apxl-tables.md](apxl-tables.md): tables in Keynote 2-5 XML
- [charts.md](charts.md): charts in Keynote 2-5 XML and Keynote 6+ (`TSCH`)
- [apxl-animation.md](apxl-animation.md): transitions and builds in Keynote 2-5 XML
- [fonts.md](fonts.md): faces, fallback fonts and line placement (renderer)
