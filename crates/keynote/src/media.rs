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
    /// The visible part (the mask), relative to `frame`'s top left in the picture's own
    /// unturned space, when the object is cropped.
    pub crop: Option<Frame>,
    /// For movies: how Keynote plays it, when stored.
    pub playback: Option<Playback>,
    /// Opacity from 0.0 (invisible) to 1.0, when below 1.
    pub opacity: Option<f64>,
    /// Shadow, when shown.
    pub shadow: Option<crate::Shadow>,
    /// Instant Alpha: the outline of the part of the picture that shows, relative to
    /// `frame`'s top left; areas enclosed an even number of times are cut away.
    pub cutout: Option<Vec<crate::PathOp>>,
    /// The file that holds a movie's data when [`Media::entry`] only points at it (Keynote 2-5
    /// keep a small `QuickTime` reference movie next to the file as inserted).
    pub source: Option<String>,
    /// Reflection below the object, when shown.
    pub reflection: Option<crate::Reflection>,
    /// Accessibility description and locking.
    pub info: crate::ObjectInfo,
    /// Mirrored left-right, top-bottom (before the turn).
    pub flip: (bool, bool),
    /// Turned by this many degrees counter-clockwise about the frame's centre.
    pub rotation: f64,
    /// A picture of an equation (Keynote 6+ picture field 102): how far the equation's
    /// baseline sits above the picture's bottom edge, in points (below it when negative). In
    /// a line of text the picture stands on that baseline (ADR 0050).
    pub baseline: Option<f64>,
    /// The mask's own turn in degrees counter-clockwise, on top of `rotation`: `crop` is
    /// stored in the picture's own, unturned space, and the mask turns with the picture
    /// and then by this (a mask kept upright on the slide holds minus `rotation`).
    pub mask_turn: f64,
}

/// What happens when a movie reaches its end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Repeat {
    /// Stop.
    #[default]
    None,
    /// Start again.
    Loop,
    /// Play backwards, then forwards again.
    BackAndForth,
}

/// A movie's playback settings.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Playback {
    /// Where playing starts, in seconds, when trimmed.
    pub start: Option<f64>,
    /// Where playing stops, in seconds, when trimmed.
    pub end: Option<f64>,
    /// What happens at the end.
    pub repeat: Repeat,
    /// Volume from 0.0 to 1.0, when stored.
    pub volume: Option<f64>,
    /// Sound off.
    pub muted: bool,
    /// Starts by itself when the slide is shown (Keynote 6+: movie field 28), when stored.
    pub autoplay: Option<bool>,
    /// Keynote 2-5 store start and end in the movie's own time units; they become seconds
    /// once the movie's time scale is read (see `Presentation`).
    pub(crate) movie_units: Option<(Option<u64>, Option<u64>)>,
}

/// The time scale (units per second) in a `QuickTime` or MP4 movie header (`mvhd`).
#[must_use]
pub(crate) fn movie_time_scale(bytes: &[u8]) -> Option<u32> {
    let at = bytes.windows(4).position(|w| w == b"mvhd")?;
    let version = *bytes.get(at + 4)?;
    let offset = if version == 1 { at + 24 } else { at + 16 };
    let scale = u32::from_be_bytes(bytes.get(offset..offset + 4)?.try_into().ok()?);
    (scale > 0).then_some(scale)
}

impl Media {
    /// Every package entry this object needs: its entry, its poster and its source.
    pub fn files(&self) -> impl Iterator<Item = &String> {
        self.entry.iter().chain(&self.poster).chain(&self.source)
    }

    /// The entry a player can play: [`Media::source`] when the movie has one, else its entry.
    #[must_use]
    pub fn playable(&self) -> Option<&str> {
        self.source.as_deref().or(self.entry.as_deref())
    }

    /// The last part of [`Media::entry`] (`pic 1.png` for `Data/pic 1.png`), when stored.
    #[must_use]
    pub fn file_name(&self) -> Option<&str> {
        let entry = self.entry.as_deref()?;
        entry.rsplit('/').next()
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
