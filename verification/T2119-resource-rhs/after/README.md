# T2119 participating-author BEFORE measurements

This is author/design evidence, not independent verification. Product checkout untouched.

## Endpoints and source
Actual T-2119 workspace.base and clean disposable clone HEAD: `2fc5c691b0d437336dee5658642154927083d941`. The source clone was created with `git clone --no-hardlinks --no-checkout /workspace /tmp/t2119-before` followed by detached checkout of that full SHA. `git status --porcelain` was empty before/after the measurements. No implementation source edits, instrumentation, or installed library changes were made. No uncached build claim: Cargo may use shared compilation cache.

Full public #1012 discussion was read using read_discussion, next_offset=null (14 records); full original public finding #7793168163 is retained in public-7793168163.txt. The exact original physical colon_copy.conf/dot_copy.conf were NOT printed in that comment. Access to its cited artifact 224efd9e-4bcb-453d-9163-7382243bae65 was attempted and denied ('artifact unavailable'); Driver asked for source access. Thus these 15 files are explicitly NEW closely related variants, NOT an exact original replay. Original replay remains pending. No original public controls were rewritten.

## Observed results
All 15 native configurations loaded and completed all phases. Literal and TX assignment controls plus adjacent +2 arithmetic control have identical retained ordered rule-message ID/message/logdata rows in both engines. For colon/dot/mixed/case/same-phase/changed/computed-key/key-case/byte-valued RESOURCE assignments, Rust reports InvalidMacro on the RHS, then PreviousExecutionFailed, while native succeeds.

Native exact-key results: guava-bin starts pulp=11, PUT changes it to 17, PATCH changes it to 23; following fresh GET transactions retain the selected key's value. HEAD binds a different literal lime-bin (or Guava-bin case variant) and sees empty, later GET returns to guava-bin and its prior value. Computed TX.bin key produces that same scoped result. Same-phase copy sees the newly assigned value; changed phase-2 value produces juice=29. Mixed RHS yields `ripe-11-11-11-end`; mixed-case `%{resource:PuLp}` resolves 11. UTF8 punctuation value `ripe_guava/é:seed` remains exact. Public retained messages and later direct juice=11 rules expose the results; phase integers alone are not used as match proof.

Unresolved controls are separate: absent member, dot absent member, and unbound collection produce empty expansion natively but InvalidMacro in Rust. These observations do not authorize scope expansion and are not counted as repaired. No malformed empty arithmetic control was authored; original public report already lists that discrepancy separately.

`summary.txt`/`comparison.json` give actual booleans, errors, and later readbacks per case. Known-answer assertions (URI witness present, all native phases complete, control parity, concrete native copy/mixed/bytes results, baseline errors) pass. A printed false equality is an observed mismatch, not a failed known-answer assertion or a pass claim. No AFTER has run yet.

## Reproduction
Keep cases/ and inputs.txt as the single shared physical inputs; BOTH clients read those exact files. No generator is invoked by run.sh. Recreate clean source checkout at the above SHA, then:

```
bash run.sh before /tmp/t2119-before 2fc5c691b0d437336dee5658642154927083d941
```

Clients are source-built: C++17 `g++ -std=c++17 -O2 native.cpp $(pkg-config --cflags --libs modsecurity)` against installed unmodified v3.0.17; Rust synchronous public Engine.load, Request, tx.process_*, tx.messages APIs. Native uses processConnection, processURI(uri,method,version), five process phase methods and tx.m_rulesMessages. No intervention API, traffic, credential, policy, or instrumentation calls. Inputs explicitly contain method URI version; connection endpoints are synthetic loopback literals, no socket activity. Empty request/response header lists/bodies, response status 200. One ruleset per case, ordered new transactions reuse it; each process starts fresh state.

Initial locked Cargo invocation without a lockfile failed (101). Copied the actual baseline Cargo.lock and built offline to add only this scratch client root, then reran `RUSTFLAGS='-D warnings' cargo build --locked --offline` successfully. Both outputs retained. Native compilation succeeded. No tests, Clippy, formatting, workspace, official suite, CRS, coverage, safety or security research performed/claimed in this evidence-only assignment.

`settings.txt` contains only explicit allowlist: source SHA/clean status, Rust/Cargo/compiler/pkg-config versions, native link flags, OS/architecture, supplied native release tar checksum. No environment dump. `fixture-sha256.txt` binds the exact inputs.

## Raw and normalization
raw/*.native.txt and *.rust-before.txt retain all outputs. Native's built-in missing-callback server logs contain only the synthetic fixture fields and nondeterministic native IDs. Comparison selects only exact `record ` rows (public retained ID/message/data) preserving every snapshot, duplicate, ordering, and value without rewriting them. Each normalized JSON also retains phase result lines verbatim; integers vs typed Results are interpreted separately and not text-equated. No transaction IDs are merged: explicit deterministic `tx=i` scopes every observation; callback-generated IDs are excluded from record comparison, raw remains available. No nondeterministic normalization changes values. Error logs are retained but not asserted wording-equal; no complete audit-log parity claim.

Bounded finite ordinary fruit pass/log examples only. No corpus/random, security/vulnerability research, unsafe/Safety conclusion, expiry, deletion, dynamic selector, malformed empty binding, arithmetic overflow, process-restart persistence, or full conformance claim. Physical files and source clones are preserved for subsequent concrete exact-commit AFTER request.
