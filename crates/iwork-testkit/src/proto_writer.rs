/// Writes protobuf wire format field by field.
#[derive(Default, Clone)]
pub struct ProtoWriter {
    bytes: Vec<u8>,
}

impl ProtoWriter {
    /// An empty message.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends a base-128 varint.
    pub fn raw_varint(&mut self, mut value: u64) -> &mut Self {
        loop {
            let byte = u8::try_from(value & 0x7f).expect("seven bits");
            value >>= 7;
            if value == 0 {
                self.bytes.push(byte);
                return self;
            }
            self.bytes.push(byte | 0x80);
        }
    }

    fn key(&mut self, field: u32, wire_type: u8) -> &mut Self {
        self.raw_varint((u64::from(field) << 3) | u64::from(wire_type))
    }

    /// A varint field (wire type 0).
    pub fn varint(&mut self, field: u32, value: u64) -> &mut Self {
        self.key(field, 0).raw_varint(value)
    }

    /// A length-delimited field (wire type 2).
    pub fn bytes(&mut self, field: u32, value: &[u8]) -> &mut Self {
        self.key(field, 2).raw_varint(value.len() as u64);
        self.bytes.extend_from_slice(value);
        self
    }

    /// A string field.
    pub fn string(&mut self, field: u32, value: &str) -> &mut Self {
        self.bytes(field, value.as_bytes())
    }

    /// A nested message field.
    pub fn message(&mut self, field: u32, value: &ProtoWriter) -> &mut Self {
        self.bytes(field, &value.bytes)
    }

    /// A packed repeated varint field.
    pub fn packed(&mut self, field: u32, values: &[u64]) -> &mut Self {
        let mut inner = ProtoWriter::new();
        for value in values {
            inner.raw_varint(*value);
        }
        self.bytes(field, &inner.bytes)
    }

    /// A fixed 32-bit field (wire type 5), e.g. a float's bits.
    pub fn fixed32(&mut self, field: u32, value: u32) -> &mut Self {
        self.key(field, 5);
        self.bytes.extend_from_slice(&value.to_le_bytes());
        self
    }

    /// A fixed 64-bit field (wire type 1).
    pub fn fixed64(&mut self, field: u32, value: u64) -> &mut Self {
        self.key(field, 1);
        self.bytes.extend_from_slice(&value.to_le_bytes());
        self
    }

    /// The serialised message.
    #[must_use]
    pub fn finish(&self) -> Vec<u8> {
        self.bytes.clone()
    }
}
