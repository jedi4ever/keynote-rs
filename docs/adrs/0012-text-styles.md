# 0012. Styled runs with resolved properties

Status: accepted (2026-12-30)

## Context

Text style is stored as chains of styles (paragraph and character, each with parents, and
in Keynote 2-5 spread over theme, master and slide stylesheets). A renderer and most
exporters need the effective style of each piece of text, not the chain.

## Decision

- `TextBlock::styled` holds `Paragraph { runs, alignment }`; a `Run` is text with one
  resolved `CharStyle { font, size, bold, italic, color }` and an optional `link`.
  `paragraphs` (plain text) stays as is.
- Properties are resolved when reading: character style chain first, then the paragraph
  style chain. `None` means stored nowhere (or explicitly unset with an empty Keynote 2-5
  property element): the application default applies, which we do not invent.
- Adjacent text with equal style and link is one run.
- Keynote 1 gets one unstyled run per paragraph until its style system is read.
- The style differential compares per slide the multiset of (font, size, bold, italic,
  colour, run text) and (alignment, paragraph text), using libetonyek's colour formula
  and treating absent bold/italic as false; link text is compared as a marker, since
  libetonyek prints it without a span.

## Consequences

284/286 files match; the 2 left are Keynote 1. Paragraph-level properties beyond
alignment (spacing, indents, list levels) and character properties beyond the five above
(underline, strikethrough, baseline, tracking) are not read yet.
