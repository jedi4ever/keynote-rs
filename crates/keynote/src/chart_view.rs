//! How a 3D chart is viewed and lit (facts: `docs/format/charts.md`; decision: ADR 0033).

/// The 3D settings of a chart's style.
#[derive(Debug, Clone, PartialEq)]
pub struct ChartView {
    /// Turn of the scene in degrees: `.0` tilts it so the viewer looks down on it, `.1`
    /// turns it about the vertical axis (negative: the right-hand end comes forward).
    pub rotation: (f64, f64),
    /// The stored scene scale (x, y, z) for the chart's kind, when stored.
    pub scale: Option<(f64, f64, f64)>,
    /// Gap between the rows of a line or area chart, in row depths.
    pub depth_gap: f64,
    /// Shape of bars and columns: 0 boxes.
    pub bar_shape: u32,
    /// Name of the lighting package ("Soft Light"), when stored.
    pub lighting: Option<String>,
    /// Keynote's perspective multiplier, when stored.
    pub perspective: Option<f64>,
}

impl Default for ChartView {
    /// Keynote 3-5's theme values; Keynote 2 stores none (inferred to be the same).
    fn default() -> Self {
        Self {
            rotation: (18.5, -18.125),
            scale: None,
            depth_gap: 1.0,
            bar_shape: 0,
            lighting: None,
            perspective: None,
        }
    }
}
