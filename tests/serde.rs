// SPDX-License-Identifier: MIT OR Apache-2.0
//! R2: `Serialize` never contains the value. R3: a panic message from `unwrap`/`expect` on a `Secret`-holding
//! `Result` never contains it. Assertions are on BYTES. Each rule has a negative control that must trip the same check.
#![cfg(feature = "serde")]

use redactant::Secret;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};

const CANARY: &str = "CANARY-9f3a7c1e-do-not-print";

fn contains(h: &[u8], n: &str) -> bool {
    h.windows(n.len()).any(|w| w == n.as_bytes())
}

#[derive(Serialize)]
struct Holder {
    token: Secret<String>,
    maybe: Option<Secret<String>>,
    many: Vec<Secret<String>>,
    map: BTreeMap<&'static str, Secret<String>>,
}

fn holder() -> Holder {
    Holder {
        token: Secret::new(CANARY.into()),
        maybe: Some(Secret::new(CANARY.into())),
        many: vec![Secret::new(CANARY.into())],
        map: BTreeMap::from([("k", Secret::new(CANARY.into()))]),
    }
}

#[test]
fn serialize_writes_the_placeholder_bytes() {
    let s = Secret::new(CANARY.to_string());
    assert_eq!(serde_json::to_vec(&s).unwrap(), b"\"<redacted>\"");
}

#[test]
fn serialize_nested_never_leaks() {
    let h = holder();
    // Read every field so the structure is real, not dead code.
    assert_eq!(h.token.expose(), CANARY);
    assert_eq!(
        h.maybe.as_ref().map(|s| s.expose().len()),
        Some(CANARY.len())
    );
    assert_eq!(h.many.len() + h.map.len(), 2);
    let out = serde_json::to_vec(&h).unwrap();
    assert!(!contains(&out, CANARY));
    assert_eq!(
        out,
        br#"{"token":"<redacted>","maybe":"<redacted>","many":["<redacted>"],"map":{"k":"<redacted>"}}"#
    );
}

#[test]
fn deserialize_reads_the_value_into_a_secret() {
    #[derive(Deserialize)]
    struct Cfg {
        token: Secret<String>,
    }
    let c: Cfg = serde_json::from_str(&format!("{{\"token\":\"{CANARY}\"}}")).unwrap();
    assert_eq!(c.token.expose(), CANARY);
    assert_eq!(format!("{}", c.token).as_bytes(), b"<redacted>");
}

/// Built through a function so clippy does not flag the deliberate unwrap of a known `Err`.
fn fail<E>(e: E) -> Result<(), E> {
    std::hint::black_box(Err(e))
}

fn succeed<T>(v: T) -> Result<T, ()> {
    std::hint::black_box(Ok(v))
}

/// The panic message of `f`, as bytes.
fn panic_bytes(f: impl FnOnce()) -> Vec<u8> {
    // The panic hook is process-wide: serialise the swap so parallel tests cannot restore each other's hook.
    static HOOK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = HOOK.lock().unwrap_or_else(|e| e.into_inner());
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let r = catch_unwind(AssertUnwindSafe(f));
    std::panic::set_hook(prev);
    let payload = r.expect_err("the closure was supposed to panic");
    match payload.downcast::<String>() {
        Ok(s) => s.into_bytes(),
        Err(p) => p
            .downcast::<&str>()
            .expect("string payload")
            .as_bytes()
            .to_vec(),
    }
}

#[test]
fn unwrap_and_expect_panics_never_leak() {
    let unwrap = panic_bytes(|| {
        let r: Result<(), Secret<String>> = fail(Secret::new(CANARY.into()));
        r.unwrap();
    });
    let expect = panic_bytes(|| {
        let r: Result<(), Secret<String>> = fail(Secret::new(CANARY.into()));
        r.expect("loading config");
    });
    let unwrap_err = panic_bytes(|| {
        let r: Result<Secret<String>, ()> = succeed(Secret::new(CANARY.into()));
        r.unwrap_err();
    });
    for out in [&unwrap, &expect, &unwrap_err] {
        assert!(!contains(out, CANARY));
    }
    assert_eq!(
        unwrap,
        b"called `Result::unwrap()` on an `Err` value: Secret(<redacted>)"
    );
}

