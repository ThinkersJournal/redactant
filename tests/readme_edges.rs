// SPDX-License-Identifier: MIT OR Apache-2.0
//! Edge cases the README states: struct defaults on wrapped secrets, empty nested values, `serde_view` shapes and
//! sharing a `Scrubber`.
#![cfg(all(feature = "derive", feature = "serde"))]

use redactant::{Context, Fingerprint, FingerprintKey, Redact, Scrubber, Secret};

#[derive(Redact)]
#[redact(default = "redact")]
struct Defaulted {
    many: Vec<Secret<String>>,
    maybe: Option<Secret<String>>,
}

#[derive(Redact)]
struct Inner {
    #[redact(keep)]
    a: u8,
}

#[derive(Redact)]
struct Edges {
    #[redact(nested)]
    list: Vec<Inner>,
    #[redact(nested)]
    map: std::collections::BTreeMap<u8, Inner>,
    #[redact(nested)]
    none: Option<Inner>,
    #[redact(keep)]
    kept: Option<u8>,
    #[redact(fingerprint)]
    fp: String,
    #[redact(nested)]
    stored: Fingerprint,
}

fn key() -> FingerprintKey {
    FingerprintKey::new(b"0123456789abcdef").unwrap()
}

fn edges() -> Edges {
    Edges {
        list: vec![],
        map: Default::default(),
        none: None,
        kept: None,
        fp: "v".into(),
        stored: Secret::new(String::from("v")).fingerprint(&key()),
    }
}

#[test]
fn a_struct_default_covers_a_wrapped_secret() {
    let d = Defaulted {
        many: vec![Secret::new("a".into())],
        maybe: None,
    };
    assert_eq!(
        d.redacted().to_string(),
        "many=<redacted>, maybe=<redacted>"
    );
}

#[test]
fn empty_nested_values_print_nothing() {
    let tag = Secret::new(String::from("v")).fingerprint(&key());
    assert_eq!(
        edges().redacted().to_string(),
        format!("kept=None, fp=<redacted>, stored={tag}")
    );
}

#[test]
fn the_serde_view_shows_a_kept_none_as_null_and_tags_as_strings() {
    let k = key();
    let e = edges();
    let tag = e.stored.to_string();
    let without = serde_json::to_string(&e.serde_view(Context::without_key())).unwrap();
    assert_eq!(
        without,
        format!(r#"{{"kept":null,"fp":"<redacted>","stored":"{tag}"}}"#)
    );
    let with = serde_json::to_string(&e.serde_view(Context::with_key(&k))).unwrap();
    assert_eq!(
        with,
        format!(r#"{{"kept":null,"fp":"{tag}","stored":"{tag}"}}"#)
    );
}

#[test]
fn a_scrubber_can_be_shared_between_threads() {
    fn send_sync<T: Send + Sync>() {}
    send_sync::<Scrubber>();
}

#[derive(Redact)]
struct Keyed {
    #[redact(nested)]
    tokens: std::collections::BTreeMap<String, Secret<String>>,
}

#[test]
fn a_map_of_secrets_is_nested_and_shows_its_keys() {
    let k = Keyed {
        tokens: [("north".to_string(), Secret::new("v".to_string()))].into(),
    };
    assert_eq!(k.redacted().to_string(), r#"tokens["north"]=<redacted>"#);
}

#[test]
fn a_registered_scrubber_cleans_from_several_threads() {
    let mut s = Scrubber::new();
    s.register(&Secret::new("hunter2".to_string())).unwrap();
    let s = std::sync::Arc::new(s);
    let threads: Vec<_> = (0..2)
        .map(|_| {
            let s = s.clone();
            std::thread::spawn(move || s.clean("pw hunter2"))
        })
        .collect();
    for t in threads {
        assert_eq!(t.join().unwrap(), "pw <redacted>");
    }
}

#[derive(Redact)]
struct Hashed {
    #[redact(nested)]
    by_name: std::collections::HashMap<&'static str, Secret<String>>,
}

#[test]
fn hash_map_entries_print_sorted_by_key() {
    let h = Hashed {
        by_name: ["d", "b", "e", "a", "c"]
            .map(|k| (k, Secret::new("v".to_string())))
            .into(),
    };
    let expected = ["a", "b", "c", "d", "e"]
        .map(|k| format!(r#"by_name["{k}"]=<redacted>"#))
        .join(", ");
    assert_eq!(h.redacted().to_string(), expected);
}
