//! Transitions and builds in words, for the info pane and Markdown.

use std::fmt::Write;

use keynote::{Build, BuildKind, Delivery, Layer, Slide, Transition, Trigger};

use crate::escape::escape;
use crate::html_builds::family_label;
use crate::html_directions::direction_label;

/// `Push (apple:push), 1.5 s`.
fn transition_text(t: &Transition) -> String {
    let mut text = format!("{} ({})", family_label(t.effect), t.kind);
    if let Some(direction) = t.heading {
        let _ = write!(text, ", {}", direction_label(direction));
    }
    if let Some(d) = t.duration {
        let _ = write!(text, ", {d} s");
    }
    if t.automatic {
        let _ = write!(text, ", automatic after {} s", t.delay.unwrap_or(0.0));
    }
    text
}

fn object_text(layer: Layer) -> String {
    match layer {
        Layer::Shape(i) => format!("shape {}", i + 1),
        Layer::Media(i) => format!("picture or movie {}", i + 1),
        Layer::Text(i) => format!("text {}", i + 1),
        Layer::Table(i) => format!("table {}", i + 1),
        Layer::Chart(i) => format!("chart {}", i + 1),
    }
}

/// `In: Dissolve (apple:dissolve), text 1, on click, 0.5 s`.
fn build_text(b: &Build) -> String {
    let kind = match b.kind {
        BuildKind::In => "In",
        BuildKind::Out => "Out",
        BuildKind::Action => "Action",
    };
    let objects: Vec<String> = b.targets.iter().map(|l| object_text(*l)).collect();
    let trigger = match b.trigger {
        Trigger::OnClick => "on click",
        Trigger::AfterPrevious => "after previous",
        Trigger::WithPrevious => "with previous",
    };
    let mut text = format!(
        "{kind}: {} ({}), {}, {trigger}",
        family_label(b.effect),
        b.effect_name,
        objects.join(" + ")
    );
    if let Some(direction) = b.heading {
        let _ = write!(text, ", {}", direction_label(direction));
    }
    let delivery = match &b.delivery {
        Delivery::ByParagraph => Some("by paragraph"),
        Delivery::ByBullet => Some("by bullet"),
        Delivery::ByBulletGroup => Some("by bullet group"),
        Delivery::ByHighlightedBullet => Some("by highlighted bullet"),
        Delivery::AllAtOnce | Delivery::Other(_) => None,
    };
    if let Some(delivery) = delivery {
        let _ = write!(text, ", {delivery}");
        if let Some(chunk) = b.chunk.filter(|c| c.count > 1) {
            let _ = write!(text, " (step {} of {})", chunk.index + 1, chunk.count);
        }
    }
    if b.delay > 0.0 {
        let _ = write!(text, " after {} s", b.delay);
    }
    if let Some(d) = b.duration {
        let _ = write!(text, ", {d} s");
    }
    text
}

/// The info pane's `Transition` and `Builds` entries (inside its `<dl>`).
pub(crate) fn meta_html(slide: &Slide, out: &mut String) {
    let transition = slide
        .transition
        .as_ref()
        .map_or_else(|| "none".to_owned(), transition_text);
    let _ = write!(out, "<dt>Transition</dt><dd>{}</dd>", escape(&transition));
    if slide.builds.is_empty() {
        return;
    }
    out.push_str("<dt>Builds</dt><dd><ol class=\"builds\">");
    for build in &slide.builds {
        let _ = write!(out, "<li>{}</li>", escape(&build_text(build)));
    }
    out.push_str("</ol></dd>");
}

/// One Markdown line for a slide with a transition or builds, else nothing.
pub(crate) fn markdown_note(slide: &Slide) -> Option<String> {
    let mut parts = Vec::new();
    if let Some(t) = &slide.transition {
        parts.push(format!("Transition: {}.", transition_text(t)));
    }
    if !slide.builds.is_empty() {
        let builds: Vec<String> = slide.builds.iter().map(build_text).collect();
        parts.push(format!("Builds: {}.", builds.join("; ")));
    }
    (!parts.is_empty()).then(|| format!("_{}_", parts.join(" ")))
}
