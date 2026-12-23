use pii_core::{PiiType, Session};

const INPUT: &str = "Hi, I'm Asha (asha@example.com, +91 98765 43210). \
Please refund card 4111 1111 1111 1111 and email asha@example.com again. \
Backup card 5555555555554444.";

#[test]
fn redact_replaces_values_with_placeholders() {
    let mut s = Session::new();
    let r = s.redact(INPUT);
    assert_eq!(
        r.text,
        "Hi, I'm Asha ([EMAIL_1], [PHONE_1]). Please refund card [CARD_1] and email [EMAIL_1] again. Backup card [CARD_2]."
    );
    assert_eq!(r.entities.len(), 5);
    assert_eq!(r.entities[0].kind, PiiType::Email);
    assert_eq!(
        &INPUT[r.entities[0].start..r.entities[0].end],
        "asha@example.com"
    );
    assert_eq!(r.entities[0].placeholder, "[EMAIL_1]");
}

#[test]
fn same_value_same_token_across_calls() {
    let mut s = Session::new();
    let a = s.redact("card 4111111111111111");
    let b = s.redact("again: 4111111111111111, new: 5555555555554444");
    assert_eq!(a.text, "card [CARD_1]");
    assert_eq!(b.text, "again: [CARD_1], new: [CARD_2]");
    assert_eq!(s.len(), 2);
}

#[test]
fn round_trip() {
    let mut s = Session::new();
    let r = s.redact(INPUT);
    assert_eq!(s.restore(&r.text), INPUT);
}

#[test]
fn restore_tolerates_mangled_tokens() {
    let mut s = Session::new();
    s.redact("4111111111111111 asha@example.com");
    for mangled in [
        "[CARD_1]",
        "CARD_1",
        "[card_1]",
        "[CARD 1]",
        "[CARD-1]",
        "[ CARD_1 ]",
        "[Card1]",
        "CARD_1]",
    ] {
        assert_eq!(
            s.restore(&format!("x {mangled} y")),
            "x 4111111111111111 y",
            "form {mangled}"
        );
    }
    assert_eq!(s.restore("Mail EMAIL_1."), "Mail asha@example.com.");
    assert_eq!(s.lookup("[card 1]"), Some("4111111111111111"));
}

#[test]
fn restore_leaves_unknown_and_lookalike_text_alone() {
    let mut s = Session::new();
    s.redact("4111111111111111");
    for text in [
        "[CARD_2]",
        "IP 1 is down",
        "DISCARD_1",
        "CARD_10",
        "[EMAIL_1]",
        "card 1",
    ] {
        assert_eq!(s.restore(text), text);
    }
}

#[test]
fn stream_restorer_handles_every_split_point() {
    let mut s = Session::new();
    let r = s.redact("card 4111111111111111 mail asha@example.com");
    let llm = "Charged [CARD_1]; receipt to [ email_1 ] and CARD_1 again.";
    let expected = s.restore(llm);
    assert_eq!(
        expected,
        "Charged 4111111111111111; receipt to asha@example.com and 4111111111111111 again."
    );
    let _ = r;
    // Split the stream at every pair of points into three chunks.
    let idx: Vec<usize> = (0..=llm.len())
        .filter(|&i| llm.is_char_boundary(i))
        .collect();
    for &i in &idx {
        for &j in idx.iter().filter(|&&j| j >= i) {
            let mut sr = s.stream_restorer();
            let mut out = String::new();
            out += &sr.push(&s, &llm[..i]);
            out += &sr.push(&s, &llm[i..j]);
            out += &sr.push(&s, &llm[j..]);
            out += &sr.finish(&s);
            assert_eq!(out, expected, "split at {i},{j}");
        }
    }
}

#[test]
fn stream_restorer_char_by_char_and_emits_early() {
    let mut s = Session::new();
    s.redact("4111111111111111");
    let llm = "Your card [CARD_1] is now blocked. A long tail of ordinary words follows here.";
    let mut sr = s.stream_restorer();
    let mut out = String::new();
    let mut emitted_before_end = false;
    for (i, ch) in llm.char_indices() {
        let piece = sr.push(&s, &ch.to_string());
        if !piece.is_empty() && i < llm.len() - 1 {
            emitted_before_end = true;
        }
        out += &piece;
    }
    out += &sr.finish(&s);
    assert_eq!(out, s.restore(llm));
    assert!(
        emitted_before_end,
        "restorer should not buffer the whole stream"
    );
}

#[test]
fn clear_forgets_everything() {
    let mut s = Session::new();
    s.redact("4111111111111111");
    s.clear();
    assert!(s.is_empty());
    assert_eq!(s.restore("[CARD_1]"), "[CARD_1]");
    assert_eq!(s.redact("5555555555554444").text, "[CARD_1]");
}

#[test]
fn debug_does_not_print_values() {
    let mut s = Session::new();
    s.redact("4111111111111111");
    assert!(!format!("{s:?}").contains("4111"));
}
