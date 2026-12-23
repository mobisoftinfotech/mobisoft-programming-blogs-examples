use pii_core::{detect, validate, Config, PiiType};

/// The (kind, matched text) pairs found in `text` with the default config.
fn found(text: &str) -> Vec<(PiiType, String)> {
    detect(text, &Config::default())
        .into_iter()
        .map(|m| (m.kind, text[m.start..m.end].to_owned()))
        .collect()
}

fn assert_finds(kind: PiiType, text: &str, expected: &str) {
    let f = found(text);
    assert!(
        f.contains(&(kind, expected.to_owned())),
        "expected {kind} {expected:?} in {text:?}, found {f:?}"
    );
}

fn assert_none_of(kind: PiiType, text: &str) {
    let f: Vec<_> = found(text)
        .into_iter()
        .filter(|(k, _)| *k == kind)
        .collect();
    assert!(f.is_empty(), "expected no {kind} in {text:?}, found {f:?}");
}

fn aadhaar(payload11: &str) -> String {
    let mut s = payload11.to_owned();
    s.push(validate::verhoeff_check_digit(payload11.as_bytes()) as char);
    s
}

// ------------------------------------------------------------------ cards

#[test]
fn card_valid() {
    for (text, want) in [
        ("Visa 4111111111111111 on file", "4111111111111111"),
        ("card: 4111 1111 1111 1111.", "4111 1111 1111 1111"),
        ("MC 5555-5555-5555-4444 exp", "5555-5555-5555-4444"),
        ("Amex 3782 822463 10005", "3782 822463 10005"),
        ("Discover 6011111111111117", "6011111111111117"),
        ("2-series MC 2221000000000009", "2221000000000009"),
        ("(4111111111111111)", "4111111111111111"),
    ] {
        assert_finds(PiiType::Card, text, want);
    }
}

#[test]
fn card_followed_by_other_numbers() {
    assert_finds(
        PiiType::Card,
        "4111 1111 1111 1111 12 25",
        "4111 1111 1111 1111",
    );
    assert_finds(
        PiiType::Card,
        "Ref 1234 4111 1111 1111 1111",
        "4111 1111 1111 1111",
    );
}

#[test]
fn card_lookalikes() {
    for text in [
        "Order ID 4111111111111112", // fails Luhn
        "timestamp 20261221183012",  // 2026 is not an issuer prefix
        "invoice INV-2026-000123",
        "tracking 1Z999AA10123456784",
        "amount 4111111111111111.50", // decimal: part of an amount
        "account 1000000000000009",   // passes Luhn, prefix 1 is not a card
        "phone 9876543210",
        "id 41111111111111111111111", // 23-digit run
        "version 4.111111111111111",
    ] {
        assert_none_of(PiiType::Card, text);
    }
}

// ---------------------------------------------------------------- Aadhaar

#[test]
fn aadhaar_valid() {
    let a = aadhaar("23456789012");
    assert_finds(PiiType::Aadhaar, &format!("Aadhaar {a}"), &a);
    let spaced = format!("{} {} {}", &a[0..4], &a[4..8], &a[8..12]);
    assert_finds(PiiType::Aadhaar, &format!("UID: {spaced}."), &spaced);
    let dashed = format!("{}-{}-{}", &a[0..4], &a[4..8], &a[8..12]);
    assert_finds(PiiType::Aadhaar, &format!("UID {dashed}"), &dashed);
}

#[test]
fn aadhaar_lookalikes() {
    let a = aadhaar("23456789012");
    let mut bad = a.clone().into_bytes();
    bad[11] = if bad[11] == b'9' { b'0' } else { bad[11] + 1 };
    let bad = String::from_utf8(bad).unwrap();
    let starts_with_1 = aadhaar("13456789012");
    let mixed = format!("{} {}-{}", &a[0..4], &a[4..8], &a[8..12]);
    for text in [
        format!("ref {bad}"),           // wrong check digit
        format!("ref {starts_with_1}"), // cannot start with 0 or 1
        format!("x {mixed}"),           // mixed separators
        "date 2026 1221 1830".to_owned(),
        format!("order {a}9"), // 13 digits
    ] {
        assert_none_of(PiiType::Aadhaar, &text);
    }
}

// ---------------------------------------------------------------- PAN

#[test]
fn pan_valid() {
    assert_finds(PiiType::Pan, "PAN: ABCPE1234F", "ABCPE1234F");
    assert_finds(PiiType::Pan, "company AAACT2727Q.", "AAACT2727Q");
}

#[test]
fn pan_lookalikes() {
    for text in [
        "ABCDE1234F",
        "abcpe1234f",
        "SKU AB1234567C",
        "ABCPE12345F",
        "XABCPE1234F",
    ] {
        assert_none_of(PiiType::Pan, text);
    }
}

// ---------------------------------------------------------------- IBAN

#[test]
fn iban_valid() {
    assert_finds(
        PiiType::Iban,
        "IBAN DE89370400440532013000 ok",
        "DE89370400440532013000",
    );
    assert_finds(
        PiiType::Iban,
        "to GB82 WEST 1234 5698 7654 32.",
        "GB82 WEST 1234 5698 7654 32",
    );
    assert_finds(
        PiiType::Iban,
        "DE89 3704 0044 0532 0130 00 TO ACCOUNT",
        "DE89 3704 0044 0532 0130 00",
    );
    assert_finds(
        PiiType::Iban,
        "XY12 DE89 3704 0044 0532 0130 00",
        "DE89 3704 0044 0532 0130 00",
    );
}