#[test]
fn deserialization_errors_never_include_the_input_value() {
    #[derive(Deserialize)]
    #[allow(dead_code)]
    struct Cfg {
        s: Option<Secret<String>>,
        b: Option<Secret<Vec<u8>>>,
        many: Option<Vec<Secret<String>>>,
    }
    let cases = [
        format!(r#"{{"b":"{CANARY}"}}"#),
        format!(r#"{{"b":[1,"{CANARY}"]}}"#),
        format!(r#"{{"s":["{CANARY}"]}}"#),
        r#"{"s":987654321}"#.to_string(),
        r#"{"many":["ok",987654321]}"#.to_string(),
    ];
    for json in cases {
        let err = serde_json::from_str::<Cfg>(&json)
            .err()
            .expect("wrong shape must fail");
        for msg in [err.to_string(), format!("{err:?}")] {
            assert!(!contains(msg.as_bytes(), CANARY), "{json}");
            assert!(!contains(msg.as_bytes(), "987654321"), "{json}");
            assert!(msg.contains("could not read a secret value"), "{msg}");
        }
    }
    // Control: a plain field's error does include the input, so the checks above can fail.
    let plain = serde_json::from_str::<Vec<u8>>(&format!("\"{CANARY}\"")).unwrap_err();
    assert!(contains(plain.to_string().as_bytes(), CANARY));
    assert!(contains(format!("{plain:?}").as_bytes(), CANARY));
}

#[test]
fn unreadable_input_gives_the_same_fixed_text() {
    struct FailingReader;
    impl std::io::Read for FailingReader {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("reader failed"))
        }
    }
    let truncated =
        serde_json::from_str::<Secret<String>>("\"abc").expect_err("truncated input must fail");
    let io = serde_json::from_reader::<_, Secret<String>>(FailingReader)
        .expect_err("a failing reader must fail");
    for err in [truncated, io] {
        let msg = err.to_string();
        assert!(
            msg.contains("unreadable, incomplete or not this type"),
            "{msg}"
        );
    }
}

// ---- negative controls ----

#[derive(Serialize)]
struct LeakyHolder {
    token: String,
}

struct LeakyErr(String);

impl std::fmt::Debug for LeakyErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "LeakyErr({})", self.0)
    }
}

#[test]
fn control_leaky_serialize_is_caught() {
    let out = serde_json::to_vec(&LeakyHolder {
        token: CANARY.into(),
    })
    .unwrap();
    assert!(contains(&out, CANARY));
    // The real check passes on the real type, so the difference is the mutation.
    assert!(!contains(&serde_json::to_vec(&holder()).unwrap(), CANARY));
}

#[test]
fn control_leaky_panic_is_caught() {
    let out = panic_bytes(|| {
        let r: Result<(), LeakyErr> = fail(LeakyErr(CANARY.into()));
        r.unwrap();
    });
    assert!(contains(&out, CANARY));
}

// ---- the round-trip trap (found by the s8 fresh-reader trial, 2026-11-09) ----

#[test]
fn deserializing_the_placeholder_is_a_named_error_not_a_silent_secret() {
    #[derive(Deserialize, Serialize)]
    struct Cfg {
        token: Secret<String>,
    }
    let original: Cfg = serde_json::from_str(&format!("{{\"token\":\"{CANARY}\"}}")).unwrap();
    let written = serde_json::to_string(&original).unwrap();
    assert_eq!(written.as_bytes(), br#"{"token":"<redacted>"}"#);
    // Reading it back must fail, with a message that says what happened.
    let err = serde_json::from_str::<Cfg>(&written)
        .err()
        .expect("round trip must fail");
    let msg = err.to_string();
    assert!(
        msg.starts_with("the value is the redaction placeholder `<redacted>`"),
        "{msg}"
    );
    assert!(msg.contains("Supply the real value"));
    assert!(!contains(msg.as_bytes(), CANARY));
}

#[test]
fn near_misses_of_the_placeholder_are_ordinary_values() {
    for text in ["<redacted>x", "redacted", "<REDACTED>", " <redacted>"] {
        let s: Secret<String> = serde_json::from_str(&format!("\"{text}\"")).unwrap();
        assert_eq!(s.expose().as_bytes(), text.as_bytes());
    }
}

#[test]
fn control_without_the_guard_the_round_trip_would_be_silent() {
    // What the old Deserialize did: a plain String reads the placeholder back happily. The guard closes this.
    let plain: String = serde_json::from_str("\"<redacted>\"").unwrap();
    assert_eq!(plain.as_bytes(), b"<redacted>");
    assert!(serde_json::from_str::<Secret<String>>("\"<redacted>\"").is_err());
}

#[test]
fn the_readme_serde_section_names_the_manifests_major_versions() {
    let readme = include_str!("../README.md");
    let start = readme.find("## serde (opt in)").expect("serde section");
    let rest = &readme[start + 2..];
    let section = &rest[..rest.find("\n## ").unwrap_or(rest.len())];
    let manifest = include_str!("../Cargo.toml");
    for name in ["serde", "serde_json"] {
        // The first requirement that starts with a digit: a `[features]` entry of the same name does not.
        let version = manifest
            .lines()
            .filter(|l| l.starts_with(&format!("{name} = ")))
            .filter_map(|l| l.split('"').nth(1))
            .find(|v| v.starts_with(|c: char| c.is_ascii_digit()))
            .expect("dependency line");
        let major = version.split('.').next().expect("major");
        let short = format!("`{name} = \"{major}\"`");
        let long = format!("`{name} = {{ version = \"{major}\"");
        assert!(
            section.contains(&short) || section.contains(&long),
            "{name}"
        );
    }
}

#[test]
fn a_byte_secret_reads_from_a_json_array_of_numbers() {
    let s: Secret<Vec<u8>> = serde_json::from_str("[115,51,99,114]").unwrap();
    assert_eq!(s.expose().as_slice(), b"s3cr");
}
