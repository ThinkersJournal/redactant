// SPDX-License-Identifier: MIT OR Apache-2.0
use redactant::Redact;

#[derive(Redact)]
struct Kept {
    #[redact(keep)]
    labels: std::collections::BTreeMap<String, String>,
}

#[derive(Redact)]
struct Nested {
    #[redact(nested)]
    labels: std::collections::BTreeMap<String, String>,
}

fn main() {}
