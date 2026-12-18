# T-3014 independent gap replay (base `e529ffba5f1b8b533653401adcd6ba7c6d779c84`)

Scope: six records AUDIT-STORAGE-EEXIST-001, T2590-RULE-METADATA-EXPANSION,
UNIT-RESIDUAL-PUBLIC-API-001, T2487-001, T2487-002, and T2525-001.
Runs used only checked-in synthetic configs and local public API clients; no traffic
was sent. Reference was the installed `pkg-config modsecurity` 3.0.17 build.

## Replays

From repository root:

```
bash verification/numeric-following-message/reproduce.sh /tmp/t2525-independent
bash verification/metadata-defaults/reproduce.sh
bash verification/rule-metadata-expansion/reproduce.sh /tmp/t2590-independent
```

All three commands exited 0. `pkg-config --modversion modsecurity` returned
`3.0.17`. Numeric-following-message replay completed its generated ordinary
numeric/apostrophe fixtures through native and Rust public API. The metadata-defaults
client replay exercised local GET/POST/GET transactions and late default variants.
The T2590 replay reported seven accepted configurations agreeing over GET/POST/GET
and native rejection of invalid severity. These are independent execution results,
not imported author observations. Outputs were temporary under `/tmp`; checked-in
author evidence remains unchanged.

## Per-record disposition

* **T2487-001 — pending.** Paired metadata-defaults replay passed. Still pending:
  exact permanent regression test invocation/result and provenance tying the fix
  evidence to the exact integrated implementation SHA; the replay alone is not
  sufficient closure evidence.
* **T2487-002 — pending.** Same replay passed, including conditional numeric and
  late-default configurations. Exact-SHA fix provenance and a named permanent
  regression result are not established by this replay.
* **T2525-001 — pending.** Reproduction script passed; this report does not claim
  its original-vs-reduced outputs are fully equivalent or bind the fix evidence to
  current-main SHA. Need inspect/compare raw outputs and verify named regression.
* **T2590-RULE-METADATA-EXPANSION — pending.** Paired replay passed as reported
  above. Named regression selection and evidence-to-current-fix-SHA association
  remain unverified here.
* **AUDIT-STORAGE-EEXIST-001 — pending.** No independent audit harness run in this
  batch; requires exact configured existing-file fixture, both transaction
  diagnostic results, retained-file/index assertions, and regression execution.
* **UNIT-RESIDUAL-PUBLIC-API-001 — pending.** No independent UNIT residual replay in
  this batch; requires paired geoLookup/validateByteRange cases, initialization
  receipt evidence, and exact registered regression test result. Held operator rows
  remain explicitly out of scope and are not treated as passed.

All six remain pending. No record is closed or called independently verified.
Record-level author evidence and its SHA references were preserved. Scope is limited
to the listed benign fixtures; no full compatibility, suite, logging, or state
equivalence claim is made. Follow-up should execute the missing targeted regressions,
compare persisted raw paired results, and bind source/tests to the exact tested head.
