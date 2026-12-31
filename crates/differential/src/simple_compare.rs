//! The comparisons that need only the deck and its path (each reads libetonyek's trace
//! itself), by fact.

use std::path::Path;

use keynote::Presentation;

/// `(same, example, pin)`, `None` when the file has nothing to compare.
pub(crate) type Compared = Option<(bool, Option<String>, String)>;

/// Every such comparison of one file, in report order.
pub(crate) fn compare_all(deck: &mut Presentation, path: &Path) -> Vec<(&'static str, Compared)> {
    vec![
        ("media", crate::media_compare::compare_file(deck, path)),
        ("shapes", crate::shape_compare::compare_deck(deck, path)),
        ("lists", crate::list_compare::compare_deck(deck, path)),
        ("backgrounds", crate::background_compare::compare_deck(deck, path)),
        ("metadata", crate::metadata_compare::compare_deck(deck, path)),
        (
            "header-rows",
            crate::header_rows_compare::compare_deck(deck, path),
        ),
        ("locks", crate::lock_compare::compare_deck(deck, path)),
        (
            "comment-frames",
            crate::comment_frame_compare::compare_deck(deck, path),
        ),
        ("text-boxes", crate::text_box_compare::compare_deck(deck, path)),
    ]
}
