//! Pictures and movie or sound files, held once in memory however often they are used.

use std::sync::Arc;

use crate::Error;

/// The picture formats written (PowerPoint shows each of them).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ImageFormat {
    /// PNG.
    Png,
    /// JPEG.
    Jpeg,
    /// GIF.
    Gif,
    /// Windows bitmap.
    Bmp,
    /// TIFF.
    Tiff,
}

/// A picture's bytes, recognised by their first bytes. Cloning shares the bytes; the
/// package stores each distinct picture once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    bytes: Arc<[u8]>,
    format: ImageFormat,
}

impl Image {
    /// A picture from its file bytes.
    ///
    /// # Errors
    /// [`Error::UnknownImageFormat`] when the bytes are not a PNG, JPEG, GIF, BMP or TIFF.
    pub fn new(bytes: impl Into<Vec<u8>>) -> Result<Image, Error> {
        let bytes: Vec<u8> = bytes.into();
        let format = match bytes.as_slice() {
            [0x89, b'P', b'N', b'G', ..] => ImageFormat::Png,
            [0xFF, 0xD8, ..] => ImageFormat::Jpeg,
            [b'G', b'I', b'F', b'8', ..] => ImageFormat::Gif,
            [b'B', b'M', ..] => ImageFormat::Bmp,
            [b'I', b'I', 42, 0, ..] | [b'M', b'M', 0, 42, ..] => ImageFormat::Tiff,
            _ => return Err(Error::UnknownImageFormat),
        };
        Ok(Image {
            bytes: bytes.into(),
            format,
        })
    }

    /// The picture's format.
    #[must_use]
    pub fn format(&self) -> ImageFormat {
        self.format
    }

    /// The file bytes.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub(crate) fn shared(&self) -> Arc<[u8]> {
        Arc::clone(&self.bytes)
    }

    /// The file extension the package gives it (`png`, `jpeg`, `gif`, `bmp`, `tiff`).
    #[must_use]
    pub fn extension(&self) -> &'static str {
        match self.format {
            ImageFormat::Png => "png",
            ImageFormat::Jpeg => "jpeg",
            ImageFormat::Gif => "gif",
            ImageFormat::Bmp => "bmp",
            ImageFormat::Tiff => "tiff",
        }
    }

    pub(crate) fn content_type(&self) -> &'static str {
        match self.format {
            ImageFormat::Png => "image/png",
            ImageFormat::Jpeg => "image/jpeg",
            ImageFormat::Gif => "image/gif",
            ImageFormat::Bmp => "image/bmp",
            ImageFormat::Tiff => "image/tiff",
        }
    }

    /// Width and height in pixels, read from the file's header (PNG, JPEG, GIF, BMP);
    /// `None` when the header is cut short or the format is TIFF.
    #[must_use]
    pub fn pixel_size(&self) -> Option<(u32, u32)> {
        let b = &self.bytes;
        let be16 = |at: usize| Some(u32::from(u16::from_be_bytes(b.get(at..at + 2)?.try_into().ok()?)));
        let le16 = |at: usize| Some(u32::from(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?)));
        let be32 = |at: usize| Some(u32::from_be_bytes(b.get(at..at + 4)?.try_into().ok()?));
        let le32 = |at: usize| Some(i32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?).unsigned_abs());
        match self.format {
            ImageFormat::Png => Some((be32(16)?, be32(20)?)),
            ImageFormat::Gif => Some((le16(6)?, le16(8)?)),
            ImageFormat::Bmp => Some((le32(18)?, le32(22)?)),
            ImageFormat::Jpeg => {
                let mut at = 2;
                loop {
                    if *b.get(at)? != 0xFF {
                        return None;
                    }
                    let marker = *b.get(at + 1)?;
                    if marker == 0xFF {
                        at += 1;
                        continue;
                    }
                    let frame = (0xC0..=0xCF).contains(&marker) && ![0xC4, 0xC8, 0xCC].contains(&marker);
                    if frame {
                        return Some((be16(at + 7)?, be16(at + 5)?));
                    }
                    at += 2 + usize::try_from(be16(at + 2)?).ok()?;
                }
            }
            ImageFormat::Tiff => None,
        }
    }
}

/// A movie or sound file to embed, with the extension that names its format.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaFile {
    bytes: Arc<[u8]>,
    extension: &'static str,
    content_type: &'static str,
}

/// Extension, content type; sounds first.
const MEDIA: &[(&str, &str)] = &[
    ("wav", "audio/wav"),
    ("mp3", "audio/mpeg"),
    ("m4a", "audio/mp4"),
    ("aiff", "audio/aiff"),
    ("aif", "audio/aiff"),
    ("wma", "audio/x-ms-wma"),
    ("mp4", "video/mp4"),
    ("m4v", "video/mp4"),
    ("mov", "video/quicktime"),
    ("avi", "video/x-msvideo"),
    ("wmv", "video/x-ms-wmv"),
    ("mpg", "video/mpeg"),
    ("mpeg", "video/mpeg"),
];

impl MediaFile {
    /// A movie or sound from its bytes and file extension (`mp4`, `mov`, `m4v`, `avi`,
    /// `wmv`, `mpg`, `wav`, `mp3`, `m4a`, `aiff`, `wma`; any case).
    ///
    /// # Errors
    /// [`Error::UnknownMediaFormat`] for any other extension.
    pub fn new(bytes: impl Into<Vec<u8>>, extension: &str) -> Result<MediaFile, Error> {
        let lower = extension.trim_start_matches('.').to_ascii_lowercase();
        let &(extension, content_type) = MEDIA
            .iter()
            .find(|(e, _)| *e == lower)
            .ok_or_else(|| Error::UnknownMediaFormat(extension.to_owned()))?;
        Ok(MediaFile {
            bytes: bytes.into().into(),
            extension,
            content_type,
        })
    }

    /// Whether it is a sound (written as an audio file) rather than a movie.
    #[must_use]
    pub fn is_audio(&self) -> bool {
        self.content_type.starts_with("audio/")
    }

    /// The file extension, in lower case.
    #[must_use]
    pub fn extension(&self) -> &'static str {
        self.extension
    }

    pub(crate) fn content_type(&self) -> &'static str {
        self.content_type
    }

    pub(crate) fn shared(&self) -> Arc<[u8]> {
        Arc::clone(&self.bytes)
    }
}
