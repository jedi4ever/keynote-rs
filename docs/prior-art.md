# Prior art

Other projects that read, write, show or document Apple Keynote files, what each does, its
licence, and what we may take from it. The rule for using them is ADR 0037 (with ADR 0002):
facts and ideas only, never code or schema text, and a fact enters `docs/format/` only once
a corpus file confirms it.

Licences are as GitHub reported them on 2026-12-31 (`gh api repos/OWNER/NAME --jq
.license.spdx_id`); a project without a licence file is "none stated". "Read" means what we
have looked at so far, so nobody has to guess what influenced this code. Rows marked
*survey* were added from the [capability survey](#the-capability-survey-31-december-2026):
for those only the documents named were read, never code.

## Official

| Project | What it is | Licence | Use for us | Read so far |
| --- | --- | --- | --- | --- |
| [apple/creator-studio-doc-format](https://github.com/apple/creator-studio-doc-format) | Apple's Python library for Keynote Interchange Format (`.keyx`, a documented JSON bundle): read, create, edit; no Mac needed | Apache-2.0 | Later (owner's call): the documented format as a reference, a format `kn` could read, a way to write decks | README; the survey read its API reference topic list and the `.keyx` release notes as a list of features only (no schema, no format detail; ADR 0037 leaves the format docs to the owner) |
| [Creator Studio Document Exporting API](https://developer.apple.com/documentation/creatorstudiodocumentexportingapi) | Apple's web service: `.key` to PDF, `.key` to `.keyx`, `.keyx` to `.key`; needs a paid developer account and a key; files are stored on Apple's servers while converting | Apple's terms (not read) | Later (owner's call): Apple's own reading and rendering of a deck as the oracle | overview and set-up pages |

## Readers and converters

| Project | What it is | Licence | Use for us | Read so far |
| --- | --- | --- | --- | --- |
| [libetonyek](https://wiki.documentfoundation.org/DLP/Libraries/libetonyek) | LibreOffice's C++ import library for Keynote, Pages, Numbers | MPL-2.0 | Its OUTPUT as an oracle and its test decks as corpus (ADR 0003); never its code | output traces only |
| [psobot/keynote-parser](https://github.com/psobot/keynote-parser) | Python: unpacks a `.key` to YAML and repacks it; carries message definitions extracted from Apple's applications | none stated (its README says MIT, but there is no licence file) | Ideas (unpack and repack, decks as text in Git); its documentation and issue tracker; not its code (no licence) and not its definitions | description only; the survey read its README and issue titles |
| [meteorlxy/keynote-parser](https://github.com/meteorlxy/keynote-parser) | TypeScript port of the above | MIT | Hints, under ADR 0037 | description only |
| [pranaygp/keynote-parser](https://github.com/pranaygp/keynote-parser) | Node decoder of Keynote's stored objects | none stated | Its README and issues only | README (*survey*) |
| [Lotes/keynote-archives](https://github.com/Lotes/keynote-archives) | TypeScript: unzip, dechunk and decode IWA archives; built for a browser-based inspector | MIT | Hints; the idea of an inspector view in our web player | description only |
| [masaccio/numbers-parser](https://github.com/masaccio/numbers-parser) | Python reader and writer for Numbers files (same container, tables); decrypts password-protected files | MIT (text in `LICENSE.rst`; GitHub says not detected) | Public password-protected samples with stated passwords (data, never committed) | `tests/data/encrypted*.numbers` and the password arguments in `tests/test_encrypted.py` (ADR 0044); no other code |
| [obriensp/iWorkFileFormat](https://github.com/obriensp/iWorkFileFormat) | Documentation of the iWork '13 container (IWA, Snappy framing, object index) | MIT | Already a cited source for the container (ADR 0002) | format notes; `iWork Encrypted Stream.md` (a pointer only) and `Crypto/NSData+IWCrypto.m` (77 lines: entry layout of encrypted files, ADR 0044) |
| [openwall/john](https://github.com/openwall/john) `run/iwork2john.py` | Password-hash extractor for iWork files | its header: redistribution and use permitted | The fixed PBKDF2 salt of iWork '09 locks (ADR 0044) | the first 80 lines of that script; no other file |
| Apple, iWork Programming Guide (iWork '06 XML) | Apple's published overview of the Keynote 2 XML | Apple documentation (ADR 0002 names it) | `key:presentation` attributes | the example and text around `key:play-mode` (ADR 0044) |
| [den-frie-vilje/cupertino-files](https://github.com/den-frie-vilje/cupertino-files) | TypeScript reader and writer for Pages, Numbers and Keynote (IWA), with published format notes and test fixtures | MIT | Already a cited source for IWA notes; fixtures used read-only as extra public samples | format notes (including the character property field list, hints for ADR 0038), fixtures (census of character property values; ADR 0041: census of drawable descriptions, locks, title/caption holders, slide-number fields and paragraph borders, by `kn dump` only, no notes read; census of charts for ADR 0042: two; table merges, formats, controls and rules from its Numbers fixtures and their previews, ADR 0040), `fixtures/ATTRIBUTION.md` (which fixture holds what; a few entries name stored fields, not used as facts); ADR 0043: its comment-bearing Keynote fixtures and two Pages documents with text comments, by `kn dump` only; ADR 0045: census of text box columns and paragraph-style fields, and the Hebrew line of its right-to-left Pages seed, by `kn dump` only; that seed's own text names one stored field, not used as a fact; the survey read `docs/COVERAGE.md` (feature rows only). Since then briefs forbid its `docs/FORMAT.md`, `proto/`, `research/` and `fixtures/ATTRIBUTION.md` |
| [zebra-pig/iwork-rs](https://github.com/zebra-pig/iwork-rs) | Rust reader and writer for all three apps, CLI `iwork` | MIT | Hints (merged cells, formulas) | README (*survey*) |
| [patrickomatic/iwork](https://github.com/patrickomatic/iwork) | Rust: metadata, theme, slide titles, text, image alt text | MIT | Hints (alt text) | README (*survey*) |
| [docling-project/docling](https://github.com/docling-project/docling) Keynote backend | Text, tables, notes and chart data to a document model for AI pipelines | MIT | None: text extraction only | descriptions; the file list of its test data (its chart sample is Apache Tika's); supported-formats and options pages (*survey*) |
| [wmentor/iwaread](https://github.com/wmentor/iwaread) | Go: iWork to Markdown | MIT | None: text extraction only; it vendors Apple message definitions (not opened) | README (*survey*) |
| [mdgate/converters](https://github.com/mdgate/converters) `@mdgate/keynote` | TypeScript: slide text and tables to Markdown | MIT | None: text extraction only | package README (*survey*) |
| [6over3/WorkKit](https://github.com/6over3/WorkKit) | Swift: iWork content visitor, previews, metadata | AGPL-3.0 | Copyleft: its documentation only | README (*survey*) |
| [opendocument-app/OpenDocument.core](https://github.com/opendocument-app/OpenDocument.core) | C++ documents to HTML; iWork text and tables, password-protected files | MPL-2.0 | None so far | README format table (*survey*) |
| [dunhamsteve/iwork](https://github.com/dunhamsteve/iwork) | Go: Pages to HTML | MIT | None: no Keynote | README (*survey*) |
| [holman/rapinoe](https://github.com/holman/rapinoe) | Ruby: slide count, embedded previews, theme colours | MIT | None so far | README (*survey*) |
| [Apache Tika](https://github.com/apache/tika) | Java content extraction; its tests carry public iWork files | Apache-2.0 | Test files as extra public samples (data, never committed) | `testNumbers2013.numbers`, `testNumbersCharts.numbers` (chart number formats, ADR 0042); `testPagesPwdProtected.pages` and the one comment in `IWorkParserTest.java` that states its password, five public Keynote 2-5 decks (show-settings census, ADR 0044); no other code |
| [orca-zhang/filens](https://github.com/orca-zhang/filens) (`@filens/iwork`) | Local preview of many formats; Keynote, Pages and Numbers in the browser, with a password prompt and comment replies | MIT | The closest to what we do; a candidate to score on the public set with our thumbnail tool | README, support matrix (*survey*) |
| [flyfish-dev/iwork-viewer](https://github.com/flyfish-dev/iwork-viewer) (`@file-viewer/renderer-iwork`) | Browser renderer for iWork '09 XML and IWA | Apache-2.0 | A candidate to score with our thumbnail tool | README, npm readme (*survey*) |
| [p10node/office-engine](https://github.com/p10node/office-engine) (`@p10node/convert`) | Browser office suite; shows `.key` read-only by converting it to PPTX; slide numbers, merged cells | MIT | Hints; a candidate to score | README, `docs/features.md`, release notes (*survey*) |
| [iotaish/key2pdf](https://github.com/iotaish/key2pdf) | JavaScript: `.key` to PDF through a canvas, or the embedded Quick Look PDF | Apache-2.0 named in a one-line `LICENSE` without the licence text (GitHub: not detected) | Hints (slide numbers, underline, strike-through); a candidate to score | README (*survey*) |
| [bramble-apps/bramble-office](https://github.com/bramble-apps/bramble-office) (Keydeck) | Desktop, web and Android app that opens, edits, plays and saves `.key`, with Magic Move and other transitions | GPL-3.0 | Copyleft: its documentation only; shows Magic Move playback is doable | README (*survey*) |
| [yijiezhong/Keynote](https://github.com/yijiezhong/Keynote) | Rust CLI for reading and editing `.key` files (some commands drive Keynote) | MIT | None so far | README command list (*survey*); not its format report |

## Around Keynote

| Project | What it is | Licence | Use for us | Read so far |
| --- | --- | --- | --- | --- |
| [kevinastuhuaman/apple-keynote-motion](https://github.com/kevinastuhuaman/apple-keynote-motion) | A Codex skill that creates and verifies builds and transitions in Keynote | MIT | Hints on builds, transitions and Magic Move, our weakest-evidenced area | description only |
| [taylorivanoff/icloud-keynote-windows](https://github.com/taylorivanoff/icloud-keynote-windows) | A Windows shell around Apple's iCloud Keynote web application | MIT | None as code; iCloud Keynote is another source of Apple's own rendering (needs an Apple account) | description only |
| [DominikPeters/keynote-clipboard](https://github.com/DominikPeters/keynote-clipboard) | Keynote's clipboard (shapes, connection lines, images) to SVG and TikZ | MIT | Hints on connection lines | README (*survey*) |
| [Arkanji/iwork-studio](https://github.com/Arkanji/iwork-studio) | MCP tools that edit iWork files, mostly by driving the apps | MIT | None so far | README (*survey*) |
| [happitec-inc/md2keyx](https://github.com/happitec-inc/md2keyx) | Markdown to `.keyx` with Apple's library | MIT | With the `.keyx` work, later | README (*survey*) |
| [johhhhnny/keyflow](https://github.com/johhhhnny/keyflow) | SVG decks to `.keyx`; builds faked as Magic Move frames | Apache-2.0 | With the `.keyx` work, later | README (*survey*) |
| [Get-Sybers/Studio-docs](https://github.com/Get-Sybers/Studio-docs) | Swift implementation of the `.keyx` package | Apache-2.0 | With the `.keyx` work, later | README (*survey*) |

## The capability survey (31 December 2026)

One research agent listed what each project above says it can do (READMEs, documentation,
feature matrices, release notes, issue titles; no code read, nothing cloned or run) and set
it against keynote-rs. Every other project's entry is its own claim, not tested here. What
others claimed and we lacked, roughly in the order it was ranked: character effects;
paragraph indents, tabs and borders; Magic Move and fuller transitions; action builds;
merged cells in Keynote 6+; reflections; slide numbers; donut, radar, bubble and
interactive charts, log scales and series symbols; password-protected decks; alt text;
comment replies, times and places; table extras (highlighting, formats, controls); show
settings and slide groups; right-to-left and vertical text; corner connection lines;
writing decks. The gaps a public sample shows were closed on 31 December (ADR 0038-0045);
the rest wait for a sample on the [coverage deck](coverage-deck.md) or stay parked
(writing, Magic Move, dynamic backgrounds). The survey also read Apple's `.keyx` reference
as a feature list (see the first row); no fact in `docs/format/` comes from it.

## Where we differ

- Three generations (Keynote 1, 2-5, 6+) in one model, rendered to HTML locally, offline
  and in the browser; none of the above does that.
- A measured score against Keynote's own thumbnails on three collections, one of them
  decks the renderer was never tuned on.
- Read-only: several of the above write or edit decks, we do not (yet).
- Keynote only: no Pages or Numbers.
