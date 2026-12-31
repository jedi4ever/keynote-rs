//! Projection and shading of 3D charts (ADR 0033). The scene is built in plot pixels with
//! x to the right, y up and z away from the viewer; the stored rotation turns it (about
//! the vertical axis, then tilts it towards the viewer), a mild perspective follows
//! Keynote's multiplier, and the projected scene is fitted into the plot rectangle. Solids
//! are painted back to front, each showing only the faces turned towards the viewer.

use keynote::{ChartView, Fill};

use crate::chart_3d_paint::{light, polygon};
use crate::chart_svg::Svg;

pub(crate) type P3 = [f64; 3];

/// Keynote 3-5 store 1.15 on every 3D chart; used when a chart stores none.
const DEFAULT_PERSPECTIVE: f64 = 1.15;

/// A flat face: its corners and its outward normal.
pub(crate) struct Face {
    pub points: Vec<P3>,
    pub normal: P3,
}

/// Faces painted with one paint.
pub(crate) struct Solid {
    pub faces: Vec<Face>,
    pub paint: Option<Fill>,
}

/// The six faces of the box from `a` to `b`.
pub(crate) fn cuboid(a: P3, b: P3) -> Vec<Face> {
    let [x0, y0, z0] = a;
    let [x1, y1, z1] = b;
    let face = |points: [P3; 4], normal: P3| Face {
        points: points.to_vec(),
        normal,
    };
    vec![
        face(
            [[x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0]],
            [0.0, 0.0, -1.0],
        ),
        face(
            [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]],
            [0.0, 0.0, 1.0],
        ),
        face(
            [[x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]],
            [0.0, 1.0, 0.0],
        ),
        face(
            [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]],
            [0.0, -1.0, 0.0],
        ),
        face(
            [[x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]],
            [1.0, 0.0, 0.0],
        ),
        face(
            [[x0, y0, z0], [x0, y1, z0], [x0, y1, z1], [x0, y0, z1]],
            [-1.0, 0.0, 0.0],
        ),
    ]
}

/// Turns, projects and fits scene points into the plot rectangle.
pub(crate) struct Projector {
    turn: [f64; 4],
    centre: f64,
    distance: f64,
    fit: [f64; 4],
}

impl Projector {
    /// A projector for `view` that fits the points `bounds` into `rect` (left, top,
    /// right, bottom).
    pub(crate) fn new(view: &ChartView, bounds: &[P3], rect: [f64; 4]) -> Self {
        let (yaw, pitch) = ((-view.rotation.1).to_radians(), view.rotation.0.to_radians());
        let mut projector = Self {
            turn: [yaw.cos(), yaw.sin(), pitch.cos(), pitch.sin()],
            centre: 0.0,
            distance: f64::INFINITY,
            fit: [1.0, 0.0, 1.0, 0.0],
        };
        let depths = bounds.iter().map(|p| projector.turned(*p)[2]);
        let (near, far) = depths.fold((f64::MAX, f64::MIN), |(n, f), d| (n.min(d), f.max(d)));
        // The nearest point is drawn `multiplier` times the size of the farthest.
        let multiplier = view.perspective.unwrap_or(DEFAULT_PERSPECTIVE);
        if far > near && multiplier > 1.0 {
            projector.centre = f64::midpoint(near, far);
            projector.distance = (far - near) / 2.0 * (multiplier + 1.0) / (multiplier - 1.0);
        }
        let screen: Vec<P3> = bounds.iter().map(|p| projector.screen(*p)).collect();
        let span = |i: usize| {
            screen
                .iter()
                .fold((f64::MAX, f64::MIN), |(lo, hi), p| (lo.min(p[i]), hi.max(p[i])))
        };
        let ((x0, x1), (y0, y1)) = (span(0), span(1));
        let sx = (rect[2] - rect[0]) / (x1 - x0).max(1e-9);
        let sy = (rect[3] - rect[1]) / (y1 - y0).max(1e-9);
        projector.fit = [sx, rect[0] - x0 * sx, sy, rect[1] - y0 * sy];
        projector
    }

    /// `p` turned to the viewer's axes: x right, y up, z depth (larger is farther).
    pub(crate) fn turned(&self, [x, y, z]: P3) -> P3 {
        let [cy, sy, cp, sp] = self.turn;
        let (x1, z1) = (x * cy + z * sy, -x * sy + z * cy);
        [x1, y * cp + z1 * sp, -y * sp + z1 * cp]
    }

    /// `p` on the screen before fitting: x, y down, depth.
    fn screen(&self, p: P3) -> P3 {
        let [x, y, z] = self.turned(p);
        let shrink = if self.distance.is_finite() {
            self.distance / (self.distance + z - self.centre)
        } else {
            1.0
        };
        [x * shrink, -y * shrink, z]
    }

    /// `p` in the chart's SVG coordinates (x, y, depth).
    pub(crate) fn point(&self, p: P3) -> P3 {
        let [x, y, z] = self.screen(p);
        [x * self.fit[0] + self.fit[1], y * self.fit[2] + self.fit[3], z]
    }

    /// Whether a face with outward `normal` is turned towards the viewer.
    pub(crate) fn faces_viewer(&self, normal: P3) -> bool {
        self.turned(normal)[2] < -1e-9
    }

    /// Paints `solids` back to front: by the depth of their centre at floor level (then
    /// lower ones first, for stacks), each solid's faces back to front with the face
    /// towards the viewer (normal -z, the nearest plane of every solid) last.
    pub(crate) fn draw(&self, solids: &[Solid], svg: &mut Svg<'_>) {
        let centre = |points: &[P3]| {
            #[allow(clippy::cast_precision_loss)] // a few corners
            let n = points.len().max(1) as f64;
            let sum = points
                .iter()
                .fold([0.0; 3], |s, p| [s[0] + p[0], s[1] + p[1], s[2] + p[2]]);
            [sum[0] / n, sum[1] / n, sum[2] / n]
        };
        let mut order: Vec<(f64, f64, &Solid)> = solids
            .iter()
            .map(|s| {
                let all: Vec<P3> = s.faces.iter().flat_map(|f| f.points.iter().copied()).collect();
                let [x, y, z] = centre(&all);
                (self.turned([x, 0.0, z])[2], y, s)
            })
            .collect();
        order.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.total_cmp(&b.1)));
        for (_, _, solid) in order {
            let mut faces: Vec<(f64, &Face)> = solid
                .faces
                .iter()
                .filter(|f| self.faces_viewer(f.normal))
                .map(|f| {
                    let front = f.normal[2] < -0.999;
                    (
                        if front {
                            f64::MIN
                        } else {
                            self.turned(centre(&f.points))[2]
                        },
                        f,
                    )
                })
                .collect();
            faces.sort_by(|a, b| b.0.total_cmp(&a.0));
            for (_, face) in faces {
                let points: Vec<P3> = face.points.iter().map(|p| self.point(*p)).collect();
                polygon(svg, &points, solid.paint.as_ref(), light(face.normal));
            }
        }
    }
}

/// Height of a scene `w` wide and `depth` deep whose orthographic picture under `view`
/// has the proportions `aspect` (height / width).
pub(crate) fn scene_height(view: &keynote::ChartView, w: f64, depth: f64, aspect: f64) -> f64 {
    let (yaw, pitch) = (
        view.rotation.1.to_radians().abs(),
        view.rotation.0.to_radians().abs(),
    );
    let across = w * yaw.cos() + depth * yaw.sin();
    let slope = (w * yaw.sin() + depth * yaw.cos()) * pitch.sin();
    (aspect * across - slope) / pitch.cos().max(1e-6)
}
