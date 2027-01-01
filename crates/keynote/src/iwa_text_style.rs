//! Styled paragraphs of a Keynote 6+ text storage (cupertino sections 7-8; facts in
//! `docs/format/keynote-iwa.md`, "Text styles").

use iwork_core::protobuf::Message;
use iwork_core::ObjectStore;

use crate::iwa_inline::{anchor, Anchor};
use crate::iwa_paragraph_layout::table;
use crate::{Alignment, CharStyle, Paragraph};

const PARAGRAPH_STYLE_TYPE: u32 = 2022;
const CHARACTER_STYLE_TYPE: u32 = 2021;
const HYPERLINK_TYPE: u32 = 2032;
const MAX_PARENTS: usize = 32;

/// A style and its parents (style field 1 `super`, its field 3 `parent`).
fn chain(store: &ObjectStore, id: Option<u64>, type_id: u32) -> Vec<Message<'_>> {
    let mut out = Vec::new();
    let mut next = id;
    while let Some(id) = next.filter(|_| out.len() < MAX_PARENTS) {
        let Some(style) = store
            .get(id)
            .filter(|o| o.type_id() == Some(type_id))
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

/// Fills unset properties of `style` from character properties (style field 11).
fn fill(style: &mut CharStyle, styles: &[Message<'_>]) {
    for props in styles.iter().filter_map(|s| s.message(11)) {
        style.bold = style.bold.or_else(|| props.varint(1).map(|v| v != 0));
        style.italic = style.italic.or_else(|| props.varint(2).map(|v| v != 0));
        style.size = style.size.or_else(|| props.float(3).map(f64::from));
        style.font = style.font.take().or_else(|| props.string(5).map(str::to_owned));
        // Newer files store the text colour as a fill (46 -> colour 1); it wins over the older
        // font colour (7) of the same style.
        style.color = style.color.or_else(|| {
            let fill = props.message(46).and_then(|f| f.message(1));
            fill.or_else(|| props.message(7))
                .as_ref()
                .and_then(crate::iwa_fill::color)
        });
    }
}

fn alignment(styles: &[Message<'_>]) -> Option<Alignment> {
    let value = styles.iter().find_map(|s| s.message(12)?.varint(1))?;
    Some(match value {
        0 => Alignment::Left,
        1 => Alignment::Right,
        2 => Alignment::Center,
        3 => Alignment::Justified,
        _ => Alignment::Natural,
    })
}

/// The entry in effect at `index`: the last one at or before it (carry-forward for
/// paragraph tables skips entries without an object).
fn at(entries: &[(usize, Option<u64>)], index: usize, carry: bool) -> Option<u64> {
    let before = entries.iter().take_while(|(i, _)| *i <= index);
    if carry {
        before.filter_map(|(_, o)| *o).last()
    } else {
        before.last().and_then(|(_, o)| *o)
    }
}

/// Paragraphs (split at `\n` and U+2029) with runs split at character-style boundaries.
/// Object anchors (U+FFFC) are dropped, except slide-number fields, which become
/// [`crate::slide_number::SLIDE_NUMBER_MARK`], and pictures, which become picture runs.
pub(crate) fn styled_paragraphs(
    store: &ObjectStore,
    data: &crate::iwa_media::DataMap,
    storage: &Message<'_>,
    text: &str,
) -> Vec<Paragraph> {
    let paragraph_styles = table(storage, 5);
    let list_styles = table(storage, 7);
    let mut counters = crate::iwa_list::Counters::default();
    let char_styles = table(storage, 8);
    let links = table(storage, 11);
    let attachments = table(storage, 9);
    let languages = crate::iwa_text_effects::languages(storage);
    let url = |id: Option<u64>| {
        let link = store
            .get(id?)
            .filter(|o| o.type_id() == Some(HYPERLINK_TYPE))?
            .message(0)?;
        link.string(2).map(str::to_owned)
    };
    let mut paragraphs = Vec::new();
    let mut current: Option<(Paragraph, Vec<Message<'_>>)> = None;
    let mut index = 0usize; // UTF-16 code units, like the tables
    let mut buffer = [0u16; 2];
    let mut cached: Option<(Option<u64>, CharStyle)> = None;
    for c in text.chars() {
        let (paragraph, para_chain) = current.get_or_insert_with(|| {
            let chain = chain(store, at(&paragraph_styles, index, true), PARAGRAPH_STYLE_TYPE);
            let mut paragraph = Paragraph {
                alignment: alignment(&chain),
                ..Paragraph::default()
            };
            let level = crate::iwa_list::level_at(storage, index);
            crate::iwa_list::apply_list(
                store,
                data,
                at(&list_styles, index, true),
                level,
                &mut counters,
                &mut paragraph,
            );
            crate::iwa_list::apply_spacing(&chain, &mut paragraph);
            crate::iwa_paragraph_layout::apply(&chain, &mut paragraph);
            if paragraph.label.is_some() && paragraph.label_color.is_none() {
                // The label is in the paragraph style's colour, not the runs' (ADR 0047).
                let mut own = CharStyle::default();
                fill(&mut own, &chain);
                paragraph.label_color = own.color;
            }
            (paragraph, chain)
        });
        if c == '\n' || c == '\u{2029}' {
            if paragraph.runs.is_empty() {
                // An empty line is as tall as the text before it; the first has its own style.
                let before = paragraphs
                    .last()
                    .and_then(|p: &Paragraph| p.runs.last().map(|r| &r.style).or(p.blank_styles.last()));
                let style = before.cloned().unwrap_or_else(|| {
                    let mut first = CharStyle::default();
                    let id = at(&char_styles, index, false);
                    fill(&mut first, &chain(store, id, CHARACTER_STYLE_TYPE));
                    fill(&mut first, para_chain);
                    first
                });
                paragraph.blank_styles = vec![style];
            }
            paragraphs.push(std::mem::take(paragraph));
            current = None;
            cached = None; // the paragraph style (part of every run's style) may change
        } else {
            let anchor = (c == '\u{fffc}').then(|| anchor(store, data, &attachments, index));
            let (c, picture) = match anchor {
                None => (c, None),
                Some(Anchor::SlideNumber) => (crate::slide_number::SLIDE_NUMBER_MARK, None),
                Some(Anchor::Picture(media)) => (c, Some(media)),
                Some(Anchor::Unread) => {
                    index += 1; // U+FFFC is one UTF-16 unit
                    continue;
                }
            };
            let char_style = at(&char_styles, index, false);
            let mut style = match &cached {
                Some((id, style)) if *id == char_style => style.clone(),
                _ => {
                    let mut style = CharStyle::default();
                    let char_chain = chain(store, char_style, CHARACTER_STYLE_TYPE);
                    fill(&mut style, &char_chain);
                    fill(&mut style, para_chain);
                    style.effects = crate::iwa_text_effects::effects(&[&char_chain, para_chain]);
                    cached = Some((char_style, style.clone()));
                    style
                }
            };
            if let Some(language) = crate::iwa_text_effects::language_at(&languages, index) {
                style.effects.language = Some(language);
            }
            let link = url(at(&links, index, false));
            match picture {
                Some(media) => paragraph.push_picture(media, style, link),
                None => paragraph.push(c.encode_utf8(&mut [0; 4]), style, link.as_deref()),
            }
        }
        index += c.encode_utf16(&mut buffer).len();
    }
    paragraphs.extend(current.map(|(p, _)| p));
    paragraphs
}

/// The character properties and alignment of paragraph style `id` (a table area's text).
pub(crate) fn paragraph_style(store: &ObjectStore, id: Option<u64>) -> (CharStyle, Option<Alignment>) {
    let chain = chain(store, id, PARAGRAPH_STYLE_TYPE);
    let mut style = CharStyle::default();
    fill(&mut style, &chain);
    style.effects = crate::iwa_text_effects::effects(&[&chain]);
    (style, alignment(&chain))
}
