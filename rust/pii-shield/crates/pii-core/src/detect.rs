//! Pattern match first, then validate, so random numbers are not flagged.
//!
//! Every pattern uses the `regex` crate, which runs in linear time: hostile
//! input cannot trigger catastrophic backtracking (no ReDoS). Word boundaries
//! are ASCII (`(?-u:\b)`): it is faster and matches how the IDs are written.

use std::net::Ipv6Addr;
use std::sync::LazyLock;

use regex::Regex;

use crate::types::{Config, Match, PiiType};
use crate::validate;

/// A validator gets the full text and the regex span. It returns the span to
/// keep (possibly trimmed), or `None` to reject the candidate.
type Validator = fn(&str, usize, usize, &Config) -> Option<(usize, usize)>;

struct Rule {
    kind: PiiType,
    regex: Regex,
    validate: Validator,
}

macro_rules! re {
    ($s:expr) => {
        Regex::new(&$s.replace(r"\b", r"(?-u:\b)")).expect("valid built-in regex")
    };
}

static RULES: LazyLock<Vec<Rule>> = LazyLock::new(|| {
    vec![
        Rule {
            kind: PiiType::Card,
            regex: re!(r"\b[0-9](?:[ -]?[0-9]){12,18}\b"),
            validate: card,
        },
        Rule {
            kind: PiiType::Aadhaar,
            regex: re!(r"\b[2-9][0-9]{3}[ -]?[0-9]{4}[ -]?[0-9]{4}\b"),
            validate: aadhaar,
        },
        Rule {
            kind: PiiType::Iban,
            regex: re!(r"\b[A-Z]{2}[0-9]{2}(?: ?[A-Z0-9]){11,30}\b"),
            validate: iban,
        },
        Rule {
            kind: PiiType::Pan,
            // 4th letter is the holder type: Person, Company, HUF, Firm, AOP,
            // Trust, BOI, Local authority, artificial Juridical person, Govt.
            regex: re!(r"\b[A-Z]{3}[ABCFGHJLPT][A-Z][0-9]{4}[A-Z]\b"),
            validate: accept,
        },
        Rule {
            kind: PiiType::Email,
            regex: re!(
                r"[A-Za-z0-9._%+-]{1,64}@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,24}\b"
            ),
            validate: email,
        },
        Rule {
            kind: PiiType::Phone,
            // Indian mobile: optional +91 / 91 / 0 prefix, 10 digits starting 6-9.
            regex: re!(r"(?:\+91[ -]?|\b91[ -]?|\b0|\b)[6-9][0-9]{4}[ -]?[0-9]{5}\b"),
            validate: phone_in,
        },
        Rule {
            kind: PiiType::Phone,
            // E.164 with optional spaces/dashes between groups.
            regex: re!(r"\+[1-9][0-9]{0,14}(?:[ -]?[0-9]{1,5}){0,6}\b"),
            validate: phone_e164,
        },
        Rule {
            kind: PiiType::Upi,
            regex: re!(r"[A-Za-z0-9._-]{2,64}@[A-Za-z][A-Za-z0-9]{1,63}\b"),
            validate: upi,
        },
        Rule {
            kind: PiiType::Ip,
            regex: re!(r"\b(?:[0-9]{1,3}\.){3}[0-9]{1,3}\b"),
            validate: ipv4,
        },
        Rule {
            kind: PiiType::Ip,
            regex: re!(r"[0-9A-Fa-f]{0,4}(?::[0-9A-Fa-f]{0,4}){2,7}(?:\.[0-9]{1,3}){0,3}"),
            validate: ipv6,
        },
    ]
});

/// Force regex compilation now (otherwise it happens on the first call).
pub fn warm_up() {
    LazyLock::force(&RULES);
}

/// Find all validated PII in `text`, with overlaps resolved.
pub fn detect(text: &str, cfg: &Config) -> Vec<Match> {
    let mut cands = Vec::new();
    for rule in RULES.iter() {
        if !cfg.is_enabled(rule.kind) {
            continue;
        }
        // Like find_iter, except a rejected candidate does not swallow its
        // span: the search resumes one character later, so a real value that
        // follows a look-alike ("XY12 DE89 3704 ...") is still found.
        let mut pos = 0;
        while let Some(m) = rule.regex.find_at(text, pos) {
            match (rule.validate)(text, m.start(), m.end(), cfg) {
                Some((start, end)) if end > start => {
                    cands.push(Match {
                        kind: rule.kind,
                        start,
                        end,
                    });
                    pos = end;
                }
                _ => pos = next_char(text, m.start()),
            }
            if pos >= text.len() {
                break;
            }
        }
    }
    resolve_overlaps(cands)
}

