# Public items census

Each public item, and the test files under `tests/` that name it. Found by searching the test sources for the name
(read, not run): "named" does not mean the test would go red if the item broke. Doctests are not counted.

48 items: 38 were named by the first search, 10 were not. Each of those 10 now has its own test in
`tests/public_items.rs`: the 10 passed unbroken at af707c8, then one break per test turned it red (10 red, 0 not red).
The other 38 were not broken for this census, and their file column is the first
search's, made before `tests/public_items.rs` was added: it does not list that file.

| Item | Test files naming it |
| --- | --- |
| `Secret` | canary.rs, derive.rs, fingerprint.rs, redact_canary.rs (+14) |
| `Secret::new` | canary.rs, derive.rs, fingerprint.rs, redact_canary.rs (+11) |
| `Secret::expose` | canary.rs, redact_canary.rs, serde.rs, ui-pass/expose.rs |
| `Secret::fingerprint` | fingerprint.rs, redact_output.rs |
| `PLACEHOLDER` | `public_items.rs::placeholder_is_the_text_every_redaction_prints` (went red when broken) |
| `Scrubber::new` | redact_output.rs, scrubber.rs |
| `Scrubber::register` | redact_output.rs, scrubber.rs |
| `Scrubber::len` | scrubber.rs |
| `Scrubber::is_empty` | redact_output.rs |
| `Scrubber::appears_in` | scrubber.rs |
| `Scrubber::clean` | scrubber.rs |
| `Scrubber::clean_or_drop` | scrubber.rs |
| `Scrubber::clean_error` | scrubber.rs |
| `Scrubber::clean_debug` | scrubber.rs |
| `MIN_SECRET_LEN` | `public_items.rs::min_secret_len_is_the_shortest_secret_registered` (went red when broken) |
| `RegisterError::Empty` | scrubber.rs |
| `RegisterError::TooShort` | scrubber.rs |
| `RegisterError::NotUtf8` | scrubber.rs |
| `FingerprintKey::new` | derive.rs, fingerprint.rs, redact_canary.rs, redact_output.rs (+2) |
| `FingerprintKey::tag` | fingerprint.rs |
| `Fingerprint (named type)` | `public_items.rs::a_fingerprint_is_a_copyable_hashable_value_with_one_text` (went red when broken) |
| `KeyError` | fingerprint.rs |
| `KeyError.len` | fingerprint.rs |
| `MIN_KEY_LEN` | `public_items.rs::min_key_len_is_the_shortest_key_accepted` (went red when broken) |
| `Context::without_key` | derive.rs, redact_canary.rs, redact_output.rs, serde_sink.rs |
| `Context::with_key` | derive.rs, redact_canary.rs, serde_sink.rs |
| `Context::with_key_id` | redact_canary.rs |
| `Context::key_id` | redact_canary.rs |
| `Context::fingerprint` | redact_canary.rs |
| `Disposition::Redacted` | derive.rs, redact_canary.rs, redact_output.rs |
| `Disposition::Fingerprint` | derive.rs, redact_canary.rs, redact_output.rs |
| `Disposition::Kept` | derive.rs, redact_canary.rs, ui/keep_secret.rs, ui-pass/keep_value.rs |
| `Segment::Field` | redact_canary.rs, redact_output.rs |
| `Segment::Variant` | `public_items.rs::a_derived_enum_reports_variant_segments` (went red when broken) |
| `Segment::Index` | `public_items.rs::a_sequence_reports_index_segments` (went red when broken) |
| `Segment::Key` | `public_items.rs::a_map_reports_key_segments` (went red when broken) |
| `Sink (implemented)` | derive.rs, redact_canary.rs, redact_output.rs |
| `Redact::describe_at` | redact_canary.rs, redact_output.rs |
| `Redact::describe` | derive.rs, redact_canary.rs |
| `Redact::schema` | derive.rs, redact_output.rs |
| `Redact::redacted` | derive.rs, redact_output.rs |
| `Redact::redacted_with` | derive.rs, redact_canary.rs |
| `Redact::serde_view` | serde_sink.rs |
| `Keep (opt in)` | derive.rs, redact_canary.rs, serde_sink.rs, ui-derive-pass/keep_user_type.rs |
| `RedactedView (named type)` | `public_items.rs::a_redacted_view_can_be_named_and_prints_the_same_either_way` (went red when broken) |
| `serde_sink::serialize` | `public_items.rs::serde_sink_serialize_writes_a_flat_map` (went red when broken) |
| `serde_sink::SerdeView (named type)` | `public_items.rs::a_serde_view_keeps_its_context` (went red when broken) |
| `derive(Redact)` | derive.rs, serde_sink.rs, ui-derive/conflict.rs, ui-derive/default_keep.rs (+20) |
