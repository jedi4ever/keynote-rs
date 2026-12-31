//! Clean-room reader for Apple Keynote presentations of every generation:
//! Keynote 1 (`presentation.apxl`), Keynote 2 to 5 (`index.apxl`) and Keynote 6 onwards
//! (`Index/*.iwa` protobuf objects).
//!
//! ```no_run
//! let deck = keynote::open(std::path::Path::new("talk.key"))?;
//! println!("{:?} stored as {:?}", deck.generation(), deck.shape());
//! # Ok::<(), keynote::KeynoteError>(())
//! ```
#![warn(missing_docs)]

mod animation;
mod animation_direction;
mod animation_effect;
mod apxl1_objects;
mod apxl1_outline;
mod apxl1_paragraph_layout;
mod apxl1_props;
mod apxl1_slide;
mod apxl1_table;
mod apxl1_text;
mod apxl_animation;
mod apxl_assets;
mod apxl_background;
mod apxl_bullets;
mod apxl_cell_layout;
mod apxl_cell_value;
mod apxl_chart;
mod apxl_chart_3d;
mod apxl_chart_style;
mod apxl_drawables;
mod apxl_geometry;
mod apxl_list;
mod apxl_masters;
mod apxl_media;
mod apxl_obsolete_table;
mod apxl_page;
mod apxl_paragraph_layout;
mod apxl_shape;
mod apxl_shape_style;
mod apxl_slides;
mod apxl_style_props;
mod apxl_styled_text;
mod apxl_styles;
mod apxl_table_lines;
mod apxl_table_style;
mod apxl_tables;
mod apxl_text;
pub mod calendar;
mod chart;
mod chart_fill;
mod chart_texture;
mod chart_view;
mod deck_parts;
mod display_p3;
mod document_info;
mod error;
mod fill;
mod generation;
mod geometry;
mod iwa_builds;
mod iwa_cell_record;
mod iwa_chart;
mod iwa_chart_style;
mod iwa_deck;
mod iwa_fill;
mod iwa_geometry;
mod iwa_line_end;
mod iwa_list;
mod iwa_media;
mod iwa_opacity;
mod iwa_paragraph_layout;
mod iwa_rich_text;
mod iwa_shadow;
mod iwa_shape;
mod iwa_shape_bounds;
mod iwa_shape_callout;
mod iwa_shape_callout_outline;
mod iwa_shape_connection;
mod iwa_shape_kinds;
mod iwa_shape_path;
mod iwa_shape_turn;
mod iwa_slide_parts;
mod iwa_slide_text;
mod iwa_slide_tree;
mod iwa_table;
mod iwa_table_strokes;
mod iwa_table_style;
mod iwa_text_layout;
mod iwa_text_style;
mod list_number;
mod media;
mod paragraph_layout;
mod presentation;
mod presentation_contents;
mod presentation_load;
mod shadow;
mod shape;
mod shape_line_end;
mod slide_text;
mod slides;
mod table;
mod table_strokes;
mod table_style;
mod table_tsv;
mod text_style;
mod xml_tree;

pub use animation::{Build, BuildKind, Chunk, Delivery, Direction, Effect, Transition, Trigger};
pub use calendar::calendar;
pub use chart::{Chart, ChartKind, ChartSeries, ChartStyle, ValueAxis};
pub use chart_view::ChartView;
pub use document_info::DocumentInfo;
pub use error::KeynoteError;
pub use fill::{Fill, GradientKind, PictureScale};
pub use generation::Generation;
pub use geometry::{Frame, Size};
pub use iwork_core::Limits;
pub use media::{mime_type, Media, MediaKind, Playback, Repeat};
pub use paragraph_layout::{LineSpacingMode, TabAlignment, TabStop};
pub use presentation::{open, open_bytes, open_bytes_with, open_with, Presentation};
pub use shadow::{Shadow, ShadowKind};
pub use shape::{LineEnd, PathOp, Shape, Stroke};
pub use slides::{Comment, Layer, Master, Slide, SlideRef, TextBlock};
pub use table::{Cell, CellValue, Table};
pub use table_style::{GridLines, TableStyle};
pub use text_style::{
    Alignment, CharStyle, Color, ColorSpace, ListLabel, Paragraph, Run, TextLayout, VerticalAlign,
};