/// When matches overlap, keep the longer one (ties: higher-priority kind,
/// then earlier start). Output is sorted by start and non-overlapping.
pub fn resolve_overlaps(mut cands: Vec<Match>) -> Vec<Match> {
    cands.sort_unstable_by(|a, b| a.start.cmp(&b.start).then(b.end.cmp(&a.end)));
    let mut out = Vec::with_capacity(cands.len());
    let mut i = 0;
    while i < cands.len() {
        // Gather a cluster of transitively overlapping candidates.
        let mut j = i + 1;
        let mut cluster_end = cands[i].end;
        while j < cands.len() && cands[j].start < cluster_end {
            cluster_end = cluster_end.max(cands[j].end);
            j += 1;
        }
        if j - i == 1 {
            out.push(cands[i]);
        } else {
            let mut cluster: Vec<Match> = cands[i..j].to_vec();
            cluster.sort_by(|a, b| {
                b.len()
                    .cmp(&a.len())
                    .then(a.kind.cmp(&b.kind))
                    .then(a.start.cmp(&b.start))
            });
            let mut kept: Vec<Match> = Vec::new();
            for m in cluster {
                if kept.iter().all(|k| m.end <= k.start || m.start >= k.end) {
                    kept.push(m);
                }
            }
            kept.sort_by_key(|m| m.start);
            out.extend(kept);
        }
        i = j;
    }
    out
}

// ---------------------------------------------------------------- helpers

fn next_char(text: &str, i: usize) -> usize {
    let mut j = i + 1;
    while j < text.len() && !text.is_char_boundary(j) {
        j += 1;
    }
    j
}

fn byte_before(text: &str, i: usize) -> Option<u8> {
    if i == 0 {
        None
    } else {
        Some(text.as_bytes()[i - 1])
    }
}

fn byte_at(text: &str, i: usize) -> Option<u8> {
    text.as_bytes().get(i).copied()
}

/// Collect the digits in `text[s..e]`. Returns the digits and, for each group
/// of consecutive digits, (byte index just past the group, digit count so far).
/// Fixed-size buffers: no allocation on the hot path.
struct Digits {
    digits: [u8; 40],
    n: usize,
    groups: [(usize, usize); 40],
    g: usize,
}

fn collect_digits(text: &str, s: usize, e: usize) -> Option<Digits> {
    let b = text.as_bytes();
    let mut d = Digits {
        digits: [0; 40],
        n: 0,
        groups: [(0, 0); 40],
        g: 0,
    };
    for i in s..e {
        if b[i].is_ascii_digit() {
            if d.n == d.digits.len() {
                return None;
            }
            d.digits[d.n] = b[i];
            d.n += 1;
            if i + 1 == e || !b[i + 1].is_ascii_digit() {
                d.groups[d.g] = (i + 1, d.n);
                d.g += 1;
            }
        }
    }
    Some(d)
}

/// Try the full candidate, then drop trailing digit groups one at a time.
/// This handles a card or phone followed by an unrelated number
/// ("4111 1111 1111 1111 12/25").
fn shrink_groups(
    text: &str,
    s: usize,
    e: usize,
    ok: impl Fn(&[u8], usize) -> bool,
) -> Option<(usize, usize)> {
    let d = collect_digits(text, s, e)?;
    for &(end, n) in d.groups[..d.g].iter().rev() {
        if ok(&d.digits[..n], end) {
            return Some((s, end));
        }
    }
    None
}

fn accept(_: &str, s: usize, e: usize, _: &Config) -> Option<(usize, usize)> {
    Some((s, e))
}

// ---------------------------------------------------------------- cards

/// Issuer prefixes: Visa 4, Mastercard 51-55 and 2221-2720, Amex 34/37,
/// Diners 30/36/38/39, JCB 35, Discover/RuPay/UnionPay/Maestro 5x/6x,
/// RuPay 81/82. Rejects things like timestamps (2026...) and IDs starting 1/7/9/0.
fn card_prefix_ok(d: &[u8]) -> bool {
    let two = (d[0] - b'0') as u32 * 10 + (d[1] - b'0') as u32;
    match d[0] {
        b'4' | b'5' | b'6' => true,
        b'3' => matches!(two, 30 | 34..=39),
        b'2' => {
            let four: u32 = d[..4].iter().fold(0, |a, &b| a * 10 + (b - b'0') as u32);
            (2221..=2720).contains(&four)
        }
        b'8' => matches!(two, 81 | 82),
        _ => false,
    }
}

