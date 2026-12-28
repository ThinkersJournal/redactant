# Design note: tagging a `Secret` field from the derive (ROADMAP row 8)

Status: decided 2026-12-25 (cluster PM): **A, keep it as it is.** No `Context` method and no public API addition.
Reopen when a named consumer asks for a fingerprint of a `Secret` field (an issue or a lane request naming the use).

**What C would have added.** One public method on `Context` that takes a `&Secret<T>` and returns a `Disposition`, so that
`#[redact(fingerprint)]` would compile on a `Secret` field. The value would be read inside the crate and the tag would
follow the key given to the `Context`. It is new public API that would have to be kept, and it would not cover
`Option<Secret<..>>` or `Vec<Secret<..>>`.

**The secrecy risk of a fingerprint.** A tag is not the secret, but it is not nothing. A reader of the log can tell which
lines used the same secret and when it changed. Someone who also holds the key can test guesses against the tag, which
is a real risk for a PIN or a chosen password.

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

For A, the claim that the attribute does not compile is kept true in CI by `ui-derive/fingerprint_secret.rs`.

## API sketches

A, today (compiles now):

```rust
#[derive(Redact)]
struct Login {
    password: Secret<String>,
    #[redact(nested)]
    password_tag: Fingerprint, // password.fingerprint(&key), computed when the record is built
}
```

B, the generated code reads the value (does not compile today):

```rust
#[derive(Redact)]
struct Login {
    #[redact(fingerprint)]
    password: Secret<String>,
}
// the derive would emit, for that field:
cx.fingerprint(::core::convert::AsRef::<[u8]>::as_ref(self.password.expose()))
```

C, a method on `Context` (the name is a placeholder):

```rust
impl Context<'_> {
    pub fn fingerprint_secret<T: Zeroize + AsRef<[u8]>>(&self, s: &Secret<T>) -> Disposition<'static>;
}
// same user attribute as B; the derive would emit:
cx.fingerprint_secret(&self.password)
```

## What an audit of `expose()` needs

| Option | A search of the user's code for `expose` finds | The auditor must also search for | In this crate |
| --- | --- | --- | --- |
| A | every read the user wrote; `Secret::fingerprint` reads inside the crate | `.fingerprint(` | no new read site |
| B | not the derive's read | `redact(fingerprint)` and `default = "fingerprint"` on a `Secret` field | the emitted `expose()` in `redactant-derive` |
| C | not the read (it is inside the crate) | the attributes as for B, and the new method name | one new read site beside `Secret::fingerprint` |

B and C also need a rule for a struct-level `default = "fingerprint"`: it must not reach a `Secret` field, or one
line on a struct would tag every secret in it.

## Compile-fail test for today's behaviour

It exists: `tests/ui-derive/fingerprint_secret.rs`, with its recorded error in the `.stderr` beside it
(``the trait bound `Secret<String>: AsRef<[u8]>` is not satisfied``), run by `compile_fail_derive.rs::ui`.

```rust
#[derive(Redact)]
struct S { #[redact(fingerprint)] a: Secret<String> }
```

## Recommendation

A, as decided. No consumer has asked for B or C.
