// SPDX-License-Identifier: MIT OR Apache-2.0
use redactant::{Keep, Redact};
use std::collections::HashMap;
#[derive(Debug, serde::Serialize, PartialEq, Eq, Hash)]
struct K(u8);
impl Keep for K {}
#[derive(Redact)]
struct V { #[redact] x: u8 }
#[derive(Redact)]
struct S { #[redact(nested)] m: HashMap<K, V> }
fn main() {}
