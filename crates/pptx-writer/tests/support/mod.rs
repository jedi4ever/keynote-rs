//! Reading a written package back the way a consumer would: the zip, its content types,
//! relationships resolved from a part, and each XML part parsed (and so checked to be
//! well-formed).
#![allow(dead_code)]
// each test file uses a different part of the support code
// Part names are written in lower case by the writer under test.
#![allow(clippy::case_sensitive_file_extension_comparisons)]

pub mod xml;
mod xml_parse;

#[path = "../../examples/support/tiny_png.rs"]
pub mod tiny_png;

use std::collections::BTreeMap;
use std::io::Read;

pub use xml::Element;

/// A written .pptx, unpacked.
pub struct Package {
    pub parts: BTreeMap<String, Vec<u8>>,
}

/// One relationship of a part.
#[derive(Debug, Clone)]
pub struct Rel {
    pub id: String,
    pub kind: String,
    pub target: String,
    pub external: bool,
}

impl Package {
    /// Unzips `bytes`; every XML part must parse.
    pub fn read(bytes: &[u8]) -> Package {
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("a zip package");
        let mut parts = BTreeMap::new();
        for i in 0..zip.len() {
            let mut file = zip.by_index(i).unwrap();
            let mut data = Vec::new();
            file.read_to_end(&mut data).unwrap();
            let name = file.name().expect("a UTF-8 entry name").to_string();
            assert!(parts.insert(name.clone(), data).is_none(), "{name} stored twice");
        }
        let pkg = Package { parts };
        for name in pkg.parts.keys() {
            if name.ends_with(".xml") || name.ends_with(".rels") {
                pkg.xml(name);
            }
        }
        pkg
    }

    /// The part's text.
    pub fn text(&self, name: &str) -> String {
        let data = self.parts.get(name).unwrap_or_else(|| panic!("no part {name}"));
        String::from_utf8(data.clone()).expect("UTF-8 part")
    }

    /// The part parsed.
    pub fn xml(&self, name: &str) -> Element {
        xml::parse(&self.text(name))
    }

    /// `ppt/slides/slideN.xml` parsed.
    pub fn slide(&self, n: usize) -> Element {
        self.xml(&format!("ppt/slides/slide{n}.xml"))
    }

    /// The content type a consumer gives the part (override, else default by extension).
    pub fn content_type(&self, name: &str) -> Option<String> {
        let types = self.xml("[Content_Types].xml");
        let over = types
            .all("Override")
            .into_iter()
            .find(|o| o.at("PartName") == format!("/{name}"));
        if let Some(o) = over {
            return Some(o.at("ContentType").to_owned());
        }
        let ext = name.rsplit('.').next()?.to_ascii_lowercase();
        let default = types
            .all("Default")
            .into_iter()
            .find(|d| d.at("Extension").to_ascii_lowercase() == ext);
        default.map(|d| d.at("ContentType").to_owned())
    }

    /// The relationships of part `name`, with internal targets resolved to part names.
    pub fn rels(&self, name: &str) -> Vec<Rel> {
        let (dir, file) = name.rsplit_once('/').unwrap_or(("", name));
        let rels_name = if dir.is_empty() {
            format!("_rels/{file}.rels")
        } else {
            format!("{dir}/_rels/{file}.rels")
        };
        let Some(_) = self.parts.get(&rels_name) else {
            return Vec::new();
        };
        let doc = self.xml(&rels_name);
        doc.all("Relationship")
            .into_iter()
            .map(|r| {
                let external = r.attr("TargetMode") == Some("External");
                let target = if external {
                    r.at("Target").to_owned()
                } else {
                    resolve(dir, r.at("Target"))
                };
                Rel {
                    id: r.at("Id").to_owned(),
                    kind: r.at("Type").rsplit('/').next().unwrap().to_owned(),
                    target,
                    external,
                }
            })
            .collect()
    }

    /// The relationship `id` of part `name`.
    pub fn rel(&self, name: &str, id: &str) -> Rel {
        self.rels(name)
            .into_iter()
            .find(|r| r.id == id)
            .unwrap_or_else(|| panic!("{name} has no relationship {id}"))
    }

    /// Names of the parts under `ppt/media/`.
    pub fn media(&self) -> Vec<&str> {
        self.parts
            .keys()
            .filter(|n| n.starts_with("ppt/media/"))
            .map(String::as_str)
            .collect()
    }
}

/// `../media/image1.png` seen from `ppt/slides` is `ppt/media/image1.png`.
fn resolve(dir: &str, target: &str) -> String {
    if let Some(abs) = target.strip_prefix('/') {
        return abs.to_owned();
    }
    let mut parts: Vec<&str> = dir.split('/').filter(|p| !p.is_empty()).collect();
    for piece in target.split('/') {
        match piece {
            ".." => {
                parts.pop();
            }
            "." | "" => {}
            p => parts.push(p),
        }
    }
    parts.join("/")
}

/// Every internal relationship of every part points at a part that exists and has a
/// content type; every part has a content type.
pub fn assert_package_complete(pkg: &Package) {
    for name in pkg.parts.keys() {
        if name == "[Content_Types].xml" || name.ends_with(".rels") && pkg.content_type(name).is_some() {
            continue;
        }
        assert!(pkg.content_type(name).is_some(), "{name} has no content type");
    }
    for name in pkg.parts.keys().filter(|n| !n.ends_with(".rels")) {
        for rel in pkg.rels(name).into_iter().filter(|r| !r.external) {
            assert!(
                pkg.parts.contains_key(&rel.target),
                "{name} {} -> missing {}",
                rel.id,
                rel.target
            );
        }
    }
}

/// A picture for the tests: `w` x `h` pixels of one colour.
pub fn png(w: u32, h: u32, rgb: [u8; 3]) -> pptx_writer::Image {
    pptx_writer::Image::new(tiny_png::solid(w, h, rgb)).expect("a PNG")
}

/// Points as EMU.
pub fn pt(v: f64) -> pptx_writer::Emu {
    pptx_writer::Emu::from_points(v)
}
