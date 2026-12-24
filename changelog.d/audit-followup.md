kind: fix: one deserialization error text that names no cause; module docs and tests
---
The fixed message for a failed `Secret<T>` deserialize now says the input is unreadable, incomplete or not this type,
and the docs state that the format's error category is not kept. The `scrubber` module docs name both forms it finds.
The README now describes `#[derive(Redact)]` and names the `Scrubber` and `FingerprintKey` signatures. New tests cover truncated input, a failing reader, control and non-printable characters, overlapping secrets and the
exact redacted output of containers and `schema()`.
