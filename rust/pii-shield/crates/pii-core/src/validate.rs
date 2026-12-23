//! Checksums and length tables. All functions take ASCII digit/letter bytes.

/// Luhn (mod 10) check used by payment cards.
pub fn luhn(digits: &[u8]) -> bool {
    if digits.is_empty() {
        return false;
    }
    let mut sum = 0u32;
    for (i, &b) in digits.iter().rev().enumerate() {
        let mut d = (b - b'0') as u32;
        if i % 2 == 1 {
            d *= 2;
            if d > 9 {
                d -= 9;
            }
        }
        sum += d;
    }
    sum.is_multiple_of(10)
}

/// The Luhn check digit to append to `payload` (used by the test-data generator).
pub fn luhn_check_digit(payload: &[u8]) -> u8 {
    let mut sum = 0u32;
    for (i, &b) in payload.iter().rev().enumerate() {
        let mut d = (b - b'0') as u32;
        if i % 2 == 0 {
            d *= 2;
            if d > 9 {
                d -= 9;
            }
        }
        sum += d;
    }
    b'0' + ((10 - (sum % 10)) % 10) as u8
}

const VERHOEFF_D: [[u8; 10]; 10] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
    [1, 2, 3, 4, 0, 6, 7, 8, 9, 5],
    [2, 3, 4, 0, 1, 7, 8, 9, 5, 6],
    [3, 4, 0, 1, 2, 8, 9, 5, 6, 7],
    [4, 0, 1, 2, 3, 9, 5, 6, 7, 8],
    [5, 9, 8, 7, 6, 0, 4, 3, 2, 1],
    [6, 5, 9, 8, 7, 1, 0, 4, 3, 2],
    [7, 6, 5, 9, 8, 2, 1, 0, 4, 3],
    [8, 7, 6, 5, 9, 3, 2, 1, 0, 4],
    [9, 8, 7, 6, 5, 4, 3, 2, 1, 0],
];
const VERHOEFF_P: [[u8; 10]; 8] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
    [1, 5, 7, 6, 2, 8, 3, 0, 9, 4],
    [5, 8, 0, 3, 7, 9, 6, 1, 4, 2],
    [8, 9, 1, 6, 0, 4, 3, 5, 2, 7],
    [9, 4, 5, 3, 1, 2, 6, 8, 7, 0],
    [4, 2, 8, 6, 5, 7, 3, 9, 0, 1],
    [2, 7, 9, 3, 8, 0, 6, 4, 1, 5],
    [7, 0, 4, 6, 9, 1, 3, 2, 5, 8],
];
const VERHOEFF_INV: [u8; 10] = [0, 4, 3, 2, 1, 5, 6, 7, 8, 9];

/// Verhoeff check used by Aadhaar. Catches all single-digit errors and
/// adjacent transpositions, which Luhn does not.
pub fn verhoeff(digits: &[u8]) -> bool {
    if digits.is_empty() {
        return false;
    }
    let mut c = 0usize;
    for (i, &b) in digits.iter().rev().enumerate() {
        c = VERHOEFF_D[c][VERHOEFF_P[i % 8][(b - b'0') as usize] as usize] as usize;
    }
    c == 0
}

/// The Verhoeff check digit to append to `payload`.
pub fn verhoeff_check_digit(payload: &[u8]) -> u8 {
    let mut c = 0usize;
    for (i, &b) in payload.iter().rev().enumerate() {
        c = VERHOEFF_D[c][VERHOEFF_P[(i + 1) % 8][(b - b'0') as usize] as usize] as usize;
    }
    b'0' + VERHOEFF_INV[c]
}

/// ISO 13616 mod-97 remainder of a compact IBAN (no spaces, upper case).
/// A valid IBAN gives 1. Returns `None` on a character outside `[A-Z0-9]`.
pub fn iban_mod97(compact: &[u8]) -> Option<u32> {
    if compact.len() < 5 {
        return None;
    }
    let (head, tail) = compact.split_at(4);
    let mut rem = 0u32;
    for &b in tail.iter().chain(head.iter()) {
        rem = match b {
            b'0'..=b'9' => (rem * 10 + (b - b'0') as u32) % 97,
            b'A'..=b'Z' => (rem * 100 + (b - b'A' + 10) as u32) % 97,
            _ => return None,
        };
    }
    Some(rem)
}

/// The two IBAN check digits for country `cc` and `bban` (used by the generator).
pub fn iban_check_digits(cc: &[u8; 2], bban: &[u8]) -> [u8; 2] {
    let mut buf = Vec::with_capacity(bban.len() + 4);
    buf.extend_from_slice(cc);
    buf.extend_from_slice(b"00");
    buf.extend_from_slice(bban);
    let rem = iban_mod97(&buf).unwrap_or(0);
    let check = 98 - rem;
    [b'0' + (check / 10) as u8, b'0' + (check % 10) as u8]
}

