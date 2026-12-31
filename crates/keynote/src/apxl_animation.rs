//! Transitions and builds of Keynote 2-5 slides (facts: `docs/format/apxl-animation.md`).

use crate::animation::{self, Build, BuildKind, Chunk, Delivery, Direction, Effect, Transition};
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
    transition.heading = transition
        .direction
        .and_then(|c| Direction::of(transition.effect, c));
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
    let parents: Vec<Option<&str>> = chunks
        .iter()
        .map(|c| c.child("parent-build-ref").and_then(|r| r.attribute("IDREF")))
        .collect();
    let positions = animation::chunk_positions(&parents);
    chunks
        .iter()
        .zip(parents.iter().zip(positions))
        .filter_map(|(chunk, (parent, position))| {
            let parent = (*parent)?;
            let build = events.iter().find(|b| b.attribute("ID") == Some(parent))?;
            read(build, Some((chunk, position)), drawn)
        })
        .collect()
}

/// One `key:build`: `info-ref` names the object, `style` holds the effect (`key:type`) and
/// its properties; a chunk's own `duration` / `delay` (when not -1) take precedence. A
/// chunk after the first of its build that defers to it takes the interchunk timing.
fn read(build: &Element, chunk: Option<(&Element, Chunk)>, drawn: &Drawn<'_>) -> Option<Build> {
    let position = chunk.map(|(_, p)| p);
    let chunk = chunk.map(|(c, _)| c);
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
    let interchunk_auto = code(style, "animationInterchunkAuto").is_some_and(|v| v != 0);
    let interchunk_delay = value(style, "animationInterchunkDelay").unwrap_or(0.0);
    let later = position.is_some_and(|p| p.index > 0)
        && chunk.and_then(|c| c.attribute("auto-defers-to-parent")) != Some("false");
    let automatic = code(style, "animationAuto").is_some_and(|v| v != 0);
    let after = code(style, "animationTimingReferent").is_none_or(|v| v != 0);
    let trigger = if later {
        animation::trigger(interchunk_auto, true)
    } else {
        animation::trigger(automatic, after)
    };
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
        .or_else(|| later.then_some(interchunk_delay))
        .or_else(|| value(style, delay_property))
        .or_else(|| value(style, "animationDelay"))
        .unwrap_or(0.0);
    let effect = Effect::of(&effect_name);
    let direction = code(style, "direction");
    Some(Build {
        targets,
        kind,
        heading: direction.and_then(|c| Direction::of(effect, c)),
        direction,
        effect,
        effect_name,
        delivery: build
            .attribute("chunking")
            .map_or(Delivery::AllAtOnce, Delivery::from_chunking),
        duration: own("duration").or_else(|| attribute("duration")),
        delay,
        trigger,
        chunk: position,
        interchunk: (position.is_none() && interchunk_auto).then_some(interchunk_delay),
    })
}
