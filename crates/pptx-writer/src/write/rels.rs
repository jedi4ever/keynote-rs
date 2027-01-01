//! Relationships of a part, and the media parts shared by the whole package (each distinct
//! picture or movie stored once).

use std::fmt::Write as _;

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use crate::write::xml::{esc, HEAD};
use crate::{Image, MediaFile};

/// Office document relationship types.
pub(crate) const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

/// One relationship.
struct Rel {
    id: String,
    kind: String,
    target: String,
    external: bool,
}

/// The relationships of one part, numbered `rId1`, `rId2`... in the order added.
#[derive(Default)]
pub(crate) struct Rels {
    list: Vec<Rel>,
}

impl Rels {
    /// The id of a relationship of `kind` (a full type URI) to `target`; the same pair
    /// asked for twice gets the same id.
    pub(crate) fn add(&mut self, kind: &str, target: &str, external: bool) -> String {
        if let Some(r) = self
            .list
            .iter()
            .find(|r| r.kind == kind && r.target == target && r.external == external)
        {
            return r.id.clone();
        }
        let id = format!("rId{}", self.list.len() + 1);
        self.list.push(Rel {
            id: id.clone(),
            kind: kind.to_owned(),
            target: target.to_owned(),
            external,
        });
        id
    }

    /// An office document relationship (`slide`, `image`, `theme`...).
    pub(crate) fn office(&mut self, kind: &str, target: &str) -> String {
        self.add(&format!("{R}/{kind}"), target, false)
    }

    /// The `.rels` part.
    pub(crate) fn xml(&self) -> String {
        let mut out = format!(
            "{HEAD}<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">"
        );
        for r in &self.list {
            let mode = if r.external {
                " TargetMode=\"External\""
            } else {
                ""
            };
            let _ = write!(
                out,
                "<Relationship Id=\"{}\" Type=\"{}\" Target=\"{}\"{mode}/>",
                r.id,
                esc(&r.kind),
                esc(&r.target)
            );
        }
        out + "</Relationships>"
    }
}

/// The package's media parts, stored once each by content.
#[derive(Default)]
pub(crate) struct MediaStore {
    index: HashMap<Arc<[u8]>, String>,
    /// Part names under `ppt/media/` with their bytes, in the order first used.
    pub(crate) parts: Vec<(String, Arc<[u8]>)>,
    /// Content type of each extension used.
    pub(crate) types: BTreeMap<&'static str, &'static str>,
}

impl MediaStore {
    fn store(
        &mut self,
        bytes: Arc<[u8]>,
        stem: &str,
        ext: &'static str,
        content_type: &'static str,
    ) -> String {
        if let Some(name) = self.index.get(&bytes) {
            return name.clone();
        }
        let name = format!("{stem}{}.{ext}", self.parts.len() + 1);
        self.types.entry(ext).or_insert(content_type);
        self.index.insert(Arc::clone(&bytes), name.clone());
        self.parts.push((name.clone(), bytes));
        name
    }
}

/// What a slide (or notes page) part is written with: its relationships and the shared
/// media parts.
pub(crate) struct PartContext<'a> {
    pub(crate) media: &'a mut MediaStore,
    pub(crate) rels: Rels,
}

impl PartContext<'_> {
    /// The relationship id of a picture.
    pub(crate) fn image(&mut self, image: &Image) -> String {
        let name = self
            .media
            .store(image.shared(), "image", image.extension(), image.content_type());
        self.rels.office("image", &format!("../media/{name}"))
    }

    /// The relationship id of an outside address.
    pub(crate) fn link(&mut self, url: &str) -> String {
        self.rels.add(&format!("{R}/hyperlink"), url, true)
    }

    /// The ids of a movie or sound's two relationships: the `video`/`audio` link and the
    /// embedded `media` part (PowerPoint 2010's `p14:media`).
    pub(crate) fn media(&mut self, file: &MediaFile) -> (String, String) {
        let name = self
            .media
            .store(file.shared(), "media", file.extension(), file.content_type());
        let target = format!("../media/{name}");
        let kind = if file.is_audio() { "audio" } else { "video" };
        let link = self.rels.office(kind, &target);
        let embed = self.rels.add(
            "http://schemas.microsoft.com/office/2007/relationships/media",
            &target,
            false,
        );
        (link, embed)
    }
}
