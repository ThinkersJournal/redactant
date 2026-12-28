kind: a quickstart example; more tests of the scrubber and the derive
---
`examples/quickstart.rs` shows the shortest use of a `Secret`, and `easyants-card.toml` lists the crate on EasyAnts. A property test checks `Scrubber::clean` against a simple model on random overlapping matches. A compile-pass case checks what the derived code does (schema strings, bounds, defaults, unit variants); `docs/MUTATION.md` records the mutation run. README wording is clearer in several places.
