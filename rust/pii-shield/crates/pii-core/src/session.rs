use std::collections::HashMap;
use std::sync::LazyLock;

use regex::{Captures, Regex};
use zeroize::Zeroize;

use crate::detect;
use crate::types::{Config, Match, PiiType};

/// One redacted item: what it was, where it was in the input (byte offsets),
/// and the placeholder that replaced it. The real value is not included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entity {
    pub kind: PiiType,
    pub start: usize,
    pub end: usize,
    pub placeholder: String,
}

/// The result of [`Session::redact`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Redaction {
    pub text: String,
    pub entities: Vec<Entity>,
}

/// Holds the placeholder ↔ value mapping for one conversation.
///
/// * The same value always gets the same placeholder within a session.
/// * The mapping lives in memory only and is overwritten with zeros when the
///   session is dropped or [`Session::clear`]ed.
///
/// Values are keyed by their exact text, so `4111 1111 1111 1111` and
/// `4111111111111111` get different placeholders. That keeps
/// `restore(redact(x)) == x` exact.
pub struct Session {
    config: Config,
    /// exact value -> canonical token (`CARD_1`)
    forward: HashMap<String, String>,
    /// canonical token (`CARD_1`) -> exact value
    reverse: HashMap<String, String>,
    counters: [u32; 8],
}

impl Default for Session {
    fn default() -> Self {
        Session::new()
    }
}

impl std::fmt::Debug for Session {
    // Never print the values.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Session")
            .field("entries", &self.reverse.len())
            .finish()
    }
}

impl Session {
    pub fn new() -> Self {
        Session::with_config(Config::default())
    }

    pub fn with_config(config: Config) -> Self {
        Session {
            config,
            forward: HashMap::new(),
            reverse: HashMap::new(),
            counters: [0; 8],
        }
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    /// Number of distinct values seen so far.
    pub fn len(&self) -> usize {
        self.reverse.len()
    }

    pub fn is_empty(&self) -> bool {
        self.reverse.is_empty()
    }

    /// Detect PII without changing the session.
    pub fn detect(&self, text: &str) -> Vec<Match> {
        detect::detect(text, &self.config)
    }

    /// Replace every PII value in `text` with a placeholder like `[CARD_1]`.
    pub fn redact(&mut self, text: &str) -> Redaction {
        let matches = detect::detect(text, &self.config);
        let mut out = String::with_capacity(text.len());
        let mut entities = Vec::with_capacity(matches.len());
        let mut last = 0;
        for m in matches {
            out.push_str(&text[last..m.start]);
            let token = self.token_for(m.kind, &text[m.start..m.end]);
            let placeholder = format!("[{token}]");
            out.push_str(&placeholder);
            entities.push(Entity {
                kind: m.kind,
                start: m.start,
                end: m.end,
                placeholder,
            });
            last = m.end;
        }
        out.push_str(&text[last..]);
        Redaction {
            text: out,
            entities,
        }
    }

    fn token_for(&mut self, kind: PiiType, value: &str) -> String {
        if let Some(t) = self.forward.get(value) {
            return t.clone();
        }
        let n = &mut self.counters[kind.index()];
        *n += 1;
        let token = format!("{}_{}", kind.label(), n);
        self.forward.insert(value.to_owned(), token.clone());
        self.reverse.insert(token.clone(), value.to_owned());
        token
    }

    /// Look up the real value for a placeholder. Accepts the same mangled
    /// forms as [`Session::restore`].
    pub fn lookup(&self, placeholder: &str) -> Option<&str> {
        let caps = TOKEN_RE.captures(placeholder)?;
        if caps.get(0)?.as_str().len() != placeholder.len() {
            return None;
        }
        let key = canonical(&caps)?;
        self.reverse.get(&key).map(String::as_str)
    }

    /// Put the real values back. Tolerates placeholders the LLM mangled:
    /// `CARD_1`, `[card_1]`, `[CARD 1]`, `[CARD-1]`, `[ CARD_1 ]`.
    /// Unknown placeholders are left as they are.
    pub fn restore(&self, text: &str) -> String {
        if self.reverse.is_empty() {
            return text.to_owned();
        }
        TOKEN_RE
            .replace_all(text, |caps: &Captures| {
                canonical(caps)
                    .and_then(|key| self.reverse.get(&key))
                    .cloned()
                    .unwrap_or_else(|| caps[0].to_owned())
            })
            .into_owned()
    }

    /// Start restoring a streamed LLM response. See [`StreamRestorer`].
    pub fn stream_restorer(&self) -> StreamRestorer {
        StreamRestorer::default()
    }

    /// Forget every mapping, overwriting the stored values with zeros.
    pub fn clear(&mut self) {
        for (mut k, mut v) in self.forward.drain() {
            k.zeroize();
            v.zeroize();
        }
        for (mut k, mut v) in self.reverse.drain() {
            k.zeroize();
            v.zeroize();
        }
        self.counters = [0; 8];
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.clear();
    }
}

const KINDS: &str = "CARD|AADHAAR|IBAN|PAN|EMAIL|PHONE|UPI|IP";

/// Bracketed form with loose separators, or the bare `KIND_N` form. The bare
/// form needs the underscore so ordinary text like "IP 1" is not touched.
/// ASCII-only (`-u`), so the regex crate's Unicode tables are not linked.
static TOKEN_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"(?i-u)\[[ \t]*({KINDS})[ _-]?([0-9]{{1,9}})[ \t]*\]|\b({KINDS})_([0-9]{{1,9}})\b\]?"
    ))
    .expect("valid token regex")
});

