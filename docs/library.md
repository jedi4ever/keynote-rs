# Using keynote-rs as a library

`kn` ([cli.md](cli.md)) is a thin layer over two Rust crates you can use directly: `keynote`
reads a presentation into a model, `keynote-render` turns that model into HTML and Markdown.
This guide starts with the short way, then the flow, what the model holds, how to open
untrusted files, recipes, and at the end the low-level layer underneath (ADR 0016). Every
item named here has rustdoc: `cargo doc --no-deps --open -p keynote -p keynote-render`.

> [!NOTE]
> The crates are 0.x and not on crates.io. The model follows the parser, so names and fields
> may change between versions; pin a git revision.

## Quick start

```rust,no_run
use keynote_render::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut deck = open("talk.key")?; // a .key file or bundle folder; safe default limits
    println!("{:?}, {} slides", deck.generation(), deck.slide_count());
    for slide in deck.slides() {
        println!("{}", slide.title().unwrap_or_default());
    }
    std::fs::write("talk.md", deck.to_markdown())?;
    deck.write_html_dir("talk-html")?; // what `kn html talk.key -o talk-html` writes
    Ok(())
}
```

The examples below that are not marked `no_run` build a small deck in memory (the hidden
lines use the test builders of `iwork-testkit`) and run as doctests of `keynote-render`.

## Which crate

| You want | Use |
| --- | --- |
| Text, notes, tables, media, the model of every generation | `keynote` |
| All of that plus HTML pages, a viewer folder, print pages, Markdown | `keynote-render` (re-exports `keynote`) |

Depend on the git repository (it is private: cargo needs your git credentials, e.g.
`CARGO_NET_GIT_FETCH_WITH_CLI=true`):

```toml
[dependencies]
keynote-render = { git = "https://github.com/jedi4ever/keynote-rs", rev = "<commit>" }
# or, for the model only:
# keynote = { git = "https://github.com/jedi4ever/keynote-rs", rev = "<commit>" }
```

## The flow

1. **Open**: `open(path)` or `open_bytes(bytes)` read the package and parse it under
   `Limits::default()`; `open_with` / `open_bytes_with` take your own limits. All four
   return a `Presentation` or a `KeynoteError`. `open_with_password` /
   `open_bytes_with_password` open a password-protected deck (ADR 0044).
2. **Inspect**: `generation()`, `slide_count()`, `slide_size()`, `slides()` (each with
   `title()`, `plain_text()`, `notes_text()`, `tables`, `media`), `masters()`, and
   across slides `tables()` and `media()`.
3. **Convert**: with `use keynote_render::prelude::*`, one call per output:
   `to_markdown()`, `to_html()`, `to_print_html()`, `write_html_dir(dir)`, and
   `to_single_file_html()` (one page, media inlined as `data:` URIs). The `_with`
   forms take an `ExportOptions` (`.slides(2..=4)`, `.slide_list("1-3, 7")`,
   `.title(..)`, `.print(true)`, `.thumbnails(true)`).

```rust
use keynote_render::prelude::*;

# let xml = br#"<key:presentation xmlns:key="k" xmlns:sf="s"><key:slide-list><key:slide>
#   <key:bullets><key:headline key:depth="0"><key:text><sf:text-storage><sf:text-body><sf:layout>
#   <sf:p>Hello</sf:p></sf:layout></sf:text-body></sf:text-storage></key:text></key:headline>
#   </key:bullets></key:slide><key:slide/></key:slide-list></key:presentation>"#;
# let bytes = iwork_testkit::zip_package(&[("index.apxl", xml)], false);
let deck = open_bytes(bytes)?; // e.g. an upload held in memory
assert_eq!(deck.slide_count(), 2);
assert_eq!(deck.slides()[0].title().as_deref(), Some("Hello"));
let markdown = deck.to_markdown();
assert!(markdown.contains("## Slide 1"));
let first = deck.to_html_with(&ExportOptions::default().slides(1..=1).title("Hello"))?;
assert!(first.contains("<title>Hello</title>"));
# Ok::<(), Box<dyn std::error::Error>>(())
```

## What the model holds

