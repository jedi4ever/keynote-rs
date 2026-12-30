# 0016. Library API in two layers: `open`, the model, and `PresentationExt`

Status: accepted (2026-12-30)

## Context

The crates were usable but only by someone who knew the pipeline: `keynote::open(&Path)`,
then `keynote_render::deck_html_for(&deck, title, &indices, &|entry| ...)` with a media URL
closure, `parse_slides` for a selection, `used_entries_for` and `read_entry` to copy the
media, and the folder layout `kn html` writes lived in the CLI. A slide's title could not be
asked for at all: the parsers knew which block was the title placeholder and dropped it.
There was no guide. We wrote the caller code we wanted first (the quick start of
`docs/library.md`) and built the API to make it compile; the sibling project clarisworks-rs
took the same route (its ADR 0038).

## Decision

1. **Opening and inspecting belong to `keynote`.** `open(path)` (now `impl AsRef<Path>`),
   `open_bytes`, `open_with`, `open_bytes_with` as before. New accessors on the model, each
   a few lines over existing fields: `Presentation::name` (file stem), `slide_count`,
   `master_of`, `tables()` and `media()` (with their slide index); `Slide::title`,
   `plain_text`, `notes_text`; `TextBlock::plain_text`; `Table::row`, `to_tsv` and
   `CellValue::to_tsv_field` (moved from `kn table`); `Media::file_name`.
2. **Titles come from the file, not from position.** `TextBlock::title` marks the title:
   Keynote 1-3 the outline's level 0, Keynote 4-5 the `title-placeholder`, Keynote 6+ the
   placeholder slide field 5 references (facts already in `docs/format/`). A slide without
   one has no title; we do not promote the first text box.
3. **Conversions are an extension trait in `keynote-render`.** `PresentationExt` (sealed,
   implemented for `Presentation`): `to_markdown`, `to_html`, `to_print_html`,
   `write_html_dir`, `to_single_file_html`, and `_with` forms taking `ExportOptions` (`slides(range)`,
   `slide_list(spec)`, `title`, `print`, `thumbnails`). `prelude` re-exports the trait, the
   options, `open*`, `Limits` and the model types; the crate re-exports `keynote`, so one
   dependency is enough.
4. **The existing functions are the low-level layer**, unchanged and documented:
   `slide_html`, `deck_html[_for]`, `print_html`, `deck_markdown`, `used_entries_for`,
   `parse_slides`, plus `write_html_dir` and `media_path` (moved from the CLI) and
   `single_file_html` / `data_uri`. Every
   high-level method is a thin wrapper, so output is byte-identical and `kn serve` keeps
   using its own URLs.
5. **Growable types are `#[non_exhaustive]`**: `ExportOptions` (private fields, built from
   `Default` with methods), `ExportError`, `HtmlFolder`, `SingleFile`, as `KeynoteError` already was.
6. **The guide is tested.** `docs/library.md` is included as a hidden doc item of
   `keynote-render` under `cfg(doctest)`, so every Rust block compiles and, unless
   `no_run`, runs against a deck built in memory with `iwork-testkit`.

## Alternatives

- **Inherent `to_html` on `Presentation`**: `keynote` would have to depend on the renderer,
  which depends on `keynote`. An extension trait keeps one `Presentation` type.
- **A wrapper type in `keynote-render`**: every model field one `.inner` away and two
  `Presentation`s in the docs.
- **Titles by heuristic** (first block, largest font): breaks rule 4 of `AGENTS.md` and
  differs per theme.

## Consequences

- `kn html` and `kn table` now call `write_html_dir_with` and `Table::to_tsv`; their output
  is unchanged (CLI tests). `kn html` rejects a bad `--slides` before writing anything.
- Adding an option or an error variant is no longer breaking. Struct literals of
  `TextBlock` outside the crate gain a field (`title`), breaking for 0.x callers.
