//! What the mapping reads from and writes to while a deck is converted: package entries
//! (each read and converted once), the slide size and the counts of what is left out.

use std::collections::HashMap;

use pptx_writer::{Image, MediaFile};

use crate::{LeftOut, Loss};

/// Reads package entries; `None` when the entry is not in the file.
pub(crate) type Entries<'a> = dyn FnMut(&str) -> Option<Vec<u8>> + 'a;

pub(crate) struct Context<'a> {
    entries: &'a mut Entries<'a>,
    images: HashMap<String, Option<Image>>,
    media: HashMap<String, Option<MediaFile>>,
    /// The slide size, in points.
    pub(crate) size: keynote::Size,
    pub(crate) left_out: LeftOut,
}

impl<'a> Context<'a> {
    pub(crate) fn new(entries: &'a mut Entries<'a>, size: keynote::Size) -> Self {
        Context {
            entries,
            images: HashMap::new(),
            media: HashMap::new(),
            size,
            left_out: LeftOut::default(),
        }
    }

    /// The picture at `entry`; TIFF and PDF pictures come back as PNG (as browsers get them).
    /// A picture not in the file, or in a format PowerPoint cannot show, is counted and `None`.
    pub(crate) fn image(&mut self, entry: &str) -> Option<Image> {
        if let Some(found) = self.images.get(entry) {
            return found.clone();
        }
        let image = match (self.entries)(entry) {
            None => {
                self.left_out.add(Loss::MissingPicture, 1);
                None
            }
            Some(raw) => {
                let image = Image::new(keynote_render::browser_bytes(entry, raw)).ok();
                if image.is_none() {
                    self.left_out.add(Loss::UnreadablePicture, 1);
                }
                image
            }
        };
        self.images.insert(entry.to_owned(), image.clone());
        image
    }

    /// The movie or sound at `entry`, when in the file and in a format PowerPoint embeds.
    pub(crate) fn media(&mut self, entry: &str) -> Option<MediaFile> {
        if let Some(found) = self.media.get(entry) {
            return found.clone();
        }
        let extension = entry.rsplit('.').next().unwrap_or_default();
        let file = (self.entries)(entry).and_then(|bytes| MediaFile::new(bytes, extension).ok());
        self.media.insert(entry.to_owned(), file.clone());
        file
    }
}

#[cfg(test)]
pub(crate) mod testing {
    //! A context over a few named entries, for the mapping's unit tests.
    use super::Context;

    /// One-pixel grey PNG.
    pub(crate) const PNG: &[u8] = &[
        137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 0, 0, 0, 0,
        58, 126, 155, 85, 0, 0, 0, 10, 73, 68, 65, 84, 8, 215, 99, 104, 0, 0, 0, 130, 0, 129, 221, 67, 106,
        244, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
    ];

    /// Runs `f` with a context whose package holds `pic.png` and `movie.mp4`, on a
    /// 1024 x 768 slide.
    pub(crate) fn with_context<T>(f: impl FnOnce(&mut Context) -> T) -> T {
        let mut read = |entry: &str| match entry {
            "pic.png" => Some(PNG.to_vec()),
            "movie.mp4" => Some(b"....ftypmp42".to_vec()),
            "odd.heic" => Some(b"....ftypheic".to_vec()),
            _ => None,
        };
        let mut cx = Context::new(
            &mut read,
            keynote::Size {
                width: 1024.0,
                height: 768.0,
            },
        );
        f(&mut cx)
    }
}
