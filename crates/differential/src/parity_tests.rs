use super::{tally, FileResult};
use crate::known::{Known, Verdict};

fn result(file: &str, same: usize, total: usize, pin: &str) -> FileResult {
    FileResult {
        file: file.into(),
        same,
        total,
        pin: pin.into(),
        example: String::new(),
    }
}

fn known(file: &str, verdict: Verdict, pin: &str, cells: Option<usize>) -> Known {
    Known {
        fact: "lists".into(),
        file: file.into(),
        verdict,
        pin: pin.into(),
        cells,
        ours: "o".into(),
        theirs: "t".into(),
        note: "n".into(),
    }
}

#[test]
fn a_pinned_entry_corrects_its_file_and_the_rest_stays_open() {
    let results = [
        result("1/a.key", 1, 1, "x"),
        result("6/list.key", 0, 1, "p1"),
        result("7/list.key", 0, 1, "p2"),
    ];
    let list = [
        known("6/list.key", Verdict::Proven, "p1", None),
        known("7/list.key", Verdict::Open, "", None),
    ];
    let t = tally("lists", &results, &list);
    assert_eq!((t.matches, t.proven, t.corrected(), t.total), (1, 1, 2, 3));
    assert_eq!(t.open.len(), 1);
    assert_eq!(t.open[0].why.as_deref(), Some("n"));
    assert_eq!(t.stale, Vec::<String>::new());
}

#[test]
fn a_changed_pin_is_a_plain_failure_again() {
    let results = [result("6/list.key", 0, 1, "changed")];
    let list = [known("6/list.key", Verdict::Proven, "p1", None)];
    let t = tally("lists", &results, &list);
    assert_eq!((t.proven, t.open.len(), t.stale.len()), (0, 1, 1));
}

#[test]
fn an_entry_for_a_file_that_now_matches_is_stale() {
    let results = [result("6/list.key", 1, 1, "p1")];
    let list = [known("6/list.key", Verdict::Proven, "p1", None)];
    let t = tally("lists", &results, &list);
    assert_eq!((t.matches, t.proven, t.stale.len()), (1, 0, 1));
}

#[test]
fn cell_entries_correct_part_of_a_file() {
    let results = [result("9/t.key", 10, 20, "p")];
    let list = [known("9/t.key", Verdict::Proven, "p", Some(8))];
    let t = tally("lists", &results, &list);
    assert_eq!((t.matches, t.proven, t.corrected(), t.total), (10, 8, 18, 20));
    assert_eq!(t.open[0].units, 2);
    let too_many = [known("9/t.key", Verdict::Proven, "p", Some(11))];
    let stale = tally("lists", &results, &too_many);
    assert_eq!(stale.stale.len(), 1);
}

#[test]
fn entries_of_other_facts_do_not_count() {
    let results = [result("6/list.key", 0, 1, "p1")];
    let mut entry = known("6/list.key", Verdict::Proven, "p1", None);
    entry.fact = "shapes".into();
    let list = [entry];
    let t = tally("lists", &results, &list);
    assert_eq!((t.proven, t.stale.len()), (0, 0));
}
