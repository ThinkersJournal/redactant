# redactant ROADMAP

| # | Row | Source | Status | Waits on |
|---|---|---|---|---|
| 1 | `Secret<T>`: blank `Display`/`Debug`, `expose()`, no `Clone`, zeroize; canary tests R1, R6 with negative controls; README hello-world compiled in CI | `docs/DESIGN.md` sections 4, 7, 11 | done (PR #2, 0.0.2) | - |
| 2 | Scrubber (R4) | `docs/DESIGN.md` section 5 | done (PR #3, 0.0.3) | - |
| 3 | Keyed fingerprints (R5) | `docs/DESIGN.md` section 6 | done (PR #6, 0.0.5); hmac 0.13.0 + sha2 0.11.1 | - |
| 4 | `serde` feature (R2, R3) | `docs/DESIGN.md` section 7 | done (PR #4, 0.0.4) | - |
| 5 | ConfigurAnt row 27 adoption; SecretAnt stub removal | `docs/DESIGN.md` section 9 | done: ConfigurAnt adopted (its row 27) and SecretAnt adopted (its row 11, 2026-12-17); redactant answers API questions | - |
| 6 | Field-level derive for structured redaction (AuditAnt); the row 1 types must allow it without breaking changes | `docs/DESIGN.md` Q4 | done: slices 1-4 on main (#25-#28; design `docs/DERIVE.md`); `redactant-derive` published (0.1.14, 0.1.17) alongside `redactant`; AuditAnt answered section 9 (DERIVE.md 9b) and consumes the derive (its row 10); patent reads for the derive family are recorded privately (outside as read, not a clearance) | - |
| 7 | Detector: screen text for secret shapes, class only (SageAnt asked 2026-11-14) | `docs/DETECT.md` | design written; patent verdicts for the family are recorded privately (`HighEntropy` not built, PM 2026-11-14; design watch in `docs/DETECT.md`); no code and no API until the PM has read it; v1 for SageAnt is the registered route (`Scrubber::appears_in`) | PM |
| 8 | Fingerprint of a `Secret` field without copying it out: design question (explicit, audited `expose()`?) | README trial 6, 2026-12-25 | decided: A, keep as is (cluster PM, 2026-12-25); reasons in `docs/DESIGN-FINGERPRINT-SECRET.md`; no code. `#[redact(fingerprint)]` on a `Secret<..>` field does not compile, and the README shows a `Fingerprint` field instead | wake: a named consumer asks for a fingerprint of a `Secret` field (an issue or a lane [ASK] naming the use) |
| 9 | Property test for `Scrubber::clean`: random overlapping matches against a simple interval-union reference, the seed printed on failure | cluster PM, 2026-12-26 | in work (`lane/scrub-property`) | - |
| 10 | Derive macro mutants that cargo-mutants reports unviable: tell macro build errors from mutants the tests would detect, and cover the generated code through the compile-pass and compile-fail cases | cluster PM, 2026-12-26 | in work (`lane/derive-mutants`) | - |