| Type | Holds |
| --- | --- |
| `Presentation` | `generation()` (`Apxl1` = Keynote 1, `Apxl2` = Keynote 2-5, `Iwa` = Keynote 6+), `shape()` (zip or folder), `name()` (file stem), `slide_size()` in points, `slides()`, `masters()`, `read_entry(name)` for media bytes, `objects()` / `apxl()` for format research |
| `Slide` | `text` (`TextBlock`s in stored order), `notes`, `tables`, `media`, `shapes`, `comments`, `background`, `master` (index into `masters()`), `skipped`, `thumbnail` (an entry), `order` (drawing order), `transition` (`Transition`), `builds` (`Build`s in play order: `targets`, `kind`, `effect`, `trigger`, ...); `title()`, `plain_text()`, `notes_text()` |
| `TextBlock` | `paragraphs` (plain), `styled` (`Paragraph` of `Run`s with `CharStyle`: font, size, bold, italic, colour, `effects` (letter spacing, lines, outline, shadow, baseline, capitals, highlight, language), link), `frame`, `layout`, `opacity`, `rotation`, `title` |
| `Table` | `rows` x `columns` `Cell`s (`CellValue`: text, number, date, duration, bool, empty, covered, unread), `frame`; `cell(r, c)`, `row(r)`, `to_tsv()` |
| `Media` | `kind` (image or movie), `entry` and `poster` (package entries), `frame`, `crop`, `playback`, `opacity`, `shadow`; `file_name()` |
| `Shape` | `path` (`PathOp`s), `fill` (`Fill`: colour, gradient, picture), `stroke`, `shadow`, `frame` |
| `Master` | `name`, and the `text`, `media` and `shapes` drawn under every slide based on it |

Text is what the file stores: a tab is `\t`, a line break inside a paragraph is U+2028
(`plain_text()` turns it into `\n`). Only data from the file is reported; a structure that
does not validate is left out, never guessed.

## Safety: untrusted files

Opening never panics on bad input, and every length, count and size read from the file is
checked against `Limits` before it sizes an allocation. The defaults admit large real decks
(an entry up to 4 GiB, 200 000 entries, 10 million objects, 4 million cells per table). For
uploads, lower them:

```rust
use keynote_render::prelude::*;

# let xml = br#"<key:presentation xmlns:key="k"><key:slide-list><key:slide/></key:slide-list></key:presentation>"#;
# let upload = iwork_testkit::zip_package(&[("index.apxl", xml)], false);
let limits = Limits {
    max_entry_bytes: 64 << 20, // 64 MiB per entry
    max_table_cells: 100_000,
    ..Limits::default()
};
match open_bytes_with(upload, &limits) {
    Ok(deck) => println!("{} slides", deck.slide_count()),
    Err(KeynoteError::PasswordProtected { hint }) => println!("needs a password (hint: {hint:?})"),
    Err(error) => println!("not readable: {error}"),
}
```

Media are read only on request (`read_entry`, `write_html_dir`), under the same entry cap.
The HTML writers escape every text and attribute taken from the file. `KeynoteError` and
`ExportError` are `#[non_exhaustive]`: match them with a catch-all arm.

## Recipes

### The text of every slide

```rust
use keynote_render::prelude::*;

# let xml = br#"<key:presentation xmlns:key="k" xmlns:sf="s"><key:slide-list><key:slide>
#   <key:bullets><key:headline key:depth="0"><key:text><sf:text-storage><sf:text-body><sf:layout>
#   <sf:p>Hello</sf:p></sf:layout></sf:text-body></sf:text-storage></key:text></key:headline>
#   </key:bullets><key:notes><sf:text-storage><sf:text-body><sf:p>Smile</sf:p></sf:text-body>
#   </sf:text-storage></key:notes></key:slide></key:slide-list></key:presentation>"#;
# let deck = open_bytes(iwork_testkit::zip_package(&[("index.apxl", xml)], false))?;
for (number, slide) in deck.slides().iter().enumerate() {
    println!("--- slide {} {}", number + 1, slide.title().unwrap_or_default());
    println!("{}", slide.plain_text());
    if !slide.notes.is_empty() {
        println!("notes: {}", slide.notes_text());
    }
}
assert_eq!(deck.slides()[0].notes_text(), "Smile");
# Ok::<(), Box<dyn std::error::Error>>(())
```

### Export an HTML folder

```rust,no_run
use keynote_render::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut deck = open("talk.key")?;
    let options = ExportOptions::default().slides(1..=3).print(true).thumbnails(true);
    let folder = deck.write_html_dir_with("talk-html", &options)?;
    println!("{}: {} slides, {} media files", folder.index.display(), folder.slides, folder.media_files);
    Ok(())
}
```

The folder holds `index.html` (every slide scaled to the window, keyboard navigation and
present mode from `viewer.js`), `media/` (the pictures and movies the slides use), and with
the options `print.html` (one slide per page, for "Save as PDF") and `thumbnails/N.jpg`.
For one file to mail instead, `deck.to_single_file_html().html` (check its `inlined_bytes`:
nothing is cut).

### Markdown

```rust
use keynote_render::prelude::*;

# let xml = br#"<key:presentation xmlns:key="k" xmlns:sf="s"><key:slide-list><key:slide>
#   <key:bullets><key:headline key:depth="0"><key:text><sf:text-storage><sf:text-body><sf:layout>
#   <sf:p>Hello</sf:p></sf:layout></sf:text-body></sf:text-storage></key:text></key:headline>
#   </key:bullets></key:slide></key:slide-list></key:presentation>"#;
# let deck = open_bytes(iwork_testkit::zip_package(&[("index.apxl", xml)], false))?;
let markdown = deck.to_markdown();
assert_eq!(markdown, "# Presentation\n\n## Slide 1\n\nHello  \n\n");
# Ok::<(), Box<dyn std::error::Error>>(())
```

