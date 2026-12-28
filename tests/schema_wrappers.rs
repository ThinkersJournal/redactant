// SPDX-License-Identifier: MIT OR Apache-2.0
//! Two types that differ only in one field's disposition give different schema strings when the field is wrapped,
//! except in the cases pinned here as limits.
#![cfg(feature = "derive")]

use redactant::Redact;
use std::collections::{BTreeMap, HashMap};

mod kept {
    #[derive(redactant::Redact)]
    pub struct Inner {
        #[redact(keep)]
        pub x: u8,
    }
}
mod held {
    #[derive(redactant::Redact)]
    pub struct Inner {
        #[redact]
        pub x: u8,
    }
}

mod control_plain {
    use super::*;
    #[test]
    fn direct() {
        assert_ne!(
            <kept::Inner as Redact>::schema(),
            <held::Inner as Redact>::schema()
        );
    }
    mod a {
        #[derive(redactant::Redact)]
        pub struct Outer {
            #[redact(nested)]
            pub f: super::super::kept::Inner,
        }
    }
    mod b {
        #[derive(redactant::Redact)]
        pub struct Outer {
            #[redact(nested)]
            pub f: super::super::held::Inner,
        }
    }
    #[test]
    fn as_a_field() {
        assert_ne!(
            a::Outer::schema(),
            b::Outer::schema(),
            "{}",
            a::Outer::schema()
        );
    }
}

mod control_vec {
    use super::*;
    #[test]
    fn direct() {
        assert_ne!(
            <Vec<kept::Inner> as Redact>::schema(),
            <Vec<held::Inner> as Redact>::schema()
        );
    }
    mod a {
        #[derive(redactant::Redact)]
        pub struct Outer {
            #[redact(nested)]
            pub f: Vec<super::super::kept::Inner>,
        }
    }
    mod b {
        #[derive(redactant::Redact)]
        pub struct Outer {
            #[redact(nested)]
            pub f: Vec<super::super::held::Inner>,
        }
    }
    #[test]
    fn as_a_field() {
        assert_ne!(
            a::Outer::schema(),
            b::Outer::schema(),
            "{}",
            a::Outer::schema()
        );
    }
}

