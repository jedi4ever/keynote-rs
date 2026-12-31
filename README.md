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
| A Keynote 6+ deck (`Index/*.iwa`) | the same (3D charts excepted), plus connection lines, Display P3 colours, slide numbers, comments with author, time and the object they are on, pictures' and shapes' accessibility descriptions (as alt text) and every stored object with decoded protobuf fields |
| A password-protected deck | opened with `--password` (or `KN_PASSWORD`); without it, `kn` says the deck is locked and shows the stored hint |

Out of it: an HTML page per deck (folder or one file), Markdown, a print page to save as
PDF, the pictures and movies, a viewer (`kn serve`), a
[web player](https://jedi4ever.github.io/keynote-rs/) that runs in the browser, and a
desktop app. The [capability table](#capabilities) shows what is done and what is partial.

Not yet: 3D charts in Keynote 6+; donut, radar, bubble and interactive charts, log axes,
trendlines and error bars (no sample deck); corner connection lines, hyphenation, vertical
text, a stored right-to-left direction (right-to-left text is drawn by its letters),
Keynote 6+ ligatures and columns of unequal widths, custom
cell formats and table names or captions on the slide, build directions in Keynote 6+,
object titles and captions, paragraph borders and backgrounds, slide numbers in Keynote 1-5
(no public deck shows them), comment replies and resolved state (no sample deck),
self-playing, links-only and looping shows as stored (present mode plays them, the reader
knows only the default), collapsed slide groups, passwords in the web player, writing
or editing decks,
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

It installs to `~/.local/bin` (`KN_INSTALL_DIR` changes that, `KN_VERSION=v1.0.0` picks a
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
- `make differential` against libetonyek's output, gated by `reports/*-baseline.txt`
  (`min_matches` for plain matches, `min_corrected` for the corrected total). Per fact:
  files (or cells) matching libetonyek, those where libetonyek is proven wrong (Keynote's
  own thumbnail or preview inside the deck shows what we read; each case has its evidence
  and is pinned to both sides' output in
  [reports/known-differences.toml](reports/known-differences.toml),
  [ADR 0036](docs/adrs/0036-proven-libetonyek-differences.md)), the corrected total, and
  what is still open; each report lists every open case and why. Keynote 2-5 lists are
  compared one level apart ([ADR 0026](docs/adrs/0026-lists-compared-one-level-apart.md)).

<!-- parity:start -->
| Fact | Matches libetonyek | libetonyek proven wrong | Corrected | Still open |
| --- | --- | --- | --- | --- |
| [Slide count](reports/slides.md) | 286 | 0 | 286 of 286 files | 0 |
| [Slide text and notes](reports/text.md) | 282 | 0 | 282 of 286 files | 4 |
| [Tables](reports/tables.md) | 34 | 0 | 34 of 34 files | 0 |
| [Comments](reports/comments.md) | 21 | 0 | 21 of 25 files | 4 |
| [Masters](reports/masters.md) | 284 | 0 | 284 of 286 files | 2 |
| [Geometry](reports/geometry.md) | 283 | 0 | 283 of 286 files | 3 |
| [Text styles](reports/styles.md) | 286 | 0 | 286 of 286 files | 0 |
| [Pictures and movies](reports/media.md) | 24 | 1 | 25 of 29 files | 4 |
| [Backgrounds](reports/backgrounds.md) | 281 | 4 | 285 of 286 files | 1 |
| [Lists](reports/lists.md) | 25 | 5 | 30 of 30 files | 0 |
| [Shapes](reports/shapes.md) | 106 | 4 | 110 of 112 files | 2 |
| [Cell fills and borders](reports/cell-styles.md) | 158 | 57 | 215 of 224 cells | 9 |
| [Character effects](reports/characters.md) | 286 | 0 | 286 of 286 files | 0 |
| [Paragraph indents](reports/indents.md) | 286 | 0 | 286 of 286 files | 0 |
| [Paragraph spacing](reports/paragraph-spacing.md) | 283 | 0 | 283 of 286 files | 3 |
| [Line spacing](reports/line-height.md) | 286 | 0 | 286 of 286 files | 0 |
| [Tab stops](reports/tab-stops.md) | 8 | 0 | 8 of 8 files | 0 |
| [Tabs and line breaks](reports/breaks.md) | 3 | 0 | 3 of 3 files | 0 |
| [Document facts](reports/metadata.md) | 286 | 0 | 286 of 286 files | 0 |
| [Table header rows](reports/header-rows.md) | 34 | 0 | 34 of 34 files | 0 |
| [Locked objects](reports/locks.md) | 3 | 0 | 3 of 3 files | 0 |
| [Comment places](reports/comment-frames.md) | 9 | 0 | 9 of 9 files | 0 |
| [Text box layout](reports/text-boxes.md) | 63 | 0 | 63 of 68 files | 5 |
<!-- parity:end -->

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
