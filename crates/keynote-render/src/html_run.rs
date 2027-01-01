//! The runs of a paragraph as HTML: styled text spans and links, and pictures inside the line
//! (ADR 0050).

use std::fmt::Write as _;

use keynote::{Master, Media, MediaKind, Paragraph, Slide};

use crate::escape::escape;
use crate::html_char_effects::{effects_css, lang_attribute};

/// Each run as a `span` (or an `a` for link text). A picture run is drawn only when `url`
/// can address its file (text boxes of slides); elsewhere it is left out.
pub(crate) fn runs_html(paragraph: &Paragraph, url: Option<&dyn Fn(&str) -> String>, out: &mut String) {
    for run in &paragraph.runs {
        let style = crate::html_paragraph::run_css(&run.style) + &effects_css(&run.style);
        let lang = lang_attribute(&run.style);
        let text = match (&run.picture, url) {
            (Some(picture), Some(url)) => inline_picture_html(picture, url),
            (Some(_), None) => continue,
            (None, _) => crate::html_paragraph_layout::text_with_tabs(&escape(&run.text)),
        };
        match &run.link {
            Some(link) => {
                let _ = write!(
                    out,
                    "<a href=\"{}\"{lang} style=\"{style}\">{text}</a>",
                    escape(link)
                );
            }
            None => {
                let _ = write!(out, "<span{lang} style=\"{style}\">{text}</span>");
            }
        }
    }
}

/// A picture in the line: a box of the visible part at its stored size standing on the
/// baseline (an equation on its own baseline), scaled with the text of a shrink-to-fit box
/// (`--k`) and never wider than the
/// column (kept in proportion), as Keynote's thumbnails show it. The full picture sits inside
/// in shares of that box, so crop, flip and turn hold at any scale. Instant Alpha outlines
/// are not applied here (a path in points cannot scale with the box).
fn inline_picture_html(media: &Media, url: &dyn Fn(&str) -> String) -> String {
    let (Some(frame), Some(visible), Some(entry)) = (media.frame, media.visible_frame(), media.playable())
    else {
        return String::new();
    };
    if media.kind != MediaKind::Image || visible.width <= 0.0 || visible.height <= 0.0 {
        return String::new();
    }
    let share = |part: f64, whole: f64| part / whole * 100.0;
    // An equation stands on its own baseline (picture field 102, from the picture's bottom).
    let lift = media
        .baseline
        .map(|b| b - (frame.y + frame.height - visible.y - visible.height));
    let lift = lift.map(|l| format!(";vertical-align:calc(var(--k,1)*{}px)", -l));
    format!(
        "<span class=\"inline-media\" style=\"width:calc(var(--k,1)*{}px);aspect-ratio:{}/{}{}{}{}{}\">\
         <img alt=\"{}\" src=\"{}\" style=\"left:{:.3}%;top:{:.3}%;width:{:.3}%;height:{:.3}%{}\"></span>",
        visible.width,
        visible.width,
        visible.height,
        lift.unwrap_or_default(),
        crate::html_media::opacity_css(media.opacity),
        crate::html_media::turn_css(media.rotation),
        crate::html_shadow::shadow_css(media.shadow.as_ref()),
        media.info.description.as_deref().map(escape).unwrap_or_default(),
        escape(&url(entry)),
        share(frame.x - visible.x, visible.width),
        share(frame.y - visible.y, visible.height),
        share(frame.width, visible.width),
        share(frame.height, visible.height),
        crate::html_media::flip_css(media.flip),
    )
}

/// The files of the pictures inside the text of `slide` and its master.
pub(crate) fn picture_entries<'a>(
    slide: &'a Slide,
    master: Option<&'a Master>,
) -> impl Iterator<Item = String> + 'a {
    let blocks = slide
        .text
        .iter()
        .chain(master.into_iter().flat_map(|m| m.text.iter()));
    let runs = blocks.flat_map(|b| b.styled.iter()).flat_map(|p| p.runs.iter());
    runs.filter_map(|r| r.picture.as_deref())
        .flat_map(|m| m.files().cloned().collect::<Vec<_>>())
}
