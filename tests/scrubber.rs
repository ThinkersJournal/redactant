// SPDX-License-Identifier: MIT OR Apache-2.0
//! R4: the scrubber removes the value from a message, an error `source()` chain and a `Debug` of a wrapped error.
//! Assertions are on BYTES. Each rule has negative controls (naive scrubbers that miss) that must trip the same check.

use redactant::{RegisterError, Scrubber, Secret};
use std::error::Error;
use std::fmt;

const CANARY: &str = "CANARY-9f3a7c1e-do-not-print";

fn contains(h: &str, n: &str) -> bool {
    h.as_bytes().windows(n.len()).any(|w| w == n.as_bytes())
}

fn scrubber() -> Scrubber {
    let mut s = Scrubber::new();
    s.register(&Secret::new(CANARY.to_string())).unwrap();
    s
}

#[derive(Debug)]
struct Inner(String);
impl fmt::Display for Inner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "bad token {}", self.0)
    }
}
impl Error for Inner {}

#[derive(Debug)]
struct Outer(Inner);
impl fmt::Display for Outer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("connect failed")
    }
}
impl Error for Outer {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.0)
    }
}

#[test]
fn message_is_cleaned_bytewise() {
    let out = scrubber().clean(&format!("connect failed for {CANARY} (twice: {CANARY})"));
    assert_eq!(
        out.as_bytes(),
        b"connect failed for <redacted> (twice: <redacted>)"
    );
}

#[test]
fn source_chain_is_cleaned() {
    let e = Outer(Inner(CANARY.into()));
    let out = scrubber().clean_error(&e);
    assert!(!contains(&out, CANARY));
    assert_eq!(out.as_bytes(), b"connect failed: bad token <redacted>");
}

#[test]
fn debug_of_wrapped_error_is_cleaned() {
    let e = Outer(Inner(CANARY.into()));
    let out = scrubber().clean_debug(&e);
    assert!(!contains(&out, CANARY));
    assert!(contains(&out, "<redacted>"));
}

#[test]
fn clean_debug_cleans_the_one_line_rendering_not_the_pretty_one() {
    let e = Outer(Inner(CANARY.into()));
    let sc = scrubber();
    let one_line = format!("{e:?}");
    let pretty = format!("{e:#?}");
    // Control: the two renderings differ, so the assertions below tell them apart.
    assert_ne!(one_line, pretty);
    assert!(pretty.contains('\n') && !one_line.contains('\n'));
    assert_eq!(sc.clean_debug(&e), sc.clean(&one_line));
    assert_ne!(sc.clean_debug(&e), sc.clean(&pretty));
}

#[test]
fn longest_secret_wins_when_one_contains_another() {
    let mut s = Scrubber::new();
    s.register(&Secret::new("hunter2".to_string())).unwrap();
    s.register(&Secret::new("hunter2-extended".to_string()))
        .unwrap();
    assert_eq!(
        s.clean("x hunter2-extended y").as_bytes(),
        b"x <redacted> y"
    );
}

#[test]
fn multibyte_text_survives() {
    let s = scrubber();
    assert_eq!(s.clean("héllo ✓ ").as_bytes(), "héllo ✓ ".as_bytes());
}

#[test]
fn clean_or_drop_matches_configurant_bytes() {
    let s = scrubber();
    assert_eq!(
        s.clean_or_drop(&format!("x {CANARY}")).as_bytes(),
        b"<redacted>: the message quoted a secret value"
    );
    assert_eq!(s.clean_or_drop("fine").as_bytes(), b"fine");
}

#[test]
fn short_and_empty_secrets_are_refused_with_a_named_error() {
    let mut s = Scrubber::new();
    let e = s.register(&Secret::new("abc".to_string())).unwrap_err();
    assert_eq!(e, RegisterError::TooShort { len: 3 });
    assert_eq!(
        e.to_string(),
        "this secret is 3 bytes; the scrubber needs at least 4 so it does not blank ordinary words"
    );
    assert_eq!(
        s.register(&Secret::new(String::new())).unwrap_err(),
        RegisterError::Empty
    );
    assert!(s.register(&Secret::new("abcd".to_string())).is_ok());
}

