kind: tests for more README claims
---
Tests now check these README sentences: `fingerprint` on a `Secret` field does not compile; a `BTreeMap` key must be `Ord` and a `HashMap` key `Hash`; the scrubber wipes its own copies when dropped; a base64, truncated or line-split secret is not found. No library code changed.
