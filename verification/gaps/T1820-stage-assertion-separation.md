# T1820 — stage measurements and assertion association

- Category/status: verification adapter boundary / addressed in FAST; synthetic-only evidence.
- Scope: `stage_projection.adapt_native_batch`, `adapt_rust_batch`, `project_pair`, and `inventory_report.report`.
- Minimal repro: run `python3 -m unittest verification/reference-regression/test_stage_projection.py` and `python3 -m unittest verification/reference-regression/test_inventory_report.py`. The new KAT uses fruit labels, declared source index 0, and deliberately mismatches expected status 452 against measured 451/453. Mutating producer verdicts leaves stage measurements unchanged.
- Producer contract (static source inspection only): `run_batch.py` emits `http_assertion`, `expected_assertions`, and per-key `assertions`; `run_rust_batch.py` emits fixture `expected` plus `assertions` from `assertion_dispositions`. These are assertion outputs, distinct from `observation.stages` / `actual.stages`.
- Evidence limits: no real declarations, source data, fixtures, runners, engines, rules, corpora, or policy were accessed or executed; no compatibility or suite credit. Synthetic adapters do not establish behavior of producer runtime execution.
- Resolution: preserve producer assertion fields verbatim at projection; retain raw stages independently. Missing/ambiguous identity remains unavailable, never guessed.
