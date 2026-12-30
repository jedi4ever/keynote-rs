/// Caps on sizes and counts read from untrusted files, checked before allocating.
///
/// Defaults admit large real presentations (video decks of several GB keep their media in
/// `Data/`, which is only read on request). Build with `Limits::default()` and override
/// fields: `Limits { max_entry_bytes: 1 << 20, ..Limits::default() }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limits {
    /// Largest package entry that [`crate::package::Package::read`] returns.
    pub max_entry_bytes: u64,
    /// Number of entries in one package (outer zip, nested `Index.zip` or folder).
    pub max_entries: usize,
    /// Largest decompressed `.iwa` component.
    pub max_component_bytes: u64,
    /// Number of objects in one document.
    pub max_objects: usize,
    /// Cells (rows x columns) of one table.
    pub max_table_cells: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_entry_bytes: 4 << 30,
            max_entries: 200_000,
            max_component_bytes: 1 << 30,
            max_objects: 10_000_000,
            max_table_cells: 4_000_000,
        }
    }
}
