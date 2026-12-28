// SPDX-License-Identifier: MIT OR Apache-2.0
//! Checks what the derived code does, not only that it compiles: exact schema strings for each way a field type can be
//! written, the bounds added for generic fields, struct and variant defaults, and unit variants.
#![allow(unused_parens, dead_code)]

use redactant::{Redact, Secret};
use std::collections::{BTreeMap, HashMap};

#[derive(Redact)]
struct Inner {
    #[redact(keep)]
    x: u8,
}

const INNER: &str = "Inner{x:keep,}";

#[derive(Redact)]
struct Wrapped {
    #[redact(nested)]
    reference: &'static Inner,
    #[redact(nested)]
    slice: &'static [Inner],
    #[redact(nested)]
    boxed: Box<Inner>,
    #[redact(nested)]
    boxed_slice: Box<[Inner]>,
    #[redact(nested)]
    vec: Vec<Box<Inner>>,
    #[redact(nested)]
    option: Option<&'static Inner>,
    #[redact(nested)]
    array: [Box<Inner>; 1],
    #[redact(nested)]
    btree: BTreeMap<u8, Box<Inner>>,
    #[redact(nested)]
    hash: HashMap<u8, Box<Inner>>,
    #[redact(nested)]
    parenthesised: (Box<Inner>),
    // A trait object has no schema to forward to: the field type is left as written.
    #[redact(nested)]
    dyn_ref: &'static dyn Redact,
    #[redact(nested)]
    dyn_box: Box<dyn Redact>,
}

/// Names the derive matches on, used by aliases with no type argument of their own.
mod aliases {
    use super::Inner;
    use redactant::Redact;

    type Vec<'a> = std::vec::Vec<&'a Inner>;
    type Option<'a> = std::option::Option<&'a Inner>;
    type Box<'a> = std::boxed::Box<&'a Inner>;
    type HashMap<V> = std::collections::HashMap<u8, V>;
    type BTreeMap<V> = std::collections::BTreeMap<u8, V>;

    #[derive(Redact)]
    pub struct Aliased {
        #[redact(nested)]
        vec: Vec<'static>,
        #[redact(nested)]
        option: Option<'static>,
        #[redact(nested)]
        boxed: Box<'static>,
        #[redact(nested)]
        hash: HashMap<std::boxed::Box<Inner>>,
        #[redact(nested)]
        btree: BTreeMap<std::boxed::Box<Inner>>,
    }
}

#[derive(Redact)]
struct Dispositions {
    #[redact(keep)]
    k: u8,
    #[redact(fingerprint)]
    f: String,
    #[redact]
    r: u8,
    s: Secret<String>,
    p: (Secret<String>),
}

macro_rules! through_a_macro {
    ($name:ident, $secret:ty, $nested:ty) => {
        #[derive(Redact)]
        struct $name {
            g: $secret,
            #[redact(nested)]
            n: $nested,
        }
    };
}
through_a_macro!(Grouped, Secret<String>, Box<Inner>);

#[derive(Redact)]
struct Generic<T, U, V> {
    #[redact(nested)]
    nested: T,
    #[redact(keep)]
    kept: [U; 1],
    #[redact(fingerprint)]
    tagged: V,
}

#[derive(Redact)]
struct Recursive {
    #[redact(nested)]
    next: Vec<Recursive>,
}

#[derive(Redact)]
#[redact(default = "redact")]
struct Defaulted {
    a: u8,
}

#[derive(Redact)]
enum Choice {
    Off,
    On {
        #[redact(keep)]
        x: u8,
    },
    #[redact(default = "redact")]
    Hidden(u8),
}

fn main() {
    let wrapped = [
        ("reference", INNER.to_string()),
        ("slice", format!("[{INNER}]")),
        ("boxed", INNER.to_string()),
        ("boxed_slice", format!("[{INNER}]")),
        ("vec", format!("[{INNER}]")),
        ("option", format!("?{INNER}")),
        ("array", format!("[{INNER}]")),
        ("btree", format!("{{{INNER}}}")),
        ("hash", format!("{{{INNER}}}")),
        ("parenthesised", INNER.to_string()),
        ("dyn_ref", String::new()),
        ("dyn_box", String::new()),
    ];
    let fields: String = wrapped
        .iter()
        .map(|(name, schema)| format!("{name}:nested({schema}),"))
        .collect();
    assert_eq!(Wrapped::schema(), format!("Wrapped{{{fields}}}"));

    assert_eq!(
        aliases::Aliased::schema(),
        "Aliased{vec:nested([]),option:nested(?),boxed:nested(),hash:nested({}),btree:nested({}),}"
    );
    assert_eq!(
        Dispositions::schema(),
        "Dispositions{k:keep,f:fingerprint,r:redact,s:secret,p:secret,}"
    );
    assert_eq!(
        Grouped::schema(),
        format!("Grouped{{g:secret,n:nested({INNER}),}}")
    );

    let generic = Generic {
        nested: Inner { x: 1 },
        kept: [2u8],
        tagged: String::from("v"),
    };
    assert_eq!(
        generic.redacted().to_string(),
        "nested.x=1, kept=[2], tagged=<redacted>"
    );
    assert_eq!(Recursive::schema(), "Recursive{next:nested([<recursive>]),}");
    assert_eq!(Defaulted { a: 1 }.redacted().to_string(), "a=<redacted>");

    assert_eq!(Choice::Off.redacted().to_string(), "Off=()");
    assert_eq!(Choice::On { x: 3 }.redacted().to_string(), "On.x=3");
    assert_eq!(Choice::Hidden(4).redacted().to_string(), "Hidden.0=<redacted>");
}
