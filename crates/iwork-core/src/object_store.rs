use std::collections::HashMap;

use crate::iwa::{decompress_component, parse_archives, ArchiveObject};
use crate::package::Package;
use crate::protobuf::Message;
use crate::{IworkError, Limits};

struct Component {
    name: String,
    stream: Vec<u8>,
    objects: Vec<ArchiveObject>,
}

/// Every object of every `Index/*.iwa` component, by identifier.
///
/// A component that does not decode is kept out and listed (opaque codec, or damaged
/// with its error); the others still load.
#[derive(Default)]
pub struct ObjectStore {
    components: Vec<Component>,
    by_id: HashMap<u64, (usize, usize)>,
    opaque: Vec<String>,
    damaged: Vec<(String, IworkError)>,
}

/// One object with the component it was read from.
#[derive(Clone, Copy)]
pub struct StoredObject<'s> {
    /// The component file name, e.g. `Index/Slide-5.iwa`.
    pub component: &'s str,
    /// The archive record.
    pub archive: &'s ArchiveObject,
    stream: &'s [u8],
}

impl<'s> StoredObject<'s> {
    /// The object identifier.
    #[must_use]
    pub fn identifier(&self) -> u64 {
        self.archive.identifier
    }

    /// The registry type of the first message.
    #[must_use]
    pub fn type_id(&self) -> Option<u32> {
        self.archive.messages.first().map(|m| m.type_id)
    }

    /// Payload bytes of message `index`.
    #[must_use]
    pub fn payload(&self, index: usize) -> Option<&'s [u8]> {
        self.stream.get(self.archive.messages.get(index)?.payload.clone())
    }

    /// Message `index` parsed; `None` when absent or not a valid message.
    #[must_use]
    pub fn message(&self, index: usize) -> Option<Message<'s>> {
        Message::parse(self.payload(index)?)
    }
}

impl ObjectStore {
    /// Reads and indexes every `Index/*.iwa` component of `package`.
    ///
    /// # Errors
    /// [`IworkError::LimitExceeded`] when the document holds more than `max_objects`.
    // Component names are exact: Apple writes `Index/<locator>.iwa` (cupertino §5.1).
    #[allow(clippy::case_sensitive_file_extension_comparisons)]
    pub fn load(package: &mut Package, limits: &Limits) -> Result<Self, IworkError> {
        let names: Vec<String> = package
            .names()
            .filter(|n| n.starts_with("Index/") && n.ends_with(".iwa"))
            .map(str::to_owned)
            .collect();
        let mut store = Self::default();
        let mut total = 0usize;
        for name in names {
            let decoded = package.read(&name).and_then(|file| {
                let stream = decompress_component(&name, &file, limits)?;
                let objects = parse_archives(&name, &stream, limits)?;
                Ok((stream, objects))
            });
            match decoded {
                Ok((stream, objects)) => {
                    total += objects.len();
                    IworkError::check("objects in the document", total as u64, limits.max_objects as u64)?;
                    store.add(Component {
                        name,
                        stream,
                        objects,
                    });
                }
                Err(IworkError::UnsupportedCodec { .. }) => store.opaque.push(name),
                Err(limit @ IworkError::LimitExceeded { .. }) => return Err(limit),
                Err(error) => store.damaged.push((name, error)),
            }
        }
        Ok(store)
    }

    fn add(&mut self, component: Component) {
        let index = self.components.len();
        for (position, object) in component.objects.iter().enumerate() {
            self.by_id.entry(object.identifier).or_insert((index, position));
        }
        self.components.push(component);
    }

    /// Number of distinct object identifiers.
    #[must_use]
    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    /// Whether no object was read.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }

    /// The object with this identifier (the first one, if a broken file repeats it).
    #[must_use]
    pub fn get(&self, identifier: u64) -> Option<StoredObject<'_>> {
        let (component, position) = *self.by_id.get(&identifier)?;
        let component = &self.components[component];
        Some(StoredObject {
            component: &component.name,
            archive: &component.objects[position],
            stream: &component.stream,
        })
    }

    /// Every object, component by component in name order, in file order.
    pub fn objects(&self) -> impl Iterator<Item = StoredObject<'_>> {
        self.components.iter().flat_map(|c| {
            c.objects.iter().map(move |archive| StoredObject {
                component: &c.name,
                archive,
                stream: &c.stream,
            })
        })
    }

    /// Identifiers of the objects whose first message has registry type `type_id`.
    pub fn ids_of_type(&self, type_id: u32) -> impl Iterator<Item = u64> + '_ {
        self.objects()
            .filter(move |o| o.type_id() == Some(type_id))
            .map(|o| o.identifier())
    }

    /// Components stored with a codec this reader does not decode (LZFSE).
    #[must_use]
    pub fn opaque_components(&self) -> &[String] {
        &self.opaque
    }

    /// Components that failed to decode, with the reason.
    #[must_use]
    pub fn damaged_components(&self) -> &[(String, IworkError)] {
        &self.damaged
    }
}
