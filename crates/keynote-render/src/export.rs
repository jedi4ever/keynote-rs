//! Whole-deck pages: the standalone viewer page, a print page (one slide per page, for
//! "Save as PDF") and slide selections like `1-3, 7`.

use std::collections::BTreeSet;

use keynote::{Fill, Presentation, Size};

use crate::escape::escape;
use crate::html::{slide_html, STYLE};

/// Shrink-to-fit for print pages (`viewer.js` has the same for viewer pages).
const SHRINK_JS: &str = concat!(include_str!("tabs.js"), include_str!("shrink.js"));

/// Slide indices (from 0) for a selection such as `all`, `3`, `1-5, 8, 10-`; numbers count
/// from 1 as shown. Indices come back sorted without duplicates.
///
/// # Errors
/// A part that is not a number or range of slides that exist.
pub fn parse_slides(spec: &str, count: usize) -> Result<Vec<usize>, String> {
    let spec = spec.trim();
    if spec.is_empty() || spec.eq_ignore_ascii_case("all") {
        return Ok((0..count).collect());
    }
    let number = |text: &str| -> Result<usize, String> {
        let n: usize = text
            .trim()
            .parse()
            .map_err(|_| format!("`{}` is not a slide number", text.trim()))?;
        if n == 0 || n > count {
            return Err(format!("slide {n} does not exist (the deck has {count})"));
        }
        Ok(n - 1)
    };
    let mut out = BTreeSet::new();
    for part in spec.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        match part.split_once('-') {
            Some((a, b)) => {
                let first = if a.trim().is_empty() { 0 } else { number(a)? };
                let last = if b.trim().is_empty() {
                    count.saturating_sub(1)
                } else {
                    number(b)?
                };
                if first > last {
                    return Err(format!("`{part}` runs backwards"));
                }
                out.extend(first..=last);
            }
            None => {
                out.insert(number(part)?);
            }
        }
    }
    Ok(out.into_iter().collect())
}

/// The frames of the slides at `indices` (see [`slide_html`]).
#[must_use]
pub fn slides_html_for(deck: &Presentation, indices: &[usize], url: &dyn Fn(&str) -> String) -> String {
    indices
        .iter()
        .map(|&index| slide_html(deck, index, url))
        .collect()
}

/// Every slide's frame, in order.
#[must_use]
pub fn slides_html(deck: &Presentation, url: &dyn Fn(&str) -> String) -> String {
    let all: Vec<usize> = (0..deck.slides().len()).collect();
    slides_html_for(deck, &all, url)
}

/// A standalone page with every slide, using `viewer.js` next to it ([`crate::VIEWER_JS`])
/// for keyboard navigation and present mode. `url` maps a picture or movie entry.
#[must_use]
pub fn deck_html(deck: &Presentation, title: &str, url: &dyn Fn(&str) -> String) -> String {
    let all: Vec<usize> = (0..deck.slides().len()).collect();
    deck_html_for(deck, title, &all, url)
}

/// [`deck_html`] for the slides at `indices`.
#[must_use]
pub fn deck_html_for(
    deck: &Presentation,
    title: &str,
    indices: &[usize],
    url: &dyn Fn(&str) -> String,
) -> String {
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\">\
<title>{}</title><style>{STYLE}{}</style></head><body><main class=\"deck\"{}>{}</main>\
<script src=\"viewer.js\" defer></script></body></html>",
        escape(title),
        crate::VIEWER_CSS,
        crate::deck_attributes(deck),
        slides_html_for(deck, indices, url)
    )
}

/// A page for printing (or "Save as PDF"): one slide per page at the slide's size. An
/// inline script shrinks shrink-to-fit text as the viewer does. With `script`, the page
/// also loads that script, which opens the print dialog once pictures load.
#[must_use]
pub fn print_html(
    deck: &Presentation,
    title: &str,
    indices: &[usize],
    url: &dyn Fn(&str) -> String,
    script: Option<&str>,
) -> String {
    let size = deck.slide_size().unwrap_or(Size {
        width: 1024.0,
        height: 768.0,
    });
    let script = script
        .map(|s| format!("<script src=\"{}\" defer></script>", escape(s)))
        .unwrap_or_default();
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><title>{}</title><style>{STYLE}\
@page{{size:{w}px {h}px;margin:0}}html,body{{background:#fff}}@media print{{html,body{{width:{w}px;overflow:hidden}}}}\
.deck{{height:auto;overflow:visible;padding:0;container-type:inline-size}}\
.frame{{width:100cqw;margin:0;box-shadow:none;break-after:page;contain:size;print-color-adjust:exact;-webkit-print-color-adjust:exact}}\
@media screen{{.deck{{width:min(100vw,{w}px);margin:0 auto}}.frame{{margin-bottom:12px;outline:1px solid #ccc}}}}\
</style></head><body class=\"print\"><main class=\"deck\">{}</main><script>{SHRINK_JS}</script>{script}</body></html>",
        escape(title),
        slides_html_for(deck, indices, url).replace(" loading=\"lazy\"", "")
            .replace("controls preload=\"none\"", "preload=\"none\""),
        w = size.width,
        h = size.height,
    )
}

/// The package entries the slides at `indices` load (their media, their masters' media,
/// shape, table cell and background pictures and thumbnails).
#[must_use]
pub fn used_entries_for(deck: &Presentation, indices: &[usize]) -> BTreeSet<String> {
    let mut entries = BTreeSet::new();
    for slide in indices.iter().filter_map(|&i| deck.slides().get(i)) {
        let master = slide.master.and_then(|m| deck.masters().get(m));
        for media in slide
            .media
            .iter()
            .chain(master.into_iter().flat_map(|m| m.media.iter()))
        {
            entries.extend(media.files().cloned());
        }
        let shapes = slide
            .shapes
            .iter()
            .chain(master.into_iter().flat_map(|m| m.shapes.iter()));
        let cells = slide.tables.iter().flat_map(|t| t.cells.iter());
        for fill in shapes
            .filter_map(|s| s.fill.as_ref())
            .chain(cells.filter_map(|c| c.fill.as_ref()))
            .chain(slide.background.as_ref())
        {
            if let Fill::Image {
                entry: Some(entry), ..
            } = fill
            {
                entries.insert(entry.clone());
            }
        }
        entries.extend(slide.thumbnail.iter().cloned());
        entries.extend(crate::html_label::picture_entries(slide, master));
        entries.extend(crate::html_run::picture_entries(slide, master));
        let chart_fills = slide
            .charts
            .iter()
            .flat_map(|c| c.series.iter())
            .filter_map(|s| s.fill.as_ref());
        for fill in chart_fills {
            if let Fill::Image {
                entry: Some(entry), ..
            } = fill
            {
                entries.insert(entry.clone());
            }
        }
    }
    entries
}

#[cfg(test)]
mod tests {
    use super::parse_slides;

    #[test]
    fn selections() {
        assert_eq!(parse_slides("all", 3), Ok(vec![0, 1, 2]));
        assert_eq!(parse_slides("3, 1-2, 2", 5), Ok(vec![0, 1, 2]));
        assert_eq!(parse_slides("4-", 5), Ok(vec![3, 4]));
        assert_eq!(parse_slides("-2", 5), Ok(vec![0, 1]));
        assert!(parse_slides("6", 5).is_err());
        assert!(parse_slides("3-1", 5).is_err());
        assert!(parse_slides("x", 5).is_err());
    }
}
