# Exact requested production endpoint AFTER

Participating-author Designer evidence, NOT independent review, verification or Safety evidence.

Concrete agent-5098 request: e62a15f0f667452968a311ef63bc75499cb8bd4f. Actual task fork from get_task: d0797e29701d72374e6b1fddef128191574164eb. Clean disposable source cloned from /workspace with --shared --no-checkout then checkout --detach at exact requested SHA; endpoint printed exact SHA, status empty before/after. Product untouched.

Previous exact AFTER was ee02042722d6ff923c71e41f325ae42baa7effa8, as documented in AFTER-EXACT-ee.md; it was NOT e62. This report adds a new actual measurement at e62. Previous physical /tmp directory did not survive turn reset. Current evidence restored from tracked verification/evidence/t2151 at e62 to /tmp/t2151-e62/evidence; frozen clients/rules/transaction checksums verified before and after. No original-inode continuity claim. Original reference/BEFORE records reused without rerunning; original clients used identical physical files; new AFTER uses their checksum-identical restored bytes.

## Measured outcomes

- External public Rust client build `cargo build --offline --locked --manifest-path /tmp/t2151-e62/evidence/build-aftere62/Cargo.toml`: PASS, debug profile, 15.19s. Exact source endpoint/command in records/endpoint-aftere62.txt; full build log records/rust-build-aftere62.txt.
- All 28 fixed benign fruit pass/log file executions completed with zero process exit codes. Printed load/runtime rejections also exit zero: not 28 compatibility passes.
- Normalization: 168 historical/current records, 15 BEFORE assertions PASS. Added aftere62 label recognition only; frozen client/rules/transactions unchanged.
- Exact AFTER evidence assertions: 10 PASS in records/assertions-e62.json. All 8 bounded core controls (excluding core-unbound) equal installed unmodified v3.0.17 on all three ordered transactions.
- Full-file observable equality 10/28 AFTER vs 3/28 BEFORE. All 28 normalized e62 observations exactly equal prior ee observations. Comparison table records/comparison-e62.tsv.
- Remaining bare RESOURCE/RESOURCE.KEY and unbound-write limitations unchanged. Equals grammar acceptance matches reference, but corresponding execution remains unequal. Acceptance, assertion results and execution compatibility are separate claims.
- Product tests, production build, Clippy and formatting NOT run in this measurement. Author owns these separate checks. External-client build is not a product acceptance run.

## Reproduce

Supply clean source at exact e62 SHA, extract this source-only evidence archive, then:

```
sha256sum -c inputs.sha256
python3 reproduce.py --source /path/to/clean/e62 --label aftere62
python3 normalize.py
python3 compare_e62.py
sha256sum -c inputs.sha256
```

`--reference` optionally rebuilds saved C++ client against pkg-config modsecurity and uses the same physical files; no archived executable is required. Public C++ tx.m_rulesMessages and processURI(uri,method,version); public Rust tx.messages(). No intervention API, traffic, instrumentation, corpus, scenarios, credentials or security work. Environment narrowly allowlisted in records/environment-aftere62-allowlist.txt. Original reference runtime/source provenance and normalization details: REPORT.md. Successful stage representations normalized; ordered messages/data, transaction indices and errors retained; load rejection wording excluded from equality only. Raw records preserved. No general compatibility, body/response or audit-sink claim. Archive excludes executables, source checkout, targets, generated build directories and caches.
