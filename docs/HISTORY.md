# How it got good: a day in numbers

This is the story of keynote-rs from the first commit to today, told through the
measurements that drove it. The whole thing happened on one day: the first commit landed on
30 December 2026 at 07:19 UTC, the 54th at 22:34. AI agents wrote it, each change kept
only if a number went up and nothing else went down (`make differential` refuses to drop
below `reports/*-baseline.txt`).

Two rulers, and two sets of decks:

- **libetonyek's output**: LibreOffice's Keynote importer, whose test set (286 public decks,
  Keynote 1 to 9) ships with a `.raw` trace of everything it read. Our reading of each deck
  is compared fact by fact with those traces. We never read libetonyek's code (ADR 0002).
- **Keynote's own thumbnails**: every Keynote 5+ deck stores a small picture of each slide,
  drawn by Keynote itself. We render each slide, print it with headless Chrome, scale it down
  and compare pixels: *close* is a mean difference of at most 3 %.
- the **public test set**: libetonyek's 286 decks, 689 slides with thumbnails;
- the **private set**: 65 of the maintainer's own decks, 14,449 slides, which never leave the
  test machine. Only counts are ever reported about them.

## The timelapse

![A timelapse of the day: 52 capability tiles in four columns (read the deck, draw the slide, show and share, prove and ship) turn from grey to amber to green at the commit that landed them; on the right, counters of facts matching libetonyek fill in through the morning, and three bars show slides close to Keynote's thumbnails: the public test set from 601 to 633 of 689, one private deck jumping from 6 to 37 of 85 when thumbnails were read through their colour profile, and the private set going from 6,884 to 10,596 of 14,449 in the evening.](media/timelapse.gif)

The whole day as a short film ([MP4](media/timelapse.mp4), [last frame](media/timelapse.png)):
a tile turns amber when part of it landed and green when it was done, at the time of the
commit on `main`. Regenerate with `make history-timelapse` (the checklist and captions are in
[history/capabilities.toml](history/capabilities.toml) and
[history/captions.toml](history/captions.toml)).

## The progress chart

![Top: facts matching libetonyek's output, one line per fact, each starting when its comparison was written: slide count 286 of 286 at 07:26, text 282, tables 34 of 34, comments 21 of 25, masters 284, geometry 283, styles 284 by 09:51, pictures and movies 24 of 29 and backgrounds 118 of 122 by 11:12, lists 25 of 30 at 13:01, shape paths from 24 of 50 at 14:15 to 104 of 111 at 20:20, backgrounds 279 of 284 and table cell styles 148 of 224 cells in the evening. Bottom: rendered slides close to Keynote's thumbnails, public test set from 601 to 633 of 689 between 12:17 and 21:27; an arrow at 14:45 for one private deck going from 6 to 37 of 85 slides with the colour-profile fix; the private set at 6,884, 6,940 and then 10,596 of 14,449 once the measuring machine had the real fonts. Dashed lines mark the milestones.](media/progress.svg)

Each line is one measurement; it starts when its comparison existed and steps at the commit
that moved it. Regenerate with `make history-chart` (the data is in
[history/measurements.toml](history/measurements.toml)).

## Act 1, morning: read every generation (07:19-09:51)

Keynote has had three file formats in 20 years: Keynote 1's `presentation.apxl` XML, Keynote
2-5's `index.apxl` XML with a richer vocabulary, and Keynote 6+'s `Index/*.iwa` protobuf
archives. The first ruler was there from minute seven: libetonyek's traces. Each new fact
came with its own comparison, and most landed near the top on the first try, because the
traces said exactly what to aim for.

## Interlude: 69 quiet minutes (09:51-11:00)

No commits: pictures, movies and the HTML renderer were being built. Then came twelve
commits in 77 minutes.

## Act 2, midday: show it (11:00-12:17)

From reading to drawing: `kn html`, `kn serve` with a viewer (folder tree, present mode,
grid, media and Markdown views, PDF and zip export), slide thumbnails. Drawing needed a new
ruler, because libetonyek's traces say what is on a slide, not what it looks like. Keynote's
own thumbnails became the second ruler at 12:17: **601 of 689** public slides close on the
first measurement.

## Act 3, afternoon: look like Keynote (13:01-14:53)

Lists, opacity, text box layout (606), shapes for Keynote 6+ (618), Keynote 2-5 shapes
(621). At 14:45 the ruler itself was fixed: newer Keynote writes its thumbnails in Display P3,
and comparing them as plain sRGB made correct slides look wrong. One private 85-slide deck
went from **6 to 37** slides close with no change to the renderer at all.

## Act 4, late afternoon: polish and ship (14:59-16:52)

Metric-compatible free fonts, list labels that no longer overlap text, dashed strokes, a
second measurement fix (long decks printed in one go lost pictures; now they print in
batches of 15), shadows (**625** of 689), the MIT licence, `curl | sh` install with
`kn update` and a release workflow, and master photo placeholders that Keynote never draws.

## Act 5, evening: everything else, in parallel (17:17-22:34)

The single thread became teams of agents, each in its own worktree, merged one at a time
behind the same gates. First the ways in: a library layer whose guide is compiled as tests,
help that generates its own reference, a WebAssembly player that needs no server, a desktop
app around it, and this history. Then the remaining gaps, six agents at once: charts,
callouts and arrow heads (shape paths **104** of 111), builds and transitions that play in
present mode, table styling, Keynote 2-5 themes, and fonts chosen by the face's name.

The evening's biggest number was again a ruler fix. The private decks are set almost
entirely in Helvetica Neue, more than half of it Medium, and the measuring machine had been
drawing all of it in a substitute. With the real fonts installed there and the font weights
read from the face names, the private set went from 6,940 to **10,596** of 14,449 slides
close; the top third of the slide, where titles sit, fell from 5.0 % to 2.9 % difference.
A title-shift probe then showed 95 % of titles with no sideways offset at all.

## The timeline

Every row is a commit on `main` (`git log --first-parent`), with the number it measured.
Times are UTC, 30 December 2026.

| When | What landed | The number at that moment |
|---|---|---|
| | ***Act 1: read every generation*** | |
| 07:19 | Scaffold: package, IWA, protobuf, generation detection, `kn info`/`dump` | |
| 07:26 | Slide lists for all generations; the first differential | slide count: **286/286** |
| 07:27 | Test that `kn info` prints the slide count | |
| 07:33 | Roadmap with the Keynote-oracle todo | |
| 07:51 | Slide text and notes, `kn text` | text: 282/286 |
| 08:20 | Tables (values, spans), `kn table` | tables: **34/34** |
| 08:29 | Comments with authors | comments: 21/25 |
| 08:38 | Master slides; libetonyek's Keynote 6 slide-order bug recorded | masters: 284/286 |
| 09:00 | Geometry: slide size, frames of text objects and tables | geometry: 283/286 |
| 09:51 | Text styles: font, size, bold, italic, colour, links, alignment | styles: 284/286 |
| | ***Act 2: show it*** | |
| 11:00 | Pictures and movies; `keynote-render` with HTML output, `kn html` | media: 24/29 |
| 11:03 | `kn serve`: a read-only viewer | |
| 11:12 | Slide backgrounds; master content in the renderer | backgrounds: 118/122 |
| 11:19 | Slides scale to the window | |
| 11:28 | Viewer: folder tree, keyboard, present mode, info and notes panes | |
| 11:46 | Skipped slides | |
| 11:50 | Slide thumbnails; grid view | |
| 11:53 | Media view and Markdown view | |
| 11:57 | Export chosen slides: PDF and HTML zip | |
| 12:02 | Thumbnail comparison tool | |
| 12:13 | Movie playback: start, end, repeat, volume | |
| 12:17 | Thumbnail report for the public test set | thumbnails: **601/689** close |
| | ***Act 3: look like Keynote*** | |
| 13:01 | Lists for Keynote 2-9, paragraph and line spacing | lists: 25/30 |
| 13:31 | Opacity; Keynote-style movie play button | |
| 13:50 | Text box layout: vertical alignment, shrink to fit, insets | thumbnails: 606 |
| 13:51 | Roadmap: Marp view, shapes, Keynote 2-5 text box layout | |
| 14:15 | Shapes for Keynote 6+: paths, rotation, flips, fills, strokes | shapes: 24/50; thumbnails: 618 |
| 14:41 | Shapes: true bounds, groups, picture fills, z-order | shapes: 42/50 |
| 14:45 | Thumbnails read through their colour profile (Display P3) | one private deck: 6 → **37** of 85 |
| 14:53 | Keynote 2-5 shapes | shapes: 91/111 (Keynote 2-9); thumbnails: 621 |
| | ***Act 4: polish and ship*** | |
| 14:59 | Font stacks: Liberation, Arimo, Tinos, Cousine | |
| 15:21 | List label widths, dashed strokes, rotated text boxes; print in batches of 15 | |
| 15:24 | Probe tools: group scaling, slide geometry | |
| 16:33 | Shadows: drop, curved, contact | thumbnails: **625/689** |
| 16:39 | Licence: MIT only | |
| 16:46 | Install with curl, `kn update`, release workflow | |
| 16:52 | Master photo placeholders are not drawn | private set: 6,884 of 14,449 close |
| | ***Act 5: everything else, in parallel*** | |
| 17:17 | `make macos`: one universal binary; steadier update tests | |
| 17:34 | Library layer with doctested guide, CLI reference from the help text, `kn html --single-file` | |
| 17:36 | Web player (WebAssembly) with embedding; this history, chart and timelapse | |
| 18:22 | Diff overlay (D) in the viewer; browser tests in Rust | 7 browser tests |
| 18:25 | Desktop app: Tauri around the web player | private set: 6,940 close |
| 20:19 | Painted title placeholders; title-shift probe | |
| 20:20 | Callouts, arrow heads, group flips; charts as SVG | shapes: **104/111** |
| 20:24 | Builds and transitions, played in present mode | thumbnails: 626/689 |
| 20:55 | Movie play button centred on the part that shows | |
| 21:24 | Font weight from the face name; print pages shrink text to fit | |
| 21:25 | Table styling: fills, header rows, banded rows, grid lines | cell styles: 148/224 cells |
| 21:27 | Keynote 2-5 themes: backgrounds, master objects, drawing order, bullet levels | backgrounds: 279/284; thumbnails: **633/689**; private set (real fonts): **10,596 close** |
| 22:12 | TIFF pictures handed to browsers as PNG | |
| 22:24 | Zero-width text boxes grow from their point by alignment | |
| 22:34 | `kn media`: list or extract pictures, movies and sounds | |

## Where it stands

| Ruler | Public test set | Private set |
|---|---|---|
| Slide count like libetonyek's | 286 of 286 files | |
| Text and notes | 282 of 286 (4 hand-indented files where libetonyek drops whitespace) | |
| Tables | 34 of 34 files with tables | |
| Comments | 21 of 25 (3 Keynote 3 decks whose comments libetonyek does not print, 1 old trace) | |
| Masters | 284 of 286 (libetonyek's slide-order bug, 1 old trace) | |
| Geometry | 283 of 286 | |
| Text styles | 284 of 286 (Keynote 1 styles not read yet) | |
| Pictures and movies | 24 of 29 | |
| Backgrounds | 279 of 284 | |
| Lists (Keynote 2-5 compared one level apart: libetonyek picks the bullet one level off) | 25 of 30 | |
| Shape paths | 104 of 111 | |
| Table cell fills and borders | 148 of 224 cells (libetonyek bands the wrong rows) | |
| Slides close to Keynote's thumbnail | **633 of 689** (91.9 %) | **10,596 of 14,449** (73.3 %); 3,201 partial, 652 different; median difference 2.1 % |

The private set is the honest number: real decks are full of pasted screenshots, movies and
tables that the test set barely has. Nearly three quarters of its slides are close, and
95.5 % are within 8 %. Its numbers are only comparable under the same fonts on the
measuring machine: the runs before 21:27 drew Helvetica Neue in a substitute.

Where libetonyek is wrong (and where we are), with reproductions ready to file:
[learnings/upstream-issues.md](learnings/upstream-issues.md).

## Lessons

- **Borrow a ruler on minute one.** libetonyek's traces gave a 286/286 seven minutes after
  the scaffold, and every fact after that came with its own comparison. Speed came from
  always knowing the score.
- **Every ruler is wrong somewhere.** libetonyek prints Keynote 6 slides out of order and
  drops Keynote 3 comments; Keynote's thumbnail settles those. It also shows where *we* are
  wrong while libetonyek is right (a flipped Keynote 2-5 square, 88 pt too high).
- **Fix the ruler before the renderer.** Two of the day's biggest jumps changed no rendering
  code: reading thumbnails through their colour profile (one deck 6 → 37 close) and printing
  long decks in batches so pictures arrive.
- **The second ruler finds different work.** Facts matching libetonyek were mostly near the
  top by 11:12; Keynote's thumbnails then pointed at text box layout, shapes and shadows,
  each worth a few slides of the 689.
- **Check what the ruler is drawn with.** The third measurement fix was fonts: the private
  set gained 3,656 close slides when the measuring machine got the decks' real fonts and
  the renderer picked the Medium face by name. Most of the "title placement" problem was
  never placement.
- **Parallel agents need a shared gate, not a shared plan.** Six branches merged in an
  evening because each had to pass the same checks alone and again after every merge;
  the breaks were all of one kind, a new field or variant the other branch had not seen.
- **Report private data as counts.** 65 decks and 14,449 slides tell the story without a
  single file name leaving the test machine.
