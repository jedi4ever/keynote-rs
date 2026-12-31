//! A fingerprint of everything one comparison saw in one file, ours and libetonyek's, so a
//! known libetonyek difference counts only while neither side's output changed (ADR 0036).

use std::fmt::{Debug, Write};

/// Collects the compared values of one file, then hashes them.
#[derive(Default)]
pub(crate) struct Pin(String);

impl Pin {
    /// Adds one compared value (its `Debug` text) to the fingerprint.
    pub(crate) fn add(&mut self, value: &impl Debug) {
        let _ = write!(self.0, "{value:?}\u{1f}");
    }

    /// The fingerprint: FNV-1a of the collected text, as 16 hex digits.
    pub(crate) fn finish(&self) -> String {
        format!("{:016x}", crate::oracle_media::hash(self.0.as_bytes()))
    }
}

/// The fingerprint of one file's compared values: ours, then libetonyek's.
pub(crate) fn pin(ours: &impl Debug, theirs: &impl Debug) -> String {
    let mut pin = Pin::default();
    pin.add(ours);
    pin.add(theirs);
    pin.finish()
}

#[cfg(test)]
mod tests {
    use super::pin;

    #[test]
    fn a_change_on_either_side_changes_the_pin() {
        let base = pin(&vec!["1 bullet ★"], &vec!["1 bullet •"]);
        assert_eq!(base, pin(&vec!["1 bullet ★"], &vec!["1 bullet •"]));
        assert_ne!(base, pin(&vec!["1 bullet •"], &vec!["1 bullet •"]));
        assert_ne!(base, pin(&vec!["1 bullet ★"], &vec!["1 bullet ★"]));
        assert_eq!(base.len(), 16);
    }

    #[test]
    fn values_do_not_run_into_each_other() {
        assert_ne!(pin(&"ab", &"c"), pin(&"a", &"bc"));
    }
}