fn card(text: &str, s: usize, e: usize, _: &Config) -> Option<(usize, usize)> {
    // A card glued to a decimal point or another separator+digit is part of
    // something else (an amount, a version, a longer ID).
    if matches!(byte_before(text, s), Some(b'.' | b'/' | b'-' | b'_'))
        && byte_before(text, s - 1).is_some_and(|b| b.is_ascii_digit())
    {
        return None;
    }
    shrink_groups(text, s, e, |d, end| {
        (13..=19).contains(&d.len())
            && card_prefix_ok(d)
            && validate::luhn(d)
            // "4111111111111111.50" is an amount, not a card
            && !(byte_at(text, end) == Some(b'.') && byte_at(text, end + 1).is_some_and(|b| b.is_ascii_digit()))
    })
}

// ---------------------------------------------------------------- Aadhaar

fn aadhaar(text: &str, s: usize, e: usize, _: &Config) -> Option<(usize, usize)> {
    let d = collect_digits(text, s, e)?;
    if d.n != 12 {
        return None;
    }
    // Mixed separators ("1234 5678-9012") are not how Aadhaar is written.
    let mut seps = text.as_bytes()[s..e].iter().filter(|b| !b.is_ascii_digit());
    match (seps.next(), seps.next()) {
        (Some(_), None) => return None,
        (Some(a), Some(b)) if a != b => return None,
        _ => {}
    }
    if !validate::verhoeff(&d.digits[..12]) {
        return None;
    }
    // Not part of a dotted / dashed number sequence.
    if matches!(byte_before(text, s), Some(b'-' | b'.' | b'/'))
        || matches!(byte_at(text, e), Some(b'-' | b'/'))
    {
        return None;
    }
    Some((s, e))
}

// ---------------------------------------------------------------- IBAN

fn iban(text: &str, s: usize, e: usize, _: &Config) -> Option<(usize, usize)> {
    let b = text.as_bytes();
    let len = validate::iban_length(&b[s..s + 2])?;
    let mut buf = [0u8; 34];
    let mut n = 0;
    let mut end = None;
    for (i, &c) in b.iter().enumerate().take(e).skip(s) {
        if c == b' ' {
            continue;
        }
        buf[n] = c;
        n += 1;
        if n == len {
            end = Some(i + 1);
            break;
        }
    }
    let end = end?;
    // The cut must fall on a group boundary, not inside a longer token.
    if end != e && b[end] != b' ' {
        return None;
    }
    (validate::iban_mod97(&buf[..len]) == Some(1)).then_some((s, end))
}

// ---------------------------------------------------------------- email / UPI

fn trim_local_start(text: &str, mut s: usize, at: usize) -> usize {
    let b = text.as_bytes();
    while s < at && matches!(b[s], b'.' | b'-' | b'_' | b'%' | b'+') {
        s += 1;
    }
    s
}

fn email(text: &str, s: usize, e: usize, _: &Config) -> Option<(usize, usize)> {
    let at = s + text[s..e].find('@')?;
    let s = trim_local_start(text, s, at);
    if s == at || text.as_bytes()[at - 1] == b'.' {
        return None;
    }
    Some((s, e))
}

/// Bank / PSP handles that appear after the `@` in a UPI ID.
const UPI_HANDLES: &[&str] = &[
    "abfspay",
    "airtel",
    "apl",
    "aubank",
    "axb",
    "axisb",
    "axisbank",
    "axl",
    "barodampay",
    "boi",
    "cboi",
    "citi",
    "citigold",
    "cnrb",
    "dbs",
    "dlb",
    "equitas",
    "fam",
    "fbl",
    "federal",
    "freecharge",
    "hdfcbank",
    "hsbc",
    "ibl",
    "icici",
    "idbi",
    "idfcbank",
    "idfcfirst",
    "ikwik",
    "indus",
    "jio",
    "jsb",
    "jupiteraxis",
    "kmbl",
    "kotak",
    "kvb",
    "mahb",
    "naviaxis",
    "okaxis",
    "okhdfcbank",
    "okicici",
    "oksbi",
    "paytm",
    "pingpay",
    "pnb",
    "postbank",
    "ptaxis",
    "pthdfc",
    "ptsbi",
    "ptyes",
    "rapl",
    "rbl",
    "sbi",
    "sc",
    "slice",
    "superyes",
    "tjsb",
    "timecosmos",
    "ubi",
    "unionbank",
    "upi",
    "waaxis",
    "wahdfcbank",
    "waicici",
    "wasbi",
    "yapl",
    "ybl",
    "yesbank",
    "yesbankltd",
    "yesg",
];

