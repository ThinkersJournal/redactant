kind: proc-macro2 1.0.108; two README claims now have tests
---
`redactant-derive` requires `proc-macro2` 1.0.108 (the newest release). Two README sentences that were listed as untested now have tests: `FingerprintKey::tag` equals `Secret::fingerprint` on the same bytes, and `Scrubber::clean_debug` cleans the one-line `{:?}` rendering, not the pretty `{:#?}` one. Both tests include a control that fails if the two sides are not told apart. Verified with `cargo test --no-fail-fast --features serde,derive`.
