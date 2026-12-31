use std::fmt::Write;

use keynote::{Media, MediaKind, Repeat};

use crate::escape::escape;

/// A picture or movie: a box at the visible frame that clips the full-size content, so
/// crops show the same part as in Keynote. Movies play with controls and show their
/// poster before playing. `url` maps a package entry to the URL it is served at.
pub(crate) fn media_html(media: &Media, url: &dyn Fn(&str) -> String, out: &mut String) {
    let (Some(frame), Some(visible)) = (media.frame, media.visible_frame()) else {
        return;
    };
    crate::html_shadow::contact_html(&visible, media.shadow.as_ref(), out);
    let _ = write!(
        out,
        "<div class=\"media\" style=\"left:{}px;top:{}px;width:{}px;height:{}px{}{}\">",
        visible.x,
        visible.y,
        visible.width,
        visible.height,
        opacity_css(media.opacity),
        crate::html_shadow::shadow_css(media.shadow.as_ref())
    );
    let inner = format!(
        "style=\"left:{}px;top:{}px;width:{}px;height:{}px\"",
        frame.x - visible.x,
        frame.y - visible.y,
        frame.width,
        frame.height
    );
    // Instant Alpha: only the inside of the outline shows.
    let inner = match &media.cutout {
        Some(path) => format!(
            "{};clip-path:path(evenodd,'{}')\"",
            inner.trim_end_matches('"'),
            crate::html_shape::svg_path(path, 0.0, 0.0)
        ),
        None => inner,
    };
    let src = |entry: Option<&str>| entry.map(|e| escape(&url(e)));
    match (media.kind, src(media.playable()), src(media.poster.as_deref())) {
        (MediaKind::Image, Some(src), _) => {
            let _ = write!(out, "<img alt=\"\" loading=\"lazy\" src=\"{src}\" {inner}>");
        }
        (MediaKind::Movie, Some(src), poster) => {
            let poster = poster.map(|p| format!(" poster=\"{p}\"")).unwrap_or_default();
            let _ = write!(
                out,
                "<video controls preload=\"none\" src=\"{src}\"{poster}{} {inner}></video>",
                playback_attributes(media)
            );
        }
        (MediaKind::Movie, None, Some(poster)) => {
            let _ = write!(
                out,
                "<img alt=\"movie not stored in the file\" loading=\"lazy\" src=\"{poster}\" {inner}>"
            );
        }
        _ => {}
    }
    out.push_str("</div>");
}

/// `data-start`, `data-end`, `data-loop`, `data-volume` and `muted` for the viewer script.
fn playback_attributes(media: &Media) -> String {
    let Some(p) = &media.playback else {
        return String::new();
    };
    let mut out = String::new();
    if let Some(start) = p.start {
        let _ = write!(out, " data-start=\"{start:.3}\"");
    }
    if let Some(end) = p.end {
        let _ = write!(out, " data-end=\"{end:.3}\"");
    }
    match p.repeat {
        Repeat::Loop => out.push_str(" data-loop=\"loop\""),
        // Browsers cannot play backwards smoothly: back-and-forth loops forwards.
        Repeat::BackAndForth => out.push_str(" data-loop=\"back-and-forth\""),
        Repeat::None => {}
    }
    if let Some(volume) = p.volume {
        let _ = write!(out, " data-volume=\"{volume:.2}\"");
    }
    if p.muted {
        out.push_str(" muted");
    }
    if p.autoplay == Some(false) {
        out.push_str(" data-autoplay=\"no\"");
    }
    out
}

/// `;opacity:x` for an object drawn see-through, else nothing.
pub(crate) fn opacity_css(opacity: Option<f64>) -> String {
    opacity.map(|o| format!(";opacity:{o:.3}")).unwrap_or_default()
}
