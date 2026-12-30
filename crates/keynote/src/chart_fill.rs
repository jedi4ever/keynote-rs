//! Chart fills whose picture is not in the file (facts: `docs/format/charts.md`).

use crate::deck_parts::DeckParts;
use crate::Fill;

/// Keynote 5 files name their charts' theme pictures (`Charts/Fills/Images/...`) without
/// storing them; such a fill paints with the series' own colour instead.
pub(crate) fn drop_missing_pictures(parts: &mut DeckParts, exists: &dyn Fn(&str) -> bool) {
    crate::table_style::drop_missing_pictures(&mut parts.slides, exists);
    let series = parts
        .slides
        .iter_mut()
        .flat_map(|s| s.charts.iter_mut())
        .flat_map(|c| c.series.iter_mut());
    for series in series {
        let missing =
            matches!(&series.fill, Some(Fill::Image { entry, .. }) if !entry.as_deref().is_some_and(exists));
        if missing {
            series.fill = series.color.map(Fill::Color);
        }
    }
}
