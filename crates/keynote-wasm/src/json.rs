//! A flat JSON object writer for the player's info (strings and numbers only), so the
//! module needs no serialisation crate.

use std::fmt::Write;

/// Builds `{"key":value,...}` in insertion order.
pub struct JsonObject {
    out: String,
}

impl Default for JsonObject {
    fn default() -> Self {
        Self::new()
    }
}

impl JsonObject {
    /// An empty object.
    #[must_use]
    pub fn new() -> Self {
        Self {
            out: String::from("{"),
        }
    }

    fn key(&mut self, key: &str) {
        if self.out.len() > 1 {
            self.out.push(',');
        }
        self.out.push_str(&quoted(key));
        self.out.push(':');
    }

    /// Adds a string member.
    pub fn string(&mut self, key: &str, value: &str) -> &mut Self {
        self.key(key);
        self.out.push_str(&quoted(value));
        self
    }

    /// Adds a whole-number member (a count).
    pub fn count(&mut self, key: &str, value: usize) -> &mut Self {
        self.key(key);
        let _ = write!(self.out, "{value}");
        self
    }

    /// Adds a number member (`null` when not finite).
    pub fn number(&mut self, key: &str, value: f64) -> &mut Self {
        self.optional_number(key, Some(value))
    }

    /// Adds a number member, `null` for `None` or a value that is not finite.
    pub fn optional_number(&mut self, key: &str, value: Option<f64>) -> &mut Self {
        self.key(key);
        match value.filter(|v| v.is_finite()) {
            Some(v) => {
                let _ = write!(self.out, "{v}");
            }
            None => self.out.push_str("null"),
        }
        self
    }

    /// The finished object.
    #[must_use]
    pub fn finish(&self) -> String {
        format!("{}}}", self.out)
    }
}

/// `text` as a JSON string literal (quotes, backslashes and control characters escaped).
#[must_use]
pub fn quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 || c == '\u{2028}' || c == '\u{2029}' => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::{quoted, JsonObject};

    #[test]
    fn writes_members_in_order_and_escapes() {
        let mut json = JsonObject::new();
        json.string("a", "x\"y\\\n\u{1}")
            .number("n", 1024.0)
            .number("half", 0.5)
            .optional_number("none", None)
            .number("nan", f64::NAN)
            .count("c", 7);
        assert_eq!(
            json.finish(),
            r#"{"a":"x\"y\\\n\u0001","n":1024,"half":0.5,"none":null,"nan":null,"c":7}"#
        );
        assert_eq!(JsonObject::new().finish(), "{}");
        assert_eq!(quoted("\u{2028}"), r#""\u2028""#);
    }
}
