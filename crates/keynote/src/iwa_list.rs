//! Keynote 6+ lists and paragraph spacing (facts: `docs/format/keynote-iwa.md`, "Lists").
//!
//! A text storage (2001) keys paragraph levels (field 6, `{1: index, 2: level}`) and list
//! styles (field 7, `{1: index, 2: ref}`) by UTF-16 offset. A list style (2023) holds one
//! entry per level: 11 label kind (0 none, 1 picture, 2 bullet, 3 number), 12 label width in
//! ems of the text,
//! 13 label indent, 14 label geometry (1 scale), 15 number format, 16 bullet text, 17 picture
//! `{3: data reference}`; one label colour (21) and label font (23) for all levels.

use iwork_core::protobuf::Message;
use iwork_core::ObjectStore;

use crate::iwa_media::DataMap;
use crate::list_number::NumberFormat;
use crate::{ListLabel, Paragraph};

const LIST_STYLE_TYPE: u32 = 2023;
const MAX_PARENTS: usize = 16;

/// The `level`th value of a repeated field in the first list style of `chain` that has it.
fn per_level<T>(
    chain: &[Message<'_>],
    level: usize,
    get: impl Fn(&Message<'_>, usize) -> Option<T>,
) -> Option<T> {
    chain.iter().find_map(|style| get(style, level))
}

fn list_chain(store: &ObjectStore, id: Option<u64>) -> Vec<Message<'_>> {
    let mut out = Vec::new();
    let mut next = id;
    while let Some(id) = next.filter(|_| out.len() < MAX_PARENTS) {
        let Some(style) = store
            .get(id)
            .filter(|o| o.type_id() == Some(LIST_STYLE_TYPE))
            .and_then(|o| o.message(0))
        else {
            break;
        };
        next = style
            .message(1)
            .and_then(|s| s.message(3))
            .and_then(|r| r.varint(1));
        out.push(style);
    }
    out
}

/// The paragraph level at UTF-16 `index` (storage field 6).
pub(crate) fn level_at(storage: &Message<'_>, index: usize) -> u32 {
    let Some(table) = storage.message(6) else { return 0 };
    let entries = table
        .repeated_messages(1)
        .filter_map(|e| Some((usize::try_from(e.varint(1)?).ok()?, e.varint(2).unwrap_or(0))));
    entries
        .take_while(|(i, _)| *i <= index)
        .last()
        .map_or(0, |(_, l)| u32::try_from(l).unwrap_or(0))
}

/// List numbering across the paragraphs of one storage: per level the count and the last
/// label written (for tiered labels like `(i)(A)`).
#[derive(Default)]
pub(crate) struct Counters(Vec<(u32, String)>);

impl Counters {
    fn next(&mut self, level: usize, format: NumberFormat, tiered: bool) -> String {
        if self.0.len() <= level {
            self.0.resize(level + 1, (0, String::new()));
        }
        self.0.truncate(level + 1);
        self.0[level].0 += 1;
        let own = format.format(self.0[level].0);
        let label = if tiered {
            let parents: String = self.0[..level].iter().map(|(_, l)| l.as_str()).collect();
            format!("{parents}{own}")
        } else {
            own.clone()
        };
        self.0[level].1 = own;
        label
    }
}

/// Sets `paragraph`'s level, label and indents from the list style `list` (an object id);
/// picture labels resolve through `data`.
pub(crate) fn apply_list(
    store: &ObjectStore,
    data: &DataMap,
    list: Option<u64>,
    level: u32,
    counters: &mut Counters,
    paragraph: &mut Paragraph,
) {
    paragraph.level = level;
    let chain = list_chain(store, list);
    let at = usize::try_from(level).unwrap_or(0);
    let floats =
        |field: u32| per_level(&chain, at, |s, l| s.packed_floats(field).get(l).copied()).map(f64::from);
    let kind = per_level(&chain, at, |s, l| s.packed_varints(11).get(l).copied()).unwrap_or(0);
    paragraph.label = match kind {
        1 => {
            // Field 17, one entry per level: `{3: data reference}` (or `{2: 1}`, no picture).
            let picture = per_level(&chain, at, |s, l| {
                s.repeated_messages(17).nth(l)?.message(3)?.varint(1)
            });
            paragraph.label_asset = picture.and_then(|id| data.asset_by_id(id));
            Some(ListLabel::Image(picture.and_then(|id| data.by_id(id))))
        }
        2 => per_level(&chain, at, |s, l| {
            s.repeated_strings(16).nth(l).map(str::to_owned)
        })
        .map(ListLabel::Bullet),
        3 => {
            let code = per_level(&chain, at, |s, l| s.packed_varints(15).get(l).copied()).unwrap_or(0);
            let format = NumberFormat::from_code(u32::try_from(code).unwrap_or(0));
            let tiered = per_level(&chain, at, |s, l| s.packed_varints(25).get(l).copied()) == Some(1);
            Some(ListLabel::Number(counters.next(at, format, tiered)))
        }
        _ => None,
    };
    if paragraph.label.is_none() {
        counters.0.clear();
        return;
    }
    paragraph.label_width = floats(12);
    paragraph.label_indent = floats(13);
    paragraph.label_scale =
        per_level(&chain, at, |s, l| s.repeated_messages(14).nth(l)?.float(1)).map(f64::from);
    // One label colour (21) and font (23) for every level of the style (ADR 0047).
    paragraph.label_color = chain.iter().find_map(|s| crate::iwa_fill::color(&s.message(21)?));
    paragraph.label_font = chain.iter().find_map(|s| s.string(23)).map(str::to_owned);
}

/// Space before (field 21), after (20) and line spacing (13 `{1: mode, 2: amount}`, mode 0
/// or absent = a multiple) from paragraph properties (style field 12), first set wins.
/// Which of 20 and 21 is before: ADR 0039.
pub(crate) fn apply_spacing(styles: &[Message<'_>], paragraph: &mut Paragraph) {
    let props: Vec<Message<'_>> = styles.iter().filter_map(|s| s.message(12)).collect();
    let first = |field: u32| props.iter().find_map(|p| p.float(field)).map(f64::from);
    paragraph.space_before = first(21);
    paragraph.space_after = first(20);
    paragraph.line_spacing = props
        .iter()
        .find_map(|p| p.message(13).filter(|s| s.varint(1).unwrap_or(0) == 0)?.float(2))
        .map(f64::from);
}
