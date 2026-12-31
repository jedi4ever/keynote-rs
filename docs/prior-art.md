# Prior art

Other projects that read, write, show or document Apple Keynote files, what each does, its
licence, and what we may take from it. The rule for using them is ADR 0037 (with ADR 0002):
facts and ideas only, never code or schema text, and a fact enters `docs/format/` only once
a corpus file confirms it.

Licences are as GitHub reported them on 2026-12-31. "Read" means what we have looked at so
far, so nobody has to guess what influenced this code.

## Official

| Project | What it is | Licence | Use for us | Read so far |
| --- | --- | --- | --- | --- |
| [apple/creator-studio-doc-format](https://github.com/apple/creator-studio-doc-format) | Apple's Python library for Keynote Interchange Format (`.keyx`, a documented JSON bundle): read, create, edit; no Mac needed | Apache-2.0 | Later (owner's call): the documented format as a reference, a format `kn` could read, a way to write decks | README only |
| [Creator Studio Document Exporting API](https://developer.apple.com/documentation/creatorstudiodocumentexportingapi) | Apple's web service: `.key` to PDF, `.key` to `.keyx`, `.keyx` to `.key`; needs a paid developer account and a key; files are stored on Apple's servers while converting | Apple's terms (not read) | Later (owner's call): Apple's own reading and rendering of a deck as the oracle | overview and set-up pages |

## Readers and converters

| Project | What it is | Licence | Use for us | Read so far |
| --- | --- | --- | --- | --- |
| [libetonyek](https://wiki.documentfoundation.org/DLP/Libraries/libetonyek) | LibreOffice's C++ import library for Keynote, Pages, Numbers | MPL-2.0 | Its OUTPUT as an oracle and its test decks as corpus (ADR 0003); never its code | output traces only |
| [psobot/keynote-parser](https://github.com/psobot/keynote-parser) | Python: unpacks a `.key` to YAML and repacks it; carries message definitions extracted from Apple's applications | none stated | Ideas (unpack and repack, decks as text in Git); its documentation and issue tracker; not its code (no licence) and not its definitions | description only |
| [meteorlxy/keynote-parser](https://github.com/meteorlxy/keynote-parser) | TypeScript port of the above | MIT | Hints, under ADR 0037 | description only |
| [Lotes/keynote-archives](https://github.com/Lotes/keynote-archives) | TypeScript: unzip, dechunk and decode IWA archives; built for a browser-based inspector | MIT | Hints; the idea of an inspector view in our web player | description only |
| [masaccio/numbers-parser](https://github.com/masaccio/numbers-parser) | Python reader and writer for Numbers files (same container, tables); decrypts password-protected files | MIT (text in `LICENSE.rst`; GitHub says not detected) | Public password-protected samples with stated passwords (data, never committed) | `tests/data/encrypted*.numbers` and the password arguments in `tests/test_encrypted.py` (ADR 0044); no other code |
| [obriensp/iWorkFileFormat](https://github.com/obriensp/iWorkFileFormat) | Documentation of the iWork '13 container (IWA, Snappy framing, object index) | MIT | Already a cited source for the container (ADR 0002) | format notes; `iWork Encrypted Stream.md` (a pointer only) and `Crypto/NSData+IWCrypto.m` (77 lines: entry layout of encrypted files, ADR 0044) |
| [openwall/john](https://github.com/openwall/john) `run/iwork2john.py` | Password-hash extractor for iWork files | its header: redistribution and use permitted | The fixed PBKDF2 salt of iWork '09 locks (ADR 0044) | the first 80 lines of that script; no other file |
| Apple, iWork Programming Guide (iWork '06 XML) | Apple's published overview of the Keynote 2 XML | Apple documentation (ADR 0002 names it) | `key:presentation` attributes | the example and text around `key:play-mode` (ADR 0044) |
| cupertino-files | TypeScript reader with published format notes and test fixtures | see its repository | Already a cited source for IWA notes; fixtures used read-only as extra public samples | format notes (including the character property field list, hints for ADR 0038), fixtures (census of character property values; ADR 0041: census of drawable descriptions, locks, title/caption holders, slide-number fields and paragraph borders, by `kn dump` only, no notes read; census of charts for ADR 0042: two; table merges, formats, controls and rules from its Numbers fixtures and their previews, ADR 0040), `fixtures/ATTRIBUTION.md` (which fixture holds what; a few entries name stored fields, not used as facts); ADR 0043: its comment-bearing Keynote fixtures and two Pages documents with text comments, by `kn dump` only; ADR 0045: census of text box columns and paragraph-style fields, and the Hebrew line of its right-to-left Pages seed, by `kn dump` only; that seed's own text names one stored field, not used as a fact |
| iwork-rs, patrickomatic/iwork | Rust readers | see their repositories | None so far | not read |
| Docling Keynote backend, `iwaread` (Go) | Text, tables and notes to Markdown for AI pipelines | see their repositories | None: text extraction only | descriptions only; the file list of Docling's test data (its chart sample is Apache Tika's) |
| [Apache Tika](https://github.com/apache/tika) | Java content extraction; its tests carry public iWork files | Apache-2.0 | Test files as extra public samples (data, never committed) | `testNumbers2013.numbers`, `testNumbersCharts.numbers` (chart number formats, ADR 0042); `testPagesPwdProtected.pages` and the one comment in `IWorkParserTest.java` that states its password, five public Keynote 2-5 decks (show-settings census, ADR 0044); no other code |
| `@filens/iwork`, `@file-viewer/renderer-iwork` | TypeScript in-browser previews of Keynote, Pages and Numbers | see their repositories | The closest to what we do; candidates to score on the public set with our thumbnail tool | descriptions only |
| yijiezhong/Keynote | Rust CLI for reading and editing `.key` files | see its repository | None so far | description only |

## Around Keynote

| Project | What it is | Licence | Use for us | Read so far |
| --- | --- | --- | --- | --- |
| [kevinastuhuaman/apple-keynote-motion](https://github.com/kevinastuhuaman/apple-keynote-motion) | A Codex skill that creates and verifies builds and transitions in Keynote | MIT | Hints on builds, transitions and Magic Move, our weakest-evidenced area | description only |
| [taylorivanoff/icloud-keynote-windows](https://github.com/taylorivanoff/icloud-keynote-windows) | A Windows shell around Apple's iCloud Keynote web application | MIT | None as code; iCloud Keynote is another source of Apple's own rendering (needs an Apple account) | description only |
| happitec-inc/md2keyx, johhhhnny/keyflow, Get-Sybers/Studio-docs | Tools and an independent implementation around `.keyx` | see their repositories | With the `.keyx` work, later | names only |

## Where we differ

- Three generations (Keynote 1, 2-5, 6+) in one model, rendered to HTML locally, offline
  and in the browser; none of the above does that.
- A measured score against Keynote's own thumbnails on a large collection.
- Read-only: several of the above write or edit decks, we do not (yet).
- Keynote only: no Pages or Numbers.
