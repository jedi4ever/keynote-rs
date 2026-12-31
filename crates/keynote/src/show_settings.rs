//! How the presentation plays (ADR 0044; facts: `docs/format/apxl.md` and
//! `docs/format/keynote-iwa.md`, "Show settings"). Keynote 2-5 keeps the settings as
//! attributes of `key:presentation`; Keynote 6+ on the show object (type 2). Only values a
//! public deck shows are decoded; any other stored value is kept in [`ShowSettings::unread`].

use iwork_core::protobuf::Message;

/// The presentation type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShowKind {
    /// Advances on a click or key (Keynote 2-5 `play-mode="interactive"`).
    Normal,
    /// Advances only through hyperlinks (no stored form seen yet).
    LinksOnly,
    /// Advances by itself after the self-playing delays (no stored form seen yet).
    SelfPlaying,
}

impl ShowKind {
    /// A short stable name (`normal`, `links-only`, `self-playing`).
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::LinksOnly => "links-only",
            Self::SelfPlaying => "self-playing",
        }
    }
}

/// The show's playback settings, where stored.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShowSettings {
    /// The presentation type.
    pub kind: Option<ShowKind>,
    /// Starts again after the last slide (`Some(false)`: plays once).
    pub looping: Option<bool>,
    /// Seconds a self-playing show waits before each transition.
    pub slide_delay: Option<f64>,
    /// Seconds a self-playing show waits before each build.
    pub build_delay: Option<f64>,
    /// Goes back to the first slide when nobody touched the show for [`Self::idle_delay`].
    pub idle_restart: Option<bool>,
    /// Seconds without input before the show restarts.
    pub idle_delay: Option<f64>,
    /// Starts playing when the file is opened.
    pub auto_play: Option<bool>,
    /// Stored settings whose meaning no available deck shows: `(where, value)`.
    pub unread: Vec<(String, String)>,
}

impl ShowSettings {
    /// Whether nothing is stored.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// Keynote 2-5: `(attribute local name, value)` of `key:presentation`.
pub(crate) fn from_apxl(attributes: &[(String, String)]) -> ShowSettings {
    let mut show = ShowSettings::default();
    for (name, value) in attributes {
        let mut unread = || show.unread.push((format!("key:{name}"), value.clone()));
        match (name.as_str(), value.as_str()) {
            ("play-mode", "interactive") => show.kind = Some(ShowKind::Normal),
            ("mode", "once") => show.looping = Some(false),
            ("idle-timer-active", "false") => show.idle_restart = Some(false),
            ("idle-timer-active", "true") => show.idle_restart = Some(true),
            ("kiosk-slide-delay", v) => show.slide_delay = seconds(v),
            ("kiosk-build-delay", v) => show.build_delay = seconds(v),
            ("play-mode" | "mode" | "idle-timer-active", _) => unread(),
            _ => {}
        }
    }
    show
}

fn seconds(value: &str) -> Option<f64> {
    value
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && *v >= 0.0)
}

/// Show fields 10, 11 and 16 (doubles) are the slide and build delays and the idle time;
/// the varint flags next to them (8, 9, 15, 18) are 0 in every available deck and listed in
/// `unread` when set.
pub(crate) fn from_show(show: &Message<'_>) -> ShowSettings {
    let double = |field| crate::iwa_builds::double(show, field).filter(|v| v.is_finite() && *v >= 0.0);
    let unread = [8, 9, 15, 18]
        .into_iter()
        .filter_map(|field| {
            let value = show.varint(field).filter(|v| *v != 0)?;
            Some((format!("show field {field}"), value.to_string()))
        })
        .collect();
    ShowSettings {
        slide_delay: double(10),
        build_delay: double(11),
        idle_delay: double(16),
        unread,
        ..ShowSettings::default()
    }
}
