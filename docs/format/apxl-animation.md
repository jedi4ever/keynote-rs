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
| Attribute properties `key:NAME/key:number sfa:number` (or `key:decimal-number`): `animationDuration` (s), `animationDelay` (s), `animationAuto` (1 = starts by itself), `direction` (an integer code: 0, 1, 11, 13, 20, 30, 31, 33, 46, 173 seen; not decoded) | corpus: dir 4 `transitions.key` |
| The duration may instead be a slide style property `sf:animationDuration` beside `sf:transition` | corpus: dir 4 `transitions.key` slides 1 and 21 |
| Effect-specific extras ride along (`...KLNSparkle.color`, `...BUKTwist.twist`, `...BLTMosaicFlip.numberOfParticles`, `BGBuildDurationProperty`); some sit under `key:type="apple:dissolve"`, so the stored kind is kept as it is | corpus: dir 4 `transitions.key` slides 4 and 19 |
| The transition set on a slide plays when the show moves on from that slide to the next | Keynote's user guide ("Add transitions between slides") |

## Builds

| Fact | Source |
| --- | --- |
| A slide's builds are `key:build` children of `key:events`; `key:info-ref sfa:IDREF` names the built object (a page drawable's `sfa:ID`) | corpus: dirs 2-5 `media.key` (2 builds on movies) |
| `key:build key:chunking` (0 = all at once) and `key:duration` (s); `key:style key:type` is the effect (`apple:appear` in dirs 2-3, `apple:movie-start` in dirs 4-5) | corpus: dirs 2-5 `media.key` |
| Style properties: `animationType` (1 = build in, the only value seen; 2 = build out inferred), `animationAuto` (0 = on click), `animationTimingReferent` (1, the default), `animationDelay`, `animationDelayAutmaticAfter` (sic), `animationDelayAutomaticWith`, `animationInterchunkAuto`, `animationInterchunkDelay`, `animationStartOffset`, `animationEndOffset` | corpus: dirs 2-5 `media.key` |
| An automatic build with referent 1 starts after the previous build, with referent 0 together with it | inferred: the same numbers as the Keynote 6+ build chunk (`keynote-iwa.md`) |
| Keynote 4-5 add `key:build-chunks/key:build-chunk` (inline or through `key:build-chunks-ref`): play order, `key:parent-build-ref` to the build; `key:duration` / `key:delay` of -1 and `auto-defers-to-parent` / `referent-defers-to-parent` = `true` take the build's values | corpus: dirs 4-5 `media.key`; -1 meaning "the build's" is inferred |
| Keynote 2-3 store no chunks: the event order is the play order | corpus: dirs 2-3 `media.key` |
| Object hyperlinks: none stored on drawables; `sf:link` appears only inside text | corpus: dirs 2-4 (150 `sf:link`, all in paragraphs) |
