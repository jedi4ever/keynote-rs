use super::{parse, Verdict};

const PROVEN: &str = r#"
# a comment
[[difference]]
fact = "lists"
file = "9/list.key"
verdict = "proven"
pin = "0123456789abcdef"
ours = "item 1: \"1 bullet ★\""
theirs = "item 1: 1 bullet •"  # trailing comment
evidence = "thumbnail 1 shows a star"
"#;

#[test]
fn reads_a_proven_entry_with_escapes_and_comments() {
    let entries = parse(PROVEN).expect("parses");
    assert_eq!(entries.len(), 1);
    let entry = &entries[0];
    assert_eq!(entry.verdict, Verdict::Proven);
    assert_eq!(entry.file, "9/list.key");
    assert_eq!(entry.ours, "item 1: \"1 bullet ★\"");
    assert_eq!(entry.theirs, "item 1: 1 bullet •");
    assert_eq!(entry.note, "thumbnail 1 shows a star");
    assert_eq!(entry.cells, None);
}

#[test]
fn reads_cells_and_open_entries() {
    let text = "[[difference]]\nfact = \"cell-styles\"\nfile = \"9/t.key\"\nverdict = \"proven\"\n\
pin = \"p\"\nours = \"o\"\ntheirs = \"t\"\nevidence = \"e\"\ncells = 10\n\n[[difference]]\n\
fact = \"text\"\nfile = \"2/styles.key\"\nverdict = \"open\"\nwhy = \"no thumbnail\"\n";
    let entries = parse(text).expect("parses");
    assert_eq!(entries[0].cells, Some(10));
    assert_eq!(entries[1].verdict, Verdict::Open);
    assert_eq!(entries[1].note, "no thumbnail");
}

#[test]
fn a_proven_entry_needs_its_evidence_and_pin() {
    let without_evidence = PROVEN.replace("evidence = \"thumbnail 1 shows a star\"", "");
    assert!(parse(&without_evidence).unwrap_err().contains("evidence"));
    let without_pin = PROVEN.replace("pin = \"0123456789abcdef\"", "");
    assert!(parse(&without_pin).unwrap_err().contains("pin"));
}

#[test]
fn rejects_unknown_keys_verdicts_and_stray_text() {
    assert!(parse(&PROVEN.replace("ours =", "our ="))
        .unwrap_err()
        .contains("unknown key"));
    assert!(parse(&PROVEN.replace("\"proven\"", "\"likely\"")).is_err());
    assert!(parse("fact = \"lists\"").is_err());
    assert!(parse("[[difference]]\nfact = \"a\" b").is_err());
}
