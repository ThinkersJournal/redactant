# Changelog

## 0.1.30 — a quickstart example; more tests of the scrubber and the derive

`examples/quickstart.rs` shows the shortest use of a `Secret`, and `easyants-card.toml` lists the crate on EasyAnts. A property test checks `Scrubber::clean` against a simple model on random overlapping matches. A compile-pass case checks what the derived code does (schema strings, bounds, defaults, unit variants); `docs/MUTATION.md` records the mutation run. README wording is clearer in several places. The earlier README wording was incorrect in two places: it listed `Clone` among the things that would let the value out without `expose`, and it said a fingerprint tells "same secret" apart. There is no `Clone`, so a second copy is written with `expose()`; a 4-byte fingerprint only hints that two secrets are the same.

## 0.1.29 — derived schema() coverage; tests for more documented claims

Tests now check these README sentences: `fingerprint` on a `Secret` field does not compile; a `BTreeMap` key must be `Ord` and a `HashMap` key `Hash`; the scrubber wipes its own copies when dropped; a base64, truncated or line-split secret is not found. CI also checks that a `Secret` does not serialize without the `serde` feature, and that the libraries build on Rust 1.88. Also checked: `FingerprintKey::tag` equals `Secret::fingerprint` on the same bytes, and `Scrubber::clean_debug` cleans the one-line rendering, not the pretty one. Item docs state more limits and behaviour.

- the derived schema() now covers record fields declared as &T, slices, Box, BTreeMap and HashMap

## 0.1.28 — recursive schemas and overlapping matches

- `schema()` now handles a type that contains itself through a list (a recursive reference is shown as <recursive>)
- the scrubber now redacts the union of overlapping matches

## 0.1.27 — fix: narrower wording for deserialization errors and the `clean_error` signature

The `Secret<T>` docs now say which failures give the fixed text and which keep the format's own, the README states the
`'static` bound of `clean_error`, and the version test reads only the README's serde section and is named for what it checks.
`docs/README-CLAIMS.md` maps each README claim to the test that checks it, with five more tests.

The README also covers more of the derive (containers, maps, `Option`, a `Secret`'s tag through a `Fingerprint` field,
which prints without a key), and `docs/PUBLIC-ITEMS.md` and `docs/FRESH-EYES-TRIAL.md` record the public-item and
reader checks.
Four derive tests cover paths a mutation run found unchecked: parenthesised and macro-passed `Secret` types, generic fields
with no declared bound, and a recursive type.

## 0.1.26 — fix: one deserialization error text that names no cause; module docs and tests

The fixed message for a failed `Secret<T>` deserialize now says the input is unreadable, incomplete or not this type,
and the docs state that the format's error category is not kept. The `scrubber` module docs name both forms it finds.
The README now describes `#[derive(Redact)]` and names the `Scrubber` and `FingerprintKey` signatures. New tests cover truncated input, a failing reader, control and non-printable characters, overlapping secrets and the
exact redacted output of containers and `schema()`.

## 0.1.25 — fix: deserialization errors never include the input value; the scrubber also finds escaped secrets

A failed `Secret<T>` deserialize reports a fixed message. `Scrubber` also finds a registered secret in its Rust
`Debug`-escaped form, so `clean`, `clean_error`, `clean_debug`, `clean_or_drop` and `appears_in` cover secrets holding
quotes, backslashes or control characters. Neither change is breaking. Also: a test that `Drop` zeroizes the owned value,
README clarifications found by cold-reader trials, and newer minimums for zeroize, serde, erased-serde, sha2, trybuild
and serde_json.

## 0.1.24 — CI

The `deny` job's cargo-deny action is repinned to the fix that restores the Docker action's `--all-features` default (coderipper 0.52.7); the job name, the checks and `deny.toml` are unchanged.

## 0.1.23 — CI

The `deny` job runs cargo-deny from the checksummed release binary of CodeRipper's composite action (cargo-deny 0.20.2, SHA-256 checked, no Docker Hub pull, which throttles) instead of the EmbarkStudios Docker image. The job name, the checks and `deny.toml` are unchanged.

— lane: coderipper

## 0.1.22 — docs

The CHANGELOG entry for the DETECT.md design watch no longer names a patent; the readings stay in the private patent records. Docs only.

## 0.1.21 — docs: patent readings moved out of DETECT.md

Docs only: the detector design document keeps its design rules and points to the private patent records for the readings behind them. No code change.

