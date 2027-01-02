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
    let picture = media.picture_in_visible().unwrap_or_default();
    crate::html_shadow::contact_html(&visible, media.shadow.as_ref(), out);
    let _ = write!(
        out,
        "<div class=\"media\" style=\"left:{}px;top:{}px;width:{}px;height:{}px{}{}{}{}\">",
        visible.x,
        visible.y,
        visible.width,
        visible.height,
        opacity_css(media.opacity),
        turn_css(media.visible_turn()),
        crate::html_shadow::shadow_css(media.shadow.as_ref()),
        crate::html_reflection::reflection_css(
            media.reflection.as_ref(),
            0.0,
            visible.height,
            visible.height
        )
    );
    let inner = format!(
        "style=\"left:{}px;top:{}px;width:{}px;height:{}px{}\"",
        picture.0,
        picture.1,
        frame.width,
        frame.height,
        picture_css(media)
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
    // The accessibility description (ADR 0041): alt text of pictures, a movie's label.
    let described = media.info.description.as_deref().map(escape);
    let alt = described.clone().unwrap_or_default();
    let label = described
        .as_ref()
        .map(|d| format!("aria-label=\"{d}\" "))
        .unwrap_or_default();
    match (media.kind, src(media.playable()), src(media.poster.as_deref())) {
        (MediaKind::Image, Some(src), _) => {
            let _ = write!(out, "<img alt=\"{alt}\" loading=\"lazy\" src=\"{src}\" {inner}>");
        }
        (MediaKind::Movie, Some(src), poster) => {
            let poster = poster.map(|p| format!(" poster=\"{p}\"")).unwrap_or_default();
            let _ = write!(
                out,
                "<video {label}controls preload=\"none\" src=\"{src}\"{poster}{} {inner}></video>",
                playback_attributes(media)
            );
        }
        (MediaKind::Movie, None, Some(poster)) => {
            let _ = write!(
                out,
                "<img alt=\"{}\" loading=\"lazy\" src=\"{poster}\" {inner}>",
                described.as_deref().unwrap_or("movie not stored in the file")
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

/// `;transform:rotate(..)` for a turned object (Keynote counts counter-clockwise).
pub(crate) fn turn_css(degrees: f64) -> String {
    let turn = degrees % 360.0;
    if turn.abs() < 0.01 || (360.0 - turn.abs()) < 0.01 {
        return String::new();
    }
    format!(";transform:rotate({:.2}deg)", -turn)
}

/// The picture's own transform inside the visible box: its flip, then (behind a mask
/// with a turn of its own) the turn back by the mask's.
fn picture_css(media: &Media) -> String {
    let back = if media.crop.is_some() {
        turn_css(-media.mask_turn)
    } else {
        String::new()
    };
    match (back.is_empty(), flip_css(media.flip)) {
        (true, flip) => flip.to_owned(),
        (false, "") => back,
        (false, flip) => format!("{back} {}", flip.trim_start_matches(";transform:")),
    }
}

/// `;transform:scale(..)` mirroring a flipped picture about its own centre.
pub(crate) fn flip_css(flip: (bool, bool)) -> &'static str {
    match flip {
        (true, true) => ";transform:scale(-1,-1)",
        (true, false) => ";transform:scale(-1,1)",
        (false, true) => ";transform:scale(1,-1)",
        (false, false) => "",
    }
}

/// `;opacity:x` for an object drawn see-through, else nothing.
pub(crate) fn opacity_css(opacity: Option<f64>) -> String {
    opacity.map(|o| format!(";opacity:{o:.3}")).unwrap_or_default()
}
