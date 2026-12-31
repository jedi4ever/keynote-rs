//! How a table cell's value is shown: its number, currency, date ... format and the
//! control it draws (facts: `docs/format/keynote-iwa.md` "Cell formats and controls",
//! `docs/format/apxl-tables.md` "Cell formats").

/// A cell's format, with the document's separators and currency symbol resolved.
#[derive(Debug, Clone, PartialEq)]
pub struct CellFormat {
    /// What kind of value it shows.
    pub kind: FormatKind,
    /// Decimal places; `None` = as many as the value needs.
    pub decimals: Option<u32>,
    /// Digits grouped by thousands.
    pub thousands: bool,
    /// ISO 4217 code of a currency format, e.g. `USD`.
    pub currency: Option<String>,
    /// Date and time pattern of a date format (Unicode letters, e.g. `M/d/yy h:mm a`).
    pub pattern: Option<String>,
    /// Fraction accuracy: -1 to -3 = up to that many digits in the denominator; a positive
    /// number = that fixed denominator.
    pub fraction: Option<i32>,
    /// Base of a base format (2 to 36) and its minimum number of digits.
    pub base: Option<(u32, u32)>,
    /// Smallest and largest unit of a duration format (1 week, 2 day, 4 hour, 8 minute,
    /// 16 second, 32 millisecond).
    pub duration_units: Option<(u32, u32)>,
    /// The document's separators and currency symbols.
    pub locale: NumberLocale,
}

impl CellFormat {
    /// A format of `kind` with nothing else set and the default (`en_US`) separators.
    #[must_use]
    pub fn new(kind: FormatKind) -> Self {
        Self {
            kind,
            decimals: None,
            thousands: false,
            currency: None,
            pattern: None,
            fraction: None,
            base: None,
            duration_units: None,
            locale: NumberLocale::default(),
        }
    }
}

/// The kind of a cell format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatKind {
    /// A plain number.
    Number,
    /// An amount of money.
    Currency,
    /// A fraction shown times 100 with `%`.
    Percentage,
    /// Mantissa and power of ten (`3E+06`).
    Scientific,
    /// A fraction (`27/50`, `2 1/3`).
    Fraction,
    /// An integer in another base.
    Base,
    /// A date and time by pattern.
    Date,
    /// A duration in units (`2h 30m`).
    Duration,
    /// Text as typed.
    Text,
    /// A boolean shown as a checkbox.
    Checkbox,
    /// A user-defined format; shown as the plain value (its definitions are not read).
    Custom,
}

/// Number symbols of the document's language. Keynote 6+ decks of recent versions store
/// them; older decks name only the language, and then `en_US`'s apply.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumberLocale {
    /// Decimal separator.
    pub decimal: String,
    /// Thousands separator.
    pub grouping: String,
    /// Currency symbols by ISO code, as stored (e.g. `USD` -> `US$`).
    pub currency_symbols: Vec<(String, String)>,
    /// Currency pattern, e.g. `¤#,##0.00` or `#,##0.00 ¤` (the symbol's side and spacing).
    pub currency_pattern: String,
    /// Percent pattern, e.g. `#,##0%` or `#,##0 %`.
    pub percent_pattern: String,
}

impl Default for NumberLocale {
    fn default() -> Self {
        Self {
            decimal: ".".into(),
            grouping: ",".into(),
            currency_symbols: Vec::new(),
            currency_pattern: "¤#,##0.00".into(),
            percent_pattern: "#,##0%".into(),
        }
    }
}

/// A control drawn in a cell instead of (or around) its value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CellControl {
    /// A checkbox, ticked when the value is true.
    Checkbox,
    /// Up to five stars: the value is the number of filled ones.
    StarRating,
    /// A slider from `min` to `max` in steps of `step`; the cell shows its value.
    Slider {
        /// Smallest value.
        min: f64,
        /// Largest value.
        max: f64,
        /// Step.
        step: f64,
    },
    /// A stepper from `min` to `max` in steps of `step`; the cell shows its value.
    Stepper {
        /// Smallest value.
        min: f64,
        /// Largest value.
        max: f64,
        /// Step.
        step: f64,
    },
    /// A pop-up menu; the cell shows the chosen item.
    PopUp,
}
