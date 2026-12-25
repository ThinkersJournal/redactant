kind: fix: narrower wording for deserialization errors and the `clean_error` signature
---
The `Secret<T>` docs now say which failures give the fixed text and which keep the format's own, the README states the
`'static` bound of `clean_error`, and the version test reads only the README's serde section and is named for what it checks.
`docs/README-CLAIMS.md` maps each README claim to the test that checks it, with five more tests.
