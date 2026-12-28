// SPDX-License-Identifier: MIT OR Apache-2.0
//! Sentences in the item docs that no other test covers.
use redactant::{Redact, Scrubber, Secret};

#[test]
fn replaced_text_is_not_rescanned() {
    let mut s = Scrubber::new();
    s.register(&Secret::new("acte".to_string())).unwrap();
    // The placeholder itself contains "acte"; it is left alone.
    assert_eq!(s.clean("x acte y"), "x <redacted> y");
    // Control: the same text typed by the caller is matched.
    assert_eq!(s.clean("<redacted>"), "<red<redacted>d>");
}

#[test]
fn a_redacted_view_ignores_width_and_padding() {
    let v = vec![Secret::new("canary".to_string())];
    let view = v.redacted();
    assert_eq!(format!("{view:>60}"), format!("{view}"));
    assert_eq!(format!("{view:<60?}"), format!("{view:?}"));
}
