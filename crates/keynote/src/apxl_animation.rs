//! Transitions and builds of Keynote 2-5 slides (facts: `docs/format/apxl-animation.md`).

use crate::animation::{self, Build, BuildKind, Delivery, Effect, Transition};
use crate::apxl_geometry::Ids;
use crate::xml_tree::Element;
use crate::Layer;

/// The slide objects each page drawable became, under the IDs that name it (its own `ID`,
/// and for a placeholder reference the placeholder's).
pub(crate) type Drawn<'a> = Vec<(Vec<&'a str>, Vec<Layer>)>;

/// The value of a `key:NAME/key:number sfa:number` (or `decimal-number`) property.
fn value(holder: &Element, name: &str) -> Option<f64> {
    let number = holder.child(name)?.elements().next()?;
    number.attribute("number")?.parse().ok()
}

/// [`value`] of an integer or flag property (stored as `sfa:number="1"`).
fn code(holder: &Element, name: &str) -> Option<i64> {
    let number = holder.child(name)?.elements().next()?;
    number.attribute("number")?.parse().ok()
}

/// The slide style's property map (`key:stylesheet/sf:styles/sf:slide-style`).
fn slide_properties(slide: &Element) -> Option<&Element> {
    let styles = slide.child("stylesheet")?.child("styles")?;
    styles
        .elements()
        .find(|s| s.name == "slide-style")?
        .child("property-map")
}

/// The slide's transition: its slide style's `transition` property, else its master's.
pub(crate) fn transition(slide: &Element, master: Option<&Element>) -> Option<Transition> {
    let properties = slide_properties(slide)
        .filter(|p| p.child("transition").is_some())
        .or_else(|| master.and_then(slide_properties))?;
    let attributes = properties.child("transition")?.child("transition-attributes")?;
    let mut transition = animation::transition(attributes.attribute("type")?)?;
    transition.duration =
        value(attributes, "animationDuration").or_else(|| value(properties, "animationDuration"));
    transition.delay = value(attributes, "animationDelay");
    transition.automatic = code(attributes, "animationAuto").is_some_and(|v| v != 0);
    transition.direction = code(attributes, "direction");
    Some(transition)
}

/// The slide's builds: in build-chunk order (Keynote 4-5) when the slide has chunks, else
/// in `key:events` order. Builds whose object is not on the slide are left out.
pub(crate) fn builds(slide: &Element, ids: &Ids<'_>, drawn: &Drawn<'_>) -> Vec<Build> {
    let events: Vec<&Element> = slide
        .child("events")
        .map(|e| e.elements().filter(|b| b.name == "build").collect())
        .unwrap_or_default();
    let chunks: Vec<&Element> = slide
        .child("build-chunks")
        .or_else(|| ids.follow(slide, "build-chunks-ref"))
        .map(|c| c.elements().filter(|c| c.name == "build-chunk").collect())
        .unwrap_or_default();
    if chunks.is_empty() {
        return events.iter().filter_map(|b| read(b, None, drawn)).collect();
    }
    chunks
        .iter()
        .filter_map(|chunk| {
            let parent = chunk.child("parent-build-ref")?.attribute("IDREF")?;
            let build = events.iter().find(|b| b.attribute("ID") == Some(parent))?;
            read(build, Some(chunk), drawn)
        })
        .collect()
}

/// One `key:build`: `info-ref` names the object, `style` holds the effect (`key:type`) and
/// its properties; a chunk's own `duration` / `delay` (when not -1) take precedence.
fn read(build: &Element, chunk: Option<&Element>, drawn: &Drawn<'_>) -> Option<Build> {
    let target = build.child("info-ref")?.attribute("IDREF")?;
    let targets = drawn.iter().find(|(names, _)| names.contains(&target))?.1.clone();
    if targets.is_empty() {
        return None;
    }
    let style = build.child("style")?;
    let effect_name = style.attribute("type")?.to_owned();
    let kind = match code(style, "animationType")? {
        1 => BuildKind::In,
        2 => BuildKind::Out,
        _ => return None,
    };
    let automatic = code(style, "animationAuto").is_some_and(|v| v != 0);
    let after = code(style, "animationTimingReferent").is_none_or(|v| v != 0);
    let trigger = animation::trigger(automatic, after);
    let own = |name: &str| {
        chunk
            .and_then(|c| c.attribute(name)?.parse::<f64>().ok())
            .filter(|v| *v >= 0.0)
    };
    let attribute = |name: &str| build.attribute(name).and_then(|v| v.parse::<f64>().ok());
    let delay_property = match trigger {
        animation::Trigger::AfterPrevious => "animationDelayAutmaticAfter",
        animation::Trigger::WithPrevious => "animationDelayAutomaticWith",
        animation::Trigger::OnClick => "animationDelay",
    };
    let delay = own("delay")
        .or_else(|| value(style, delay_property))
        .or_else(|| value(style, "animationDelay"))
        .unwrap_or(0.0);
    Some(Build {
        targets,
        kind,
        effect: Effect::of(&effect_name),
        effect_name,
        delivery: match build.attribute("chunking") {
            Some("0") | None => Delivery::AllAtOnce,
            Some(other) => Delivery::Other(other.to_owned()),
        },
        duration: own("duration").or_else(|| attribute("duration")),
        delay,
        trigger,
    })
}
