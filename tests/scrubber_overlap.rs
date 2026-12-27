// SPDX-License-Identifier: MIT OR Apache-2.0
//! `clean` redacts the union of all matches, however they sit against or inside each other.

use redactant::{Scrubber, Secret};

fn scrubber(secrets: &[&str]) -> Scrubber {
    let mut s = Scrubber::new();
    for v in secrets {
        s.register(&Secret::new(v.to_string())).unwrap();
    }
    s
}

#[test]
fn control_separate_secrets() {
    let s = scrubber(&["AAAAbbbb", "CCCCdddd"]);
    assert_eq!(
        s.clean("x AAAAbbbb y CCCCdddd z"),
        "x <redacted> y <redacted> z"
    );
}

#[test]
fn partly_overlapping_secrets() {
    let s = scrubber(&["AAAAbbbb", "bbbbCCCC"]);
    assert_eq!(s.clean("x AAAAbbbbCCCC y"), "x <redacted> y");
}

#[test]
fn three_way_overlap() {
    let s = scrubber(&["AAAAbbbb", "bbbbCCCC", "CCCCdddd"]);
    assert_eq!(s.clean("x AAAAbbbbCCCCdddd y"), "x <redacted> y");
}

#[test]
fn secret_wholly_inside_another() {
    let s = scrubber(&["bbbb", "AAbbbbCC"]);
    assert_eq!(s.clean("x AAbbbbCC y"), "x <redacted> y");
}

#[test]
fn equal_secrets() {
    let s = scrubber(&["AAAAbbbb", "AAAAbbbb"]);
    assert_eq!(s.clean("x AAAAbbbb y"), "x <redacted> y");
}

#[test]
fn adjacent_touching_secrets() {
    let s = scrubber(&["AAAA", "BBBB"]);
    assert_eq!(s.clean("x AAAABBBB y"), "x <redacted> y");
}

#[test]
fn a_secret_overlapping_itself() {
    let s = scrubber(&["abab"]);
    assert_eq!(s.clean("x ababab y"), "x <redacted> y");
}

#[test]
fn overlap_with_multibyte_characters() {
    let s = scrubber(&["ééAA", "AAüü"]);
    assert_eq!(s.clean("x ééAAüü y"), "x <redacted> y");
}
