/// The kinds of PII this crate understands.
///
/// The declaration order is also the tie-break priority when two equally long
/// matches overlap (earlier wins).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PiiType {
    Card,
    Aadhaar,
    Iban,
    Pan,
    Email,
    Phone,
    Upi,
    Ip,
}

impl PiiType {
    pub const ALL: [PiiType; 8] = [
        PiiType::Card,
        PiiType::Aadhaar,
        PiiType::Iban,
        PiiType::Pan,
        PiiType::Email,
        PiiType::Phone,
        PiiType::Upi,
        PiiType::Ip,
    ];

    /// Upper-case label used in placeholders, e.g. `CARD` in `[CARD_1]`.
    pub fn label(self) -> &'static str {
        match self {
            PiiType::Card => "CARD",
            PiiType::Aadhaar => "AADHAAR",
            PiiType::Iban => "IBAN",
            PiiType::Pan => "PAN",
            PiiType::Email => "EMAIL",
            PiiType::Phone => "PHONE",
            PiiType::Upi => "UPI",
            PiiType::Ip => "IP",
        }
    }

    /// Parse a label case-insensitively (`card`, `CARD`, `Card`).
    pub fn from_label(s: &str) -> Option<PiiType> {
        PiiType::ALL
            .into_iter()
            .find(|t| t.label().eq_ignore_ascii_case(s))
    }

    pub(crate) fn index(self) -> usize {
        self as usize
    }
}

impl std::fmt::Display for PiiType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.label())
    }
}

/// A validated detection: `text[start..end]` (byte offsets) is PII of `kind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Match {
    pub kind: PiiType,
    pub start: usize,
    pub end: usize,
}

impl Match {
    pub fn len(&self) -> usize {
        self.end - self.start
    }

    pub fn is_empty(&self) -> bool {
        self.end == self.start
    }
}

/// Which detectors run, and how strict the optional checks are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    enabled: [bool; 8],
    /// Only accept UPI IDs whose handle (the part after `@`) is on the known
    /// list of bank/PSP handles. On by default: without it, any `word@word`
    /// looks like a UPI ID.
    pub upi_known_handles_only: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            enabled: [true; 8],
            upi_known_handles_only: true,
        }
    }
}

impl Config {
    pub fn is_enabled(&self, kind: PiiType) -> bool {
        self.enabled[kind.index()]
    }

    pub fn set_enabled(&mut self, kind: PiiType, on: bool) -> &mut Self {
        self.enabled[kind.index()] = on;
        self
    }

    /// A config with only the given kinds enabled.
    pub fn only(kinds: &[PiiType]) -> Self {
        let mut c = Config {
            enabled: [false; 8],
            ..Config::default()
        };
        for k in kinds {
            c.enabled[k.index()] = true;
        }
        c
    }
}
