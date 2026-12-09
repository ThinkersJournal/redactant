kind: Fixed
---
Updated `serde` (with `serde_core`, `serde_derive`) in `Cargo.lock` from the yanked 1.0.229 to 1.0.230, and stopped tracking the lane working note `HANDOFF.md` (now in `.gitignore`). Verified with `cargo test --no-fail-fast --features serde`.