fn upi(text: &str, s: usize, e: usize, cfg: &Config) -> Option<(usize, usize)> {
    // `name@bank.com` is an email, not a UPI ID.
    if byte_at(text, e) == Some(b'.')
        && byte_at(text, e + 1).is_some_and(|b| b.is_ascii_alphanumeric())
    {
        return None;
    }
    let at = s + text[s..e].find('@')?;
    let s = trim_local_start(text, s, at);
    if at - s < 2 {
        return None;
    }
    if cfg.upi_known_handles_only {
        let handle = &text[at + 1..e];
        if !UPI_HANDLES.iter().any(|h| h.eq_ignore_ascii_case(handle)) {
            return None;
        }
    }
    Some((s, e))
}

// ---------------------------------------------------------------- phone

fn digits_continue(text: &str, e: usize) -> bool {
    // "98765 43210-7" or "98765.43210.5": followed by separator + digit.
    matches!(byte_at(text, e), Some(b'-' | b'.' | b'/'))
        && byte_at(text, e + 1).is_some_and(|b| b.is_ascii_digit())
}

fn phone_in(text: &str, s: usize, e: usize, _: &Config) -> Option<(usize, usize)> {
    if digits_continue(text, e) {
        return None;
    }
    let before = byte_before(text, s);
    if text.as_bytes()[s] != b'+' && matches!(before, Some(b'+' | b'-' | b'.' | b'/' | b'#')) {
        return None;
    }
    if text.as_bytes()[s] == b'+' && before.is_some_and(|b| b.is_ascii_alphanumeric()) {
        return None;
    }
    Some((s, e))
}

fn phone_e164(text: &str, s: usize, e: usize, _: &Config) -> Option<(usize, usize)> {
    if byte_before(text, s).is_some_and(|b| b.is_ascii_alphanumeric()) {
        return None;
    }
    shrink_groups(text, s, e, |d, end| {
        if !(8..=15).contains(&d.len()) || digits_continue(text, end) {
            return false;
        }
        let digits = std::str::from_utf8(d).unwrap_or("");
        for cc_len in 1..=3 {
            if let Some((lo, hi)) = validate::phone_national_lengths(&digits[..cc_len]) {
                let national = d.len() - cc_len;
                return (lo..=hi).contains(&national);
            }
        }
        true
    })
}

// ---------------------------------------------------------------- IP

fn ipv4(text: &str, s: usize, e: usize, _: &Config) -> Option<(usize, usize)> {
    // Part of a longer dotted sequence (version strings, OIDs).
    if byte_before(text, s) == Some(b'.')
        && byte_before(text, s - 1).is_some_and(|b| b.is_ascii_alphanumeric())
    {
        return None;
    }
    if byte_at(text, e) == Some(b'.') && byte_at(text, e + 1).is_some_and(|b| b.is_ascii_digit()) {
        return None;
    }
    for octet in text[s..e].split('.') {
        if octet.len() > 1 && octet.starts_with('0') {
            return None;
        }
        if octet.parse::<u16>().ok()? > 255 {
            return None;
        }
    }
    Some((s, e))
}

fn ipv6(text: &str, s: usize, mut e: usize, _: &Config) -> Option<(usize, usize)> {
    let b = text.as_bytes();
    while e > s && b[e - 1] == b'.' {
        e -= 1;
    }
    let cand = &text[s..e];
    if cand.len() < 3 || !cand.bytes().any(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    // Inside a word or identifier (`std::fmt`, `a::b`): not an address.
    let bad =
        |c: Option<u8>| c.is_some_and(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b':');
    if bad(byte_before(text, s)) || bad(byte_at(text, e)) {
        return None;
    }
    cand.parse::<Ipv6Addr>().ok()?;
    Some((s, e))
}
