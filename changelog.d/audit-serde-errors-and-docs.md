kind: fix: deserialization errors never include the input value; the scrubber also finds escaped secrets
---
A failed `Secret<T>` deserialize reports a fixed message. `Scrubber` also finds a registered secret in its Rust
`Debug`-escaped form, so `clean`, `clean_error`, `clean_debug`, `clean_or_drop` and `appears_in` cover secrets holding
quotes, backslashes or control characters. Neither change is breaking. Also: a test that `Drop` zeroizes the owned value,
README clarifications found by cold-reader trials, and newer minimums for zeroize, serde, erased-serde, sha2, trybuild
and serde_json.
