# Mutation record

Tool: cargo-mutants 27.1.0. Features `serde,derive`, in cargo-mutants' own copy of the tree. `--list` counts are the population; each row adds up to it.

## 2026-12-26, run at 537d34c

| File | `--list` | Caught | Missed | Timeout | Unviable |
|---|---|---|---|---|---|
| `src/scrubber.rs` | 32 | 32 | 0 | 0 | 0 |
| `redactant-derive/src/lib.rs` | 29 | 5 | 1 | 0 | 23 |
| `src/secret.rs` | 7 | 4 | 0 | 0 | 3 |

`src/scrubber.rs` ran alone. The other two ran together with `--workspace --test-workspace=true`.

The one missed mutant deletes the `"keep"` arm of `default_of` in `redactant-derive/src/lib.rs`. No unit test sees it. The compile test `ui-derive/default_keep` fails with that arm removed (applied by hand at 3bde447; `default_of` is the same at 537d34c).

## 2026-12-26, run at 23993a4

One run over all three files, `--workspace --test-workspace=true`, its own output directory. Baseline 19 s build + 3 s test; test limit 20 s; no timeouts.

| File | `--list` | Caught | Missed | Timeout | Unviable |
|---|---|---|---|---|---|
| `src/redact.rs` | 50 | 36 | 1 | 0 | 13 |
| `src/fingerprint.rs` | 7 | 4 | 0 | 0 | 3 |
| `src/serde_sink.rs` | 8 | 6 | 0 | 0 | 2 |

The missed mutant replaces the body of `Context::without_key` with `Default::default()`. It is equivalent: the body is `Context::default()`, which is the same call.

## 2026-12-28, derive, compile cases only, run at 07103a1

`redactant-derive/src/lib.rs`, tests limited to the compile-pass and compile-fail cases: `cargo mutants --workspace --test-workspace=true --features ui-tests,derive --file redactant-derive/src/lib.rs --cargo-test-arg=--test --cargo-test-arg=compile_fail_derive --baseline=skip --timeout=900` (rustc 1.99.1; the unmutated test command passed first).

| `--list` | Caught | Missed | Timeout | Unviable |
|---|---|---|---|---|
| 51 | 26 | 0 | 0 | 25 |

Without `ui-derive-pass/generated.rs` the same run gives 1 caught, 25 missed and 25 unviable.

"Unviable" means the build failed, which covers two different things. Read from each mutant's build log:

- 4 are macro build errors (`redactant-derive` itself does not compile): `Default::default()` bodies for `field_disposition`, `default_of`, `schema_type` and `field_parts`.
- 21 are detected: the macro builds and at least one test target of `redactant` does not compile with the code it generates.
