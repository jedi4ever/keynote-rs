//! Styled paragraphs of a Keynote 2-5 text body: `sf:p sf:style` (paragraph style) holding
//! character data and `sf:span sf:style` (character style); `sf:tab`, `sf:lnbr`/`sf:crbr`
//! (line break, U+2028) and `sf:br` (paragraph break). Character data is kept as is, except
//! whitespace holding a line feed (the indentation of a file formatted by hand: Keynote writes
//! breaks as elements): one space between text, none at a paragraph's ends (ADR 0039).

use std::collections::HashMap;

use crate::apxl_style_props::{alignment, char_style};
use crate::apxl_styles::Styles;
use crate::xml_tree::{Element, Node};
use crate::{CharStyle, Paragraph};

struct Walker<'s, 'a> {
    styles: Option<&'s Styles<'a>>,
    paragraph_chain: Vec<&'a Element>,
    sheet: Option<&'a Element>,
    current: Paragraph,
    /// Paragraph-level properties for paragraphs split off this `sf:p`.
    template: Paragraph,
    out: Vec<Paragraph>,
    cache: HashMap<Option<&'a str>, CharStyle>,
    link: Option<&'a str>,
    /// Indentation seen after text (its span style and link): a space once more text follows.
    pending_space: Option<(Option<&'a str>, Option<&'a str>)>,
}

impl<'a> Walker<'_, 'a> {
    fn style(&mut self, span: Option<&'a str>) -> CharStyle {
        let Some(styles) = self.styles else {
            return CharStyle::default();
        };
        let chain = &self.paragraph_chain;
        let sheet = self.sheet;
        self.cache
            .entry(span)
            .or_insert_with(|| {
                let mut full = styles.chain(span, sheet);
                full.extend(chain.iter().copied());
                char_style(&full)
            })
            .clone()
    }

    fn push(&mut self, text: &str, span: Option<&'a str>) {
        let ends_in_space = self.current.runs.last().is_some_and(|r| r.text.ends_with(' '));
        if let Some((space_span, link)) = self.pending_space.take() {
            if !ends_in_space && !text.starts_with(' ') {
                let style = self.style(space_span);
                self.current.push(" ", style, link);
            }
        }
        let style = self.style(span);
        self.current.push(text, style, self.link);
    }

    /// Character data; indentation (whitespace with a line feed) only marks a space.
    fn push_text(&mut self, text: &str, span: Option<&'a str>) {
        if text.contains('\n') && text.trim().is_empty() {
            if !self.current.runs.is_empty() && self.pending_space.is_none() {
                self.pending_space = Some((span, self.link));
            }
        } else {
            self.push(text, span);
        }
    }

    fn walk(&mut self, element: &'a Element, span: Option<&'a str>) {
        for node in &element.children {
            match node {
                Node::Text(text) => self.push_text(text, span),
                Node::Element(child) => match child.name.as_str() {
                    "tab" => self.push("\t", span),
                    "lnbr" | "crbr" => self.push("\u{2028}", span),
                    "br" => self.finish(),
                    "span" => self.walk(child, child.attribute("style").or(span)),
                    "link" => {
                        let outer = self.link.replace(child.attribute("href").unwrap_or(""));
                        self.walk(child, span);
                        self.link = outer;
                    }
                    _ => self.walk(child, span),
                },
            }
        }
    }

    fn finish(&mut self) {
        self.pending_space = None;
        let done = std::mem::replace(&mut self.current, self.template.clone());
        self.out.push(done);
    }
}

/// The paragraphs of the `text-body` child of `owner`; unstyled without `styles`.
pub(crate) fn styled_paragraphs<'a>(owner: &'a Element, styles: Option<&Styles<'a>>) -> Vec<Paragraph> {
    let mut elements = Vec::new();
    if let Some(body) = owner.child("text-body") {
        body.find_all("p", &mut elements);
    }
    let sheet = owner
        .child("stylesheet-ref")
        .and_then(|r| styles?.sheet(r.attribute("IDREF")?));
    let mut out = Vec::new();
    for p in elements {
        let paragraph_chain = styles
            .map(|s| s.chain(p.attribute("style"), sheet))
            .unwrap_or_default();
        let mut template = Paragraph {
            alignment: alignment(&paragraph_chain),
            level: list_level(p),
            ..Paragraph::default()
        };
        if let Some(styles) = styles {
            let stored = p.attribute("list-level").and_then(|l| l.parse().ok());
            crate::apxl_list::apply(styles, &paragraph_chain, stored.unwrap_or(0), &mut template);
            crate::apxl_paragraph_layout::apply(styles, &paragraph_chain, &mut template);
        }
        let mut walker = Walker {
            styles,
            paragraph_chain,
            sheet,
            current: template.clone(),
            template,
            out: Vec::new(),
            cache: HashMap::new(),
            link: None,
            pending_space: None,
        };
        walker.walk(p, None);
        // A break that ends the `sf:p` ends its paragraph; no empty one follows (libetonyek
        // prints none: dir 5 `table-text.key`, `styles2.key`).
        let broke = !walker.out.is_empty() && walker.current.text().trim().is_empty();
        if !broke {
            walker.finish();
        }
        out.extend(walker.out);
    }
    out
}

/// `sf:list-level` (from 1) as a level from 0.
fn list_level(p: &Element) -> u32 {
    p.attribute("list-level")
        .and_then(|l| l.parse::<u32>().ok())
        .map_or(0, |l| l.saturating_sub(1))
}