Per slide: its text, tables as GFM tables, pictures as `![name](media/NAME)` (the paths
`write_html_dir` uses, see `keynote_render::media_path`), movies as links, notes as quotes.
The title is `name()` (the file stem) when opened from a path.

### Tables as TSV

```rust
use keynote_render::prelude::*;

# let xml = br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a"><key:slide-list><key:slide><key:page>
#   <sf:layers><sf:layer><sf:drawables><sf:tabular-info><sf:tabular-model>
#   <sf:grid sf:numrows="1" sf:numcols="2"><sf:datasource><sf:n sf:v="2" sf:ct="0"/>
#   <sf:t><sf:ct sfa:s="x"/></sf:t></sf:datasource></sf:grid></sf:tabular-model></sf:tabular-info>
#   </sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"#;
# let deck = open_bytes(iwork_testkit::zip_package(&[("index.apxl", xml)], false))?;
for (slide, table) in deck.tables() {
    println!("slide {}: {} x {}", slide + 1, table.rows, table.columns);
    print!("{}", table.to_tsv());
}
let (_, table) = deck.tables().next().expect("one table");
assert_eq!(table.to_tsv(), "2\tx\n");
assert_eq!(table.cell(0, 1).map(|c| &c.value), Some(&CellValue::Text("x".into())));
# Ok::<(), Box<dyn std::error::Error>>(())
```

`to_tsv` prints what `kn table` prints: dates as UTC ISO 8601, durations in seconds,
booleans `TRUE`/`FALSE`, formulas their stored result, `?` for a cell not decoded yet.

### Pictures and movies

```rust
use keynote_render::prelude::*;

# let xml = br#"<key:presentation xmlns:key="k" xmlns:sf="s"><key:slide-list><key:slide><key:page>
#   <sf:layers><sf:layer><sf:drawables><sf:media><sf:content><sf:image-media><sf:filtered-image>
#   <sf:filtered><sf:data sf:path="Data/pic.png"/></sf:filtered></sf:filtered-image></sf:image-media>
#   </sf:content></sf:media></sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list>
#   </key:presentation>"#;
# let entries: [(&str, &[u8]); 2] = [("index.apxl", xml), ("Data/pic.png", b"png")];
# let mut deck = open_bytes(iwork_testkit::zip_package(&entries, false))?;
# let dir = std::env::temp_dir().join(format!("kn-guide-{}", std::process::id()));
std::fs::create_dir_all(&dir)?;
// Collect the entries first: reading needs `&mut deck`.
let pictures: Vec<String> = deck
    .media()
    .filter(|(_, m)| m.kind == MediaKind::Image)
    .filter_map(|(_, m)| m.entry.clone())
    .collect();
for entry in &pictures {
    let bytes = deck.read_entry(entry)?;
    std::fs::write(dir.join(keynote_render::safe_name(entry)), bytes)?;
}
assert_eq!(std::fs::read(dir.join("Data_pic.png"))?, b"png");
# std::fs::remove_dir_all(&dir)?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

`keynote::mime_type(entry)` gives the MIME type from the extension. Masters' pictures are in
each `Master`'s `media`.

## The low-level layer

The prelude's methods wrap public functions you can call yourself, for example to serve
pages and map media to your own URLs as `kn serve` does:

| Function | Gives |
| --- | --- |
| `slide_html(deck, index, url)` | one slide's `div.frame` |
| `deck_html_for(deck, title, indices, url)` / `deck_html` | the viewer page (loads `viewer.js`, `VIEWER_JS`) |
| `print_html(deck, title, indices, url, script)` | the print page |
| `deck_markdown(deck, title, url)` | the Markdown |
| `used_entries_for(deck, indices)` | the package entries those slides load |
| `parse_slides("1-3, 7", count)` | slide indices from a selection |
| `write_html_dir(deck, dir, options)` | the folder, as `write_html_dir_with` |

`url` maps a package entry to the link the page uses:

```rust
# let xml = br#"<key:presentation xmlns:key="k"><key:slide-list><key:slide/></key:slide-list></key:presentation>"#;
# let deck = keynote::open_bytes(iwork_testkit::zip_package(&[("index.apxl", xml)], false))?;
let url = |entry: &str| format!("/media?entry={}", keynote_render::safe_name(entry));
let page = keynote_render::deck_html_for(&deck, "Talk", &[0], &url);
assert!(page.contains("data-slide=\"1\""));
# Ok::<(), Box<dyn std::error::Error>>(())
```
