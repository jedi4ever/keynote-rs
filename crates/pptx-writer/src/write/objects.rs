//! Slide objects: shapes (`p:sp`), pictures and movies (`p:pic`).

use crate::write::drawing::{geometry, non_visual, xfrm};
use crate::write::paint::{blip, effects, fill, rect};
use crate::write::rels::PartContext;
use crate::{Movie, Picture, Shape};

/// Opacity as a factor 0..1 (not-a-number: opaque).
fn fade(opacity: f64) -> f64 {
    if opacity.is_nan() {
        1.0
    } else {
        opacity.clamp(0.0, 1.0)
    }
}

pub(crate) fn shape(s: &Shape, id: u32, cx: &mut PartContext) -> String {
    let fade = fade(s.opacity);
    let name = s.name.clone().unwrap_or_else(|| format!("Shape {id}"));
    let text_box = if s.text_box { " txBox=\"1\"" } else { "" };
    let mut out = format!(
        "<p:sp><p:nvSpPr>{}<p:cNvSpPr{text_box}/><p:nvPr/></p:nvSpPr><p:spPr>",
        non_visual(id, &name, s.description.as_deref(), "")
    );
    out += &xfrm("a:xfrm", &s.transform);
    out += &geometry(&s.geometry);
    out += &fill(&s.fill, fade, cx);
    out += &crate::write::line::line("a:ln", s.line.as_ref(), fade);
    out += &effects(s.shadow.as_ref(), s.reflection.as_ref(), fade);
    out += "</p:spPr>";
    if let Some(t) = &s.text {
        out += &crate::write::text::shape_body(t, fade, cx);
    }
    out + "</p:sp>"
}

pub(crate) fn picture(p: &Picture, id: u32, cx: &mut PartContext) -> String {
    let rid = cx.image(&p.image);
    let name = format!("Picture {id}");
    let mut out = format!(
        "<p:pic><p:nvPicPr>{}<p:cNvPicPr><a:picLocks noChangeAspect=\"1\"/></p:cNvPicPr><p:nvPr/></p:nvPicPr>\
         <p:blipFill>{}{}<a:stretch><a:fillRect/></a:stretch></p:blipFill><p:spPr>",
        non_visual(id, &name, p.description.as_deref(), ""),
        blip(&rid, fade(p.opacity)),
        rect("a:srcRect", p.crop)
    );
    out += &xfrm("a:xfrm", &p.transform);
    out += &geometry(&p.geometry);
    if let Some(l) = &p.line {
        out += &crate::write::line::line("a:ln", Some(l), 1.0);
    }
    out += &effects(p.shadow.as_ref(), p.reflection.as_ref(), 1.0);
    out + "</p:spPr></p:pic>"
}

/// A movie or sound: its poster as the picture, the file linked for playing and embedded
/// for PowerPoint 2010 and later (`p14:media`), a click starting it.
pub(crate) fn movie(m: &Movie, id: u32, cx: &mut PartContext) -> String {
    let poster = cx.image(&m.poster);
    let (link, embed) = cx.media(&m.media);
    let file = if m.media.is_audio() {
        "audioFile"
    } else {
        "videoFile"
    };
    let click = "<a:hlinkClick r:id=\"\" action=\"ppaction://media\"/>";
    let name = format!("Movie {id}");
    let mut out = format!(
        "<p:pic><p:nvPicPr>{}<p:cNvPicPr><a:picLocks noChangeAspect=\"1\"/></p:cNvPicPr><p:nvPr>\
         <a:{file} r:link=\"{link}\"/><p:extLst><p:ext uri=\"{{DAA4B4D4-6D71-4841-9C94-3DE7FCFB9230}}\">\
         <p14:media xmlns:p14=\"http://schemas.microsoft.com/office/powerpoint/2010/main\" r:embed=\"{embed}\"/>\
         </p:ext></p:extLst></p:nvPr></p:nvPicPr><p:blipFill>{}<a:stretch><a:fillRect/></a:stretch></p:blipFill><p:spPr>",
        non_visual(id, &name, m.description.as_deref(), click),
        blip(&poster, 1.0)
    );
    out += &xfrm("a:xfrm", &m.transform);
    out + "<a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></p:spPr></p:pic>"
}
