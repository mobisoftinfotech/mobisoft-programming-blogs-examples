//! Synthetic test data with known PII at a controlled density.
//!
//! Everything here is fake: names come from a small list, every number is
//! random, and checksum-valid numbers are generated, never copied. Look-alikes
//! (order IDs, timestamps, invoice numbers, Luhn-invalid 16-digit refs, ...)
//! are mixed in so precision is measured, not just recall.
//!
//! Output is ASCII only, so byte offsets equal UTF-16 offsets and the JS
//! implementation can be scored against the same label files.

use pii_core::validate;
use serde::{Deserialize, Serialize};

/// Deterministic PRNG (SplitMix64): same seed, same corpus, on every machine.
pub struct Rng(u64, bool);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed, false)
    }
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }
    pub fn range(&mut self, lo: u64, hi_inclusive: u64) -> u64 {
        lo + self.below(hi_inclusive - lo + 1)
    }
    pub fn chance(&mut self, p: f64) -> bool {
        ((self.next_u64() >> 11) as f64 / (1u64 << 53) as f64) < p
    }
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len() as u64) as usize]
    }
    pub fn digits(&mut self, n: usize) -> Vec<u8> {
        (0..n).map(|_| b'0' + self.below(10) as u8).collect()
    }
    pub fn upper(&mut self, n: usize) -> String {
        (0..n)
            .map(|_| (b'A' + self.below(26) as u8) as char)
            .collect()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Label {
    pub kind: String,
    pub start: usize,
    pub end: usize,
}

/// A document under construction: text plus the labels of the PII in it.
#[derive(Default)]
pub struct Doc {
    pub text: String,
    pub labels: Vec<Label>,
}

impl Doc {
    fn s(&mut self, t: &str) {
        self.text.push_str(t);
    }
    fn pii(&mut self, kind: &str, v: &str) {
        let start = self.text.len();
        self.text.push_str(v);
        self.labels.push(Label {
            kind: kind.into(),
            start,
            end: self.text.len(),
        });
    }
}

const FIRST: &[&str] = &[
    "Asha", "Rahul", "Priya", "Vikram", "Meera", "Arjun", "Kavya", "Rohan", "Sneha", "Aditya",
    "Emma", "Liam", "Olivia", "Noah", "Sofia", "Lukas", "Chloe", "Mateo", "Yuki", "Wei",
];
const LAST: &[&str] = &[
    "Rao", "Sharma", "Iyer", "Patel", "Nair", "Gupta", "Reddy", "Das", "Kulkarni", "Menon",
    "Smith", "Muller", "Martin", "Garcia", "Rossi", "Tanaka", "Chen", "Brown", "Novak", "Silva",
];
const CITIES: &[&str] = &[
    "Pune",
    "Mumbai",
    "Bengaluru",
    "Chennai",
    "Delhi",
    "London",
    "Berlin",
    "Paris",
    "Austin",
    "Singapore",
];
const DOMAINS: &[&str] = &[
    "example.com",
    "example.org",
    "example.net",
    "mail.example.in",
    "corp.example.co.uk",
];
const UPI_HANDLES: &[&str] = &[
    "okaxis",
    "okhdfcbank",
    "okicici",
    "oksbi",
    "ybl",
    "ibl",
    "paytm",
    "upi",
    "axl",
];

// ------------------------------------------------------------ valid values

pub fn card(r: &mut Rng) -> String {
    let (prefix, len): (&str, usize) = *r.pick(&[
        ("4", 16),
        ("51", 16),
        ("55", 16),
        ("2221", 16),
        ("37", 15),
        ("6011", 16),
        ("6521", 16),
        ("4", 13),
    ]);
    let mut d: Vec<u8> = prefix.bytes().collect();
    d.extend(r.digits(len - 1 - d.len()));
    d.push(validate::luhn_check_digit(&d));
    let s = String::from_utf8(d).unwrap();
    match (len, r.below(3)) {
        (16, 0) => format!("{} {} {} {}", &s[0..4], &s[4..8], &s[8..12], &s[12..16]),
        (16, 1) => format!("{}-{}-{}-{}", &s[0..4], &s[4..8], &s[8..12], &s[12..16]),
        (15, 0) => format!("{} {} {}", &s[0..4], &s[4..10], &s[10..15]),
        _ => s,
    }
}

pub fn aadhaar(r: &mut Rng) -> String {
    let mut d = vec![b'0' + r.range(2, 9) as u8];
    d.extend(r.digits(10));
    d.push(validate::verhoeff_check_digit(&d));
    let s = String::from_utf8(d).unwrap();
    match r.below(3) {
        0 => format!("{} {} {}", &s[0..4], &s[4..8], &s[8..12]),
        1 => format!("{}-{}-{}", &s[0..4], &s[4..8], &s[8..12]),
        _ => s,
    }
}

pub fn pan(r: &mut Rng) -> String {
    let holder = *r.pick(&['P', 'P', 'P', 'C', 'H', 'F', 'T']);
    format!(
        "{}{}{}{}{}",
        r.upper(3),
        holder,
        r.upper(1),
        String::from_utf8(r.digits(4)).unwrap(),
        r.upper(1)
    )
}

pub fn iban(r: &mut Rng) -> String {
    let (cc, bban): ([u8; 2], Vec<u8>) = match r.below(4) {
        0 => (*b"DE", r.digits(18)),
        1 => {
            let mut b = r.upper(4).into_bytes();
            b.extend(r.digits(14));
            (*b"GB", b)
        }
        2 => (*b"FR", {
            let mut b = r.digits(21);
            b.extend(r.upper(1).bytes());
            b.extend(r.digits(1));
            b
        }),
        _ => (*b"NL", {
            let mut b = r.upper(4).into_bytes();
            b.extend(r.digits(10));
            b
        }),
    };
    let ck = validate::iban_check_digits(&cc, &bban);
    let mut s = String::from_utf8(cc.to_vec()).unwrap();
    s.push_str(std::str::from_utf8(&ck).unwrap());
    s.push_str(std::str::from_utf8(&bban).unwrap());
    if r.chance(0.5) {
        s.as_bytes()
            .chunks(4)
            .map(|c| std::str::from_utf8(c).unwrap())
            .collect::<Vec<_>>()
            .join(" ")
    } else {
        s
    }
}

pub fn email(r: &mut Rng) -> String {
    let f = r.pick(FIRST).to_lowercase();
    let l = r.pick(LAST).to_lowercase();
    let sep = *r.pick(&[".", "_", ""]);
    let n = if r.chance(0.4) {
        r.below(100).to_string()
    } else {
        String::new()
    };
    format!("{f}{sep}{l}{n}@{}", r.pick(DOMAINS))
}

pub fn phone(r: &mut Rng) -> String {
    let first = r.range(6, 9);
    let rest = String::from_utf8(r.digits(9)).unwrap();
    let m = format!("{first}{rest}");
    match r.below(7) {
        0 => m,
        1 => format!("+91 {} {}", &m[..5], &m[5..]),
        2 => format!("+91-{m}"),
        3 => format!("+91{m}"),
        4 => format!("{} {}", &m[..5], &m[5..]),
        5 => format!(
            "+1 {} {} {}",
            r.range(201, 989),
            r.range(200, 999),
            String::from_utf8(r.digits(4)).unwrap()
        ),
        _ => format!(
            "+44 20 {} {}",
            r.range(7000, 8999),
            String::from_utf8(r.digits(4)).unwrap()
        ),
    }
}

pub fn upi(r: &mut Rng) -> String {
    let local = if r.chance(0.3) {
        format!(
            "{}{}",
            r.range(6, 9),
            String::from_utf8(r.digits(9)).unwrap()
        )
    } else {
        format!(
            "{}.{}",
            r.pick(FIRST).to_lowercase(),
            r.pick(LAST).to_lowercase()
        )
    };
    format!("{local}@{}", r.pick(UPI_HANDLES))
}

pub fn ip(r: &mut Rng) -> String {
    match r.below(4) {
        0 => format!("192.168.{}.{}", r.below(256), r.range(1, 254)),
        1 => format!("10.{}.{}.{}", r.below(256), r.below(256), r.range(1, 254)),
        2 => format!(
            "{}.{}.{}.{}",
            r.range(11, 223),
            r.below(256),
            r.below(256),
            r.range(1, 254)
        ),
        _ => format!(
            "2001:db8:{:x}:{:x}::{:x}",
            r.below(0xffff),
            r.below(0xffff),
            r.range(1, 0xffff)
        ),
    }
}

pub const KINDS: [&str; 8] = [
    "CARD", "AADHAAR", "IBAN", "PAN", "EMAIL", "PHONE", "UPI", "IP",
];

/// Real-world formats the detectors do NOT support. Used only in the "hard"
/// corpus, so recall there shows what is missed in the wild.
fn hard_value(r: &mut Rng, kind: &str) -> String {
    let v = match kind {
        "CARD" => card(r).replace([' ', '-'], ""),
        "AADHAAR" => aadhaar(r).replace([' ', '-'], ""),
        "PHONE" => phone(r).replace([' ', '-', '+'], ""),
        _ => String::new(),
    };
    match (kind, r.below(3)) {
        ("CARD", 0) => format!("{}.{}.{}.{}", &v[0..4], &v[4..8], &v[8..12], &v[12..]),
        ("CARD", 1) => format!("{}  {}  {}  {}", &v[0..4], &v[4..8], &v[8..12], &v[12..]),
        ("CARD", _) => format!("{} {}", &v[0..8], &v[8..]),
        ("AADHAAR", 0) => format!("{}  {}  {}", &v[0..4], &v[4..8], &v[8..12]),
        ("AADHAAR", _) => format!("{}.{}.{}", &v[0..4], &v[4..8], &v[8..12]),
        ("PHONE", 0) => format!(
            "({}) {}-{}",
            r.range(201, 989),
            r.range(200, 999),
            String::from_utf8(r.digits(4)).unwrap()
        ),
        ("PHONE", 1) => format!(
            "(+91) {}-{}",
            r.range(60000, 99999),
            String::from_utf8(r.digits(5)).unwrap()
        ),
        ("PHONE", _) => format!(
            "+91 {}-{}-{}",
            r.range(60, 99),
            String::from_utf8(r.digits(4)).unwrap(),
            String::from_utf8(r.digits(4)).unwrap()
        ),
        ("EMAIL", 0) => email(r)
            .replace('@', " [at] ")
            .replace(".com", " [dot] com"),
        ("EMAIL", _) => email(r).replace('@', " at "),
        ("PAN", _) => pan(r).to_lowercase(),
        ("IBAN", _) => iban(r).to_lowercase(),
        ("UPI", _) => upi(r).replace('@', " @ "),
        _ => format!(
            "{:x}:{:x}:{:x}:{:x}:{:x}:{:x}:{:x}:{:x}:{:x}",
            r.below(0xffff),
            1,
            2,
            3,
            4,
            5,
            6,
            7,
            8
        ), // not an IP; never labelled
    }
}

fn value(r: &mut Rng, kind: &str) -> String {
    if r.1 && kind != "IP" && r.chance(0.5) {
        return hard_value(r, kind);
    }
    match kind {
        "CARD" => card(r),
        "AADHAAR" => aadhaar(r),
        "IBAN" => iban(r),
        "PAN" => pan(r),
        "EMAIL" => email(r),
        "PHONE" => phone(r),
        "UPI" => upi(r),
        _ => ip(r),
    }
}

// ------------------------------------------------------------ look-alikes

/// Text that resembles PII but is not: the detectors must leave it alone.
fn distractor(r: &mut Rng) -> String {
    match r.below(14) {
        0 => format!(
            "Order ORD-{} was placed on 2026-{:02}-{:02}.",
            String::from_utf8(r.digits(8)).unwrap(),
            r.range(1, 12),
            r.range(1, 28)
        ),
        1 => format!(
            "Invoice INV-2026-{:06} totals Rs. {},{:03}.{:02}.",
            r.below(1_000_000),
            r.range(1, 99),
            r.below(1000),
            r.below(100)
        ),
        2 => format!(
            "Tracking number 1Z{}{}.",
            r.upper(6),
            String::from_utf8(r.digits(10)).unwrap()
        ),
        3 => format!(
            "Ticket #{}{} has been escalated.",
            r.range(1, 5),
            String::from_utf8(r.digits(9)).unwrap()
        ),
        4 => format!(
            "Build v{}.{}.{}.{} shipped at 2026-12-{:02}T{:02}:{:02}:{:02}Z.",
            r.below(10),
            r.below(30),
            r.below(100),
            r.below(1000),
            r.range(1, 28),
            r.below(24),
            r.below(60),
            r.below(60)
        ),
        5 => format!("Unix time {}.", r.range(1_700_000_000, 1_799_999_999)),
        6 => {
            // 16 digits starting with 4 that fail Luhn: the hardest card look-alike.
            let mut d = vec![b'4'];
            d.extend(r.digits(14));
            let ok = validate::luhn_check_digit(&d);
            d.push(b'0' + ((ok - b'0' + 1 + r.below(9) as u8) % 10));
            format!("Reference {}.", String::from_utf8(d).unwrap())
        }
        7 => {
            // 12 digits starting 2-9 with a wrong Verhoeff digit.
            let mut d = vec![b'0' + r.range(2, 9) as u8];
            d.extend(r.digits(10));
            let ok = validate::verhoeff_check_digit(&d);
            d.push(b'0' + ((ok - b'0' + 1 + r.below(9) as u8) % 10));
            format!("Policy no. {}.", String::from_utf8(d).unwrap())
        }
        8 => format!(
            "SKU {}{}{}.",
            r.upper(2),
            String::from_utf8(r.digits(6)).unwrap(),
            r.upper(2)
        ),
        9 => {
            // PAN shape with an invalid holder-type letter.
            let bad = *r.pick(&['D', 'E', 'I', 'K', 'M', 'N', 'O', 'Q', 'R', 'S']);
            format!(
                "Code {}{}{}{}{}.",
                r.upper(3),
                bad,
                r.upper(1),
                String::from_utf8(r.digits(4)).unwrap(),
                r.upper(1)
            )
        }
        10 => format!(
            "Meeting moved to {:02}:{:02}:00 in room {}.",
            r.below(24),
            r.below(60),
            r.range(100, 999)
        ),
        11 => format!(
            "Pin code {} and amount Rs. {}.{:02}.",
            r.range(110_001, 855_999),
            r.range(1000, 9_999_999),
            r.below(100)
        ),
        12 => format!(
            "Reach the team at @support-{} on chat.",
            r.pick(CITIES).to_lowercase()
        ),
        _ => format!(
            "See docs section {}.{}.{} for details.",
            r.range(1, 9),
            r.range(1, 20),
            r.range(1, 20)
        ),
    }
}

const PROSE: &[&str] = &[
    "Thanks for getting back to me so quickly.",
    "I am following up on the issue from last week.",
    "The app keeps logging me out after the update.",
    "Could you please confirm once this is done?",
    "Let me know if you need anything else from my side.",
    "We noticed a duplicate charge on the statement.",
    "The delivery was delayed again this month.",
    "Please treat this as urgent.",
];

fn pii_sentence(r: &mut Rng, d: &mut Doc) {
    let kind = *r.pick(&KINDS);
    let v = value(r, kind);
    let (pre, post) = match kind {
        "CARD" => *r.pick(&[
            ("My card ", " was charged twice."),
            ("Please refund to card ", "."),
            ("Card on file: ", ", expiry 08/29."),
        ]),
        "AADHAAR" => *r.pick(&[
            ("My Aadhaar number is ", "."),
            ("UID ", " for KYC verification."),
        ]),
        "IBAN" => *r.pick(&[
            ("Wire it to IBAN ", " please."),
            ("Beneficiary account ", "."),
        ]),
        "PAN" => *r.pick(&[("PAN: ", "."), ("My PAN is ", " for the tax form.")]),
        "EMAIL" => *r.pick(&[
            ("Send the receipt to ", "."),
            ("You can also write to ", " anytime."),
        ]),
        "PHONE" => *r.pick(&[("Call me on ", " after 6pm."), ("My number is ", ".")]),
        "UPI" => *r.pick(&[("I paid via UPI to ", " yesterday."), ("UPI ID: ", ".")]),
        _ => *r.pick(&[
            ("Login attempt from ", " was blocked."),
            ("Server ", " is not responding."),
        ]),
    };
    d.s(pre);
    d.pii(kind, &v);
    d.s(post);
}

fn body(r: &mut Rng, d: &mut Doc, density: f64) {
    for _ in 0..r.range(3, 8) {
        let roll = r.below(1000) as f64 / 1000.0;
        if roll < density {
            pii_sentence(r, d);
        } else if roll < density + (1.0 - density) / 3.0 {
            let t = distractor(r);
            d.s(&t);
        } else {
            d.s(r.pick(PROSE));
        }
        d.s(" ");
    }
}

fn name(r: &mut Rng) -> String {
    format!("{} {}", r.pick(FIRST), r.pick(LAST))
}

fn email_doc(r: &mut Rng, d: &mut Doc, density: f64) {
    d.s("From: ");
    let e = email(r);
    d.pii("EMAIL", &e);
    d.s("\nTo: ");
    d.pii("EMAIL", "support@example.com");
    let date = format!(
        "\nDate: 2026-12-{:02}T{:02}:{:02}:{:02}Z\nSubject: Re: account issue\n\nHi team,\n\n",
        r.range(1, 28),
        r.below(24),
        r.below(60),
        r.below(60)
    );
    d.s(&date);
    body(r, d, density);
    let n = name(r);
    d.s(&format!("\n\nRegards,\n{n}\n\n---\n"));
}

fn ticket_doc(r: &mut Rng, d: &mut Doc, density: f64) {
    let t = format!(
        "Ticket #{}{}: payment failed\nCustomer: {}\nPriority: High\nCity: {}\n",
        r.range(1, 5),
        String::from_utf8(r.digits(6)).unwrap(),
        name(r),
        r.pick(CITIES)
    );
    d.s(&t);
    body(r, d, density);
    d.s("\nStatus: open\n\n---\n");
}

fn csv_doc(r: &mut Rng, d: &mut Doc, density: f64) {
    d.s("id,name,email,phone,card,upi,city,amount,created_at\n");
    for _ in 0..r.range(5, 15) {
        let row_id = format!("{},{},", r.range(10_000, 99_999), name(r));
        d.s(&row_id);
        for kind in ["EMAIL", "PHONE", "CARD", "UPI"] {
            if r.chance(density.max(0.05) * 2.0) {
                let v = value(r, kind);
                d.pii(kind, &v);
            } else {
                d.s("N/A");
            }
            d.s(",");
        }
        let tail = format!(
            "{},{}.{:02},2026-12-{:02} {:02}:{:02}\n",
            r.pick(CITIES),
            r.range(10, 99_999),
            r.below(100),
            r.range(1, 28),
            r.below(24),
            r.below(60)
        );
        d.s(&tail);
    }
    d.s("\n---\n");
}

/// Generate about `target_bytes` of mixed emails, support tickets and CSV
/// with known PII. `density` (0..1) is the share of body sentences that carry
/// a PII value; most of the rest are look-alikes and plain prose.
pub fn generate(target_bytes: usize, density: f64, seed: u64) -> Doc {
    generate_with(target_bytes, density, seed, false)
}

/// Like [`generate`]; with `hard`, half of the PII uses formats the detectors
/// do not support (dotted cards, `(415) 555-0100`, `name [at] example [dot] com`,
/// lower-case PAN/IBAN, ...). Those are still labelled as PII.
pub fn generate_with(target_bytes: usize, density: f64, seed: u64, hard: bool) -> Doc {
    let mut r = Rng::new(seed);
    r.1 = hard;
    let mut d = Doc::default();
    while d.text.len() < target_bytes {
        match r.below(3) {
            0 => email_doc(&mut r, &mut d, density),
            1 => ticket_doc(&mut r, &mut d, density),
            _ => csv_doc(&mut r, &mut d, density),
        }
    }
    // Trim to size on a label-safe boundary (a newline before the target).
    if d.text.len() > target_bytes {
        let cut = d.text[..target_bytes]
            .rfind('\n')
            .map(|i| i + 1)
            .unwrap_or(target_bytes);
        d.text.truncate(cut);
        d.labels.retain(|l| l.end <= cut);
    }
    d
}

/// The sizes used by every benchmark, as (name, bytes).
pub const SIZES: [(&str, usize); 4] = [
    ("1kb", 1 << 10),
    ("100kb", 100 << 10),
    ("1mb", 1 << 20),
    ("10mb", 10 << 20),
];

/// Seed and density used for the published benchmark corpus.
pub const BENCH_SEED: u64 = 0x5EED_2026;
pub const BENCH_DENSITY: f64 = 0.3;
/// A different seed for the accuracy corpus so it is not the data we tuned on.
pub const ACCURACY_SEED: u64 = 0xACC0_2026;

// ------------------------------------------------------------ scoring

#[derive(Debug, Default, Clone, Copy, Serialize)]
pub struct Score {
    pub tp: usize,
    pub fp: usize,
    #[serde(rename = "fn")]
    pub fn_: usize,
    /// Labels overlapped by any prediction (of any kind): at least partly redacted.
    pub covered: usize,
}

impl Score {
    pub fn precision(&self) -> f64 {
        if self.tp + self.fp == 0 {
            1.0
        } else {
            self.tp as f64 / (self.tp + self.fp) as f64
        }
    }
    pub fn covered_recall(&self) -> f64 {
        if self.tp + self.fn_ == 0 {
            1.0
        } else {
            self.covered as f64 / (self.tp + self.fn_) as f64
        }
    }
    pub fn recall(&self) -> f64 {
        if self.tp + self.fn_ == 0 {
            1.0
        } else {
            self.tp as f64 / (self.tp + self.fn_) as f64
        }
    }
}

/// Exact-span scoring: a prediction counts only if kind, start and end all match.
pub fn score(labels: &[Label], predicted: &[Label]) -> Vec<(String, Score)> {
    use std::collections::HashSet;
    let gold: HashSet<(&str, usize, usize)> = labels
        .iter()
        .map(|l| (l.kind.as_str(), l.start, l.end))
        .collect();
    let pred: HashSet<(&str, usize, usize)> = predicted
        .iter()
        .map(|l| (l.kind.as_str(), l.start, l.end))
        .collect();
    // (start, end) of predictions, sorted by end, for overlap queries
    let mut sorted: Vec<(usize, usize)> = predicted.iter().map(|p| (p.start, p.end)).collect();
    sorted.sort_by_key(|p| p.1);
    KINDS
        .iter()
        .map(|&k| {
            let mut s = Score::default();
            for p in pred.iter().filter(|p| p.0 == k) {
                if gold.contains(p) {
                    s.tp += 1
                } else {
                    s.fp += 1
                }
            }
            s.fn_ = gold
                .iter()
                .filter(|g| g.0 == k && !pred.contains(*g))
                .count();
            s.covered = labels
                .iter()
                .filter(|g| g.kind == k)
                .filter(|g| {
                    // predictions are few per label; sorted search keeps this linear-ish
                    let i = sorted.partition_point(|p| p.1 <= g.start);
                    i < sorted.len() && sorted[i].0 < g.end
                })
                .count();
            (k.to_string(), s)
        })
        .collect()
}
