// SPDX-License-Identifier: MIT OR Apache-2.0
use redactant::Secret;
fn main() {
    let a = Secret::new(String::from("x"));
    let b = Secret::new(String::from("x"));
    let _same = a == b;
}
