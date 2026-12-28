# Fresh-eyes README trials

Each trial: a fresh Sonnet reader gets `README.md` and nothing else, writes a first program without building it, and
reports what it had to guess. The program is then built against the published crate. A trial passes when a reader
reports no new gap and its program builds. Trial 7 passed. Trial 4 did not: its reader reported
no gap, but its program did not compile.

| Trial | README read | Build against published 0.1.25 | Gaps reported |
| --- | --- | --- | --- |
| 1 (2026-12-25) | at 89a449f | built first try, ran, its assertions held, printed lines showed no secret | 8 |
| 2 (2026-12-25) | with trial 1's fixes | built, ran, its assertions held, printed lines showed no secret | 7 |
| 3 (2026-12-25) | with trial 2's fixes | built, ran, its assertions held, printed lines showed no secret | 2 |
| 4 (2026-12-25) | with trial 3's fixes | did NOT compile: a generic function over `Secret<T>` lacked `T: Zeroize` | none |
| 5 (2026-12-25) | with trial 4's fix | built, ran, its assertions held, printed lines showed no secret | 2 |
| 6 (2026-12-25) | with trial 5's fixes | built, ran, its assertions held, printed lines showed no secret | 1 |
| 7 (2026-12-25) | with trial 6's fix | built, ran, its assertions held, printed lines showed no secret | none |

## Gaps and what changed in the README

Trial 1: using both features together; which containers are `Keep`; `redact` on a non-`String` field; lists of nested or
secret values; how a nested record prints and whether the key reaches it; how a kept number or list prints; how to
build and use a `Context`; getting the fingerprint key out of a `Secret`.

Trial 2: where `Keep` is imported from and what it requires; which map types work and how entries print; how an
`Option` prints; what `FingerprintKey::tag` returns; whether a `RegisterError` message can carry the value; how a
plain `Secret` field prints with a key; field order.

Trial 3: the signature of `clean_or_drop`; whether `clean_debug` means `{:?}` or `{:#?}`.

Trial 4: found by the build, not by the reader: that `Secret<T>` requires `T: Zeroize`.

Trial 5: how a kept `Option` prints; the path prefix of a single nested record.

Trial 6: whether `fingerprint` works on a `Secret` field (it does not; the README now says what to do instead).

The fixes are a few sentences and two more README examples, which the doctests check (11 of 11 passed at f08557d, with 13 of 13 `serde` tests; a `Fingerprint` field compiled and ran, and
`fingerprint` on a `Secret` field failed to compile).

## Reader-only rounds, 2026-12-26

A fresh Sonnet reader gets `README.md` only and plans three tasks: log a config struct as text and JSON, scrub third-party
error text from several threads, tag a secret. Nothing was built in these rounds, so they are not trials in the sense
above. Every reported gap was checked against the code by a run before the README changed.

| Round | README read | Gaps | Kind |
| --- | --- | --- | --- |
| 1 | at ce96bd3 | 7 | not recorded by kind |
| 2 | at 23993a4 | 2 | maps of secrets; sharing a `Scrubber` |
| 3 | at 5d9bc62 | 3 | 1 cannot write code, 2 cannot predict output |
| 4 | at 795e6b8 | 2 | 1 cannot write code, 1 cannot predict output |
| 5 | at 8cb064f | 0 | - |

Round 5 noted one non-blocking wording point, left as is. Its text:

> Line 211-212: "(a method of the `redactant::Redact` trait...)" sits right after `Context::without_key()`, but it
> seems to mean `serde_view`. Importing both `Context` and `Redact` works either way.