#[test]
fn a_refusal_keeps_what_was_registered_before_it() {
    let mut s = scrubber();
    assert!(s.register(&Secret::new("abc".to_string())).is_err());
    assert_eq!(s.len(), 1);
    assert_eq!(s.clean(CANARY).as_bytes(), b"<redacted>");
}

#[test]
fn byte_secrets_are_accepted_and_non_utf8_is_refused_by_name() {
    let mut s = Scrubber::new();
    s.register(&Secret::new(CANARY.as_bytes().to_vec()))
        .unwrap();
    assert_eq!(s.clean(&format!("x {CANARY}")).as_bytes(), b"x <redacted>");
    let e = s
        .register(&Secret::new(vec![0xff, 0xfe, 0xfd, 0xfc, 0xfb]))
        .unwrap_err();
    assert_eq!(e, RegisterError::NotUtf8);
    assert_eq!(
        e.to_string(),
        "this secret is not valid UTF-8; the scrubber cleans text, so it cannot find it and it was not registered"
    );
}

#[test]
fn scrubber_debug_does_not_leak() {
    assert_eq!(
        format!("{:?}", scrubber()).as_bytes(),
        b"Scrubber(1 secrets)"
    );
}

/// A `Debug` rendering escapes `"`, `\\` and control characters; a registered secret is found in that form too.
#[test]
fn a_secret_is_found_in_its_debug_escaped_form() {
    let value = "pa\"ss\\word\n-9f3a";
    let mut s = Scrubber::new();
    s.register(&Secret::new(value.to_string())).unwrap();
    assert_eq!(s.len(), 1);
    let rendered = format!("{:?}", Inner(value.to_string()));
    // Control: the raw value is not in the rendering, only its escaped form.
    assert!(!contains(&rendered, value) && contains(&rendered, "pa\\\"ss"));
    assert_eq!(
        s.clean_debug(&Inner(value.to_string())),
        r#"Inner("<redacted>")"#
    );
    assert!(s.appears_in(&rendered));
    assert_eq!(
        s.clean_or_drop(&rendered),
        "<redacted>: the message quoted a secret value"
    );
    let e = Outer(Inner(format!("{value:?}")));
    assert_eq!(
        s.clean_error(&e),
        r#"connect failed: bad token "<redacted>""#
    );
    assert_eq!(s.clean(value), "<redacted>");
}

// ---- negative controls ----

#[test]
fn control_ignoring_source_chain_leaks() {
    // Mutation: clean only the top-level message and ignore `source()`.
    let e = Outer(Inner(CANARY.into()));
    let naive = scrubber().clean(&e.to_string());
    // The mutation applied: it differs from the real output.
    assert_ne!(naive, scrubber().clean_error(&e));
    // The chain really holds the canary, so a scrubber that skipped it would leak.
    let full = format!("{}: {}", e, e.source().unwrap());
    assert!(contains(&full, CANARY));
    assert!(!contains(&scrubber().clean_error(&e), CANARY));
}

#[test]
fn control_shortest_first_leaks_a_tail() {
    // Mutation: replace the shorter secret first. The longer one is then split and its tail leaks.
    let text = "x hunter2-extended y";
    let mutated = text
        .replace("hunter2", "<redacted>")
        .replace("hunter2-extended", "<redacted>");
    assert!(contains(&mutated, "-extended"));
    let mut real = Scrubber::new();
    real.register(&Secret::new("hunter2".to_string())).unwrap();
    real.register(&Secret::new("hunter2-extended".to_string()))
        .unwrap();
    let real = real.clean(text);
    assert!(!contains(&real, "-extended"));
}