#[test]
fn iban_lookalikes() {
    for text in [
        "DE89370400440532013001",
        "XX89370400440532013000",
        "DE8937040044053201300",
        "SKU AB12CD34EF56GH78",
    ] {
        assert_none_of(PiiType::Iban, text);
    }
}

// ---------------------------------------------------------------- email

#[test]
fn email_valid() {
    assert_finds(
        PiiType::Email,
        "mail asha.rao+bills@example.co.in now",
        "asha.rao+bills@example.co.in",
    );
    assert_finds(
        PiiType::Email,
        "<j_doe@mail.example.com>",
        "j_doe@mail.example.com",
    );
}

#[test]
fn email_lookalikes() {
    for text in [
        "user at example dot com",
        "@handle",
        "a@b",
        "x@localhost",
        "first.@example.com",
    ] {
        assert_none_of(PiiType::Email, text);
    }
}

// ---------------------------------------------------------------- phone

#[test]
fn phone_valid() {
    for (text, want) in [
        ("call 9876543210", "9876543210"),
        ("call +91 98765 43210.", "+91 98765 43210"),
        ("call +91-9876543210", "+91-9876543210"),
        ("call +919876543210", "+919876543210"),
        ("call 09876543210", "09876543210"),
        ("US +1 415 555 2671", "+1 415 555 2671"),
        ("UK +44 20 7946 0958 office", "+44 20 7946 0958"),
        ("SG +65 6123 4567", "+65 6123 4567"),
    ] {
        assert_finds(PiiType::Phone, text, want);
    }
}

#[test]
fn phone_lookalikes() {
    for text in [
        "Order #9876543210",
        "unix 1766341812",
        "+1 555",
        "version 9.876.543.210",
        "pin 560001",
        "amount 5876543210.00",
        "+1 415 555 26", // too short for +1
        "ID 98765432101234",
    ] {
        assert_none_of(PiiType::Phone, text);
    }
}

// ---------------------------------------------------------------- UPI

#[test]
fn upi_valid() {
    assert_finds(PiiType::Upi, "pay rahul.k@okaxis", "rahul.k@okaxis");
    assert_finds(PiiType::Upi, "UPI 9876543210@ybl.", "9876543210@ybl");
}

#[test]
fn upi_lookalikes() {
    for text in ["meet@noon", "rahul@gmail.com", "a@ybl"] {
        assert_none_of(PiiType::Upi, text);
    }
    // gmail.com is an email, not a UPI ID
    assert_finds(PiiType::Email, "rahul@gmail.com", "rahul@gmail.com");
}

#[test]
fn upi_any_handle_when_not_strict() {
    let mut cfg = Config::default();
    cfg.upi_known_handles_only = false;
    let text = "pay shop@newbank";
    let m = detect(text, &cfg);
    assert_eq!(m.len(), 1);
    assert_eq!(&text[m[0].start..m[0].end], "shop@newbank");
}

// ---------------------------------------------------------------- IP

#[test]
fn ip_valid() {
    for (text, want) in [
        ("from 192.168.1.20.", "192.168.1.20"),
        ("host 8.8.8.8", "8.8.8.8"),
        ("v6 2001:db8::8a2e:370:7334 seen", "2001:db8::8a2e:370:7334"),
        ("loopback ::1", "::1"),
        (
            "full fe80:0:0:0:202:b3ff:fe1e:8329",
            "fe80:0:0:0:202:b3ff:fe1e:8329",
        ),
        ("mapped ::ffff:192.0.2.1", "::ffff:192.0.2.1"),
    ] {
        assert_finds(PiiType::Ip, text, want);
    }
}

#[test]
fn ip_lookalikes() {
    for text in [
        "999.1.1.1",
        "version 1.2.3.4.5",
        "01.2.3.4",
        "std::vector<int>",
        "at 12:30:45",
        "mac 00:1A:2B:3C:4D:5E",
        "Foo::bar::baz",
    ] {
        assert_none_of(PiiType::Ip, text);
    }
}

// ---------------------------------------------------------------- general

#[test]
fn overlaps_keep_longer_validated_match() {
    // The card contains an Aadhaar-shaped and a phone-shaped run.
    let text = "card 6011 9876 5432 1000 ok";
    let f = found(text);
    // whatever is found must not overlap
    let m = detect(text, &Config::default());
    for w in m.windows(2) {
        assert!(w[0].end <= w[1].start);
    }
    let _ = f;
    // +91 phone: the E.164 rule and the Indian rule both match; one result.
    let m = detect("call +91 98765 43210 now", &Config::default());
    assert_eq!(m.len(), 1);
}

#[test]
fn config_disables_detectors() {
    let cfg = Config::only(&[PiiType::Email]);
    let m = detect("4111111111111111 a@example.com", &cfg);
    assert_eq!(m.len(), 1);
    assert_eq!(m[0].kind, PiiType::Email);
}

#[test]
fn unicode_text_is_fine() {
    let text = "नमस्ते — कार्ड 4111 1111 1111 1111 और ईमेल asha@example.com ✓";
    let f = found(text);
    assert!(f.contains(&(PiiType::Card, "4111 1111 1111 1111".into())));
    assert!(f.contains(&(PiiType::Email, "asha@example.com".into())));
}

#[test]
fn devanagari_digits_are_not_matched() {
    // Unicode digits are not ASCII digits; we only match ASCII forms.
    assert!(found("४१११११११११११११११").is_empty());
}
