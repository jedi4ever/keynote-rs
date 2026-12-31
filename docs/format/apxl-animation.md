# Transitions and builds in Keynote 2-5 XML

Facts used by `apxl_animation.rs` (ADR 0025). Corpus = libetonyek test set (ADR 0003).
libetonyek's `.raw` traces print neither transitions nor builds, so these facts come from
the XML itself; "inferred" marks a reading that no sample confirms yet.

## Slide transitions

| Fact | Source |
| --- | --- |
| A slide's transition is the `sf:transition` property of its slide style (`key:stylesheet/sf:styles/sf:slide-style/sf:property-map`), holding `sf:transition-attributes key:type` | corpus: dir 4 `transitions.key` (28 slides) |
| Masters store `key:type="none"` (no transition); every slide style names `slideStyleID` as its parent, so a slide without its own property has its master's | corpus: dirs 2-5, every `*.key` (14 masters each, 225 in `themes.key`) |
| Effect names as stored: `apple:dissolve`, `apple:push`, `apple:slide`, `apple:reveal`, `apple:wipe`, `apple:wipe-iris`, `apple:scale`, `apple:3D-cube`, `apple:doorway`, `apple:revolve`, `apple:pageflip`, `com.apple.iWork.Keynote.BLT*` (MosaicFlip, Reflection, RevolvingDoor, FadeThruColor), `com.apple.iWork.Keynote.KLNSwap` | corpus: dir 4 `transitions.key` |
| Attribute properties `key:NAME/key:number sfa:number` (or `key:decimal-number`): `animationDuration` (s), `animationDelay` (s), `animationAuto` (1 = starts by itself), `direction` (an integer code per effect; see "Directions") | corpus: dir 4 `transitions.key` |
| The duration may instead be a slide style property `sf:animationDuration` beside `sf:transition` | corpus: dir 4 `transitions.key` slides 1 and 21 |
| Effect-specific extras ride along (`...KLNSparkle.color`, `...BUKTwist.twist`, `...BLTMosaicFlip.numberOfParticles`, `BGBuildDurationProperty`); some sit under `key:type="apple:dissolve"`, so the stored kind is kept as it is | corpus: dir 4 `transitions.key` slides 4 and 19 |
| The transition set on a slide plays when the show moves on from that slide to the next | Keynote's user guide ("Add transitions between slides") |

## Builds

| Fact | Source |
| --- | --- |
| A slide's builds are `key:build` children of `key:events`; `key:info-ref sfa:IDREF` names the built object (a page drawable's `sfa:ID`) | corpus: dirs 2-5 `media.key` (2 builds on movies) |
| `key:build key:chunking` (0 = all at once) and `key:duration` (s); `key:style key:type` is the effect (`apple:appear` in dirs 2-3, `apple:movie-start` in dirs 4-5) | corpus: dirs 2-5 `media.key` |
| Style properties: `animationType` (1 = build in, the only value seen; 2 = build out inferred), `animationAuto` (0 = on click), `animationTimingReferent` (1, the default), `animationDelay`, `animationDelayAutmaticAfter` (sic), `animationDelayAutomaticWith`, `animationInterchunkAuto`, `animationInterchunkDelay`, `animationStartOffset`, `animationEndOffset` (read: all but the two offsets, 0 on every build seen), `direction` (see "Directions") | corpus: dirs 2-5 `media.key` |
| An automatic build with referent 1 starts after the previous build, with referent 0 together with it | inferred: the same numbers as the Keynote 6+ build chunk (`keynote-iwa.md`) |
| Keynote 4-5 add `key:build-chunks/key:build-chunk` (inline or through `key:build-chunks-ref`): play order, `key:parent-build-ref` to the build; `key:duration` / `key:delay` of -1 and `auto-defers-to-parent` / `referent-defers-to-parent` = `true` take the build's values | corpus: dirs 4-5 `media.key`; -1 meaning "the build's" is inferred |
| Keynote 2-3 store no chunks: the event order is the play order | corpus: dirs 2-3 `media.key` |
| Object hyperlinks: none stored on drawables; `sf:link` appears only inside text | corpus: dirs 2-4 (150 `sf:link`, all in paragraphs) |