fn canonical(caps: &Captures) -> Option<String> {
    let (kind, num) = match (caps.get(1), caps.get(2)) {
        (Some(k), Some(n)) => (k.as_str(), n.as_str()),
        _ => (caps.get(3)?.as_str(), caps.get(4)?.as_str()),
    };
    let kind = PiiType::from_label(kind)?;
    let num: u32 = num.parse().ok()?;
    Some(format!("{}_{}", kind.label(), num))
}

/// Restores a response that arrives in chunks. A placeholder can be split
/// across chunks (`[CA` + `RD_1]`), so the tail that might still become a
/// placeholder is held back until the next chunk (or [`finish`]).
///
/// The restorer does not borrow the session, so it can live in a struct next
/// to it (WASM, FFI); pass the session to each call.
///
/// [`finish`]: StreamRestorer::finish
#[derive(Default)]
pub struct StreamRestorer {
    buf: String,
}

/// Longest text we hold back while waiting for a placeholder to complete.
const MAX_HOLD: usize = 32;

impl StreamRestorer {
    /// Feed one chunk; returns the text that is safe to show now.
    pub fn push(&mut self, session: &Session, chunk: &str) -> String {
        self.buf.push_str(chunk);
        let cut = hold_point(&self.buf);
        if cut == 0 {
            return String::new();
        }
        let ready: String = self.buf.drain(..cut).collect();
        session.restore(&ready)
    }

    /// Flush whatever is left at the end of the stream.
    pub fn finish(&mut self, session: &Session) -> String {
        let rest = std::mem::take(&mut self.buf);
        session.restore(&rest)
    }
}

impl Drop for StreamRestorer {
    fn drop(&mut self) {
        self.buf.zeroize();
    }
}

/// Byte index where the possibly-incomplete placeholder at the end begins.
fn hold_point(buf: &str) -> usize {
    let b = buf.as_bytes();
    let len = b.len();
    let window_start = len.saturating_sub(MAX_HOLD);
    // An unclosed '[' near the end.
    if let Some(p) = b[window_start..].iter().rposition(|&c| c == b'[') {
        let p = window_start + p;
        if !b[p..].contains(&b']') {
            return p;
        }
    }
    // A trailing word that may be a bare `CARD_1` (or `CARD_1` + more digits).
    let mut i = len;
    while i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_') {
        i -= 1;
    }
    if len - i <= MAX_HOLD {
        i
    } else {
        len
    }
}
