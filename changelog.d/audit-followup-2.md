kind: fix: narrower wording for deserialization errors and the `clean_error` signature
---
The `Secret<T>` docs now say which failures give the fixed text and which keep the format's own, the README states the
`'static` bound of `clean_error`, and the version test reads only the README's serde section and is named for what it checks.
`docs/README-CLAIMS.md` maps each README claim to the test that checks it, with five more tests.

The README also covers more of the derive (containers, maps, `Option`, a `Secret`'s tag through a `Fingerprint` field,
which prints without a key), and `docs/PUBLIC-ITEMS.md` and `docs/FRESH-EYES-TRIAL.md` record the public-item and
reader checks.
Four derive tests cover paths a mutation run found unchecked: parenthesised and macro-passed `Secret` types, generic fields
with no declared bound, and a recursive type.
