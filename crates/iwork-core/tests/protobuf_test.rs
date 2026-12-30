use iwork_core::protobuf::{Message, WireValue};
use iwork_testkit::ProtoWriter;

#[test]
fn reads_every_wire_type() {
    let mut inner = ProtoWriter::new();
    inner.varint(1, 42);
    let bytes = ProtoWriter::new()
        .varint(1, 300)
        .string(2, "hello")
        .fixed32(3, 1.5f32.to_bits())
        .fixed64(4, 7)
        .message(5, &inner)
        .finish();
    let message = Message::parse(&bytes).expect("valid message");
    assert_eq!(message.varint(1), Some(300));
    assert_eq!(message.string(2), Some("hello"));
    assert_eq!(message.float(3), Some(1.5));
    assert_eq!(message.fields()[3].value, WireValue::Fixed64(7));
    assert_eq!(message.message(5).and_then(|m| m.varint(1)), Some(42));
}

#[test]
fn repeated_and_packed_varints_read_the_same() {
    let packed = ProtoWriter::new().packed(2, &[1, 0, 5]).finish();
    let unpacked = ProtoWriter::new().varint(2, 1).varint(2, 0).varint(2, 5).finish();
    for bytes in [packed, unpacked] {
        assert_eq!(Message::parse(&bytes).unwrap().packed_varints(2), vec![1, 0, 5]);
    }
}

#[test]
fn last_value_wins_for_singular_fields() {
    let bytes = ProtoWriter::new().varint(1, 1).varint(1, 2).finish();
    assert_eq!(Message::parse(&bytes).unwrap().varint(1), Some(2));
}

#[test]
fn rejects_truncated_input_at_every_length() {
    let bytes = ProtoWriter::new()
        .varint(1, 300)
        .string(2, "hello")
        .fixed64(4, 7)
        .finish();
    let boundaries = [0, 3, 10, bytes.len()];
    for cut in 0..bytes.len() {
        let parsed = Message::parse(&bytes[..cut]);
        assert_eq!(parsed.is_some(), boundaries.contains(&cut), "cut at {cut}");
    }
}

#[test]
fn rejects_groups_and_field_zero() {
    assert!(Message::parse(&[0x0b]).is_none(), "start group");
    assert!(Message::parse(&[0x00, 0x01]).is_none(), "field number 0");
    assert!(Message::parse(&[0x0e]).is_none(), "wire type 6");
}

#[test]
fn rejects_overlong_varint() {
    let mut bytes = vec![0x08];
    bytes.extend([0xff; 10]);
    bytes.push(0x01);
    assert!(Message::parse(&bytes).is_none());
}
