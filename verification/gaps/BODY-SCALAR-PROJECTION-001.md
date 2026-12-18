# BODY-SCALAR-PROJECTION-001

- Category/status: semantic differences corrected; independent confirmation open.
- Found on: `379b3ee767946ed2289452350cab37f154405961`; skipped-P2 variant also reproduced on intermediate `39f33064035c1e0d2ab22cade482cc4cec91dc29`.
- Scope: bare and grouped body scalars, early empty response candidates, disabled/skipped request-body publication in later phases.
- Expected (unmodified v3.0.17 public APIs): empty RESPONSE_BODY matches `@rx ^$` in phases 1–3. Request body remains empty in later phases when access is Off or P2 is skipped, despite a host attachment.
- Before fix: Rust early response has no candidate; disabled/skipped late request uses original body. Generic host body readback is UnsupportedSelector (missing Rust API capability, not native getter parity).
- Root causes: optional response attachment confused with scalar existence; late snapshot fallback used original request rather than publication state.
- Fix: always project a response scalar, default empty; late request projection uses published inspected snapshot or empty. Add borrowed phase-aware host scalar readback without changing producers.
- Fix revision: `e56e5d7eefebe74884a8fb70e0e43fbd7370b61e`, T-2772.
- Evidence, inputs, baseline/raw output, commands and limitations: `verification/body-projection/README.md`; final artifact `6b76d6a0-597d-4d80-83a1-304ca7dc7adc`.
- Permanent regressions: five tests in `crates/modsec/tests/body_contracts/body_projection.rs`, selected with `cargo test --locked -p modsec --test request_body_contracts body_projection`.
- Related: `REQUEST-BODY-ACCESS-LIMIT-001` preserved; `REQUEST-BODY-REJECT-PHASE-001` excluded/open. Independent integrated confirmation is required before closure.
