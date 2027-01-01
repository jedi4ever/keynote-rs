//! Keynote 6+ paragraph indents and tab stops (facts: `docs/format/keynote-iwa.md`,
//! "Paragraph layout"). Paragraph properties (paragraph style field 12), first set value
//! along the style chain wins: 4 tab interval, 7 first-line indent, 11 left indent, 19 right
//! indent (points), 25 tab stops `{1: stop {1: position, 2: kind, 3: leader}}`.

use iwork_core::protobuf::Message;

use crate::{Paragraph, TabAlignment, TabStop};

/// Stops of a tab list (field 25). A stop with a stored kind (field 2) is left out: no public
/// deck has one, so which number is which kind is not known.
fn stops(tabs: &Message<'_>) -> Vec<TabStop> {
    let stops = tabs.repeated_messages(1).filter_map(|stop| {
        if stop.varint(2).is_some_and(|kind| kind != 0) {
            return None;
        }
        Some(TabStop {
            position: f64::from(stop.float(1)?),
            alignment: TabAlignment::Left,
        })
    });
    stops.collect()
}

/// Sets indents and tab stops of `paragraph` from its paragraph style chain `styles`.
pub(crate) fn apply(styles: &[Message<'_>], paragraph: &mut Paragraph) {
    let props: Vec<Message<'_>> = styles.iter().filter_map(|s| s.message(12)).collect();
    let first = |field: u32| props.iter().find_map(|p| p.float(field)).map(f64::from);
    paragraph.tab_interval = first(4);
    paragraph.first_line_indent = first(7);
    paragraph.left_indent = first(11);
    paragraph.right_indent = first(19);
    paragraph.tab_stops = props
        .iter()
        .find_map(|p| p.message(25))
        .map(|t| stops(&t))
        .unwrap_or_default();
}

/// `ObjectAttributeTable` entries `(UTF-16 index, object)`, in order.
pub(crate) fn table(storage: &Message<'_>, field: u32) -> Vec<(usize, Option<u64>)> {
    let Some(table) = storage.message(field) else {
        return Vec::new();
    };
    let entries = table.repeated_messages(1).filter_map(|e| {
        let index = usize::try_from(e.varint(1)?).ok()?;
        Some((index, e.message(2).and_then(|r| r.varint(1))))
    });
    entries.collect()
}
