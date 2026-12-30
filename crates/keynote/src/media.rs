//! Pictures and movies placed on slides.

use crate::Frame;

/// What a media object shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaKind {
    /// A still picture.
    Image,
    /// A movie or sound (played from `entry`; `poster` is its still frame).
    Movie,
}

/// A picture or movie on a slide.
#[derive(Debug, Clone, PartialEq)]
pub struct Media {
    /// Image or movie.
    pub kind: MediaKind,
    /// Where the object sits on the slide, when known.
    pub frame: Option<Frame>,
    /// The package entry holding the picture or movie data, when stored in the package.
    pub entry: Option<String>,
    /// For movies: the package entry of the poster picture, when stored.
    pub poster: Option<String>,
    /// The visible part, relative to `frame`'s top left, when the object is cropped.
    pub crop: Option<Frame>,
}

impl Media {
    /// The visible part on the slide: the crop moved to the slide, else the frame.
    #[must_use]
    pub fn visible_frame(&self) -> Option<Frame> {
        let frame = self.frame?;
        Some(self.crop.map_or(frame, |c| Frame {
            x: frame.x + c.x,
            y: frame.y + c.y,
            ..c
        }))
    }
}

/// The MIME type for a package entry, from its extension.
#[must_use]
pub fn mime_type(entry: &str) -> &'static str {
    let ext = entry.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "tif" | "tiff" => "image/tiff",
        "pdf" => "application/pdf",
        "heic" => "image/heic",
        "svg" => "image/svg+xml",
        "mov" => "video/quicktime",
        "mp4" | "m4v" => "video/mp4",
        "m4a" => "audio/mp4",
        "mp3" => "audio/mpeg",
        "aif" | "aiff" => "audio/aiff",
        "wav" => "audio/wav",
        _ => "application/octet-stream",
    }
}
