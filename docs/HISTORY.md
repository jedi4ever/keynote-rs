# How it got good: two days in numbers

This is the story of keynote-rs from the first commit to its first release, 1.0.0, told
through the measurements that drove it. It took two days: the first commit landed on
30 December 2026 at 07:19 UTC, and by 20:55 on 31 December `main` held 95 commits (the
quiet night between them lasted from 23:54 to 04:50). AI agents wrote it, each change kept
only if a number went up and nothing else went down (`make differential` refuses to drop
below `reports/*-baseline.txt`).

Two rulers, and three sets of decks:

- **libetonyek's output**: LibreOffice's Keynote importer, whose test set (286 public decks,
  Keynote 1 to 9) ships with a `.raw` trace of everything it read. Our reading of each deck
  is compared fact by fact with those traces. We never read libetonyek's code (ADR 0002).
- **Keynote's own thumbnails**: every Keynote 5+ deck stores a small picture of each slide,
  drawn by Keynote itself. We render each slide, print it with headless Chrome, scale it down
  and compare pixels: *close* is a mean difference of at most 3 %.
- the **public test set**: libetonyek's 286 decks, 689 slides with thumbnails (694 once
  Keynote 1's thumbnails were read on the second morning);
- the **private set**: 65 of the maintainer's own decks, 14,449 slides, which never leave the
  test machine. Only counts are ever reported about them.
- the **downloaded decks**: 318 decks collected from public archives, 10,504 slides, added on
  the second day as a ruler nobody had tuned against. They are treated like the private set:
  counts only, never named, never committed.

## The timelapse

