//! Keynote 1 paragraph indents and tab stops (facts: `docs/format/apxl1.md`): `content`
//! attributes `paragraph-head-indent` (left indent), `paragraph-first-line-indent` and
//! `tab-stops` (`kind position` pairs: `L` left, `C` centre, `R` right, `D` decimal).

use crate::apxl1_props::Chain;
use crate::{Paragraph, TabAlignment, TabStop};

const MAX_STOPS: usize = 64;

fn stops(value: &str) -> Vec<TabStop> {
    let words: Vec<&str> = value.split_whitespace().take(MAX_STOPS * 2).collect();
    let pairs = words.as_chunks::<2>().0.iter().filter_map(|pair| {
        let alignment = match pair[0] {
            "L" => TabAlignment::Left,
            "C" => TabAlignment::Center,
            "R" => TabAlignment::Right,
            "D" => TabAlignment::Decimal,
            _ => return None,
        };
        let position = pair[1].parse::<f64>().ok().filter(|p| p.is_finite())?;
        Some(TabStop { position, alignment })
    });
    pairs.collect()
}

/// Sets indents and tab stops of `paragraph` from the `content` chain.
pub(crate) fn apply(chain: &Chain<'_>, paragraph: &mut Paragraph) {
    paragraph.left_indent = chain.number("paragraph-head-indent");
    paragraph.first_line_indent = chain.number("paragraph-first-line-indent");
    paragraph.tab_stops = chain.attribute("tab-stops").map(stops).unwrap_or_default();
}
