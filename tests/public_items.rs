// SPDX-License-Identifier: MIT OR Apache-2.0
//! One test for each public item no other test named (docs/PUBLIC-ITEMS.md).

use redactant::{
    Context, Disposition, Fingerprint, FingerprintKey, KeyError, MIN_KEY_LEN, MIN_SECRET_LEN,
    PLACEHOLDER, Redact, RedactedView, RegisterError, Scrubber, Secret, Segment, Sink,
};
use std::collections::{BTreeMap, HashSet};

/// A leaf that reports itself as withheld, at whatever path it is given.
struct Leaf;
impl Redact for Leaf {
    fn describe_at(&self, path: &[Segment<'_>], _: &Context<'_>, sink: &mut dyn Sink) {
        sink.field(path, Disposition::Redacted);
    }
}

/// Records the last segment of every path, by kind.
#[derive(Default)]
struct Kinds(Vec<String>);
impl Sink for Kinds {
    fn field(&mut self, path: &[Segment<'_>], _: Disposition<'_>) {
        self.0.push(match path.last() {
            Some(Segment::Field(n)) => format!("field {n}"),
            Some(Segment::Variant(n)) => format!("variant {n}"),
            Some(Segment::Index(i)) => format!("index {i}"),
            Some(Segment::Key(k)) => format!("key {k:?}"),
            _ => "none".to_string(),
        });
    }
}

fn kinds<T: Redact + ?Sized>(v: &T) -> Vec<String> {
    let mut s = Kinds::default();
    v.describe(&Context::without_key(), &mut s);
    s.0
}

#[test]
fn placeholder_is_the_text_every_redaction_prints() {
    assert_eq!(PLACEHOLDER, "<redacted>");
    assert_eq!(Secret::new(String::from("s3cr3t")).to_string(), PLACEHOLDER);
}

#[test]
fn min_secret_len_is_the_shortest_secret_registered() {
    assert_eq!(MIN_SECRET_LEN, 4);
    let mut s = Scrubber::new();
    let short = "x".repeat(MIN_SECRET_LEN - 1);
    assert_eq!(
        s.register(&Secret::new(short)),
        Err(RegisterError::TooShort {
            len: MIN_SECRET_LEN - 1
        })
    );
    assert_eq!(s.register(&Secret::new("x".repeat(MIN_SECRET_LEN))), Ok(()));
}

#[test]
fn min_key_len_is_the_shortest_key_accepted() {
    assert_eq!(MIN_KEY_LEN, 16);
    assert_eq!(
        FingerprintKey::new(&[7u8; MIN_KEY_LEN - 1]).err(),
        Some(KeyError {
            len: MIN_KEY_LEN - 1
        })
    );
    assert!(FingerprintKey::new(&[7u8; MIN_KEY_LEN]).is_ok());
}

#[test]
fn a_fingerprint_is_a_copyable_hashable_value_with_one_text() {
    let key = FingerprintKey::new(&[7u8; MIN_KEY_LEN]).unwrap();
    let a: Fingerprint = key.tag(b"one");
    let copy = a;
    assert_eq!(HashSet::from([a, copy, key.tag(b"one")]).len(), 1);
    assert_eq!(format!("{a:?}"), a.to_string());
}

#[test]
fn a_sequence_reports_index_segments() {
    assert_eq!(kinds(&vec![Leaf, Leaf]), ["index 0", "index 1"]);
}

#[test]
fn a_map_reports_key_segments() {
    let map = BTreeMap::from([(String::from("a"), Leaf)]);
    assert_eq!(kinds(&map), ["key \"a\""]);
}

#[cfg(feature = "derive")]
#[test]
fn a_derived_enum_reports_variant_segments() {
    #[derive(Redact)]
    enum Event {
        Logout,
    }
    assert_eq!(kinds(&Event::Logout), ["variant Logout"]);
}

#[test]
fn a_redacted_view_can_be_named_and_prints_the_same_either_way() {
    let list = vec![Leaf];
    let view: RedactedView<'_, 'static, Vec<Leaf>> = list.redacted();
    assert_eq!(view.to_string(), "[0]=<redacted>");
    assert_eq!(format!("{view:?}"), "[0]=<redacted>");
}

#[cfg(feature = "serde")]
#[test]
fn serde_sink_serialize_writes_a_flat_map() {
    let mut out = Vec::new();
    let mut json = serde_json::Serializer::new(&mut out);
    redactant::serde_sink::serialize(&vec![Leaf], &Context::without_key(), &mut json).unwrap();
    assert_eq!(out, br#"{"[0]":"<redacted>"}"#);
}

/// One field that asks for a fingerprint, so the view's context changes what is written.
#[cfg(feature = "serde")]
struct Tagged;
#[cfg(feature = "serde")]
impl Redact for Tagged {
    fn describe_at(&self, _: &[Segment<'_>], cx: &Context<'_>, sink: &mut dyn Sink) {
        sink.field(&[Segment::Field("tag")], cx.fingerprint(b"one"));
    }
}

#[cfg(feature = "serde")]
#[test]
fn a_serde_view_keeps_its_context() {
    use redactant::serde_sink::SerdeView;
    let key = FingerprintKey::new(&[7u8; MIN_KEY_LEN]).unwrap();
    let view: SerdeView<'_, '_, Tagged> = Tagged.serde_view(Context::with_key(&key));
    assert_eq!(
        serde_json::to_string(&view).unwrap(),
        format!(r#"{{"tag":"{}"}}"#, key.tag(b"one"))
    );
}
