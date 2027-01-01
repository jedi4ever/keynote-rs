//! Keynote 1 styled text (facts: `docs/format/apxl1.md`): a `content` element's text with
//! its attributes (falling back to its prototype's `content`), and the slide's bullet
//! outline styled by the master's `prototype-bullets` of each level.

use crate::apxl1_props::{alignment, char_style, Chain};
use crate::apxl1_slide::Keynote1;
use crate::xml_tree::Element;
use crate::{ListLabel, Paragraph, Run, TextBlock};

/// The paragraphs of `chain[0]` (a `content`), split at line feeds, styled by the chain.
pub(crate) fn content_paragraphs(chain: &Chain<'_>) -> Vec<Paragraph> {
    let Some(content) = chain.0.first() else {
        return Vec::new();
    };
    let style = char_style(chain);
    let mut template = Paragraph {
        alignment: alignment(chain),
        ..Paragraph::default()
    };
    crate::apxl1_paragraph_layout::apply(chain, &mut template);
    let text = content.text();
    content_text(&text)
        .split(['\n', '\r', '\u{2029}'])
        .map(|text| Paragraph {
            runs: vec![Run {
                text: text.to_owned(),
                style: style.clone(),
                link: None,
                picture: None,
            }],
            ..template.clone()
        })
        .collect()
}

/// The text without the file's indentation around a CDATA section: whitespace-only lines
/// at the start and whitespace at the end.
fn content_text(text: &str) -> &str {
    let text = text.trim_end();
    let body = text.trim_start();
    let prefix = &text[..text.len() - body.len()];
    match prefix.rfind(['\n', '\r']) {
        Some(at) => &text[at + 1..],
        None => text,
    }
}

/// A `content` element styled by `fallbacks` (prototype `content` elements, nearest first).
pub(crate) fn content_block(content: &Element, fallbacks: &[&Element]) -> TextBlock {
    let mut chain = vec![content];
    chain.extend_from_slice(fallbacks);
    TextBlock::from_styled(content_paragraphs(&Chain(chain)))
}

/// The title (level 0) and body paragraphs of `bullets`, styled, with labels, indents and
/// spacing; `indents` is the body's `bullet-indentation` (one value per level).
pub(crate) fn bullet_paragraphs<'a>(
    k1: &Keynote1<'a, '_>,
    bullets: &'a Element,
    indents: &[f64],
) -> [Vec<Paragraph>; 2] {
    let mut out = [Vec::new(), Vec::new()];
    let mut counters: Vec<u32> = Vec::new();
    for bullet in bullets.elements().filter(|b| b.name == "bullet") {
        let level: usize = bullet
            .attribute("level")
            .and_then(|l| l.parse().ok())
            .unwrap_or(0);
        let prototype = k1.master_bullet(level);
        let own_marker = bullet.attribute("marker-type").filter(|m| *m != "inherited");
        let (marker, source) = match own_marker {
            Some(marker) => (Some(marker), Some(bullet)),
            None => (prototype.and_then(|p| p.attribute("marker-type")), prototype),
        };
        // A style element of the marker: the bullet's own, else its prototype's.
        let part = |name: &str| {
            source
                .and_then(|s| s.child(name))
                .or_else(|| prototype?.child(name))
        };
        counters.truncate(level + 1);
        counters.resize(level + 1, 0);
        if marker == Some("sequence") {
            counters[level] += 1;
        } else {
            counters[level] = 0;
        }
        let label = match marker {
            Some("character") => part("character-bullet-style")
                .and_then(|s| s.child("bullet-characters"))
                .map(|c| ListLabel::Bullet(c.text())),
            Some("sequence") => part("sequence-bullet-style").and_then(|s| sequence(s, counters[level])),
            Some("image") => part("image-bullet-style")
                .map(|s| ListLabel::Image(s.attribute("image-data").map(str::to_owned))),
            _ => None,
        };
        let scale_source = match marker {
            Some("character") => part("character-bullet-style"),
            Some("sequence") => part("sequence-bullet-style"),
            Some("image") => part("image-bullet-style"),
            _ => None,
        };
        let mut chain = bullet.child("content").into_iter().collect::<Vec<_>>();
        chain.extend(prototype.and_then(|p| p.child("content")));
        let spacing = bullet
            .attribute("spacing")
            .or_else(|| prototype?.attribute("spacing"))
            .and_then(|s| s.parse::<f64>().ok())
            .filter(|s| *s > 0.0);
        let body = level > 0;
        for mut paragraph in content_paragraphs(&Chain(chain)) {
            if body {
                paragraph.level = u32::try_from(level - 1).unwrap_or(0);
                paragraph.label.clone_from(&label);
                paragraph.label_scale = scale_source.and_then(relative_size);
                paragraph.label_indent = indents.get(level).copied();
                paragraph.space_before = spacing;
            }
            out[usize::from(body)].push(paragraph);
        }
    }
    out
}

/// `size` of a bullet style when it is relative to the text (`size-technique="relative"`,
/// or no technique stored).
fn relative_size(style: &Element) -> Option<f64> {
    let relative = style.attribute("size-technique").is_none_or(|t| t == "relative");
    let size = style.attribute("size")?.parse::<f64>().ok()?;
    (relative && size > 0.0 && size.is_finite()).then_some(size)
}

/// `sequence-bullet-style`: `format-string` with `%@` replaced by the number; only the
/// `arabic` sequence type is known.
fn sequence(style: &Element, number: u32) -> Option<ListLabel> {
    if style.attribute("sequence-type")? != "arabic" {
        return None;
    }
    let format = style.attribute("format-string").unwrap_or("%@");
    Some(ListLabel::Number(format.replace("%@", &number.to_string())))
}
