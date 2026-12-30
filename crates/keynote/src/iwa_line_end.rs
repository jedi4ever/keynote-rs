//! Line end marks as stored (facts: `docs/format/keynote-iwa.md`, "Line ends").
//!
//! Keynote 6+: shape style properties (1 -> 11) field 6 is the end mark, 7 the start mark:
//! `{1: path {1: elements}, 3: end point, 4: 1 when filled, 5: name}`; an empty path is none.
//! Keynote 2-5: `sf:headLineEnd` (end) and `sf:tailLineEnd` (start) hold `sf:line-end`
//! (`sf:filled`, `sf:identifier`) with `sf:path sfa:path` and `sf:end-point`, or `sf:null`.

use iwork_core::protobuf::Message;

use crate::xml_tree::Element;
use crate::LineEnd;

/// A Keynote 6+ line end message; `None` when its path is empty.
pub(crate) fn iwa_line_end(message: &Message<'_>) -> Option<LineEnd> {
    let path = crate::iwa_shape_path::elements(&message.message(1)?);
    if path.is_empty() {
        return None;
    }
    let end = message.message(3)?;
    Some(LineEnd {
        path,
        end_point: (
            f64::from(end.float(1).unwrap_or(0.0)),
            f64::from(end.float(2).unwrap_or(0.0)),
        ),
        filled: message.varint(4) == Some(1),
        name: message.string(5).map(str::to_owned),
    })
}

/// A Keynote 2-5 `sf:line-end`; `None` for `sf:null` or an empty path.
pub(crate) fn apxl_line_end(value: &Element) -> Option<LineEnd> {
    if value.name != "line-end" {
        return None;
    }
    let path = crate::apxl_shape::parse_path(value.child("path")?.attribute("path")?);
    if path.is_empty() {
        return None;
    }
    let end = value.child("end-point");
    let number = |key: &str| {
        end.and_then(|e| e.attribute(key))
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.0)
    };
    Some(LineEnd {
        path,
        end_point: (number("x"), number("y")),
        filled: value.attribute("filled") == Some("true"),
        name: value.attribute("identifier").map(str::to_owned),
    })
}
