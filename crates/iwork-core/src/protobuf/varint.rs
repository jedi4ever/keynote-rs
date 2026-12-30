/// Reads a base-128 varint at `pos`; `None` when truncated or longer than 10 bytes.
pub(crate) fn read_varint(bytes: &[u8], pos: &mut usize) -> Option<u64> {
    let mut value = 0u64;
    for index in 0..10 {
        let byte = *bytes.get(*pos)?;
        *pos += 1;
        if index == 9 && byte > 1 {
            return None; // more than 64 bits
        }
        value |= u64::from(byte & 0x7f) << (7 * index);
        if byte & 0x80 == 0 {
            return Some(value);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::read_varint;

    #[test]
    fn reads_multi_byte_values() {
        let mut pos = 0;
        assert_eq!(read_varint(&[0xac, 0x02, 0x01], &mut pos), Some(300));
        assert_eq!(pos, 2);
        assert_eq!(read_varint(&[0xac, 0x02, 0x01], &mut pos), Some(1));
    }

    #[test]
    fn stops_at_the_end() {
        assert_eq!(read_varint(&[0x80], &mut 0), None);
    }
}
