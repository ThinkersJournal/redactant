# README claims census

Each claim in `README.md`, and the test that checks it. Names are `file::function` under `tests/`; `doctest` means a
code block in the README, run by `cargo test`; `untested` means no test would go red if the claim stopped being true.
The tests in "Proven by breaking the code"
below went red when the code was broken; every other listed test has only been read.

## `Secret`

| Claim | Checked by |
| --- | --- |
| An enum's variant name is printed in the field path | `derive.rs::enum_variants_report_variant_then_field_paths` |
| A default never applies to a field written as `Secret<..>` | `derive.rs::enum_defaults_apply_per_variant_and_the_schema_names_every_variant` (the schema string shows `password:secret`) |
| The derive knows a `Secret` field by the name `Secret`; an alias or renamed import needs an attribute | no test; read from `is_secret` in `redactant-derive/src/lib.rs` |
| `serde_view` serializes a flat map of dispositions | `serde_sink.rs` (leak and value checks), `public_items.rs::a_serde_view_keeps_its_context` |
| `Secret` has no `==`; no constant-time comparison is offered | `compile_fail.rs::ui` (`ui/eq.rs`, the `==` half) |
| A `Scrubber`'s `Debug` prints only the count | `scrubber.rs::a_scrubbers_debug_prints_only_the_count` |
| A `FingerprintKey`'s `Debug` is blank | `fingerprint.rs::key_debug_is_blank_and_bytes_exact` |
| A `KeyError` carries the length only | `fingerprint.rs::a_key_error_carries_the_length_only` |
| A `FingerprintKey` is wiped on drop | untested (the types say so) |
| `fingerprint` needs bytes, by attribute or struct default | `compile_fail_derive.rs::ui` (`ui-derive/fingerprint_not_bytes.rs`, `ui-derive/fingerprint_default_not_bytes.rs`) |
| A struct default covers a `Vec` or `Option` of secrets | `readme_edges.rs::a_struct_default_covers_a_wrapped_secret` |
| `None` and an empty list or map print nothing | `readme_edges.rs::empty_nested_values_print_nothing` |
| In `serde_view` a kept `None` is `null` and tags are strings | `readme_edges.rs::the_serde_view_shows_a_kept_none_as_null_and_tags_as_strings` |
| A map of secrets is `nested` and shows its keys | `readme_edges.rs::a_map_of_secrets_is_nested_and_shows_its_keys` |
| A registered `Scrubber` cleans from several threads | `readme_edges.rs::a_registered_scrubber_cleans_from_several_threads` |
| A `HashMap` prints sorted by key | `readme_edges.rs::hash_map_entries_print_sorted_by_key` |
| A map of plain values is neither `keep` nor `nested` | `compile_fail_derive.rs::ui` (`ui-derive/keep_map.rs`) |
| `serde_view` keys follow the printed order | `readme_edges.rs::the_serde_view_shows_a_kept_none_as_null_and_tags_as_strings` |
| A `Scrubber` can be shared between threads | `readme_edges.rs::a_scrubber_can_be_shared_between_threads` |
| The tag is the first 4 bytes of HMAC-SHA-256 | `src/fingerprint.rs::matches_rfc_4231_case_2` |
| The derive takes named, tuple and unit structs, enums and generics, not unions | `derive.rs::tuple_and_unit_structs_and_generics_and_user_keep`, `compile_fail_derive.rs::ui` (`ui-derive/union_not_supported.rs`) |
| The derive does not touch `Debug` or `Serialize` | untested (a negative about generated code) |
| Errors from the rest of a struct may quote their input | untested (the format's behaviour, not this crate's) |
| Copies made before a value reaches the `Secret` are not wiped | untested (this crate never sees those buffers) |
| With `serde` on anywhere in the build, a `Keep` type must be `Serialize` | untested |
| `Secret<T>` needs `T: Zeroize`; generic code repeats the bound | doctest (the generic function compiles with it) |
| Prints as `<redacted>` / `Secret(<redacted>)`, also nested | `canary.rs::display_and_debug_bytes_are_exact`, `canary.rs::nested_never_leaks` |
| `expose()` returns the stored value | `canary.rs::expose_is_the_only_way_to_the_value` |
| No `Clone`, `Deref`, `AsRef` or `Into<T>` | `compile_fail.rs::ui` (`ui/clone.rs`, `ui/deref.rs`, `ui/as_ref.rs`, `ui/into.rs`) |
| Wipes its memory when dropped | `canary.rs::drop_zeroizes_the_owned_value` (checks the call to `zeroize`; the wiping is `zeroize`'s own contract) |
| Needs Rust 1.88 or newer | CI step `Rust 1.88 floor` (the libraries build on 1.88; that an older one fails is not checked) |
| Without the `serde` feature, a struct deriving `Serialize` around a `Secret` does not compile | `tools/check-serde-off.sh` on `serde-off/`, in CI (the `Serialize` half, not `Deserialize`) |

## Scrubber

| Claim | Checked by |
| --- | --- |
| Removes a registered secret as written | `scrubber.rs::message_is_cleaned_bytewise` |
| Also in its `Debug`-escaped form | `scrubber.rs::a_secret_is_found_in_its_debug_escaped_form`, `scrubber.rs::control_and_non_printable_characters_are_found_when_escaped` |
| `clean_error` joins the `source()` chain with `": "` and cleans it | `scrubber.rs::source_chain_is_cleaned` |
| `clean_debug` cleans a `Debug` rendering | `scrubber.rs::debug_of_wrapped_error_is_cleaned` |
| ... the `{:?}` one, not `{:#?}` | `scrubber.rs::clean_debug_cleans_the_one_line_rendering_not_the_pretty_one` |
| `register` takes `Secret<String>` and `Secret<Vec<u8>>` | `scrubber.rs::byte_secrets_are_accepted_and_non_utf8_is_refused_by_name` |
| ... and any `Secret<T>` with `T: AsRef<[u8]>` (a caller's own type) | `scrubber.rs::a_callers_own_byte_type_can_be_registered` |
| The scrubber's own copy is wiped when it is dropped | `scrubber_wipe.rs::the_scrubbers_copies_are_wiped_when_it_is_dropped` (the plain and the escaped copy) |
| `RegisterError` implements `std::error::Error`, so `?` works | `scrubber.rs::both_refusal_errors_work_with_the_question_mark` |
| `RegisterError` has exactly `Empty`, `TooShort { len }`, `NotUtf8` | `scrubber.rs::register_error_has_exactly_the_three_documented_variants` |
| Refuses empty, under 4 bytes, non-UTF-8 | `scrubber.rs::short_and_empty_secrets_are_refused_with_a_named_error`, `scrubber.rs::byte_secrets_are_accepted_and_non_utf8_is_refused_by_name` |
| A refusal keeps what was registered before | `scrubber.rs::a_refusal_keeps_what_was_registered_before_it` |
| A refused secret is not scrubbed | `scrubber.rs::a_refused_secret_is_not_scrubbed` (the too-short refusal; an empty or non-UTF-8 value cannot appear in text as written) |
| A transformed secret is not found (the stated limit) | `scrubber.rs::control_transformed_secret_is_not_found_and_says_so` (percent-encoding, base64, truncation, a line split) |
| `clean_or_drop` returns the message or the fixed replacement | `scrubber.rs::clean_or_drop_matches_configurant_bytes` |
| The startup pattern registers two of three | doctest |

## Fingerprint

| Claim | Checked by |
| --- | --- |
| Same secret and key give the same tag | `fingerprint.rs::stable_for_one_key_and_value` |
| Different keys give different tags | `fingerprint.rs::differs_across_keys_and_across_values` |
| 11 characters, `fp:` and 8 hex (a 4-byte tag) | `fingerprint.rs::shape_is_fp_colon_eight_lowercase_hex` |
| Key under 16 bytes is refused | `fingerprint.rs::short_key_is_refused_with_a_named_error` |
| `KeyError` implements `std::error::Error` | `scrubber.rs::both_refusal_errors_work_with_the_question_mark` |
| Key bytes are used as written (no hex decoding, no trimming) | `fingerprint.rs::key_bytes_are_used_as_written` |
| `key.tag(bytes)` equals `Secret::fingerprint` on the same bytes | `fingerprint.rs::key_tag_equals_secret_fingerprint_on_the_same_bytes` |
| Tags match across restarts | `fingerprint.rs::key_bytes_are_used_as_written` (the tag equals an independently computed HMAC) |

## Records (`derive`)

| Claim | Checked by |
| --- | --- |
| The `Login` example prints as shown | `derive.rs::the_readme_example_prints_what_the_readme_says`, doctest |
| `keep` needs `Keep`; `Secret<T>` never has it | `compile_fail_derive.rs::ui` (`ui-derive/keep_secret.rs`, `ui-derive/keep_user_type.rs`) |
| Primitives, `String` and containers are `Keep`; a user type opts in | `redact_canary.rs::keep_is_implemented_for_the_documented_types_and_a_user_type_opts_in` |
| `fingerprint` shows a tag with a key, `<redacted>` without | `derive.rs::d3_d4_fingerprint_with_and_without_a_key` |
| `redact` withholds; `nested` descends | `derive.rs::d1_d2_d5_paths_and_dispositions_through_the_derive` |
| A field with no attribute is a compile error | `compile_fail_derive.rs::ui` (`ui-derive/unannotated.rs`) |
| `#[redact(default = "redact" / "fingerprint")]` | `derive.rs::struct_default_redact_covers_unannotated_fields_and_explicit_wins`, `derive.rs::enum_defaults_apply_per_variant_and_the_schema_names_every_variant` |

| Fields print in declared order | `derive.rs::d1_d2_d5_paths_and_dispositions_through_the_derive` |
| `fingerprint` on a `Secret` field does not compile | `compile_fail_derive.rs::ui` (`ui-derive/fingerprint_secret.rs`) |
| A stored `Fingerprint` field prints its tag without a key | `derive.rs::a_stored_fingerprint_shows_without_a_key_and_does_not_follow_the_secret`, doctest |
| A stored `Fingerprint` field does not follow a later change to the secret | `derive.rs::a_stored_fingerprint_shows_without_a_key_and_does_not_follow_the_secret` |
| `nested` takes an `Option`, `Vec`, array or map; the `User` example prints as shown | doctest |
| `None` prints nothing | `redact_output.rs::every_container_impl_reports_its_contents`, doctest |
| A map key must be `Keep` | `compile_fail_derive.rs::ui` (`ui-derive/map_secret_key.rs`) |
| ... and `Ord` (`BTreeMap`) or `Eq + Hash` (`HashMap`) | `compile_fail_derive.rs::ui` (`ui-derive/map_key_btree.rs`, `ui-derive/map_key_hash.rs`; the `Hash` half, not `Eq` alone) |

## serde

| Claim | Checked by |
| --- | --- |
| The named major versions of `serde` and `serde_json` | `serde.rs::the_readme_serde_section_names_the_manifests_major_versions` |
| `Secret<Vec<u8>>` reads from a JSON array of numbers | `serde.rs::a_byte_secret_reads_from_a_json_array_of_numbers` |
| `Serialize` writes `"<redacted>"` | `serde.rs::serialize_writes_the_placeholder_bytes`, `serde.rs::serialize_nested_never_leaks` |
| `Deserialize` reads the value | `serde.rs::deserialize_reads_the_value_into_a_secret` |
| Deserialization errors never include the input value | `serde.rs::deserialization_errors_never_include_the_input_value` (a set of cases, not a proof), `serde.rs::unreadable_input_gives_the_same_fixed_text` |
| Reading `"<redacted>"` back is an error | `serde.rs::deserializing_the_placeholder_is_a_named_error_not_a_silent_secret` |
| The `serialize_with` persisting example | doctest |

Statements of non-goals ("What it does not do") have nothing to test.

## Item rustdoc

The crate page is the README (`src/lib.rs` includes it), so the tables above cover it. These are sentences in the item
docs that the tables above do not.

| Claim | Checked by |
| --- | --- |
| Touching matches are removed as one span | `scrubber_overlap.rs::adjacent_touching_secrets` (broken: red) |
| Replaced text is not rescanned | `rustdoc_claims.rs::replaced_text_is_not_rescanned` (broken: red) |
| A `RedactedView` ignores width and padding | `rustdoc_claims.rs::a_redacted_view_ignores_width_and_padding` (broken: red) |
| `{:#?}` prints one pair per line | `redact_output.rs::view_prints_every_path_on_one_line_or_one_per_line` (broken: red) |
| A hand-written impl's default schema is empty | `redact_output.rs::schema_text_of_wrappers_and_the_default` (broken: red) |
| The context carries the key id | `redact_canary.rs::output_is_deterministic_and_carries_the_key_id` (broken: red) |
| The derived `schema()` covers record fields declared as `&T`, slices, `Box`, `BTreeMap` and `HashMap`; the direct calls and generic fields stay empty | `schema_wrappers.rs` |
| `is_empty` is true only with nothing registered | `redact_output.rs::a_scrubber_with_a_secret_is_not_empty` (broken: red) |

Seven breaks, one at a time, on 2026-12-27, each after its test passed unbroken: 7 red.

Not tested, by kind:

| Kind | Sentences |
| --- | --- |
| Type shape, no compile-fail case | `FingerprintKey` has no `Clone`; `Fingerprint` has no `Serialize` impl |
| Wiping | a `FingerprintKey` is wiped on drop |
| Generated code or bounds | a `Keep` type must be `Serialize` under `serde`; a type alias of `Secret` is not recognised |
| Error text from other code | errors raised around a value keep the format's or the outer derive's text |
| Accessors | `len` counts a secret registered twice; `appears_in` matches the `Debug`-escaped form |
| Negatives and properties of the primitive | the crate stores no keys; a leaked log without the key does not allow testing guesses |

## Proven by breaking the code

13 breaks, one at a time, on 2026-12-25 at 5497652, after the same tests passed unbroken: 13 red, 0 not red.
The first 13 ran at 5497652; `Deref`, `AsRef` and `Into` ran at 4cc69ef, after the unbroken suite passed: 3 red.
The code under test is the same at both.
For these three the run script's own tally was wrong at first ("red 0": colour codes). `AsRef` and `Into` were read
from the saved output, all 8 case verdicts each. `Deref` was run again at 637d316 with the whole output saved and read:
8 of 8 verdicts, 3 not ok (`ui/deref.rs` and `ui/clone.rs` compiled; `ui/as_ref.rs` still failed to compile, with a
different error from the recorded one), after the unbroken suite gave 8 ok.

Why `ui/as_ref.rs` goes red under the `Deref` break: `s.as_ref()` now reaches the inner `String` through `Deref`.
Recorded error: ``E0599: no method named `as_ref` found for struct `Secret<T>` in the current scope``. Error with the
break: ``E0277: the trait bound `String: AsRef<String>` is not satisfied``. Without the break the case is ok.

| Break | Went red |
| --- | --- |
| `drop` no longer calls `zeroize` | `canary.rs::drop_zeroizes_the_owned_value` |
| `Debug` prints the value | `canary.rs::display_and_debug_bytes_are_exact` |
| `Display` prints the value | `canary.rs::display_and_debug_bytes_are_exact` |
| `Secret` gains `Clone` | `compile_fail.rs::ui` |
| `Serialize` writes the value | `serde.rs::serialize_writes_the_placeholder_bytes` |
| The format's own deserialization error passes through | `serde.rs::deserialization_errors_never_include_the_input_value` |
| The placeholder is accepted on read | `serde.rs::deserializing_the_placeholder_is_a_named_error_not_a_silent_secret` |
| `clean` returns its input | `scrubber.rs::message_is_cleaned_bytewise` |
| The escaped form is not registered | `scrubber.rs::a_secret_is_found_in_its_debug_escaped_form` |
| The shortest match wins | `scrubber.rs::longest_secret_wins_when_one_contains_another` |
| `clean_error` ignores `source()` | `scrubber.rs::source_chain_is_cleaned` |
| The fingerprint ignores the key | `fingerprint.rs::differs_across_keys_and_across_values` |
| The key's `Debug` prints the key | `fingerprint.rs::key_debug_is_blank_and_bytes_exact` |
| `Secret` gains `Deref` | `compile_fail.rs::ui`: `ui/deref.rs` compiled; this break also turns `ui/clone.rs` (compiled) and `ui/as_ref.rs` (different error) red |
| `Secret` gains `AsRef` | `compile_fail.rs::ui`: `ui/as_ref.rs` compiled |
| `Secret<String>` converts into `String` | `compile_fail.rs::ui`: `ui/into.rs` compiled |

Three more breaks on 2026-12-25, on the tree at 6ec6c06 plus these tests, after the unbroken suite passed: 3 red.

| Break | Went red |
| --- | --- |
| `drop` no longer calls `zeroize` | `scrubber_wipe.rs` (both copies freed unwiped) |
| The map impls lose their `Ord` and `Eq + Hash` bounds | `compile_fail_derive.rs::ui`: the two `map_key` cases compiled; `map_secret_key` changed its error |
| `Secret` gains `AsRef<[u8]>` | `compile_fail_derive.rs::ui`: a case compiled |