## Census of stored values

Public decks, dirs 2-5 (counts from `index.apxl`; ADR 0034). 2,934 slide and master
styles store `none`; the stored transitions all sit in dir 4 `transitions.key`.

| Transition `key:type` | `direction` codes (count) |
| --- | --- |
| `apple:dissolve` (12) | none (6), 11 (4), 0 (1), 13 (1) |
| `apple:scale` (2) | 30 (1), 33 (1) |
| `apple:push`, `apple:slide`, `apple:reveal`, `apple:3D-cube`, `apple:revolve`, `com.apple.iWork.Keynote.BLTMosaicFlip`, `com.apple.iWork.Keynote.KLNSwap` (1 each) | 11 |
| `apple:wipe` (1) | 20 |
| `apple:wipe-iris` (1) | 173 |
| `apple:pageflip` (1) | 1 |
| `com.apple.iWork.Keynote.BLTReflection` (1) | 46 |
| `com.apple.iWork.Keynote.BLTRevolvingDoor` (1) | 31 |
| `apple:doorway`, `com.apple.iWork.Keynote.BLTFadeThruColor` (1 each) | none |

Transition properties: `animationAuto` and `animationDelay` (2,840 each), `animationDuration`
(328), `direction` (20), `BGBuildDurationProperty` (6), one each of the effect extras above.
Builds: 8 (dirs 2-5 `media.key`), all `key:chunking="0"`, none with a `direction`; every
build style holds `animationType` 1, `animationAuto` 0, `animationTimingReferent` 1,
`animationInterchunkAuto` 0, `animationInterchunkDelay` 0. Chunks: 4, all `duration` and
`delay` -1 and both `defers-to-parent` `true`.

## Directions

`Direction::of` in `animation_direction.rs`; transitions and builds share the tables. Every
row is inferred: no public deck names a direction or shows one, and libetonyek's `.raw`
traces print no transitions. Unknown codes keep today's behaviour (a transition from the
right, a build from the left).

| Effect family | Codes | Source |
| --- | --- | --- |
| push, move in (`apple:slide`, `movein`), reveal | 10 left to right, 11 right to left, 12 top to bottom, 13 bottom to top, 14-17 the corners (top left, top right, bottom left, bottom right to the opposite one) | inferred: 11 is the code on all 7 directional transitions of `transitions.key` but the wipe, matching Keynote's default push "Right to Left"; the order of the others is assumed |
| cube, flip (`revolve`, `pageflip`, mosaic flip) | 10-13 as above | inferred, as above (cube, revolve, mosaic flip store 11; page flip's 1 is outside the table) |
| wipe | 20 left to right, 21 right to left, 22 top to bottom, 23 bottom to top | inferred: the one wipe stores 20, the first of its own range; the order is assumed to follow push's |
| scale | 30 scale up, 31 scale down, 32 scale out, 33 scale in | inferred: the two scale slides store 30 and 33 |
| others (dissolve, iris 173, page flip 1, reflection 46, revolving door 31) | not decoded | dissolve has no direction in Keynote's inspector: its 0 / 11 / 13 look left over from an earlier effect (inferred) |

## Text delivery

| Fact | Source |
| --- | --- |
| `key:chunking`: 0 all at once (seen); 1 by bullet, 2 by bullet group (one top-level paragraph with the deeper ones after it) | 0: corpus (8 builds); 1 and 2 inferred from Keynote's delivery menu order; other values are kept and play all at once |
| A build delivered by paragraph plays one step per paragraph: the first on the build's own trigger, each later one on a click, or with `animationInterchunkAuto` 1 by itself `animationInterchunkDelay` s after the previous step | inferred from the property names (corpus values all 0) |
| Keynote 4-5 list one `key:build-chunk` per step of the same build, in play order; a later chunk that defers to its build takes the interchunk trigger and delay | inferred: corpus chunks are one per all-at-once build |
