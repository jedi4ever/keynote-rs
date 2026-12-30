//! Keynote 2-5 lists and paragraph spacing (facts: `docs/format/apxl.md`, "Lists").
//!
//! A paragraph style's `listStyle` names a `sf:liststyle`; its properties are per-level
//! arrays: `listLabelTypes` (`sf:list-label-typeinfo sf:type` none, text, image; a text label
//! holds `sf:text-label sf:type="bullet" sf:format`), `listLabelIndents`, `listTextIndents`
//! and `listLabelGeometries` (`sf:scale`). Item 0 is the title level: a paragraph with
//! `sf:list-level` N reads item N (none: item 0).

use crate::apxl_styles::{lookup, number, Styles};
use crate::xml_tree::Element;
use crate::{ListLabel, Paragraph};

/// The `level`th item of array property `name` in the list style `chain`.
fn item<'a>(styles: &Styles<'a>, chain: &[&'a Element], name: &str, level: usize) -> Option<&'a Element> {
    lookup(chain, name, |array| {
        let array = styles.resolve(array);
        array.elements().nth(level).map(|e| styles.resolve(e))
    })
}

fn label(styles: &Styles<'_>, info: &Element) -> Option<ListLabel> {
    match info.attribute("type")? {
        "text" => {
            let text = styles.resolve(info.elements().next()?);
            let format = text.attribute("format")?;
            Some(ListLabel::Bullet(format.to_owned()))
        }
        "image" => Some(ListLabel::Image(None)),
        _ => None,
    }
}

/// Sets level-dependent list properties and spacing of `paragraph` from its paragraph style
/// `chain` (nearest first); `level` is the stored `sf:list-level` (0 when absent).
pub(crate) fn apply(styles: &Styles<'_>, chain: &[&Element], level: usize, paragraph: &mut Paragraph) {
    paragraph.space_before = lookup(chain, "spaceBefore", number);
    paragraph.space_after = lookup(chain, "spaceAfter", number);
    paragraph.line_spacing = lookup(chain, "lineSpacing", |v| {
        let spacing = styles.resolve(v);
        (spacing.attribute("mode") == Some("relative")).then(|| spacing.attribute("amt")?.parse().ok())?
    });
    let Some(list) = lookup(chain, "listStyle", |v| Some(styles.resolve(v))) else {
        return;
    };
    let list_chain = styles.chain(list.attribute("ID"), None);
    let list_chain = if list_chain.is_empty() {
        vec![list]
    } else {
        list_chain
    };
    let label_at =
        |level| item(styles, &list_chain, "listLabelTypes", level).and_then(|info| label(styles, info));
    paragraph.parent_label = level.checked_sub(1).and_then(label_at);
    paragraph.label = label_at(level);
    if paragraph.label.is_none() {
        return;
    }
    paragraph.label_indent = item(styles, &list_chain, "listLabelIndents", level).and_then(number);
    paragraph.text_indent = item(styles, &list_chain, "listTextIndents", level).and_then(number);
    paragraph.label_scale = item(styles, &list_chain, "listLabelGeometries", level)
        .and_then(|g| g.attribute("scale")?.parse().ok());
}
