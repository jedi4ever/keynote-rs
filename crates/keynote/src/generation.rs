use iwork_core::package::Package;

use crate::KeynoteError;

/// The file-format generation, decided by which root file the package holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Generation {
    /// Keynote 1: `presentation.apxl`, APXL schema (Apple TN2067).
    Apxl1,
    /// Keynote 2 to 5 (iWork '05 to '09): `index.apxl`, `key:`/`sf:` XML namespaces.
    Apxl2,
    /// Keynote 6 onwards: `Index/*.iwa` Snappy-compressed protobuf objects.
    Iwa,
}

impl Generation {
    /// Short stable name used in CLI output and reports.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Apxl1 => "apxl1",
            Self::Apxl2 => "apxl2",
            Self::Iwa => "iwa",
        }
    }
}

/// Root files of the XML generations, in the order they are tried.
const XML_ROOTS: [(&str, Generation); 4] = [
    ("presentation.apxl", Generation::Apxl1),
    ("presentation.apxl.gz", Generation::Apxl1),
    ("index.apxl", Generation::Apxl2),
    ("index.apxl.gz", Generation::Apxl2),
];

/// The generation and, for XML generations, the entry holding the XML.
pub(crate) fn detect(package: &Package) -> Result<(Generation, Option<&'static str>), KeynoteError> {
    if let Some(protection) = package.protection().filter(|_| !package.is_unlocked()) {
        return Err(KeynoteError::PasswordProtected {
            hint: protection.hint.clone(),
        });
    }
    if package.protection().is_none() && package.contains(".iwph") {
        return Err(KeynoteError::PasswordProtected { hint: None });
    }
    if let Some((name, generation)) = XML_ROOTS.iter().find(|(name, _)| package.contains(name)) {
        return Ok((*generation, Some(name)));
    }
    if package.contains("Index/Document.iwa") {
        return Ok((Generation::Iwa, None));
    }
    let found = if package.contains("index.xml") || package.contains("index.xml.gz") {
        "an iWork '09 Pages or Numbers document".to_owned()
    } else {
        format!("{} entries, no Keynote root file", package.names().count())
    };
    Err(KeynoteError::NotKeynote(found))
}
