# Public items census

Each public item, and the test files under `tests/` that name it. Found by searching the test sources for the name
(read, not run): "named" does not mean the test would go red if the item broke. Doctests are not counted.

48 items: 38 named, 10 not named.

| Item | Test files naming it |
| --- | --- |
| `Secret` | canary.rs, derive.rs, fingerprint.rs, redact_canary.rs (+14) |
| `Secret::new` | canary.rs, derive.rs, fingerprint.rs, redact_canary.rs (+11) |
| `Secret::expose` | canary.rs, redact_canary.rs, serde.rs, ui-pass/expose.rs |
| `Secret::fingerprint` | fingerprint.rs, redact_output.rs |
| `PLACEHOLDER` | untested by name; its text `<redacted>` is asserted literally |
| `Scrubber::new` | redact_output.rs, scrubber.rs |
| `Scrubber::register` | redact_output.rs, scrubber.rs |
| `Scrubber::len` | scrubber.rs |
| `Scrubber::is_empty` | redact_output.rs |
| `Scrubber::appears_in` | scrubber.rs |
| `Scrubber::clean` | scrubber.rs |
| `Scrubber::clean_or_drop` | scrubber.rs |
| `Scrubber::clean_error` | scrubber.rs |
| `Scrubber::clean_debug` | scrubber.rs |
| `MIN_SECRET_LEN` | untested by name; 3 bytes refused and 4 accepted is tested |
| `RegisterError::Empty` | scrubber.rs |
| `RegisterError::TooShort` | scrubber.rs |
| `RegisterError::NotUtf8` | scrubber.rs |
| `FingerprintKey::new` | derive.rs, fingerprint.rs, redact_canary.rs, redact_output.rs (+2) |
| `FingerprintKey::tag` | fingerprint.rs |
| `Fingerprint (named type)` | untested by name; values are compared and printed |
| `KeyError` | fingerprint.rs |
| `KeyError.len` | fingerprint.rs |
| `MIN_KEY_LEN` | untested by name; 5 bytes refused and 16 accepted (15 is not tried) |
| `Context::without_key` | derive.rs, redact_canary.rs, redact_output.rs, serde_sink.rs |
| `Context::with_key` | derive.rs, redact_canary.rs, serde_sink.rs |
| `Context::with_key_id` | redact_canary.rs |
| `Context::key_id` | redact_canary.rs |
| `Context::fingerprint` | redact_canary.rs |
| `Disposition::Redacted` | derive.rs, redact_canary.rs, redact_output.rs |
| `Disposition::Fingerprint` | derive.rs, redact_canary.rs, redact_output.rs |
| `Disposition::Kept` | derive.rs, redact_canary.rs, ui/keep_secret.rs, ui-pass/keep_value.rs |
| `Segment::Field` | redact_canary.rs, redact_output.rs |
| `Segment::Variant` | untested by name; variant names appear in asserted paths |
| `Segment::Index` | untested by name; `[0]` appears in asserted paths |
| `Segment::Key` | untested by name; map keys appear in asserted paths |
| `Sink (implemented)` | derive.rs, redact_canary.rs, redact_output.rs |
| `Redact::describe_at` | redact_canary.rs, redact_output.rs |
| `Redact::describe` | derive.rs, redact_canary.rs |
| `Redact::schema` | derive.rs, redact_output.rs |
| `Redact::redacted` | derive.rs, redact_output.rs |
| `Redact::redacted_with` | derive.rs, redact_canary.rs |
| `Redact::serde_view` | serde_sink.rs |
| `Keep (opt in)` | derive.rs, redact_canary.rs, serde_sink.rs, ui-derive-pass/keep_user_type.rs |
| `RedactedView (named type)` | untested by name; its output is asserted through `redacted()` |
| `serde_sink::serialize` | untested by name; reached through `serde_view` |
| `serde_sink::SerdeView (named type)` | untested by name; returned by `serde_view` |
| `derive(Redact)` | derive.rs, serde_sink.rs, ui-derive/conflict.rs, ui-derive/default_keep.rs (+20) |