#[test]
fn control_transformed_secret_is_not_found_and_says_so() {
    // The documented limit: a transformed secret passes through. This pins the limit so it cannot change silently.
    let encoded = CANARY.replace('-', "%2D");
    assert_eq!(scrubber().clean(&encoded), encoded);
    // The other transformations the README names: base64, truncation and a split across lines.
    let base64 = "Q0FOQVJZLTlmM2E3YzFlLWRvLW5vdC1wcmludA==";
    let truncated = &CANARY[..CANARY.len() - 1];
    let split = format!("{}\n{}", &CANARY[..4], &CANARY[4..]);
    for text in [base64, truncated, &split] {
        assert_eq!(scrubber().clean(text), text);
    }
}

#[test]
fn control_and_non_printable_characters_are_found_when_escaped() {
    for value in ["fake\u{1}placeholder", "fake\u{200b}placeholder"] {
        let quoted = format!("{value:?}");
        assert!(!quoted.contains(value), "the escaped form must differ");
        let mut s = Scrubber::new();
        s.register(&Secret::new(value.to_string())).unwrap();
        assert!(s.appears_in(&quoted));
        assert_eq!(s.clean(&quoted), "\"<redacted>\"");
    }
}

#[test]
fn the_longest_match_wins_between_an_escaped_and_a_plain_form() {
    // The escaped form of the first value starts with the whole of the second.
    let quoted_value = "fake-value\ntail";
    let plain_value = r"fake-value\n";
    for order in [[quoted_value, plain_value], [plain_value, quoted_value]] {
        let mut s = Scrubber::new();
        for v in order {
            s.register(&Secret::new(v.to_string())).unwrap();
        }
        assert_eq!(s.clean(r"x fake-value\ntail y"), "x <redacted> y");
    }
}

#[test]
fn register_error_has_exactly_the_three_documented_variants() {
    // No wildcard arm: a fourth variant stops this file compiling.
    fn name(e: RegisterError) -> &'static str {
        match e {
            RegisterError::Empty => "Empty",
            RegisterError::TooShort { .. } => "TooShort",
            RegisterError::NotUtf8 => "NotUtf8",
        }
    }
    let all = [
        RegisterError::Empty,
        RegisterError::TooShort { len: 1 },
        RegisterError::NotUtf8,
    ];
    assert_eq!(all.map(name), ["Empty", "TooShort", "NotUtf8"]);
}

#[test]
fn a_refused_secret_is_not_scrubbed() {
    let mut s = scrubber();
    assert!(s.register(&Secret::new("abc".to_string())).is_err());
    assert_eq!(s.clean("quoted abc here"), "quoted abc here");
    assert!(!s.appears_in("abc"));
}

#[test]
fn a_callers_own_byte_type_can_be_registered() {
    struct Token([u8; 8]);
    impl zeroize::Zeroize for Token {
        fn zeroize(&mut self) {
            self.0.zeroize();
        }
    }
    impl AsRef<[u8]> for Token {
        fn as_ref(&self) -> &[u8] {
            &self.0
        }
    }
    let mut s = Scrubber::new();
    s.register(&Secret::new(Token(*b"tok-9f3a"))).unwrap();
    assert_eq!(s.clean("x tok-9f3a y"), "x <redacted> y");
}

#[test]
fn both_refusal_errors_work_with_the_question_mark() {
    fn register() -> Result<(), Box<dyn Error>> {
        Scrubber::new().register(&Secret::new("abc".to_string()))?;
        Ok(())
    }
    fn key() -> Result<(), Box<dyn Error>> {
        redactant::FingerprintKey::new(b"short")?;
        Ok(())
    }
    assert!(register().is_err());
    assert!(key().is_err());
}

#[test]
fn a_scrubbers_debug_prints_only_the_count() {
    assert_eq!(format!("{:?}", scrubber()), "Scrubber(1 secrets)");
    assert_eq!(format!("{:?}", Scrubber::new()), "Scrubber(0 secrets)");
}
