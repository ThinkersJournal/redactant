kind: derived schema() coverage; tests for more documented claims
---
Tests now check these README sentences: `fingerprint` on a `Secret` field does not compile; a `BTreeMap` key must be `Ord` and a `HashMap` key `Hash`; the scrubber wipes its own copies when dropped; a base64, truncated or line-split secret is not found. CI also checks that a `Secret` does not serialize without the `serde` feature, and that the libraries build on Rust 1.88. Also checked: `FingerprintKey::tag` equals `Secret::fingerprint` on the same bytes, and `Scrubber::clean_debug` cleans the one-line rendering, not the pretty one. Item docs state more limits and behaviour.

- the derived schema() now covers record fields declared as &T, slices, Box, BTreeMap and HashMap