![A timelapse of the two days: 80 capability tiles in five columns (read the deck, text and tables, draw the slide, show and share, prove and ship) turn from grey to amber to green at the commit that landed them, the night passing in a second; on the right, counters of 23 facts matching libetonyek fill in, and four bars show slides close to Keynote's thumbnails: the public test set from 601 of 689 to 647 of 694, one private deck jumping from 6 to 37 of 85 when thumbnails were read through their colour profile, the private set from 6,884 to 12,631 of 14,449, and the downloaded decks from 4,987 to 5,769 of 10,504 on the second evening.](media/timelapse.gif)

Both days as a short film ([MP4](media/timelapse.mp4), [last frame](media/timelapse.png)):
a tile turns amber when part of it landed and green when it was done, at the time of the
commit on `main`. Quiet hours and the night go by faster. Regenerate with
`make history-timelapse` (the checklist and captions are in
[history/capabilities.toml](history/capabilities.toml) and
[history/captions.toml](history/captions.toml)).

## The progress chart

![Top: facts matching libetonyek's output, one line per fact, each starting when its comparison was written; twelve facts end at every file (slide count, tables, text styles, character effects, paragraph indents, line spacing, tab stops, tabs and line breaks, document facts, table header rows, locked objects, comment places), the others at masters 284 of 286, geometry and paragraph spacing 283, text 282, backgrounds 281, shape paths 106 of 112, text box layout 63 of 68, comments 21 of 25, lists 25 of 30, pictures and movies 24 of 29, table cell styles 158 of 224 cells. Bottom: rendered slides close to Keynote's thumbnails: the public test set from 601 of 689 on the first noon to 647 of 694; an arrow on the first afternoon for one private deck going from 6 to 37 of 85 slides with the colour-profile fix; the private set from 6,884 to 10,596 with the real fonts, then 11,851, 11,887, 12,612 and 12,631 of 14,449 on the second day; the downloaded decks from 4,987 to 5,065, 5,132 and 5,769 of 10,504 on the second evening. A grey band marks the night without commits, dashed lines the milestones.](media/progress.svg)

Each line is one measurement; it starts when its comparison existed and steps at the commit
that moved it. The night is drawn narrow. Regenerate with `make history-chart` (the data is
in [history/measurements.toml](history/measurements.toml)).

## Day one, 30 December

### Act 1, morning: read every generation (07:19-09:51)

Keynote has had three file formats in 20 years: Keynote 1's `presentation.apxl` XML, Keynote
2-5's `index.apxl` XML with a richer vocabulary, and Keynote 6+'s `Index/*.iwa` protobuf
archives. The first ruler was there from minute seven: libetonyek's traces. Each new fact
came with its own comparison, and most landed near the top on the first try, because the
traces said exactly what to aim for.

### Interlude: 69 quiet minutes (09:51-11:00)

No commits: pictures, movies and the HTML renderer were being built. Then came twelve
commits in 77 minutes.

### Act 2, midday: show it (11:00-12:17)

From reading to drawing: `kn html`, `kn serve` with a viewer (folder tree, present mode,
grid, media and Markdown views, PDF and zip export), slide thumbnails. Drawing needed a new
ruler, because libetonyek's traces say what is on a slide, not what it looks like. Keynote's
own thumbnails became the second ruler at 12:17: **601 of 689** public slides close on the
first measurement.

### Act 3, afternoon: look like Keynote (13:01-14:53)

Lists, opacity, text box layout (606), shapes for Keynote 6+ (618), Keynote 2-5 shapes
(621). At 14:45 the ruler itself was fixed: newer Keynote writes its thumbnails in Display P3,
and comparing them as plain sRGB made correct slides look wrong. One private 85-slide deck
went from **6 to 37** slides close with no change to the renderer at all.

### Act 4, late afternoon: polish and ship (14:59-16:52)

Metric-compatible free fonts, list labels that no longer overlap text, dashed strokes, a
second measurement fix (long decks printed in one go lost pictures; now they print in
batches of 15), shadows (**625** of 689), the MIT licence, `curl | sh` install with
`kn update` and a release workflow, and master photo placeholders that Keynote never draws.

### Act 5, evening: everything else, in parallel (17:17-22:46)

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

## The night (22:46-09:06)

### Act 6: the slides tell you what is wrong

A score says how much, not why. At 23:15 a triage tool sorted the private set's thumbnail
scores by what is on each slide (counts only), and the categories with far more than their
share of "different" slides pointed at four causes in one evening: Display P3 colours drawn
as if they were sRGB, empty paragraphs that lost their line, a text fill that should win
over the font colour, and one object hanging over a slide's edge that made Chrome shrink a
whole batch of print pages. The night itself had no commits (23:54-04:50).

The early morning brought the next layer the triage named: Instant Alpha
cut-outs (a picture's stored outline clips it), PDF pictures rasterised for browsers and
then for the web player too, and movies that took their style from the wrong field. Then
the overnight branches merged one after the other: Keynote 1 slides laid out and styled
(text styles **286** of 286), rich text in table cells (cell styles **158** of 224),
builds by paragraph with directions, colour spaces kept wide in the model, 3D charts drawn
in 3D, and Keynote 6+ connection lines.

## Day two, 31 December

### Act 7, morning: text formatting and parity (09:24-11:37)

Two rules arrived first. ADR 0037 let other projects be read for hints where their licence
allows, with a fact entering the format notes only once a deck confirms it, and
`docs/prior-art.md` lists what was read. ADR 0036 made "libetonyek is wrong here" a pinned,
reviewed claim: an entry needs the deck's own thumbnail as evidence, and the parity table
shows matches, proven libetonyek errors, the corrected total and what is still open.

Then the text. A census of what libetonyek prints showed how much of a paragraph we never
read. Two agents split it by where the model changes: character effects (underline,
strike-through, letter spacing, capitals, shadow, highlight, language) and paragraph layout
(indents, tab stops, line spacing modes, document facts), each property found in both
generations, read test-first, drawn, and compared. Eight new facts entered `make
differential`, most at every file. In between, Keynote 2-5 movies started to play the file
that holds their data, and auto-sizing text boxes learned to wrap at the slide's width, the
largest single cause the blurred score found on the private set. The private set went
from 11,851 to 11,887 and then **12,612** of 14,449 close, with 51 different.

### Act 8, midday: the gaps others had closed (10:45-14:33)

A research agent surveyed what other open projects and Apple's references say a deck can
hold, and ranked what others claim to read that we did not. The gaps were closed in waves of
three build agents, split by code area so they never touched each other's files: first
objects (alt text, reflections, slide numbers, locks), chart details (symbols, number
formats, a second value axis) and table extras (merged cells, cell formats, checkboxes and
star ratings, conditional highlighting); then comments (place, time, colour and what they
are on), show settings with slide groups and password-protected decks, and right-to-left
text with columns. Whatever no available deck shows went onto the
[coverage deck](coverage-deck.md) as a slide to make in Keynote, not into the code as a
guess. The public score barely moved (641, 642 of 694): these decks rarely hold any of it.

### Act 9, evening: a ruler nobody had tuned on (14:33-20:55)

The private set said 87 % close. The downloaded decks said **47 %**: 4,987 of 10,504 slides
close and 1,705 different on the first full run. The renderer had been fitted, fix by fix,
to one person's theme, fonts and habits, and on strangers' decks the faults it never met
showed at once. The causes came out of those decks, sized over all their slides before any
fix:

- **Theme pictures that are not in the file.** A deck made from a built-in theme names its
  background texture but does not store it; Keynote draws it from the app. 8 % of the
  downloaded slides were drawn flat grey. Apple's pictures may not be shipped, so the
  stand-ins are measured colours from Keynote's own thumbnails, and for the uneven ones the
  top-to-bottom gradient they show: 5,065 then **5,132** close, different from 1,705 to
  1,262 to **1,161**.
- **Layout placeholders drawn by mistake.** A master's tagged objects are placeholders for
  the slides made from it; Keynote never draws them on a slide. We did, on up to a fifth of
  the slides: sample photos and text over real content.
- **Text shapes that grow.** A filled text shape stored with height 0 grows with its text
  around its stored top; we drew it empty.
- **Half the tables stored their cells in an older record form** that was never decoded, so
  their cells came out blank; cells naming their own style and the table style's line
  switches did the rest (really different table slides 90 to 53 of 110).
- List labels as Keynote shows them (picture bullets, label colour and font, Keynote 2-5
  indents), PDF pictures cut to their art box, and a missing font replaced by one of the same
  kind (serif by serif, monospaced by monospaced).

Not every experiment survived. A default line height for paragraphs that store none was
tried on every eighth private deck and every sixth downloaded deck: 635 private slides got
worse against 68 better, and it was dropped. The combined measurement of the evening's
merges on both sets is the release's number: private set 12,631 of 14,449 close
(1,772 partial, 46 different; 33 slides better than the afternoon's run, none worse),
downloaded decks 5,769 of 10,504 close (3,970 partial, 765 different; 1,948 slides better
than before the evening's merges, 100 worse, 84 of those by under one point).

## The timeline

Every row is a commit on `main` (`git log --first-parent`), with the number it measured.
Times are UTC.

| When | What landed | The number at that moment |
|---|---|---|
| | ***30 December. Act 1: read every generation*** | |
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
| 22:46 | History: the evening in parallel; chart and timelapse re-rendered | |
| | ***The night. Act 6: the slides tell you what is wrong*** | |
| 23:02 | Keynote 2-5 lists compared with libetonyek again, one level apart | lists: 25/30 |
| 23:05 | Browser tests on thirtyfour; the advisory ignore leaves `deny.toml` | |
| 23:15 | Triage tool: thumbnail scores by what is on each slide | |
| 23:54 | Four causes from flagged slides: P3 colours, empty paragraphs, text fill, print shrink | |
| | ***31 December*** | |
| 04:50 | Browser tests keep Chrome's profile in their own temp folder | |
| 05:32 | Instant Alpha cut-outs; movies print without controls | |
| 05:47 | PDF pictures reach browsers as PNG (native builds) | |
| 05:51 | Comparison tool removes Chrome's temp folders | |
| 06:32 | The web player rasterises PDF pictures too | |
| 07:16 | Movie style from field 19; unpainted Keynote 2-5 shapes kept | shapes: 105/111 |
| 07:18 | Keynote 1 slides laid out and styled; Keynote 1 thumbnails scored | styles: **286/286**; backgrounds: 281/286; shapes: 106/112 |
| 07:36 | Rich text in table cells; Keynote 4 cell styles | cell styles: 158/224 cells |
| 08:12 | Builds by paragraph, decoded directions, more effects | |
| 08:17 | Colour spaces: Display P3 kept wide, TIFF profiles kept, CMYK read | |
| 08:23 | 3D charts drawn in 3D (Keynote 2-5) | |
| 08:24 | Probe tools: best shift per slide, a font's tracking table | |
| 08:38 | Keynote 6+ connection lines drawn | |
| 08:50 | Shift probe lists the slides a shift helps | |
| 09:06 | Web player: the arrow keys move the slides | |
| | ***Act 7: text formatting and parity*** | |
| 09:24 | Prior art and ADR 0037; `make fonts` and the measuring-fonts guide; Keynote 1 thumbnails read as gamma 1.8 | thumbnails: 640/694; private set: 11,851 close |
| 09:29 | Proven libetonyek errors pinned, corrected counts (ADR 0036) | corrected: lists 30/30, backgrounds 285/286 |
| 09:41 | Keynote 2-5 movies play their real file; a blurred score per slide | |
| 11:30 | Auto-sizing text boxes wrap at the slide's width; cause ranking by blurred score | private set: 11,887 close (run at about 11:40) |
| 11:32 | Character effects (ADR 0038) | character effects: **286/286** |
| 11:37 | Paragraph layout and document facts (ADR 0039) | indents, line spacing, document facts 286/286; paragraph spacing 283/286; tab stops 8/8 |
| | ***Act 8: the gaps others had closed*** | |
| 13:14 | Cause ranking: text-formatting categories | private set: **12,612 close** (run at about 13:30) |
| 13:15 | Objects: alt text, reflections, slide numbers, locks (ADR 0041) | locks: 3/3 |
| 13:16 | Charts: series symbols, number formats, second value axis (ADR 0042) | thumbnails: 641/694 |
| 13:20 | Tables: merged cells, cell formats, checkboxes, ratings, highlighting (ADR 0040) | |
| 14:27 | Comments: place, time, colour, what they are on (ADR 0043) | comment places: 9/9 |
| 14:28 | Show settings, slide groups, password-protected decks (ADR 0044) | |
| 14:33 | Right-to-left text, columns, Keynote 2-5 text box layout (ADR 0045) | text box layout: 63/68; thumbnails: 642/694; downloaded decks: 4,987 of 10,504 close (baseline; run time not recorded) |
| | ***Act 9: a ruler nobody had tuned on*** | |
| 17:41 | Theme pictures not in the file: measured stand-in colours | downloaded decks: 5,065 close |
| 17:55 | Reflections fade within 110 pt | |
| 18:50 | Uneven theme backgrounds as gradients | downloaded decks: **5,132 close**, 1,161 different |
| 19:12 | Strike-through and highlight confirmed on real slides | |
| 20:47 | Layout placeholders not drawn, grown text shapes, PDF art boxes, font fallback by kind (ADR 0048) | |
| 20:52 | Tables of current Keynote: old cell records, own cell styles, line switches (ADR 0046) | downloaded table slides really different: 90 → 53 |
| 20:55 | List labels: picture bullets, colours, indents, spacing (ADR 0047) | thumbnails: **647/694** |

## Where it stands

| Ruler | Public test set | Private set | Downloaded decks |
|---|---|---|---|
| Slide count like libetonyek's | 286 of 286 files | | |
| Text and notes | 282 of 286 (4 hand-indented files where libetonyek drops whitespace) | | |
| Tables | 34 of 34 files with tables | | |
| Comments | 21 of 25 (3 Keynote 3 decks whose comments libetonyek does not print, 1 old trace) | | |
| Masters | 284 of 286 (libetonyek's slide-order bug, 1 old trace) | | |
| Geometry | 283 of 286 | | |
| Text styles | 286 of 286 | | |
| Pictures and movies | 24 of 29 (25 corrected) | | |
| Backgrounds | 281 of 286 (285 corrected) | | |
| Lists (Keynote 2-5 compared one level apart: libetonyek picks the bullet one level off) | 25 of 30 (30 corrected) | | |
| Shape paths | 106 of 112 (110 corrected) | | |
| Table cell fills and borders | 158 of 224 cells (215 corrected: libetonyek bands the wrong rows) | | |
| Character effects, paragraph indents, line spacing, document facts | 286 of 286 each | | |
| Paragraph spacing | 283 of 286 | | |
| Tab stops; tabs and line breaks; table header rows; locked objects; comment places | 8 of 8; 3 of 3; 34 of 34; 3 of 3; 9 of 9 | | |
| Text box layout | 63 of 68 | | |
| Slides close to Keynote's thumbnail | **647 of 694** (93.2 %); 35 partial, 12 different | **12,631 of 14,449** (87.4 %); 1,772 partial, 46 different | **5,769 of 10,504** (54.9 %); 3,970 partial, 765 different |

The two counted sets say different things, and both matter. The private set is real work
full of pasted screenshots, movies and tables, and most of it is close: but it is also the
set the renderer was tuned on. The downloaded decks are strangers' work in themes and fonts
nobody had looked at, and the gap between the two (87 % against 47 % on the first run) is
the honest measure of how far "close" carries beyond the decks it was fitted to. Their
numbers are only comparable under the same fonts on the measuring machine.

Where libetonyek is wrong (and where we are), with reproductions ready to file:
[learnings/upstream-issues.md](learnings/upstream-issues.md).

## Lessons

- **Borrow a ruler on minute one.** libetonyek's traces gave a 286/286 seven minutes after
  the scaffold, and every fact after that came with its own comparison. Speed came from
  always knowing the score.
- **Every ruler is wrong somewhere.** libetonyek prints Keynote 6 slides out of order and
  drops Keynote 3 comments; Keynote's thumbnail settles those. It also shows where *we* are
  wrong while libetonyek is right (a flipped Keynote 2-5 square, 88 pt too high).
- **Fix the ruler before the renderer.** Two of the first day's biggest jumps changed no
  rendering code: reading thumbnails through their colour profile (one deck 6 → 37 close)
  and printing long decks in batches so pictures arrive.
- **The second ruler finds different work.** Facts matching libetonyek were mostly near the
  top by 11:12; Keynote's thumbnails then pointed at text box layout, shapes and shadows,
  each worth a few slides of the 689.
- **Check what the ruler is drawn with.** The third measurement fix was fonts: the private
  set gained 3,656 close slides when the measuring machine got the decks' real fonts and
  the renderer picked the Medium face by name. Most of the "title placement" problem was
  never placement.
- **Measure on decks you did not tune on.** 87 % close on the owner's decks was 47 % on
  strangers'. Every fix of the second evening came from the downloaded decks, and none of
  those faults had shown on the decks the renderer grew up with.
- **A border is not a background.** The first theme stand-ins took the colour at the edge
  of Keynote's thumbnail; for two themes the edge was a frame and the slides got up to 15
  points worse, and some backgrounds turned out to be gradients. Measure the middle too.
- **One pair image names a symptom; rank the causes first.** The first look at a bad table
  slide blamed unread default borders. Sizing the causes over every table slide found the
  real one: half the tables stored their cells in a form that was never decoded.
- **A rejected experiment is a result.** A fixed default line height made 635 private
  slides worse against 68 better; it was dropped and written down, so nobody tries it again.
- **Parallel agents need a shared gate, not a shared plan.** Six branches merged in an
  evening because each had to pass the same checks alone and again after every merge;
  the breaks were all of one kind, a new field or variant the other branch had not seen.
  Waves of three, split by code area, kept the build machine alive the second day.
- **Watch the disk.** A full disk on the build machine killed a running agent mid-work;
  its edits survived uncommitted in its worktree, and free space is now checked after every
  merge wave.
- **Report private data as counts.** 65 private and 318 downloaded decks, 24,953 slides,
  tell the story without a single file name leaving the test machine.
