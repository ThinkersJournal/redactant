kind: recursive schemas and overlapping matches
---
- `schema()` now handles a type that contains itself through a list (a recursive reference is shown as <recursive>)
- the scrubber now redacts the union of overlapping matches
