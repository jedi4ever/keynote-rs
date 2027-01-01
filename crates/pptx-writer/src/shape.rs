//! Shapes and text boxes.

use crate::{Fill, Geometry, Line, Reflection, Shadow, TextBody, Transform};

/// A drawn shape, optionally holding text; a text box is a shape without fill or line.
#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    /// Where it sits.
    pub transform: Transform,
    /// Its outline.
    pub geometry: Geometry,
    /// The paint inside.
    pub fill: Fill,
    /// The line along the outline; `None` draws none.
    pub line: Option<Line>,
    /// Shadow.
    pub shadow: Option<Shadow>,
    /// Reflection.
    pub reflection: Option<Reflection>,
    /// Opacity of the whole shape, 0.0 to 1.0 (applied to its fill, line and shadow).
    pub opacity: f64,
    /// Text inside.
    pub text: Option<TextBody>,
    /// Marked as a text box (PowerPoint's "Text Box" rather than a shape with text).
    pub text_box: bool,
    /// Name shown in PowerPoint's selection pane.
    pub name: Option<String>,
    /// Alternative text for screen readers.
    pub description: Option<String>,
}

impl Shape {
    /// A shape with this outline, unfilled and without a line.
    #[must_use]
    pub fn new(transform: Transform, geometry: Geometry) -> Shape {
        Shape {
            transform,
            geometry,
            fill: Fill::None,
            line: None,
            shadow: None,
            reflection: None,
            opacity: 1.0,
            text: None,
            text_box: false,
            name: None,
            description: None,
        }
    }

    /// A rectangle.
    #[must_use]
    pub fn rect(transform: Transform) -> Shape {
        Shape::new(transform, Geometry::Rect)
    }

    /// A text box holding `text`.
    #[must_use]
    pub fn text_box(transform: Transform, text: TextBody) -> Shape {
        Shape {
            text: Some(text),
            text_box: true,
            ..Shape::rect(transform)
        }
    }

    /// Painted with `fill`.
    #[must_use]
    pub fn fill(self, fill: Fill) -> Shape {
        Shape { fill, ..self }
    }

    /// Outlined with `line`.
    #[must_use]
    pub fn line(self, line: Line) -> Shape {
        Shape {
            line: Some(line),
            ..self
        }
    }

    /// With a shadow.
    #[must_use]
    pub fn shadow(self, shadow: Shadow) -> Shape {
        Shape {
            shadow: Some(shadow),
            ..self
        }
    }

    /// With a reflection.
    #[must_use]
    pub fn reflection(self, reflection: Reflection) -> Shape {
        Shape {
            reflection: Some(reflection),
            ..self
        }
    }

    /// See-through.
    #[must_use]
    pub fn opacity(self, opacity: f64) -> Shape {
        Shape { opacity, ..self }
    }

    /// Holding text.
    #[must_use]
    pub fn text(self, text: TextBody) -> Shape {
        Shape {
            text: Some(text),
            ..self
        }
    }

    /// Named.
    #[must_use]
    pub fn named(self, name: impl Into<String>) -> Shape {
        Shape {
            name: Some(name.into()),
            ..self
        }
    }

    /// With alternative text.
    #[must_use]
    pub fn description(self, text: impl Into<String>) -> Shape {
        Shape {
            description: Some(text.into()),
            ..self
        }
    }
}
