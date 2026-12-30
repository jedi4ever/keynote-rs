//! Schema-less protobuf wire reader (ADR 0005).
//!
//! The iWork schemas are not used: callers ask for field numbers documented in
//! `docs/format/`, and a message that does not parse completely is rejected.

mod varint;

pub(crate) use varint::read_varint;

/// One decoded field value, by wire type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WireValue<'a> {
    /// Wire type 0.
    Varint(u64),
    /// Wire type 1.
    Fixed64(u64),
    /// Wire type 2: bytes, string, nested message or packed values.
    Bytes(&'a [u8]),
    /// Wire type 5.
    Fixed32(u32),
}

/// A field number with its value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Field<'a> {
    /// Field number (never 0).
    pub number: u32,
    /// The value.
    pub value: WireValue<'a>,
}

/// A parsed message: its fields in file order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message<'a> {
    fields: Vec<Field<'a>>,
}

impl<'a> Message<'a> {
    /// Parses `bytes` completely; `None` if any field is malformed or truncated.
    #[must_use]
    pub fn parse(bytes: &'a [u8]) -> Option<Self> {
        let mut fields = Vec::new();
        let mut pos = 0;
        while pos < bytes.len() {
            let key = read_varint(bytes, &mut pos)?;
            let number = u32::try_from(key >> 3).ok().filter(|n| *n != 0)?;
            let value = match key & 7 {
                0 => WireValue::Varint(read_varint(bytes, &mut pos)?),
                1 => WireValue::Fixed64(u64::from_le_bytes(take(bytes, &mut pos, 8)?.try_into().ok()?)),
                2 => {
                    let len = usize::try_from(read_varint(bytes, &mut pos)?).ok()?;
                    WireValue::Bytes(take(bytes, &mut pos, len)?)
                }
                5 => WireValue::Fixed32(u32::from_le_bytes(take(bytes, &mut pos, 4)?.try_into().ok()?)),
                _ => return None,
            };
            fields.push(Field { number, value });
        }
        Some(Self { fields })
    }

    /// All fields in file order.
    #[must_use]
    pub fn fields(&self) -> &[Field<'a>] {
        &self.fields
    }

    fn last(&self, number: u32) -> Option<WireValue<'a>> {
        self.fields
            .iter()
            .rev()
            .find(|f| f.number == number)
            .map(|f| f.value)
    }

    /// The last varint value of field `number`.
    #[must_use]
    pub fn varint(&self, number: u32) -> Option<u64> {
        match self.last(number)? {
            WireValue::Varint(v) => Some(v),
            _ => None,
        }
    }

    /// The last fixed32 value of field `number`, as a float.
    #[must_use]
    pub fn float(&self, number: u32) -> Option<f32> {
        match self.last(number)? {
            WireValue::Fixed32(v) => Some(f32::from_bits(v)),
            _ => None,
        }
    }

    /// The last length-delimited value of field `number`.
    #[must_use]
    pub fn bytes(&self, number: u32) -> Option<&'a [u8]> {
        match self.last(number)? {
            WireValue::Bytes(v) => Some(v),
            _ => None,
        }
    }

    /// Field `number` as UTF-8 text.
    #[must_use]
    pub fn string(&self, number: u32) -> Option<&'a str> {
        std::str::from_utf8(self.bytes(number)?).ok()
    }

    /// Field `number` parsed as a nested message.
    #[must_use]
    pub fn message(&self, number: u32) -> Option<Message<'a>> {
        Message::parse(self.bytes(number)?)
    }

    /// Every length-delimited value of repeated field `number`.
    pub fn repeated_bytes(&self, number: u32) -> impl Iterator<Item = &'a [u8]> + '_ {
        self.fields
            .iter()
            .filter(move |f| f.number == number)
            .filter_map(|f| match f.value {
                WireValue::Bytes(v) => Some(v),
                _ => None,
            })
    }

    /// Every value of repeated field `number` parsed as a message (invalid ones skipped).
    pub fn repeated_messages(&self, number: u32) -> impl Iterator<Item = Message<'a>> + '_ {
        self.repeated_bytes(number).filter_map(Message::parse)
    }

    /// Repeated floats (fixed32) of field `number`, packed or not.
    #[must_use]
    pub fn packed_floats(&self, number: u32) -> Vec<f32> {
        let mut out = Vec::new();
        for field in self.fields.iter().filter(|f| f.number == number) {
            match field.value {
                WireValue::Fixed32(v) => out.push(f32::from_bits(v)),
                WireValue::Bytes(run) => {
                    out.extend(run.as_chunks::<4>().0.iter().map(|c| f32::from_le_bytes(*c)));
                }
                _ => {}
            }
        }
        out
    }

    /// Every value of repeated field `number` as UTF-8 text (invalid ones skipped).
    pub fn repeated_strings(&self, number: u32) -> impl Iterator<Item = &'a str> + '_ {
        self.repeated_bytes(number)
            .filter_map(|b| std::str::from_utf8(b).ok())
    }

    /// Repeated varints of field `number`, packed or not; a bad packed run yields nothing.
    #[must_use]
    pub fn packed_varints(&self, number: u32) -> Vec<u64> {
        let mut out = Vec::new();
        for field in self.fields.iter().filter(|f| f.number == number) {
            match field.value {
                WireValue::Varint(v) => out.push(v),
                WireValue::Bytes(run) => {
                    let mut pos = 0;
                    while pos < run.len() {
                        match read_varint(run, &mut pos) {
                            Some(v) => out.push(v),
                            None => return Vec::new(),
                        }
                    }
                }
                _ => {}
            }
        }
        out
    }
}

fn take<'a>(bytes: &'a [u8], pos: &mut usize, len: usize) -> Option<&'a [u8]> {
    let end = pos.checked_add(len)?;
    let slice = bytes.get(*pos..end)?;
    *pos = end;
    Some(slice)
}