mod reference {
    use super::*;
    /// A limit: the wrapper accepts unsized targets and `schema()` needs a sized one, so a direct call cannot forward.
    #[test]
    fn a_direct_call_gives_an_empty_schema() {
        assert_eq!(<&'static kept::Inner as Redact>::schema(), "");
        assert_eq!(<&'static held::Inner as Redact>::schema(), "");
    }
    mod a {
        #[derive(redactant::Redact)]
        pub struct Outer {
            #[redact(nested)]
            pub f: &'static super::super::kept::Inner,
        }
    }
    mod b {
        #[derive(redactant::Redact)]
        pub struct Outer {
            #[redact(nested)]
            pub f: &'static super::super::held::Inner,
        }
    }
    #[test]
    fn as_a_field() {
        assert_ne!(
            a::Outer::schema(),
            b::Outer::schema(),
            "{}",
            a::Outer::schema()
        );
    }
}

mod boxed {
    use super::*;
    /// A limit: the wrapper accepts unsized targets and `schema()` needs a sized one, so a direct call cannot forward.
    #[test]
    fn a_direct_call_gives_an_empty_schema() {
        assert_eq!(<Box<kept::Inner> as Redact>::schema(), "");
        assert_eq!(<Box<held::Inner> as Redact>::schema(), "");
    }
    mod a {
        #[derive(redactant::Redact)]
        pub struct Outer {
            #[redact(nested)]
            pub f: Box<super::super::kept::Inner>,
        }
    }
    mod b {
        #[derive(redactant::Redact)]
        pub struct Outer {
            #[redact(nested)]
            pub f: Box<super::super::held::Inner>,
        }
    }
    #[test]
    fn as_a_field() {
        assert_ne!(
            a::Outer::schema(),
            b::Outer::schema(),
            "{}",
            a::Outer::schema()
        );
    }
}

mod slice {
    use super::*;
    /// A limit: the wrapper accepts unsized targets and `schema()` needs a sized one, so a direct call cannot forward.
    #[test]
    fn a_direct_call_gives_an_empty_schema() {
        assert_eq!(<&'static [kept::Inner] as Redact>::schema(), "");
        assert_eq!(<&'static [held::Inner] as Redact>::schema(), "");
    }
    mod a {
        #[derive(redactant::Redact)]
        pub struct Outer {
            #[redact(nested)]
            pub f: &'static [super::super::kept::Inner],
        }
    }
    mod b {
        #[derive(redactant::Redact)]
        pub struct Outer {
            #[redact(nested)]
            pub f: &'static [super::super::held::Inner],
        }
    }
    #[test]
    fn as_a_field() {
        assert_ne!(
            a::Outer::schema(),
            b::Outer::schema(),
            "{}",
            a::Outer::schema()
        );
    }
}

mod boxed_slice {
    use super::*;
    /// A limit: the wrapper accepts unsized targets and `schema()` needs a sized one, so a direct call cannot forward.
    #[test]
    fn a_direct_call_gives_an_empty_schema() {
        assert_eq!(<Box<[kept::Inner]> as Redact>::schema(), "");
        assert_eq!(<Box<[held::Inner]> as Redact>::schema(), "");
    }
    mod a {
        #[derive(redactant::Redact)]
        pub struct Outer {
            #[redact(nested)]
            pub f: Box<[super::super::kept::Inner]>,
        }
    }
    mod b {
        #[derive(redactant::Redact)]
        pub struct Outer {
            #[redact(nested)]
            pub f: Box<[super::super::held::Inner]>,
        }
    }
    #[test]
    fn as_a_field() {
        assert_ne!(
            a::Outer::schema(),
            b::Outer::schema(),
            "{}",
            a::Outer::schema()
        );
    }
}

mod btree_map {
    use super::*;
    #[test]
    fn direct() {
        assert_ne!(
            <BTreeMap<String, kept::Inner> as Redact>::schema(),
            <BTreeMap<String, held::Inner> as Redact>::schema()
        );
    }
    mod a {
        #[derive(redactant::Redact)]
        pub struct Outer {
            #[redact(nested)]
            pub f: std::collections::BTreeMap<String, super::super::kept::Inner>,
        }
    }
    mod b {
        #[derive(redactant::Redact)]
        pub struct Outer {
            #[redact(nested)]
            pub f: std::collections::BTreeMap<String, super::super::held::Inner>,
        }
    }
    #[test]
    fn as_a_field() {
        assert_ne!(
            a::Outer::schema(),
            b::Outer::schema(),
            "{}",
            a::Outer::schema()
        );
    }
}

mod hash_map {
    use super::*;
    #[test]
    fn direct() {
        assert_ne!(
            <HashMap<String, kept::Inner> as Redact>::schema(),
            <HashMap<String, held::Inner> as Redact>::schema()
        );
    }
    mod a {
        #[derive(redactant::Redact)]
        pub struct Outer {
            #[redact(nested)]
            pub f: std::collections::HashMap<String, super::super::kept::Inner>,
        }
    }
    mod b {
        #[derive(redactant::Redact)]
        pub struct Outer {
            #[redact(nested)]
            pub f: std::collections::HashMap<String, super::super::held::Inner>,
        }
    }
    #[test]
    fn as_a_field() {
        assert_ne!(
            a::Outer::schema(),
            b::Outer::schema(),
            "{}",
            a::Outer::schema()
        );
    }
}

/// A limit: a field whose type names a generic parameter is left as written.
mod generic_field {
    use super::*;
    #[derive(redactant::Redact)]
    struct Holder<'a, T: Redact> {
        #[redact(nested)]
        f: &'a T,
    }
    #[test]
    fn gives_an_empty_schema() {
        assert_eq!(Holder::<kept::Inner>::schema(), "Holder{f:nested(),}");
        assert_eq!(Holder::<held::Inner>::schema(), "Holder{f:nested(),}");
    }
}
