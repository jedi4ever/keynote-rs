use std::io::Read;
use std::path::Path;

use iwork_core::package::{ContainerShape, Package};
use iwork_core::{IworkError, Limits, ObjectStore};

use crate::generation::{detect, Generation};
use crate::{apxl_slides, iwa_slide_text, iwa_slide_tree, KeynoteError, Slide, SlideRef};

/// An opened presentation.
pub struct Presentation {
    generation: Generation,
    package: Package,
    apxl: Option<Vec<u8>>,
    objects: Option<ObjectStore>,
    slides: Vec<Slide>,
}

/// Opens a `.key` file or bundle folder with default [`Limits`].
///
/// # Errors
/// See [`KeynoteError`].
pub fn open(path: &Path) -> Result<Presentation, KeynoteError> {
    open_with(path, &Limits::default())
}

/// Opens a `.key` file or bundle folder with explicit limits (for untrusted input).
///
/// # Errors
/// See [`KeynoteError`].
pub fn open_with(path: &Path, limits: &Limits) -> Result<Presentation, KeynoteError> {
    Presentation::load(Package::open(path, limits)?, limits)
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
        let slides = match (&apxl, &objects) {
            (Some(xml), _) => apxl_slides::slides(xml, limits)?,
            (None, Some(store)) => iwa_slides(store, limits)?,
            (None, None) => Vec::new(),
        };
        Ok(Self {
            generation,
            package,
            apxl,
            objects,
            slides,
        })
    }

    /// The file-format generation.
    #[must_use]
    pub fn generation(&self) -> Generation {
        self.generation
    }

    /// How the package is stored.
    #[must_use]
    pub fn shape(&self) -> ContainerShape {
        self.package.shape()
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

    /// The protobuf objects, for Keynote 6 onwards.
    #[must_use]
    pub fn objects(&self) -> Option<&ObjectStore> {
        self.objects.as_ref()
    }
}

fn iwa_slides(store: &ObjectStore, limits: &Limits) -> Result<Vec<Slide>, KeynoteError> {
    let mut slides = Vec::new();
    for reference in iwa_slide_tree::slide_order(store) {
        let content = match reference {
            SlideRef::Object(id) => iwa_slide_text::slide_content(store, id, limits)?,
            SlideRef::XmlElement(_) => iwa_slide_text::SlideContent::default(),
        };
        slides.push(Slide {
            reference,
            text: content.text,
            notes: content.notes,
            tables: content.tables,
            comments: content.comments,
        });
    }
    Ok(slides)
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