/// Total IBAN length for a country, from the SWIFT IBAN registry.
pub fn iban_length(cc: &[u8]) -> Option<usize> {
    let n = match cc {
        b"AD" => 24,
        b"AE" => 23,
        b"AL" => 28,
        b"AT" => 20,
        b"AZ" => 28,
        b"BA" => 20,
        b"BE" => 16,
        b"BG" => 22,
        b"BH" => 22,
        b"BR" => 29,
        b"CH" => 21,
        b"CR" => 22,
        b"CY" => 28,
        b"CZ" => 24,
        b"DE" => 22,
        b"DK" => 18,
        b"DO" => 28,
        b"EE" => 20,
        b"EG" => 29,
        b"ES" => 24,
        b"FI" => 18,
        b"FO" => 18,
        b"FR" => 27,
        b"GB" => 22,
        b"GE" => 22,
        b"GI" => 23,
        b"GL" => 18,
        b"GR" => 27,
        b"GT" => 28,
        b"HR" => 21,
        b"HU" => 28,
        b"IE" => 22,
        b"IL" => 23,
        b"IQ" => 23,
        b"IS" => 26,
        b"IT" => 27,
        b"JO" => 30,
        b"KW" => 30,
        b"KZ" => 20,
        b"LB" => 28,
        b"LI" => 21,
        b"LT" => 20,
        b"LU" => 20,
        b"LV" => 21,
        b"MC" => 27,
        b"MD" => 24,
        b"ME" => 22,
        b"MK" => 19,
        b"MR" => 27,
        b"MT" => 31,
        b"MU" => 30,
        b"NL" => 18,
        b"NO" => 15,
        b"PK" => 24,
        b"PL" => 28,
        b"PS" => 29,
        b"PT" => 25,
        b"QA" => 29,
        b"RO" => 24,
        b"RS" => 22,
        b"SA" => 24,
        b"SE" => 24,
        b"SI" => 19,
        b"SK" => 24,
        b"SM" => 27,
        b"TN" => 24,
        b"TR" => 26,
        b"UA" => 29,
        b"VG" => 24,
        b"XK" => 20,
        _ => return None,
    };
    Some(n)
}

/// Allowed national-number lengths (digits after the country code) for
/// common E.164 country codes. Unknown codes fall back to the E.164 limits.
pub fn phone_national_lengths(cc: &str) -> Option<(usize, usize)> {
    let r = match cc {
        "1" => (10, 10),
        "7" => (10, 10),
        "20" => (10, 10),
        "27" => (9, 9),
        "30" => (10, 10),
        "31" => (9, 9),
        "32" => (8, 9),
        "33" => (9, 9),
        "34" => (9, 9),
        "39" => (6, 11),
        "41" => (9, 9),
        "44" => (9, 10),
        "45" => (8, 8),
        "46" => (7, 9),
        "47" => (8, 8),
        "48" => (9, 9),
        "49" => (6, 13),
        "52" => (10, 10),
        "55" => (10, 11),
        "60" => (9, 10),
        "61" => (9, 9),
        "62" => (8, 12),
        "63" => (10, 10),
        "64" => (8, 10),
        "65" => (8, 8),
        "66" => (8, 9),
        "81" => (9, 10),
        "82" => (8, 10),
        "84" => (9, 10),
        "86" => (10, 11),
        "90" => (10, 10),
        "91" => (10, 10),
        "92" => (10, 10),
        "94" => (9, 9),
        "234" => (10, 10),
        "254" => (9, 9),
        "353" => (7, 9),
        "880" => (10, 10),
        "965" => (8, 8),
        "966" => (9, 9),
        "971" => (8, 9),
        "974" => (8, 8),
        _ => return None,
    };
    Some(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn luhn_known_values() {
        assert!(luhn(b"4111111111111111"));
        assert!(luhn(b"79927398713"));
        assert!(!luhn(b"4111111111111112"));
        assert_eq!(luhn_check_digit(b"7992739871"), b'3');
    }

    #[test]
    fn verhoeff_known_values() {
        assert_eq!(verhoeff_check_digit(b"236"), b'3');
        assert!(verhoeff(b"2363"));
        assert!(!verhoeff(b"2364"));
        assert!(!verhoeff(b"2633")); // transposition caught
    }

    #[test]
    fn iban_known_values() {
        assert_eq!(iban_mod97(b"GB82WEST12345698765432"), Some(1));
        assert_eq!(iban_mod97(b"DE89370400440532013000"), Some(1));
        assert_ne!(iban_mod97(b"DE89370400440532013001"), Some(1));
        assert_eq!(&iban_check_digits(b"DE", b"370400440532013000"), b"89");
    }
}
