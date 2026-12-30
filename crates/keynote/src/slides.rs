/// Where a slide is stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlideRef {
    /// Keynote 6+: the identifier of the `KN.SlideArchive` object (type 5).
    Object(u64),
    /// Keynote 1 to 5: the position of the slide element in the XML slide list.
    XmlElement(usize),
}
