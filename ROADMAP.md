# redactant ROADMAP

| # | Row | Source | Status | Waits on |
|---|---|---|---|---|
| 1 | `Secret<T>`: blank `Display`/`Debug`, `expose()`, no `Clone`, zeroize; canary tests R1, R6 with negative controls; README hello-world compiled in CI | `docs/DESIGN.md` sections 4, 7, 11 | done (PR #2, 0.0.2) | - |
| 2 | Scrubber (R4) | `docs/DESIGN.md` section 5 | done (PR #3, 0.0.3) | - |
| 3 | Keyed fingerprints (R5) | `docs/DESIGN.md` section 6 | done (PR #6, 0.0.5); hmac 0.13.0 + sha2 0.11.1 | - |
| 4 | `serde` feature (R2, R3) | `docs/DESIGN.md` section 7 | done (PR #4, 0.0.4) | - |
| 5 | ConfigurAnt row 27 adoption; SecretAnt stub removal | `docs/DESIGN.md` section 9 | unblocked: 0.1.2 published and tagged v0.1.2 (2026-11-09); consumer lanes adopt (ConfigurAnt row 27 adopted 0.1.2; SecretAnt consuming it) | consumer lanes; redactant answers API questions |
| 6 | Field-level derive for structured redaction (AuditAnt); the row 1 types must allow it without breaking changes | `docs/DESIGN.md` Q4 | done: slices 1-4 on main (#25-#28; design `docs/DERIVE.md`); `redactant-derive` published (0.1.14, 0.1.17) alongside `redactant`; AuditAnt answered section 9 (DERIVE.md 9b) and consumes the derive; patent (`PATENT-SWEEP.md` Re-sweep 4, read 2026-12-02, after slice 4 merged): US12367314B1 and US8301726B2 (grant of US20090164515A1) outside as read at d550f7c, not a clearance; the other five applications on that list read the same day and outside as read, as is an unlisted active GB2506489A-family set (US9349026B2, EP2734953B1, AU2012288609B2); findings, not a clearance | consumer-owned adoption; redactant answers API questions |
| 7 | Detector: screen text for secret shapes, class only (SageAnt asked 2026-11-14) | `docs/DETECT.md` | design written; patent verdicts for the family are in `PATENT-SWEEP.md` Re-sweep 2 (`HighEntropy` not built, PM 2026-11-14) and, for US8156159B2 claim 11, in the Re-sweep 4 reads (design watch in `docs/DETECT.md`); no code and no API until the PM has read it; v1 for SageAnt is the registered route (`Scrubber::appears_in`) | PM |
