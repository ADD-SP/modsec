# T-2413 — `MODSEC_BUILD` scalar compatibility

- Category: behavior compatibility / regression.
- Baseline: unmodified v3.0.17; source-only native/Rust paired comparison.
- Evidence: paired frozen 16-case source/client/provenance archive `d7c0f313-35f2-47ec-9ace-b964504e5807` (artifact; includes original BEFORE and measured AFTER source/results, exact fixtures, raw and normalized observations, reference excerpts, and reproduction). Native reference source is unchanged for the paired run.
- Native measured facts: case-insensitive bare scalar, canonical retained name `MODSEC_BUILD`, bytes `030017100`; scalar count result one; keyed bare selectors and keyed macro references rejected; transformations affect comparison input but not the underlying macro scalar; matched-name logdata is canonical; TX copy and later-phase readback persist across fresh transactions. Literal controls 3.0.17 and 03001700 do not match.
- Permanent regression: grouped in `crates/modsec/tests/request_count/request_variable_rules.rs`; retains direct byte resolution, case variants, bare-vs-keyed/count-suffix admission, count, transforms, literal control, logdata scalar and canonical matched name, and compile-time rejection of keyed macro references. The original §2.1 regression remains in `crates/modsec/tests/phase1.rs`.
- Scope limitation: this fixed compatibility scalar does not perform host version detection. Native rejects explicitly empty quoted `msg`/`logdata`; Rust retains that separate existing admission behavior. No unsupported contract is forced.
- Reproduction: `cargo test -p modsec --test request_count --locked`; `cargo test -p modsec --test phase1 --locked`.
