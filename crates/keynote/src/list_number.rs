//! List numbers as text: `3.`, `(iv)`, `B)`.

/// How list numbers are written (Keynote 6+ list style field 15: style = code / 3,
/// punctuation = code % 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct NumberFormat {
    style: u32,
    punctuation: u32,
}

impl NumberFormat {
    pub(crate) fn from_code(code: u32) -> Self {
        Self {
            style: code / 3,
            punctuation: code % 3,
        }
    }

    /// `number` (from 1) in this format.
    pub(crate) fn format(self, number: u32) -> String {
        let digits = match self.style {
            1 => roman(number),
            2 => roman(number).to_lowercase(),
            3 => alpha(number),
            4 => alpha(number).to_lowercase(),
            _ => number.to_string(),
        };
        match self.punctuation {
            1 => format!("({digits})"),
            2 => format!("{digits})"),
            _ => format!("{digits}."),
        }
    }
}

fn roman(mut n: u32) -> String {
    const PARTS: [(u32, &str); 13] = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut out = String::new();
    for (value, text) in PARTS {
        while n >= value {
            out.push_str(text);
            n -= value;
        }
    }
    out
}

/// A, B, ..., Z, AA, AB, ...
fn alpha(n: u32) -> String {
    let mut n = n.max(1);
    let mut out = Vec::new();
    while n > 0 {
        n -= 1;
        out.push(char::from(b'A' + u8::try_from(n % 26).unwrap_or(0)));
        n /= 26;
    }
    out.iter().rev().collect()
}

#[cfg(test)]
mod tests {
    use super::NumberFormat;

    #[test]
    fn formats() {
        assert_eq!(NumberFormat::from_code(0).format(3), "3.");
        assert_eq!(NumberFormat::from_code(7).format(4), "(iv)");
        assert_eq!(NumberFormat::from_code(10).format(2), "(B)");
        assert_eq!(NumberFormat::from_code(5).format(1994), "MCMXCIV)");
        assert_eq!(NumberFormat::from_code(8).format(9), "ix)");
        assert_eq!(NumberFormat::from_code(9).format(28), "AB.");
    }
}
