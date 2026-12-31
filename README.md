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
| A Keynote 1 deck (`presentation.apxl`) | slides laid out and styled: text, bullets, shapes and lines, pictures, tables, master backgrounds, speaker notes; rendered as HTML |
| A Keynote 2-5 / iWork '05-'09 deck (`index.apxl`) | text, notes, comments, tables, pictures and movies, shapes, charts (2D and 3D), masters and themes, builds and transitions; rendered as HTML |
| A Keynote 6+ deck (`Index/*.iwa`) | the same (3D charts excepted), plus connection lines, Display P3 colours and every stored object with decoded protobuf fields |

Out of it: an HTML page per deck (folder or one file), Markdown, a print page to save as
PDF, the pictures and movies, a viewer (`kn serve`), a
[web player](https://jedi4ever.github.io/keynote-rs/) that runs in the browser, and a
desktop app. The [capability table](#capabilities) shows what is done and what is partial.

Not yet: 3D charts in Keynote 6+, corner connection lines, underline, strike-through and
outlined text, merged table cells, build directions in Keynote 6+, writing or editing decks,
a native PDF writer. Several stored values are read on a guess where no public deck shows
them (marked "inferred" in the [format notes](docs/format/README.md)); a
[coverage deck](docs/coverage-deck.md) is planned to settle them. See the
[roadmap](docs/specs/roadmap.md) and the [prior art](docs/prior-art.md). Pages and Numbers
can reuse the `iwork-core` layer later.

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
| Desktop app | *Keynote Viewer* for macOS, Linux and Windows: the web player as an app that opens `.key` files and package folders by double-click, Open or drag and drop ([desktop.md](docs/desktop.md)) |

| Command | What it does |
| --- | --- |
| `kn text` | The text of every slide, optionally with notes, comments, frames, styles |
| `kn table` | Every table as tab-separated rows |
| `kn media` | List the pictures and movies on the slides, or extract them (`-o DIR`, `--slides`, `--png`) |
| `kn html` | Every slide as an HTML page with its media (`-o DIR`, `--slides`, `--thumbnails`) |
| `kn html --print` | Also `print.html`, one slide per page: open it and Print -> Save as PDF |
| `kn html --single-file` | One self-contained HTML file, pictures and movies inlined |
| `kn serve` | A read-only web viewer for the decks in a folder |
| `kn info` | Generation, container and contents of a presentation |
| `kn dump` | The stored objects of a Keynote 6+ deck, for format research |
| `kn version`, `kn update` | The version; replace `kn` with the latest release |

## Capabilities

<!-- capabilities:start -->
45 of 53 capabilities done (✅ done, 🟡 partial; the same list as the [timelapse](docs/HISTORY.md), from [docs/history/capabilities.toml](docs/history/capabilities.toml)).

| Read the deck | Draw the slide | Show and share | Prove and ship |
|---|---|---|---|
| 🟡 Keynote 1 (2003) | ✅ Geometry | ✅ HTML renderer | ✅ libetonyek gate |
| ✅ Keynote 2-5 (XML) | ✅ Pictures | ✅ kn serve viewer | ✅ Thumbnail ruler |
| ✅ Keynote 6+ (IWA) | ✅ Movies and audio | ✅ Present mode | ✅ Install with curl |
| ✅ Slides and notes | ✅ Backgrounds | ✅ Slide thumbnails | ✅ kn update |
| ✅ Skipped slides | ✅ Opacity | ✅ Grid view | ✅ Release workflow |
| ✅ Text | 🟡 Text box layout | ✅ Media view | ✅ Library guide |
| 🟡 Text styles | 🟡 Shape paths | ✅ Markdown view | ✅ CLI reference |
| ✅ Lists | ✅ Fills and strokes | ✅ PDF and zip export | ✅ macOS build |
| ✅ Tables | ✅ Groups | ✅ Single-file HTML | ✅ Browser tests |
| ✅ Comments | ✅ Shadows | ✅ Web player | ✅ History, timelapse |
| ✅ Masters | ✅ Font fallbacks | 🟡 Desktop app |  |
| 🟡 Table styling | ✅ Callouts, line ends | ✅ Diff overlay |  |
| 🟡 Charts | ✅ Drawing order | ✅ Present-mode builds |  |
| 🟡 Builds and transitions | ✅ Font weight by name | ✅ kn media (extract) |  |
|  | ✅ TIFF pictures |  |  |
<!-- capabilities:end -->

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
  - slide size and the frames of text objects and tables equal for **283/286** files
    ([report](reports/geometry.md)): 1 libetonyek integer-size quirk, 2 auto-sizing text boxes
    whose size libetonyek estimates from the text;
  - text styles of every run equal for **284/286** files ([report](reports/styles.md));
    Keynote 1 styles are not read yet;
  - pictures and movies equal for **24/29** files with media ([report](reports/media.md));
  - slide backgrounds equal for **279/284** files ([report](reports/backgrounds.md));
  - list items (level and label) equal for **25/30** files with lists
    ([report](reports/lists.md)); Keynote 2-5 is compared one level apart, because libetonyek
    picks the bullet one level off ([ADR 0026](docs/adrs/0026-lists-compared-one-level-apart.md));
  - shape paths equal for **104/111** files with shapes ([report](reports/shapes.md));
  - table cell fills and borders equal for **148/224** cells ([report](reports/cell-styles.md)).
- Rendered slides against Keynote's own thumbnails: **645 of 699** public slides close, 42
  partial, 12 different (every deck with thumbnails; `make thumbs` writes the per-folder
  [report](reports/thumbnails.md)); on a private set of 65 decks (14,449 slides, counts only)
  11,851 close, 2,545 partial, 53 different. The measuring machine needs the decks' fonts:
  [measuring with the Mac fonts](docs/measuring-fonts.md).
- The `kn serve` viewer in a real headless Chrome (`make e2e`, [ADR 0019](docs/adrs/0019-browser-end-to-end-tests.md)):
  navigation, slide fit, the scroll-tracked info pane, the Markdown view and the thumbnail
  and diff overlays; `make check` runs the same tests and skips them without Chrome.
- How these numbers grew over the first day: [docs/HISTORY.md](docs/HISTORY.md). Where
  libetonyek is wrong (and where we are), with the evidence:
  [upstream issues](docs/learnings/upstream-issues.md) (notes only; nothing is filed).

## Internals

[How it works](docs/HOW-IT-WORKS.md) · [Format notes](docs/format/README.md) ·
[Decisions](docs/adrs/README.md) · [Roadmap](docs/specs/roadmap.md) · [Dead ends](docs/DEAD-ENDS.md) ·
[Prior art](docs/prior-art.md) · [Measuring with the Mac fonts](docs/measuring-fonts.md) · [Agent rules](AGENTS.md)

## Development

`make check` runs formatting, clippy (pedantic), Python/shell/Markdown lint, the file-size
limit (200 lines), rustdoc and all tests; the git hooks run it (`git config core.hooksPath
.githooks`).

## Licence

MIT, see `LICENSE` and `NOTICE`.
