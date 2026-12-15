# T-1323 — request body length after body processing / T-1323——请求体处理后的长度

- Category/status: scoped semantic-difference check; **excluded (measured no discrepancy)**.
- Scope: ordinary `REQUEST_BODY_LENGTH`, phase 2 after explicit request-body processing; empty candidate vs absent body vs present bytes; separate missing collection control.
- Discovery revision: `7dba4061dfa23551860016729050b0fceddf7147` (phase-one work); phase-two probe and regression are in this change.
- Input and shared fixture: `verification/gaps/evidence/T1323/rules.conf`; Rust test and native client use that exact file. Fresh POSTs: omitted body, explicitly present empty body, `apple`.
- Expected/native/Rust public observations: omitted and empty select `@eq 0` (status 461); `apple` selects `@eq 5` (status 462). Header processing continues; explicit body processing triggers the marker. Rust missing `REQUEST_HEADERS:X-Missing` does not match `@eq 0` and continues.
- Interpretation limit: the matching numeric `@eq 0` result for omitted and explicitly empty bodies does **not** distinguish their raw representations, nor does it establish behavior for a body containing the literal byte `0`. This evidence is about the scoped numeric predicate only; raw-value behavior is unmeasured here.
- Reproduction, environment, source, raw evidence, and limits: `verification/gaps/evidence/T1323/README.md`, `native.cpp`, `native.raw`, and `rules.conf`.
- Root cause: none found within measured scope; existing Rust behavior agrees. No engine behavior changed. This is a durable exclusion, not proof of general compatibility.
- Regression: `crates/modsec/tests/body_length_t1323.rs`.
