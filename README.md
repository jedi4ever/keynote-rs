# keynote-rs

Read Apple **Keynote** presentations of every generation (Keynote 1 from 2003 to today's
Keynote) without Keynote, LibreOffice or a Mac, as a Rust library and the `kn` command.

> [!CAUTION]
> **This project was written by AI agents** (Claude, directed and reviewed by a human), code,
> tests and docs alike. It is tested (see [How we know it works](#how-we-know-it-works)), but
> it has not had a line-by-line human review. Keep your original files and check important
> output by eye.

## What it does

| You have | You get (today) |
| --- | --- |
| A Keynote 1 deck (`presentation.apxl`) | slides, slide text and speaker notes as plain text |
| A Keynote 2-5 / iWork '05-'09 deck (`index.apxl`) | the same, plus tables (values, merges) and comments |
| A Keynote 6+ deck (`Index/*.iwa`) | the same with comment authors (table merges not yet), plus every stored object with decoded protobuf fields |

Not yet: styles, images, Keynote 1 tables; then a native renderer (PDF, SVG, HTML,
Markdown). See the [roadmap](docs/specs/roadmap.md). Pages and Numbers can reuse the `iwork-core` layer later.

## Install

Linux (x86_64, arm64) and macOS (Intel and Apple silicon):

```sh
curl -fsSL https://raw.githubusercontent.com/jedi4ever/keynote-rs/main/install.sh | sh
kn version --check     # installed version, and whether a newer release exists
kn update              # replace kn with the latest release
```

It installs to `~/.local/bin` (`KN_INSTALL_DIR` changes that, `KN_VERSION=v0.1.0` picks a
release) and checks the download against the release's `SHA256SUMS`. While the repository
is private, the plain download needs the GitHub CLI logged in (`gh auth login`); the
script then uses it. Release builds come from `.github/workflows/release.yml` on a `v*`
tag.

## Quick start

```sh
make corpus            # fetch the public test corpus (not committed)
make differential      # compare with libetonyek's output
cargo build --release
target/release/kn info talk.key
target/release/kn text --notes --comments --frames talk.key
target/release/kn text --styles talk.key
target/release/kn html talk.key -o talk-html   # open talk-html/index.html
target/release/kn table talk.key
target/release/kn dump --fields talk.key
```

## Interfaces

| Interface | Entry point |
| --- | --- |
| CLI | `kn <command>` (`kn --help`, every option in [docs/cli.md](docs/cli.md)) |
| Rust | `use keynote_render::prelude::*;` then `open(path)?.to_markdown()`, `write_html_dir(..)`; guide in [docs/library.md](docs/library.md) |
| Web player | a static WebAssembly page, no server: drop a `.key`, or embed it with `?src=`, an iframe or `<keynote-player>` ([web-player.md](docs/web-player.md), [embedding.md](docs/embedding.md)) |

| Command | What it does |
| --- | --- |
| `kn text` | The text of every slide, optionally with notes, comments, frames, styles |
| `kn table` | Every table as tab-separated rows |
| `kn html` | Every slide as an HTML page with its media (`-o DIR`, `--slides`, `--thumbnails`) |
| `kn html --print` | Also `print.html`, one slide per page: open it and Print -> Save as PDF |
| `kn html --single-file` | One self-contained HTML file, pictures and movies inlined |
| `kn serve` | A read-only web viewer for the decks in a folder |
| `kn info` | Generation, container and contents of a presentation |
| `kn dump` | The stored objects of a Keynote 6+ deck, for format research |
| `kn version`, `kn update` | The version; replace `kn` with the latest release |

## How we know it works

- Unit and integration tests on synthetic files (`iwork-testkit`), including truncation at
  every byte.
- Corpus: all 286 Keynote files of the libetonyek test set (Keynote 1 to 9) open and every
  IWA component decodes.
- `make differential` against libetonyek's output, gated by `reports/*-baseline.txt`:
  - slide count equal for **286/286** files ([report](reports/slides.md));
  - slide text and notes equal for **282/286** files ([report](reports/text.md)); the other 4
    are hand-indented test files where libetonyek drops whitespace (a reference quirk);
  - tables equal (size, covered cells, spans, values) for **34/34** files with tables
    ([report](reports/tables.md));
  - comments equal for **21/25** files with comments ([report](reports/comments.md)); the other
    4 are Keynote 3 comments and an old trace, which libetonyek does not print;
  - each slide's master equal for **284/286** files ([report](reports/masters.md)); the other 2
    are an old trace and a libetonyek slide-order bug on nested Keynote 6 slides;
  - list items (level and label) equal for **25/30** files with lists
    ([report](reports/lists.md));
  - rendered slides close to Keynote's own thumbnails for **601/689** slides
    ([report](reports/thumbnails.md));
  - slide backgrounds (colour, gradient, picture) equal for **118/122** Keynote 6+ files
    ([report](reports/backgrounds.md));
  - pictures and movies (type, visible frame, exact data) equal for **24/29** files with
    media ([report](reports/media.md));
  - text styles (font, size, bold, italic, colour, alignment) of every run equal for
    **284/286** files ([report](reports/styles.md)); Keynote 1 styles are not read yet;
  - slide size and the frames of text objects and tables equal for **283/286** files
    ([report](reports/geometry.md)): 1 libetonyek integer-size quirk, 2 auto-sizing text boxes
    whose size libetonyek estimates from the text.

## Internals

[How it works](docs/HOW-IT-WORKS.md) · [Format notes](docs/format/README.md) ·
[Decisions](docs/adrs/README.md) · [Roadmap](docs/specs/roadmap.md) · [Dead ends](docs/DEAD-ENDS.md) · [Agent rules](AGENTS.md)

## Development

`make check` runs formatting, clippy (pedantic), Python/shell/Markdown lint, the file-size
limit (200 lines), rustdoc and all tests; the git hooks run it (`git config core.hooksPath
.githooks`).

## Licence

MIT, see `LICENSE` and `NOTICE`.
