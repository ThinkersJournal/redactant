// SPDX-License-Identifier: MIT OR Apache-2.0
#![cfg(feature = "derive")]
//! `schema()` on a type that contains itself (directly, or through another type) returns a finite string.

use redactant::Redact;

#[derive(Redact)]
struct Tree {
    #[redact(keep)]
    v: u32,
    #[redact(nested)]
    kids: Vec<Tree>,
}

#[derive(Redact)]
struct Ping {
    #[redact(nested)]
    next: Vec<Pong>,
}

#[derive(Redact)]
struct Pong {
    #[redact(nested)]
    back: Vec<Ping>,
}

#[derive(Redact)]
struct Flat {
    #[redact(keep)]
    a: u32,
}

#[derive(Redact)]
struct Outer {
    #[redact(nested)]
    f: Flat,
    #[redact(nested)]
    g: Flat,
}

#[test]
fn a_self_containing_type_has_a_finite_schema() {
    assert_eq!(Tree::schema(), "Tree{v:keep,kids:nested([<recursive>]),}");
}

#[test]
fn two_types_containing_each_other_have_a_finite_schema() {
    assert_eq!(
        Ping::schema(),
        "Ping{next:nested([Pong{back:nested([<recursive>]),}]),}"
    );
    assert_eq!(
        Pong::schema(),
        "Pong{back:nested([Ping{next:nested([<recursive>]),}]),}"
    );
}

#[test]
fn the_same_type_twice_side_by_side_is_not_recursion() {
    assert_eq!(
        Outer::schema(),
        "Outer{f:nested(Flat{a:keep,}),g:nested(Flat{a:keep,}),}"
    );
}

#[test]
fn the_schema_is_the_same_on_every_call() {
    assert_eq!(Tree::schema(), Tree::schema());
    assert_eq!(Ping::schema(), Ping::schema());
}
