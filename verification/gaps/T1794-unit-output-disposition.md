# T1794 — UNIT output disposition and synthetic producer/consumer KAT

Status: bounded verification-tool contract coverage; not an engine compatibility claim.

Scope: synthetic fruit-labeled transformation records on existing native and Rust producer APIs, consumed by the existing Python batch projector and paired report. Tests distinguish a missing expected output, an explicitly empty expected output, an incorrect expected output, unsupported transformation, and an unavailable measurement. A valid measured byte string remains comparable when expectation is absent; an absent measurement remains unavailable. Assertion applicability, producer assertion consistency, measurement validity, and actual-to-actual comparability are separate fields/dispositions. Ordinary `noMatch` records are handled by the dedicated `admit_no_match.py` route and focused KAT, not inferred through transformation-output disposition.

Reproduce: `python3 -m unittest verification.unit-inventory.test_fruit_operator_batch verification.unit-inventory.test_paired_report`; Rust component build/test: `cargo test -p modsec-unit-replay --locked`.

Limits: synthetic offline labels only. No historical replay, inventory refresh, full runner/corpus, source-corpus scenario, security testing, or compatibility conclusion. Existing earlier reports are not reinterpreted as new passes; unmeasured observations remain unmeasured. Transformation availability documentation was corrected from a static reading of the named KAT scope; no availability inventory was refreshed.
