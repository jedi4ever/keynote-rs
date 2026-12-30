use std::io::Read;
use std::path::Path;

use iwork_core::package::{ContainerShape, Package};
use iwork_core::{IworkError, Limits, ObjectStore};

use crate::deck_parts::DeckParts;
use crate::generation::{detect, Generation};
use crate::{iwa_deck, KeynoteError, Master, Size, Slide};

/// An opened presentation.
pub struct Presentation {
    generation: Generation,
    package: Package,
    apxl: Option<Vec<u8>>,
    objects: Option<ObjectStore>,
    slides: Vec<Slide>,
    masters: Vec<Master>,
    slide_size: Option<Size>,
    name: Option<String>,
}

/// Opens a `.key` file or bundle folder with default [`Limits`].
///
/// # Errors
/// See [`KeynoteError`].
pub fn open(path: impl AsRef<Path>) -> Result<Presentation, KeynoteError> {
    open_with(path, &Limits::default())
}

/// Opens a `.key` file or bundle folder with explicit limits (for untrusted input).
///
/// # Errors
/// See [`KeynoteError`].
pub fn open_with(path: impl AsRef<Path>, limits: &Limits) -> Result<Presentation, KeynoteError> {
    let path = path.as_ref();
    let mut deck = Presentation::load(Package::open(path, limits)?, limits)?;
    deck.name = path.file_stem().map(|s| s.to_string_lossy().into_owned());
    Ok(deck)
}

/// Opens a zipped presentation held in memory with default [`Limits`].
///
/// # Errors
/// See [`KeynoteError`].
pub fn open_bytes(bytes: Vec<u8>) -> Result<Presentation, KeynoteError> {
    open_bytes_with(bytes, &Limits::default())
}

/// Opens a zipped presentation held in memory with explicit limits.
///
/// # Errors
/// See [`KeynoteError`].
pub fn open_bytes_with(bytes: Vec<u8>, limits: &Limits) -> Result<Presentation, KeynoteError> {
    Presentation::load(Package::from_bytes(bytes, limits)?, limits)
}

impl Presentation {
    fn load(mut package: Package, limits: &Limits) -> Result<Self, KeynoteError> {
        let (generation, xml_entry) = detect(&package)?;
        let apxl = match xml_entry {
            Some(name) => Some(read_xml(&mut package, name, limits)?),
            None => None,
        };
        let objects = match generation {
            Generation::Iwa => Some(ObjectStore::load(&mut package, limits)?),
            Generation::Apxl1 | Generation::Apxl2 => None,
        };
        let mut parts = match (&apxl, &objects) {
            (Some(xml), _) => crate::apxl_assets::slides(xml, limits, &|name| package.contains(name))?,
            (None, Some(store)) => iwa_deck::slides(store, limits, &|name| package.contains(name))?,
            (None, None) => DeckParts::default(),
        };
        movie_seconds(&mut parts, &mut package);
        crate::chart_fill::drop_missing_pictures(&mut parts, &|name| package.contains(name));
        Ok(Self {
            generation,
            package,
            apxl,
            objects,
            slides: parts.slides,
            masters: parts.masters,
            slide_size: parts.slide_size,
            name: None,
        })
    }

    /// The file-format generation.
    #[must_use]
    pub fn generation(&self) -> Generation {
        self.generation
    }

    /// The file name without its extension (`talk` for `talk.key`) when opened from a path;
    /// `None` for [`open_bytes`].
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// How the package is stored.
    #[must_use]
    pub fn shape(&self) -> ContainerShape {
        self.package.shape()
    }

    /// The bytes of a package entry, e.g. [`crate::Media::entry`].
    ///
    /// # Errors
    /// When the entry is missing or unreadable, or above the entry size limit.
    pub fn read_entry(&mut self, name: &str) -> Result<Vec<u8>, KeynoteError> {
        Ok(self.package.read(name)?)
    }

    /// The package, for reading media and other entries.
    pub fn package(&mut self) -> &mut Package {
        &mut self.package
    }

    /// Entry names of the package.
    pub fn entry_names(&self) -> impl Iterator<Item = &str> {
        self.package.names()
    }

    /// The APXL XML (decompressed), for Keynote 1 to 5.
    #[must_use]
    pub fn apxl(&self) -> Option<&[u8]> {
        self.apxl.as_deref()
    }

    /// The slides in presentation order (hidden slides included).
    #[must_use]
    pub fn slides(&self) -> &[Slide] {
        &self.slides
    }

    /// The slide size in points, when stored.
    #[must_use]
    pub fn slide_size(&self) -> Option<Size> {
        self.slide_size
    }

    /// The master slides, in stored order ([`Slide::master`] indexes this list).
    #[must_use]
    pub fn masters(&self) -> &[Master] {
        &self.masters
    }

    /// The protobuf objects, for Keynote 6 onwards.
    #[must_use]
    pub fn objects(&self) -> Option<&ObjectStore> {
        self.objects.as_ref()
    }
}

fn read_xml(package: &mut Package, name: &str, limits: &Limits) -> Result<Vec<u8>, KeynoteError> {
    let bytes = package.read(name)?;
    if !bytes.starts_with(&[0x1f, 0x8b]) {
        return Ok(bytes);
    }
    let mut xml = Vec::new();
    flate2::read::GzDecoder::new(bytes.as_slice())
        .take(limits.max_entry_bytes.saturating_add(1))
        .read_to_end(&mut xml)
        .map_err(|e| KeynoteError::BadGzip(e.to_string()))?;
    if xml.len() as u64 > limits.max_entry_bytes {
        return Err(IworkError::LimitExceeded {
            what: "decompressed XML size",
            limit: limits.max_entry_bytes,
            actual: xml.len() as u64,
        }
        .into());
    }
    Ok(xml)
}

/// Keynote 2-5 movie start and end times are in the movie's own units: divide by the time
/// scale in the movie's header (one read per movie that has them).
fn movie_seconds(parts: &mut DeckParts, package: &mut Package) {
    let movies = parts.slides.iter_mut().flat_map(|s| s.media.iter_mut());
    for media in movies {
        let (Some(entry), Some(playback)) = (media.entry.as_deref(), media.playback.as_mut()) else {
            continue;
        };
        let Some((start, end)) = playback.movie_units.take() else {
            continue;
        };
        let Some(scale) = package
            .read(entry)
            .ok()
            .and_then(|b| crate::media::movie_time_scale(&b))
        else {
            continue;
        };
        #[allow(clippy::cast_precision_loss)] // movie times are far below 2^52
        let seconds = |units: u64| units as f64 / f64::from(scale);
        playback.start = start.filter(|s| *s > 0).map(seconds);
        playback.end = end.map(seconds);
    }
}
