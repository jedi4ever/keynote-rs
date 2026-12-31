//! Keynote 2-5 paragraph indents and tab stops (facts: `docs/format/apxl.md`, "Paragraph
//! layout"): paragraph style properties `firstLineIndent`, `leftIndent`, `rightIndent`
//! (points from the box's inner edges), `defaultTabStops` (the interval) and `tabs` (an
//! `sf:tabs` of `sf:tabstop sf:pos sf:align`, or a reference to one).

use crate::apxl_styles::{lookup, number, Styles};
use crate::xml_tree::Element;
use crate::{Paragraph, TabAlignment, TabStop};

/// `sf:align` of a tab stop. Only `left` is in the public decks; the other names are
/// inferred from Keynote's tab kinds.
fn alignment(name: &str) -> Option<TabAlignment> {
    match name {
        "left" => Some(TabAlignment::Left),
        "center" => Some(TabAlignment::Center),
        "right" => Some(TabAlignment::Right),
        "decimal" => Some(TabAlignment::Decimal),
        _ => None,
    }
}

fn stops(styles: &Styles<'_>, value: &Element) -> Vec<TabStop> {
    let tabs = styles.resolve(value);
    let stops = tabs
        .elements()
        .filter(|e| e.name == "tabstop")
        .filter_map(|stop| {
            Some(TabStop {
                position: stop.attribute("pos")?.parse().ok()?,
                alignment: alignment(stop.attribute("align").unwrap_or("left"))?,
            })
        });
    stops.collect()
}

/// Sets indents and tab stops of `paragraph` from its paragraph style `chain` (nearest first).
pub(crate) fn apply(styles: &Styles<'_>, chain: &[&Element], paragraph: &mut Paragraph) {
    paragraph.first_line_indent = lookup(chain, "firstLineIndent", number);
    paragraph.left_indent = lookup(chain, "leftIndent", number);
    paragraph.right_indent = lookup(chain, "rightIndent", number);
    paragraph.tab_interval = lookup(chain, "defaultTabStops", number);
    paragraph.tab_stops = lookup(chain, "tabs", |v| Some(stops(styles, v))).unwrap_or_default();
}
