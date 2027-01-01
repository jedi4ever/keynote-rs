//! Tables (`p:graphicFrame` holding `a:tbl`).

use std::fmt::Write as _;

use crate::table::Place;
use crate::write::drawing::{non_visual, xfrm};
use crate::write::line::line;
use crate::write::paint::fill;
use crate::write::rels::PartContext;
use crate::write::text::cell_body;
use crate::write::xml::emu;
use crate::{Anchor, Cell, Table, Transform};

pub(crate) fn table(t: &Table, id: u32, cx: &mut PartContext) -> String {
    let frame = Transform::new(
        t.x,
        t.y,
        t.columns().iter().copied().sum(),
        t.rows().iter().copied().sum(),
    );
    let name = format!("Table {id}");
    let mut out = format!(
        "<p:graphicFrame><p:nvGraphicFramePr>{}<p:cNvGraphicFramePr><a:graphicFrameLocks noGrp=\"1\"/>\
         </p:cNvGraphicFramePr><p:nvPr/></p:nvGraphicFramePr>",
        non_visual(id, &name, None, "")
    );
    out += &xfrm("p:xfrm", &frame);
    out += "<a:graphic><a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/table\"><a:tbl><a:tblPr/><a:tblGrid>";
    let hi = crate::units::MAX_COORDINATE;
    for w in t.columns() {
        let _ = write!(out, "<a:gridCol w=\"{}\"/>", emu(*w, 0, hi));
    }
    out += "</a:tblGrid>";
    let empty = Cell::default();
    for (r, h) in t.rows().iter().enumerate() {
        let _ = write!(out, "<a:tr h=\"{}\">", emu(*h, 0, hi));
        for c in 0..t.columns().len() {
            let cell = t.cell(r, c).unwrap_or(&empty);
            out += &cell_xml(cell, t.place(r, c), cx);
        }
        out += "</a:tr>";
    }
    out + "</a:tbl></a:graphicData></a:graphic></p:graphicFrame>"
}

fn cell_xml(cell: &Cell, place: Place, cx: &mut PartContext) -> String {
    let mut attrs = String::new();
    let covered = match place {
        Place::Origin(rows, columns) => {
            if columns > 1 {
                let _ = write!(attrs, " gridSpan=\"{columns}\"");
            }
            if rows > 1 {
                let _ = write!(attrs, " rowSpan=\"{rows}\"");
            }
            false
        }
        Place::Covered {
            from_left,
            from_above,
        } => {
            if from_left {
                attrs += " hMerge=\"1\"";
            }
            if from_above {
                attrs += " vMerge=\"1\"";
            }
            true
        }
    };
    let mut out = format!("<a:tc{attrs}>");
    // A covered cell shows nothing of its own.
    out += &if covered {
        cell_body(&crate::TextBody::new(), cx)
    } else {
        cell_body(&cell.text, cx)
    };
    let i = cell.text.insets;
    let hi = i64::from(i32::MAX);
    let anchor = match cell.anchor {
        Anchor::Top => "t",
        Anchor::Middle => "ctr",
        Anchor::Bottom => "b",
    };
    let _ = write!(
        out,
        "<a:tcPr marL=\"{}\" marR=\"{}\" marT=\"{}\" marB=\"{}\" anchor=\"{anchor}\">",
        emu(i.left, -hi, hi),
        emu(i.right, -hi, hi),
        emu(i.top, -hi, hi),
        emu(i.bottom, -hi, hi)
    );
    let b = &cell.borders;
    for (tag, l) in [
        ("a:lnL", &b.left),
        ("a:lnR", &b.right),
        ("a:lnT", &b.top),
        ("a:lnB", &b.bottom),
    ] {
        out += &line(tag, l.as_ref(), 1.0);
    }
    out += &fill(&cell.fill, 1.0, cx);
    out + "</a:tcPr></a:tc>"
}