## 0.1.20 — docs: patent records moved out of the repo

Docs only: the sweep record file is removed from the repository and the roadmap and design documents no longer carry patent numbers; the design constraints they state are unchanged. No code change.

## 0.1.19 — Fixed

Updated `serde` (with `serde_core`, `serde_derive`) in `Cargo.lock` from the yanked 1.0.229 to 1.0.230, and stopped tracking the lane working note `HANDOFF.md` (now in `.gitignore`). Verified with `cargo test --no-fail-fast --features serde`.

## 0.1.18 — docs: derive status brought up to date

ROADMAP row 6 and `docs/DERIVE.md` now say what is on main: derive slices 1-4 (#25-#28) and `redactant-derive` published (0.1.14, 0.1.17). `PATENT-SWEEP.md` records the reads of the whole Re-sweep 4 list and an unlisted active family (outside as read, not a clearance); `docs/DETECT.md` gains a design watch from the private patent records. Docs only.

## 0.1.17 — ci: repin portfolio workflow to coderipper 0.48.1

Repins the advisory `portfolio` job to coderipper 0.48.1 (workflow SHA 467fd259). One-line CI change, no code change.

## 0.1.16 — serde sink adapter (DERIVE slice 4)

New `redactant::serde_sink::serialize` and `Redact::serde_view` (feature `serde`): write a record's field dispositions into any `serde::Serializer` as a flat map keyed by path (`role`, `login.email`, `items[0]`). `Redacted` is written as the placeholder, `Fingerprint` as its `fp:` text (placeholder without a key), only `Keep` fields as themselves. It is an output of `describe`, not a tree masker (PATENT-SWEEP Re-sweep 4). Verified by byte-level canary tests with a negative control.

## 0.1.15 — `#[derive(Redact)]` for enums; `Redact` for `BTreeMap` and `HashMap`

`#[derive(Redact)]` now accepts enums (DERIVE slice 3). The variant name is always reported, as a `Variant` path segment ahead of the variant's field paths; each variant's fields follow the struct rules, a variant may carry `#[redact(default = "redact"|"fingerprint")]` (overriding the enum's), and a variant with no fields reports itself as one `Kept(())` at its `Variant` path so the choice stays visible. `Redact::schema()` names every variant. `Redact` is implemented for `BTreeMap<K, V>` and `HashMap<K, V, S>` with `Redact` values, reporting each value under a `Key` segment; the key is shown, so `K` must be `Keep` (a `Secret` key is a compile error), and a hash map's entries are sorted by the keys' `Debug` text so the output is deterministic whatever the iteration order. Additive only. Verified by new tests in `tests/derive.rs` (variant and index paths, unit variants, per-variant defaults, schema, map order across 20 repeats, hygiene with lifetime, `where` clause and a shadowed `Result`/`Box`) and compile-fail cases for an unannotated enum field and a `Secret` map key, each with a passing twin.

Also replaces `LICENSE-APACHE` with the canonical Apache-2.0 text (our copy had drifted in section 6, section 9 and the appendix wrapping); only the appendix copyright line is ours.

## 0.1.14 — `#[derive(Redact)]` for structs (feature `derive`; new crate `redactant-derive`)

Adds `redactant-derive` (a proc-macro crate carrying this crate's version, re-exported as `redactant::Redact` under the new off-by-default feature `derive`) and `#[derive(Redact)]` for structs (named, tuple, unit; generics with the bounds the attributes imply). Every field must state what it may reveal: `#[redact(keep)]` (needs `Keep`), `#[redact(fingerprint)]` (needs `AsRef<[u8]>`), `#[redact]` (withhold) or `#[redact(nested)]` (needs `Redact`); a `Secret<..>` field needs no attribute and cannot be `keep`; an unannotated field is a compile error naming the field and the choices, unless the struct says `#[redact(default = "redact")]` or `"fingerprint"` (`"keep"` is refused). `skip`, conflicting options, unions and enums (a later release) are errors. `Redact` gains a provided `schema()` returning a canonical string of a type's field dispositions (the derive writes it; Option/Vec/array forward to their element), so a consumer can hash it to notice a changed disposition (AuditAnt's answer 6). Additive only. Verified by `tests/derive.rs` (D1-D5 through the macro, schema, defaults, generics, hygiene with shadowed `Option`/`Some`/`Vec`/`String`) and nine compile-fail cases each with a passing twin (`tests/ui-derive*`); CI now runs the workspace and the derive compile-fail target. `tools/check-fragment.py` no longer counts the `version =` line of a manifest the PR adds at the base version as a bump (a new crate needs one), with tests in `tools/test_check_fragment.py` run by the fragment workflow; a real bump of an existing crate still fails. Also records the PM's read of the patent re-sweep 3 (document, not the patents). The PM publishes `redactant-derive` before `redactant`.

## 0.1.13 — structured redaction core: `Redact`, `Sink`, `Context`, `Disposition`, `Keep`

Adds the hand-written half of field-level redaction (`docs/DERIVE.md` slice 1, ROADMAP row 6; no derive macro yet). A record implements `Redact::describe_at` and reports each field to a `Sink` as `Disposition::Redacted`, `Disposition::Fingerprint` (keyed, from `Context::fingerprint`; no key means `Redacted`, never a bare hash) or `Disposition::Kept`, which only accepts a type implementing the marker trait `Keep` (never `Secret<T>`; under feature `serde` a `Keep` type must also be `serde::Serialize`, via `erased-serde`, now an optional dependency of that feature). `Context` can carry a caller-supplied key id. `Redact` is implemented for `Secret<T>`, `Fingerprint`, `&T`, `Box<T>`, `Option<T>`, slices, arrays and `Vec<T>` (index path segments); `x.redacted()` / `redacted_with(cx)` return a deterministic `Display`/`Debug` view. `FingerprintKey::tag(&[u8])` is new and `Secret::fingerprint` now calls it. All additions; `Disposition` and `Segment` are `#[non_exhaustive]`. Verified by canary tests D1-D5 with a negative control each (`tests/redact_canary.rs`), a compile-fail case that `Kept(&Secret)` is refused with a passing twin, and the existing suites unchanged. `cargo semver-checks` 0.51.0 against 0.1.2 passes (202 checks pass, 58 skip; no semver update required) with default features and with `--features serde`.

## 0.1.12 — repin portfolio to coderipper 0.47.5; tag components pure

Moves the portfolio caller in `ci.yml` to coderipper c72a6e0 (the workflow that installs 0.47.5). `migrate-rule-ids.py` reports nothing to migrate: `.coderipper.toml` names no check or blocking rule and no file calls `coderipper check <old>`. Coderipper 0.47.5 added EFX-001, which did not run (no component tagged `pure`), so `secret`, `scrubber` and `api` are tagged `pure = true` (not `fingerprint`: its declared role is adapter, which coderipper refuses to combine with pure) in `.coderipper.toml`: no source file names a file, network, environment, process, clock, randomness or thread API (grep over `src/`). No code change; verified by reading the whole Portfolio job on this PR.

## 0.1.11 — coderipper 0.43.77 repin; declare no composition root

Repins the portfolio caller in `ci.yml` to coderipper 58e2f7a (workflow installs 0.43.77) and adds `none = ["composition"]` to `[architecture]` in `.coderipper.toml`: the crate only re-exports and wires nothing, so ARC-012 now runs with 0 sites by declaration instead of reading "not run". The other optional inputs (volatile, api_budget, owns_data) stay declared. No code change; verified by reading the whole portfolio job log on this PR.

## 0.1.10 — SPDX headers on the trybuild test sources

Adds the `SPDX-License-Identifier: MIT OR Apache-2.0` header to `tests/ui-pass/expose.rs` and `tests/ui/{as_ref,clone,deref,field,into}.rs` (closes #18). The header shifts every line by one, so the five `tests/ui/*.stderr` snapshots were regenerated with `TRYBUILD=overwrite cargo +1.99.1 test --features ui-tests --test compile_fail`; the diff is the line number in each snapshot and nothing else. Verified: compile_fail passes on rustc 1.99.1 without the overwrite flag.

## 0.1.9 — docs: patent re-sweep of the detector family (design only)

Docs only: `PATENT-SWEEP.md` gains a second pass for the unbuilt detector family of `docs/DETECT.md` (six queries, eleven documents read whole, verdicts "outside as read" with the limitation quoted, routes not run stated, design constraints, and one decision requested about the entropy class). No code and no public API change.

## 0.1.8 — docs: detector design (ROADMAP row 7)

Docs only: `docs/DETECT.md` designs shape-based screening of text for secrets nobody registered (match classes, results that never carry matched text, regex and entropy dependency options, false-positive policy, test plan with negative controls and run-time-assembled fixtures, patent re-sweep plan, questions for the PM and SageAnt); `docs/DESIGN.md` section 3 is amended per the PM (2026-11-14): shape-based screening behind a feature, never on by default, never a claim of completeness, no code until the re-sweep gate is cleared; ROADMAP row 7 points at it. No code and no public API change.

## 0.1.7 — ci: repin the portfolio caller to coderipper 42dd497; declare api_budget, owns_data, adapter role

CI and declaration only: the advisory `portfolio` job called coderipper `portfolio.yml@30e012b7` (CodeRipper 0.9.6), which cannot parse the `[architecture]` table declared in 0.1.6. It now calls the merge commit of coderipper#313 (`42dd497d`, CodeRipper 0.43.49). `.coderipper.toml` also declares what is true of the crate: an `api_budget` of 4 for `secret` (counted by hand), `owns_data` for the placeholder text, and `fingerprint` as an adapter over hmac and sha2; no composition root is declared because the library wires nothing, so ARC-012 does not run. No code change.

## 0.1.6 — chore: [architecture] declaration; Secret moves to its own module (ARC/MOD programme)

Declares `[architecture]` in `.coderipper.toml` (components secret, fingerprint, scrubber, api; layers core, services, facade; ARC/MOD programme, CireSnave 2026-11-12). The crate root held `Secret` and also re-exported the other modules, which coderipper read as a cycle (ARC-001/ARC-002); `Secret` and `PLACEHOLDER` now live in `src/secret.rs` and `lib.rs` only declares and re-exports. Public paths are unchanged (`redactant::Secret`, `redactant::PLACEHOLDER`); no behaviour change.

## 0.1.5 — docs: field-level derive design (ROADMAP row 6)

Docs only: `docs/DERIVE.md` writes the redactant-side design for structured redaction (attribute syntax, enums and nesting, sink-based consumption, additive-only check against row 1, canary and compile-fail test plan with negative controls, questions for the AuditAnt author); ROADMAP row 6 points at it. No code change.

## 0.1.4 — adopt the fragment+stamp kit (chore)

Chore: adopt the PM changelog-fragment kit (tools/stamp-version.py, tools/check-fragment.py, .github/workflows/changelog-fragment.yml, changelog.d/README.md). From here a PR carries one changelog.d fragment and no version edit; the PM stamps at merge. Dry run with a throwaway fragment listed Cargo.toml, Cargo.lock and CHANGELOG.md. No code change.

## 0.1.3

- Docs: ROADMAP row 5 no longer says "held; rows 1-3 published (PM)". redactant 0.1.2 is published and tagged, so the row reads unblocked and waits on the consumer lanes. No code change. (Version allocated by the PM 2026-11-10; this repo has no `tools/stamp-version.py`, so the lane carries its own version.)

## 0.1.2

- Publish readiness (PM task 2026-11-09): `PATENT-SWEEP.md` (first pass at 0.1.1 @ b502904, 17 patents read, no `needs-review`, design constraints recorded); `publish = false` removed; `keywords` and `categories` added so `releaseant plan --require-metadata readme,keywords,rust-version,categories,repository` passes; README install snippet now `version = "0.1"` and drops the "not on crates.io" line. No code change.

## 0.1.1

- Docs: README rewritten after the s8 fresh-reader trial: a quick start for every shipped feature (use the value, scrub an error, fingerprint, serde), the limits stated where the user will look (scrubber matches plain bytes only and refuses short, empty or non-UTF-8 secrets; fingerprint key must be 16+ bytes and stable, the 4-byte tag can collide; a serde round trip cannot carry the secret). After trial 2 it also has the install snippet (with the `serde` feature) before the first example, a binary-secret note (register the hex/base64 form), a startup pattern that keeps going when a secret is refused, fingerprint key guidance (generate, hold, rotate), and a persist-a-config recipe with `serialize_with`; the format of `clean_error` and the return of `clean_or_drop` are stated. All eight Rust examples are doctests, run in CI. `redactant` lists itself as a dev-dependency with the `serde` feature so they run under plain `cargo test`.

## 0.1.0 (**Breaking**, pre-1.0 so the second number)

- PM ruling 2026-11-09 after the s8 fresh-reader trial. **Breaking:** `Scrubber::with` (a consuming builder that lost the scrubber on a refusal) is replaced by `Scrubber::register(&mut self, &Secret<T>) -> Result<(), RegisterError>`. A refusal changes nothing, so the scrubber keeps what it had. `register` takes any `Secret<T>` where `T: Zeroize + AsRef<[u8]>` (`String`, `Vec<u8>`, ...); non-UTF-8 bytes are refused with the new `RegisterError::NotUtf8` (the scrubber cleans text; such a secret could never match as written).
- **Breaking** (`serde`): `Deserialize for Secret<T>` now needs `T: AsRef<[u8]>` and refuses the exact text `<redacted>` with an error that says a serialize step already destroyed the secret, instead of silently storing the literal placeholder as the secret (a config write-then-read round trip). Why `AsRef<[u8]>`: only byte-like values can be mistaken for the placeholder. Tests: `tests/serde.rs` +3 (round trip errors with the message; near-misses stay ordinary values; control shows a plain `String` would have read it silently); removing the guard fails 2. `tests/scrubber.rs` +2 (a refusal keeps earlier secrets; byte secrets accepted, non-UTF-8 refused by name).

## 0.0.5

- ROADMAP row 3: keyed fingerprints (R5). `secret.fingerprint(&key)` returns a `Fingerprint` printed as `fp:` plus 8 lowercase hex characters (first 4 bytes of HMAC-SHA-256). `FingerprintKey::new(bytes)` refuses a key under 16 bytes with `KeyError { len }` (names the length, never the key); the key has blank `Debug` and zeroizes on drop; RedactAnt never stores keys. New dependencies `hmac` 0.13.0 and `sha2` 0.11.1 (PM-approved 2026-11-09; pure Rust, RustCrypto). Tests: `tests/fingerprint.rs` (10, byte-exact, 3 controls) and an RFC 4231 case 2 vector pinning the primitive; ignoring the key fails 3 (2 integration + the vector).

## 0.0.4

- ROADMAP row 4: cargo feature `serde`. `Secret<T>` implements `Serialize` writing the placeholder `"<redacted>"` (never the value; call `expose()` to serialize the real one) and `Deserialize` reading a value straight into a `Secret`. Tests: `tests/serde.rs` (6, byte-exact; R2 nested in struct/Option/Vec/map, R3 `unwrap`/`expect`/`unwrap_err` panic bytes, 2 negative controls). The CI test job now passes `--features serde` so they run.

## 0.0.3

- CI fix: the test job ran only `--lib --test canary`, which would have skipped `tests/scrubber.rs`. It now runs every test target (`cargo test --no-fail-fast`); `compile_fail` has `required-features = ["ui-tests"]` and runs only in the pinned compile-fail job (`--features ui-tests`). New cargo feature `ui-tests` (test-only, empty).
- ROADMAP row 2: `Scrubber` (R4). `Scrubber::new().with(&Secret<String>)?` registers a secret, refusing an empty or under-4-byte one with `RegisterError::{Empty, TooShort}` (names the length, never the value; DESIGN Q3). `clean` replaces every occurrence with `<redacted>`, longest secret first; `clean_or_drop` is ConfigurAnt's whole-message mode (same bytes); `clean_error` cleans an error and its whole `source()` chain; `clean_debug` cleans a `Debug` rendering. Plain bytes only: encoded or transformed secrets pass through (a test pins this). Tests: `tests/scrubber.rs` (11, byte-exact, 3 controls); reversing the longest-first sort fails 2.

## 0.0.2

- ROADMAP row 1: `Secret<T: Zeroize>` with blank `Display` (`<redacted>`) and `Debug` (`Secret(<redacted>)`), `expose()`, no `Clone`/`Deref`/`AsRef`/`Into`, zeroize on drop. Tests: `tests/canary.rs` (R1, byte-exact, nested in struct/Option/Vec/HashMap, 3 negative controls; a leaking `Display` mutation fails `display_and_debug_bytes_are_exact`), `tests/compile_fail.rs` (R6: clone, deref, into, as_ref, private field; one pass control). README example compiled as a doctest. The compile-fail (trybuild) tests run in their own CI job pinned to rustc 1.99.1, and the normal test job skips them, so a stable rustc bump cannot redden CI by changing error text.

## 0.0.1

- Docs only: `docs/DESIGN.md` and `ROADMAP.md`; open questions Q1-Q5 answered by the PM (one crate with a `serde` feature; encoding-aware scrubbing later; refuse short secrets with a named error; AuditAnt derive deferred, ROADMAP row 6; fixed `<redacted>` placeholder). No API yet; `publish = false`.
