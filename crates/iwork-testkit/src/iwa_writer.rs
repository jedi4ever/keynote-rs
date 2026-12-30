use crate::ProtoWriter;

/// One object for [`IwaWriter`]: an identifier and its messages `(type, payload)`.
pub struct ArchiveSpec {
    /// Document-wide object identifier.
    pub identifier: u64,
    /// Messages of the object: registry type and payload bytes.
    pub messages: Vec<(u32, Vec<u8>)>,
    /// Object identifiers listed in the first message's `object_references`.
    pub references: Vec<u64>,
}

/// Serialises objects as an `.iwa` component (archive stream, Snappy chunks).
#[derive(Default)]
pub struct IwaWriter {
    stream: Vec<u8>,
}

impl IwaWriter {
    /// An empty component.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends one object: `varint len`, `ArchiveInfo`, then the payloads.
    pub fn object(&mut self, spec: &ArchiveSpec) -> &mut Self {
        let mut info = ProtoWriter::new();
        info.varint(1, spec.identifier);
        for (index, (type_id, payload)) in spec.messages.iter().enumerate() {
            let mut message_info = ProtoWriter::new();
            message_info.varint(1, u64::from(*type_id));
            message_info.packed(2, &[1, 0, 5]);
            message_info.varint(3, payload.len() as u64);
            if index == 0 && !spec.references.is_empty() {
                message_info.packed(5, &spec.references);
            }
            info.message(2, &message_info);
        }
        let info = info.finish();
        let mut length = ProtoWriter::new();
        length.raw_varint(info.len() as u64);
        self.stream.extend_from_slice(&length.finish());
        self.stream.extend_from_slice(&info);
        for (_, payload) in &spec.messages {
            self.stream.extend_from_slice(payload);
        }
        self
    }

    /// The decompressed archive stream.
    #[must_use]
    pub fn stream(&self) -> Vec<u8> {
        self.stream.clone()
    }

    /// The component file: chunks of `0x00`, 24-bit length, raw Snappy block,
    /// each covering at most `chunk_size` bytes of the stream.
    #[must_use]
    pub fn chunked(&self, chunk_size: usize) -> Vec<u8> {
        let mut out = Vec::new();
        for piece in self.stream.chunks(chunk_size.max(1)) {
            let block = snap::raw::Encoder::new().compress_vec(piece).expect("snappy");
            let length = u32::try_from(block.len()).expect("chunk fits 24 bits");
            out.push(0);
            out.extend_from_slice(&length.to_le_bytes()[..3]);
            out.extend_from_slice(&block);
        }
        out
    }

    /// The component file with Apple's 64 KiB chunks.
    #[must_use]
    pub fn finish(&self) -> Vec<u8> {
        self.chunked(64 * 1024)
    }
}
