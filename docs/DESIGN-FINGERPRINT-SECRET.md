# Design note: tagging a `Secret` field from the derive (ROADMAP row 8)

Status: options only. Nothing here is decided or built.

## What exists today

- `Secret<T>::fingerprint(&key)` (`T: Zeroize + AsRef<[u8]>`) already computes a tag without copying the value out. No new
  hashing is needed, inside `Secret` or elsewhere.
- What is missing is the derive: `#[redact(fingerprint)]` on a `Secret<..>` field does not compile, because the generated
  code asks the field for `AsRef<[u8]>` and `Secret` deliberately has none.
- The documented way is a `redactant::Fingerprint` field marked `#[redact(nested)]`.

So the question is only whether the derive should compute the tag itself.

## Any tag of a secret leaks this much

A tag is the first 4 bytes of HMAC-SHA-256 under the caller's key. Whoever reads the log learns which lines used the same
secret, and when it changed. Whoever also holds the key can test guesses against it, which matters for a short or guessable
secret (a PIN, a chosen password); 4 bytes leaves collisions, so a match is strong evidence, not proof. This is the same
for every option below: they differ in who writes the code that reads the value.

## Options

| | Option | What the user writes | Added exposure | Cost |
| --- | --- | --- | --- | --- |
| A | Keep it as it is | a `Fingerprint` field, filled with `secret.fingerprint(&key)` | none beyond the tag | the tag is computed when the record is built, so it can go stale, the key must be at hand there, and it ignores the key given to `redacted_with` (a tag appears even with `Context::without_key()`) |
| B | The derive calls `expose()` | `#[redact(fingerprint)]` on the field | the read is in generated code, so a search of the user's source for `expose` no longer finds every read (the attribute is searchable) | no new API; `expose()` on whatever type is named `Secret` |
| C | A method on `Context` that takes `&Secret<T>` and returns a `Disposition`; the derive calls it | the same attribute; a hand-written `Redact` impl can call the method | as B for searching; the value is read inside the crate and never handed to the caller | one public method, which is an API addition (PM decision) |

In B and C the key comes from the `Context`, so no key means `<redacted>`, as for other fields. Neither covers
`Option<Secret<..>>` or `Vec<Secret<..>>`, which would need their own rule.

The type itself stays as it is in all three: no `AsRef`, `Deref` or `Clone` on `Secret`.

## Tests that would pin B or C

- The tag printed equals `key.tag(bytes)` and `secret.fingerprint(&key)`.
- Without a key the field prints `<redacted>`.
- The value appears in no output: `redacted()`, `redacted_with`, `{:#?}`, the serde view, and the schema string.
- A `Secret` field with no attribute still prints `<redacted>`, also under `#[redact(default = "fingerprint")]`: tagging a
  secret must be asked for on the field.
- A `Secret<T>` whose `T` is not bytes does not compile, with a passing twin beside it.
- `keep` on a `Secret` field still does not compile (`ui-derive/keep_secret.rs`).

For A, the existing claim is that the attribute does not compile; a `ui-derive` case would keep that true in CI. Today it
has only been checked by hand (2026-12-25).
