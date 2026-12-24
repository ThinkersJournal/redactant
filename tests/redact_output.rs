// SPDX-License-Identifier: MIT OR Apache-2.0
//! The exact bytes of the redacted view and of the container impls. A check that only says "the secret is absent"
//! passes on empty output, so these state what must be present.

use redactant::{Context, Disposition, FingerprintKey, Redact, Scrubber, Secret, Segment, Sink};
use std::collections::BTreeMap;

fn secret() -> Secret<String> {
    Secret::new("CANARY-9f3a7c1e-do-not-print".to_string())
}

struct Record {
    one: Secret<String>,
    many: Vec<Secret<String>>,
    map: BTreeMap<String, Secret<String>>,
}

impl Redact for Record {
    fn describe_at(&self, path: &[Segment<'_>], cx: &Context<'_>, sink: &mut dyn Sink) {
        let mut p = path.to_vec();
        p.push(Segment::Field("in"));
        p.push(Segment::Field("one"));
        self.one.describe_at(&p, cx, sink);
        p.truncate(path.len());
        p.push(Segment::Field("many"));
        self.many.describe_at(&p, cx, sink);
        p.truncate(path.len());
        p.push(Segment::Field("map"));
        self.map.describe_at(&p, cx, sink);
    }
}

fn record() -> Record {
    Record {
        one: secret(),
        many: vec![secret(), secret()],
        map: BTreeMap::from([("k".to_string(), secret())]),
    }
}

#[test]
fn view_prints_every_path_on_one_line_or_one_per_line() {
    let r = record();
    let line = r#"in.one=<redacted>, many[0]=<redacted>, many[1]=<redacted>, map["k"]=<redacted>"#;
    assert_eq!(r.redacted().to_string(), line);
    assert_eq!(format!("{:?}", r.redacted()), line);
    assert_eq!(format!("{:#?}", r.redacted()), line.replace(", ", "\n"));
}

/// Counts the fields reported and keeps what each printed as.
#[derive(Default)]
struct Seen(Vec<String>);

impl Sink for Seen {
    fn field(&mut self, _path: &[Segment<'_>], d: Disposition<'_>) {
        self.0.push(match d {
            Disposition::Redacted => "redacted".to_string(),
            Disposition::Fingerprint(f) => f.to_string(),
            _ => "kept".to_string(),
        });
    }
}

fn seen<T: Redact + ?Sized>(v: &T) -> Vec<String> {
    let mut s = Seen::default();
    v.describe_at(&[], &Context::without_key(), &mut s);
    s.0
}

#[test]
fn every_container_impl_reports_its_contents() {
    let key = FingerprintKey::new(&[7u8; 16]).unwrap();
    let fp = secret().fingerprint(&key);
    assert_eq!(seen(&fp), [fp.to_string()]);
    let s = secret();
    assert_eq!(seen::<&Secret<String>>(&&s), ["redacted"]);
    assert_eq!(seen(&Box::new(secret())), ["redacted"]);
    assert_eq!(seen(&Some(secret())), ["redacted"]);
    assert_eq!(seen(&None::<Secret<String>>), Vec::<String>::new());
    assert_eq!(seen(&[secret(), secret()]), ["redacted", "redacted"]);
    let slice: &[Secret<String>] = &[secret()];
    assert_eq!(seen(slice), ["redacted"]);
}

struct Named;
impl Redact for Named {
    fn schema() -> String {
        "Named{}".to_string()
    }
    fn describe_at(&self, _: &[Segment<'_>], _: &Context<'_>, _: &mut dyn Sink) {}
}

#[test]
fn schema_text_of_wrappers_and_the_default() {
    assert_eq!(<Option<Named>>::schema(), "?Named{}");
    assert_eq!(<Vec<Named>>::schema(), "[Named{}]");
    assert_eq!(<[Named; 2]>::schema(), "[Named{}]");
    assert_eq!(Record::schema(), "");
}

#[test]
fn a_scrubber_with_a_secret_is_not_empty() {
    let mut s = Scrubber::new();
    assert!(s.is_empty());
    s.register(&secret()).unwrap();
    assert!(!s.is_empty());
}
