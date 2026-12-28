// SPDX-License-Identifier: MIT OR Apache-2.0
use redactant::Redact;

#[derive(Redact)]
#[redact(default = "fingerprint")]
struct Defaulted {
    n: u64,
}

#[derive(Redact)]
struct List {
    #[redact(fingerprint)]
    names: Vec<String>,
}

fn main() {}
