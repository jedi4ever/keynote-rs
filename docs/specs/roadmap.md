# Roadmap

| Item | Status |
| --- | --- |
| Container, IWA objects, generation detection (`kn info`, `kn dump`) | done |
| Slide list for all generations, slide-count differential (286/286) | done |
| Slide text and notes for all generations, text differential (282/286), `kn text` | done |
| Tables for Keynote 2-5 and 6+ (values, spans), table differential (34/34), `kn table` | done |
| Comments with authors for Keynote 3-9, comment differential (21/25), `kn text --comments` | done |
| Master slides (names, each slide's master), master differential (284/286) | done |
| Geometry: slide size, frames of text objects and tables (283/286), `kn text --frames` | done |
| Text styles: runs with font, size, bold, italic, colour, links; paragraph alignment (284/286), `kn text --styles` | done |
| Pictures and movies: data, crops, adjusted versions, posters (24/29) | done |
| HTML renderer (`kn html`): positioned styled text, tables, pictures, movies | done |
| Viewer (`kn serve`): folder tree, keyboard navigation, present mode, info and notes panes, media downloads, slide in the URL | done |
| Backgrounds (118/122) and master content, Keynote 6+ | done |
| Shapes: outlines, fills, strokes; rotation | next |
| Backgrounds and master content for Keynote 1-5 | todo |
| Keynote 1 text styles; paragraph levels, spacing, indents | todo |
| Sizes of auto-growing text boxes (needs text layout, i.e. the renderer) | todo |
| Keynote 6+ merged cells (no corpus file has one), rich-text cells | todo |
| Keynote 1 plug-in tables (no libetonyek oracle) | todo |
| Master slides, styles, shapes, images and media extraction | todo |
| Native renderer (PDF, SVG, HTML, Markdown) | todo |
| Keynote itself as rendering oracle on a Mac (Tart VM + AppleScript export), ADR 0008 | todo (later) |
| Original Keynote 1-3 / '09 in QEMU on Linux (PPC 10.4, x86 10.6), ADR 0008 | todo (later) |
| Spike: current Keynote in an emulated arm64 macOS on Linux (Snapintosh), ADR 0008 | todo (later, curiosity) |

## Keynote oracle todo (ADR 0008)

Spikes, riskiest first; each gets a README with a verdict before anything is built:

- [ ] S1 App Store sign-in and Keynote install inside a Tart macOS VM; survives cloning.
- [ ] S2 `osascript` drives Keynote over SSH without a manual Automation (TCC) prompt.
- [ ] S3 Current Keynote opens all 286 corpus decks (Keynote 1-5 included) without blocking
  dialogs; seconds per deck.
- [ ] S4 Fonts in the VM vs the decks' fonts; record substitutions.
- [ ] S5 Snapintosh (arm64 macOS emulated on x86 Linux, Metal to Vulkan): does Keynote launch
  and export at all? Curiosity only, not a gate (translated graphics).
- [ ] S6 Keynote 1-3 on Mac OS X 10.4 under `qemu-system-ppc`, Keynote '09 on 10.6 under KVM:
  scripted export of the corpus decks of their own generation.

## Viewer and output todo

- [ ] Marp view: the deck as Marp Markdown (`---` per slide, front matter with size and
  theme, background pictures as `![bg]`, notes as `<!-- -->` comments), with preview/source
  like the Markdown view and a download link; `kn md --marp` for the same text.
- [ ] Shapes: fills, borders, shadows, opacity (the coloured boxes behind labels).
- [ ] Text box layout for Keynote 2-5 (vertical alignment, shrink to fit, insets).
