//! One known box under Keynote 5's theme view: which faces show, where its corners land,
//! and how they are lit.

use keynote::ChartView;

use crate::chart_3d::{cuboid, Projector, P3};
use crate::chart_3d_paint::light;

fn view(perspective: f64) -> ChartView {
    ChartView {
        perspective: Some(perspective),
        ..ChartView::default()
    }
}

fn unit_box() -> Vec<P3> {
    cuboid([0.0; 3], [1.0; 3])
        .into_iter()
        .flat_map(|f| f.points)
        .collect()
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn a_box_turned_by_the_theme_view_shows_its_front_top_and_right_side() {
    let projector = Projector::new(&view(1.0), &unit_box(), [0.0, 0.0, 100.0, 100.0]);
    let shown: Vec<P3> = cuboid([0.0; 3], [1.0; 3])
        .into_iter()
        .filter(|f| projector.faces_viewer(f.normal))
        .map(|f| f.normal)
        .collect();
    assert_eq!(shown, [[0.0, 0.0, -1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]]);
}

#[test]
fn the_theme_view_turns_the_right_hand_end_forward_and_looks_down() {
    let projector = Projector::new(&view(1.0), &unit_box(), [0.0, 0.0, 100.0, 100.0]);
    let (yaw, pitch) = (18.125_f64.to_radians(), 18.5_f64.to_radians());
    let [x, y, z] = projector.turned([1.0, 0.0, 0.0]);
    assert!(close(x, yaw.cos()) && close(y, -yaw.sin() * pitch.sin()) && close(z, -yaw.sin() * pitch.cos()));
    // Orthographic (multiplier 1): the near bottom right corner is the lowest point, at
    // cos / (cos + sin) of the width (the far right corner is the rightmost).
    let [px, py, _] = projector.point([1.0, 0.0, 0.0]);
    assert!(close(py, 100.0), "{py}");
    assert!(close(px, 100.0 * yaw.cos() / (yaw.cos() + yaw.sin())), "{px}");
    let [lx, ly, _] = projector.point([0.0, 1.0, 1.0]);
    assert!(close(lx, 0.0) || lx > 0.0);
    assert!(close(ly, 0.0), "the far top left corner is the highest: {ly}");
}

#[test]
fn perspective_draws_near_edges_larger_than_far_ones() {
    let projector = Projector::new(&view(1.15), &unit_box(), [0.0, 0.0, 100.0, 100.0]);
    let height = |x: f64, z: f64| projector.point([x, 0.0, z])[1] - projector.point([x, 1.0, z])[1];
    let (near, far) = (height(1.0, 0.0), height(0.0, 1.0));
    assert!(near > far * 1.1, "near {near} far {far}");
}

#[test]
fn tops_are_lightest_and_right_hand_sides_darkest() {
    let (front, top, right) = (
        light([0.0, 0.0, -1.0]),
        light([0.0, 1.0, 0.0]),
        light([1.0, 0.0, 0.0]),
    );
    assert!(top > front && front > right, "{top} {front} {right}");
    assert!(
        (front - 1.0).abs() < 0.01,
        "the front shows the material colour: {front}"
    );
}
