use pii_core::{detect, validate, Config, Session};
use proptest::prelude::*;

/// Matches anything that `restore` would treat as a placeholder. Inputs that
/// already contain one cannot round-trip exactly (a documented limitation).
fn has_token_like(s: &str) -> bool {
    let up = s.to_ascii_uppercase();
    [
        "CARD", "AADHAAR", "IBAN", "PAN", "EMAIL", "PHONE", "UPI", "IP",
    ]
    .iter()
    .any(|k| {
        up.contains(&format!("{k}_"))
            || up.contains(&format!("[{k}"))
            || up.contains(&format!("{k} "))
            || up.contains(&format!("{k}-"))
    })
}

fn card() -> impl Strategy<Value = String> {
    (
        prop::sample::select(vec!["4", "51", "55", "6011", "37"]),
        prop::collection::vec(0u8..10, 14),
    )
        .prop_map(|(prefix, rest)| {
            let len = if prefix == "37" { 15 } else { 16 };
            let mut d: Vec<u8> = prefix.bytes().collect();
            d.extend(rest.iter().map(|x| b'0' + x));
            d.truncate(len - 1);
            let c = validate::luhn_check_digit(&d);
            d.push(c);
            String::from_utf8(d).unwrap()
        })
}

fn aadhaar() -> impl Strategy<Value = String> {
    (2u8..10, prop::collection::vec(0u8..10, 10)).prop_map(|(first, rest)| {
        let mut d = vec![b'0' + first];
        d.extend(rest.iter().map(|x| b'0' + x));
        let c = validate::verhoeff_check_digit(&d);
        d.push(c);
        let s = String::from_utf8(d).unwrap();
        format!("{} {} {}", &s[0..4], &s[4..8], &s[8..12])
    })
}

fn pii() -> impl Strategy<Value = String> {
    prop_oneof![
        card(),
        aadhaar(),
        "[a-z]{3,8}\\.[a-z]{2,6}@example\\.(com|org|in)",
        "\\+91 [6-9][0-9]{4} [0-9]{5}",
        "[a-z]{3,8}@(okaxis|ybl|paytm)",
        "(10|172|192)\\.[1-9][0-9]?\\.[1-9][0-9]?\\.[1-9][0-9]?",
        "[A-Z]{3}P[A-Z][0-9]{4}[A-Z]",
        Just("DE89 3704 0044 0532 0130 00".to_owned()),
    ]
}

/// Filler text: words, punctuation and digit runs, no letters-digit mixes
/// that could fuse with neighbouring PII.
fn filler() -> impl Strategy<Value = String> {
    prop_oneof![
        "[a-z]{1,10}",
        "[,.;!?()]",
        "[0-9]{1,4}",
        "(é|ü|नमस्ते|日本|✓)"
    ]
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 2000, .. ProptestConfig::default() })]

    /// Arbitrary input never panics and always round-trips.
    #[test]
    fn arbitrary_input_round_trips(x in "\\PC{0,200}") {
        prop_assume!(!has_token_like(&x));
        let mut s = Session::new();
        let r = s.redact(&x);
        prop_assert_eq!(s.restore(&r.text), x);
    }

    /// Byte soup made of PII-ish characters: the worst case for the regexes.
    #[test]
    fn pii_alphabet_round_trips(x in "[0-9 +\\-.:@A-Za-z_\\[\\]]{0,300}") {
        prop_assume!(!has_token_like(&x));
        let mut s = Session::new();
        let r = s.redact(&x);
        let out = s.restore(&r.text);
        prop_assert_eq!(out, x);
    }

    /// Text with embedded valid PII: every value is removed, and it round-trips.
    #[test]
    fn embedded_pii_is_removed(parts in prop::collection::vec(prop_oneof![3 => filler(), 1 => pii()], 1..40)) {
        let x = parts.join(" ");
        prop_assume!(!has_token_like(&x));
        let mut s = Session::new();
        let r = s.redact(&x);
        prop_assert_eq!(s.restore(&r.text), x.clone());
        // Every inserted PII value must be gone from the redacted text.
        let mut rng_free = Session::new();
        for p in &parts {
            if rng_free.detect(p).iter().any(|m| m.start == 0 && m.end == p.len()) {
                prop_assert!(!r.text.contains(p.as_str()), "{} leaked in {}", p, r.text);
            }
        }
        let _ = &mut rng_free;
    }

    /// Detection output is sorted and non-overlapping on any input.
    #[test]
    fn matches_are_disjoint(x in "\\PC{0,300}") {
        let m = detect(&x, &Config::default());
        for w in m.windows(2) {
            prop_assert!(w[0].end <= w[1].start);
        }
        for mm in &m {
            prop_assert!(x.is_char_boundary(mm.start) && x.is_char_boundary(mm.end));
        }
    }

    /// Streaming restore equals one-shot restore for any chunking.
    #[test]
    fn streaming_equals_oneshot(parts in prop::collection::vec(prop_oneof![
            "[a-z ]{1,6}", Just("[CARD_1]".to_owned()), Just("EMAIL_1".to_owned()),
            Just("[ phone 1 ]".to_owned()), Just("[".to_owned()), Just("]".to_owned())], 0..30),
        cuts in prop::collection::vec(0usize..400, 0..10)) {
        let mut s = Session::new();
        s.redact("4111111111111111 asha@example.com +91 98765 43210");
        let text = parts.concat();
        let mut cuts: Vec<usize> = cuts.into_iter().map(|c| c % (text.len() + 1)).collect();
        cuts.sort();
        let mut sr = s.stream_restorer();
        let mut out = String::new();
        let mut last = 0;
        for c in cuts {
            out += &sr.push(&s, &text[last..c]);
            last = c;
        }
        out += &sr.push(&s, &text[last..]);
        out += &sr.finish(&s);
        prop_assert_eq!(out, s.restore(&text));
    }
}
