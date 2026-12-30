use iwork_core::iwa::{decompress_component, parse_archives};
use iwork_core::{IworkError, Limits};
use iwork_testkit::{ArchiveSpec, IwaWriter, ProtoWriter};

fn first_object_only() -> IwaWriter {
    let mut writer = IwaWriter::new();
    writer.object(&ArchiveSpec {
        identifier: 1,
        messages: vec![(1, vec![0x08, 0x05])],
        references: vec![7],
    });
    writer
}

fn two_objects() -> IwaWriter {
    let text = ProtoWriter::new().string(3, "Hello slide").finish();
    let mut writer = IwaWriter::new();
    writer
        .object(&ArchiveSpec {
            identifier: 1,
            messages: vec![(1, vec![0x08, 0x05])],
            references: vec![7],
        })
        .object(&ArchiveSpec {
            identifier: 7,
            messages: vec![(2001, text)],
            references: vec![],
        });
    writer
}

#[test]
fn decompresses_and_concatenates_chunks() {
    let writer = two_objects();
    let limits = Limits::default();
    for chunk_size in [1, 5, 64 * 1024] {
        let stream = decompress_component("Index/Slide.iwa", &writer.chunked(chunk_size), &limits).unwrap();
        assert_eq!(stream, writer.stream(), "chunk size {chunk_size}");
    }
}

#[test]
fn reads_archive_infos_and_payloads() {
    let stream = two_objects().stream();
    let objects = parse_archives("Index/Slide.iwa", &stream, &Limits::default()).unwrap();
    assert_eq!(objects.len(), 2);
    assert_eq!(objects[0].identifier, 1);
    assert_eq!(objects[0].messages[0].type_id, 1);
    assert_eq!(objects[0].messages[0].versions, vec![1, 0, 5]);
    assert_eq!(objects[0].messages[0].object_references, vec![7]);
    let text = &objects[1].messages[0];
    assert_eq!(text.type_id, 2001);
    assert_eq!(
        &stream[text.payload.clone()],
        ProtoWriter::new().string(3, "Hello slide").finish().as_slice()
    );
}

#[test]
fn truncated_components_fail_cleanly_at_every_length() {
    let file = two_objects().finish();
    let limits = Limits::default();
    for cut in 0..file.len() {
        let result = decompress_component("c", &file[..cut], &limits)
            .and_then(|stream| parse_archives("c", &stream, &limits).map(|_| ()));
        if cut == 0 {
            assert!(result.is_ok(), "empty component is valid");
        } else {
            assert!(result.is_err(), "cut at {cut} must not validate");
        }
    }
    let stream = two_objects().stream();
    let first_object_end = first_object_only().stream().len();
    let valid: Vec<usize> = (1..stream.len())
        .filter(|cut| parse_archives("c", &stream[..*cut], &limits).is_ok())
        .collect();
    assert_eq!(
        valid,
        vec![first_object_end],
        "only the object boundary is a valid cut"
    );
}

#[test]
fn reports_lzfse_components_as_unsupported_codec() {
    let error = decompress_component("Index/OperationStorage.iwa", b"bvxn\0\0\0\0", &Limits::default());
    assert!(matches!(error, Err(IworkError::UnsupportedCodec { .. })));
}

#[test]
fn refuses_a_component_larger_than_the_limit() {
    let file = two_objects().finish();
    let limits = Limits {
        max_component_bytes: 8,
        ..Limits::default()
    };
    let error = decompress_component("c", &file, &limits);
    assert!(matches!(error, Err(IworkError::LimitExceeded { .. })));
}
