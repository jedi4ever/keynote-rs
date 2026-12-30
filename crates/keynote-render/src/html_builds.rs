//! Transitions and builds on the page: a `data-anim` JSON attribute that `viewer.js` plays in
//! present mode, wrappers around built objects, and short descriptions for the info pane and
//! Markdown (ADR 0025).

use std::fmt::Write;

use keynote::{Build, BuildKind, Effect, Layer, Slide, Transition, Trigger};

use crate::escape::escape;

/// The viewer's name of an effect family.
fn family(effect: Effect) -> &'static str {
    match effect {
        Effect::Appear => "appear",
        Effect::Dissolve => "dissolve",
        Effect::MoveIn => "movein",
        Effect::Push => "push",
        Effect::Reveal => "reveal",
        Effect::Wipe => "wipe",
        Effect::Scale => "scale",
        Effect::MediaStart => "media",
        Effect::Emphasis => "emphasis",
        Effect::Other => "other",
    }
}

/// The family as a word for people.
pub(crate) fn family_label(effect: Effect) -> &'static str {
    match effect {
        Effect::Appear => "Appear",
        Effect::Dissolve => "Dissolve",
        Effect::MoveIn => "Move in",
        Effect::Push => "Push",
        Effect::Reveal => "Reveal",
        Effect::Wipe => "Wipe",
        Effect::Scale => "Scale",
        Effect::MediaStart => "Start movie",
        Effect::Emphasis => "Emphasis",
        Effect::Other => "Other",
    }
}

/// The `data-layer` name of an object: `s`, `m`, `t`, `b` (table) or `c` (chart) and its index.
pub(crate) fn layer_name(layer: Layer) -> String {
    match layer {
        Layer::Shape(i) => format!("s{i}"),
        Layer::Media(i) => format!("m{i}"),
        Layer::Text(i) => format!("t{i}"),
        Layer::Table(i) => format!("b{i}"),
        Layer::Chart(i) => format!("c{i}"),
    }
}

/// Every object some build animates.
pub(crate) fn targets(slide: &Slide) -> Vec<Layer> {
    slide
        .builds
        .iter()
        .flat_map(|b| b.targets.iter().copied())
        .collect()
}

/// A JSON string (names are stored text).
fn json_string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn kind_code(kind: BuildKind) -> &'static str {
    match kind {
        BuildKind::In => "in",
        BuildKind::Out => "out",
        BuildKind::Action => "action",
    }
}

fn trigger_code(trigger: Trigger) -> &'static str {
    match trigger {
        Trigger::OnClick => "click",
        Trigger::AfterPrevious => "after",
        Trigger::WithPrevious => "with",
    }
}

fn transition_json(t: &Transition) -> String {
    format!(
        "{{\"e\":\"{}\",\"n\":{},\"d\":{},\"w\":{},\"a\":{}}}",
        family(t.effect),
        json_string(&t.kind),
        t.duration.unwrap_or(1.0),
        t.delay.unwrap_or(0.0),
        t.automatic
    )
}

fn build_json(b: &Build) -> String {
    let layers: Vec<String> = b.targets.iter().map(|l| json_string(&layer_name(*l))).collect();
    format!(
        "{{\"l\":[{}],\"k\":\"{}\",\"e\":\"{}\",\"d\":{},\"w\":{},\"g\":\"{}\"}}",
        layers.join(","),
        kind_code(b.kind),
        family(b.effect),
        b.duration.unwrap_or(0.5),
        b.delay,
        trigger_code(b.trigger)
    )
}

/// ` data-anim="{...}"` for a slide with a transition or builds, else nothing. Missing
/// durations play as 1 s (transitions) and 0.5 s (builds).
pub(crate) fn anim_attribute(slide: &Slide) -> String {
    if slide.transition.is_none() && slide.builds.is_empty() {
        return String::new();
    }
    let mut json = String::from("{");
    if let Some(t) = &slide.transition {
        let _ = write!(json, "\"t\":{},", transition_json(t));
    }
    let builds: Vec<String> = slide.builds.iter().map(build_json).collect();
    let _ = write!(json, "\"b\":[{}]}}", builds.join(","));
    format!(" data-anim=\"{}\"", escape(&json))
}
