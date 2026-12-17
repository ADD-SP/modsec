# T2122 author BEFORE evidence

Participating Designer; **author evidence, not independent verification**. Product baseline is actual T-2122 workspace.base `2fc5c691b0d437336dee5658642154927083d941`, confirmed from get_task and printed disposable checkout endpoint. `/workspace` product untouched; no implementation commits. Local disposable clone `/tmp/t2122-before`, shared physical evidence files `/tmp/t2122-evidence` retained for concrete AFTER request.

## Findings

28 configurations, 84 fresh transactions per engine, 108 Rust / 168 native ordered message records. All 56 executions exited zero; all loads accepted. 17/28 exact normalized fixture streams agree; 11 differ. These are behavioral assertions, not build failures. Native stage returns1 and Rust Continue are preserved in raw output, not treated as evidence of match parity.

* Exact public #1026 comment7793216063 query chain reconstructs 0 Rust versus6 native events. Native transaction0/2 emit211530, immediate211531 and body211532 with `|||TX:query_seen|NECTARINE`; transaction1 emits none. Literal control agrees6/6; pattern/literal LYCHEE misses agree0/0.
* Simple-rule variant, replacing only chain/child with same-rule setvar, differs0/9. Native immediate/body witnesses show MANGO in all three transactions; literal simple agrees9/9. This establishes an observable selector-family gap without needing a chain. It does not establish internal root cause.
* Renamed orchard/PAPAYA, suffix `_02$`, exact anchored name regex, reverse parameter order and equal repeated-name positives differ0/6 each. Missing-pattern/literal controls agree0/0.
* Candidate-dependent pattern chain: native `basket_02=MANGO&basket_11=PLUM` yields `2|1|seed-MANGO-PLUM|PLUM|PLUM`, reversed insertion yields `2|1|seed-PLUM-MANGO|MANGO|MANGO`. Mixed repeated basket_02 yields first sequence. Native immediate/body readbacks agree within each transaction. Rust produces only witnesses with `0|0|seed||`,6 events versus9. This distinguishes actual candidate effects/order and capture RHS; no assertion about internal traversal is made.
* Exact public named-query #1023 neighbor, crate=MANGO/PLUM, agrees9/9 with `2|1|seed-PLUM-MANGO|MANGO|MANGO`; reversed, one-match, equal and absent controls agree. Equal repeated MANGO yields hits2/children1; one-match preserves hits1/children0 with no chain event. Pattern order must not be inferred from literal order.
* Reconstructed #1023/#1033 negative ordinary chain controls agree: repeated skip yields hits2/children1 and one chain event; all kiwi and absent yield0/0; mixed kiwi/plum/plum yields2/1. These are reconstructed from full public textual semantics, NOT exact historical archived bytes and not a repeat of historical reports' full suites.
* Count-pattern `&ARGS_GET:/^basket_/ @eq 2` differs0/6; literal repeated-name count agrees6/6; absent pattern count agrees0/0. This is recorded as a separate target/control with no presumption it belongs in implementation scope.

## Provenance and normalization

Full public discussions #1026/#1023/#1033 read via read_discussion with pagination exhausted. Original #1026 isolated archive is not supplied by accessible public comment; source client.rs/native.cpp and exact public query/named configuration blocks reconstructed from full public comment7793216063. No archived executable used. Sources retained verbatim except new example filename. `prepare.py` documents derivations; `extend.py` adds candidate/count controls. Negative configurations explicitly reconstructed from public #1023/#1033 descriptions; no claim of archival byte identity. Public bodies retained. Native compiled against installed unmodified /usr/local v3.0.17 (runtime and pkg-config agree), supplied archive hash verified. Native library not independently rebuilt. No instrumentation.

Both clients open one identical physical rule pathname per fixture. URI and ordered methods from the SAME inputs.json entry passed to each executable. Rule set loaded once and reused across3 independent transactions. Identical connection127.0.0.1:15321 ->127.0.0.1:8080, HTTP1.1, no added headers/body bytes. Connection -> URI(native) -> request headers -> empty body; Rust URI embedded in Request. Public processURI(uri,method,version), tx.m_rulesMessages and Rust tx.messages() used. No interventions. Fixture SHA256/device/inode/path captured in before/physical-files.json, preserved files not recreated after measurement. These will be compared at AFTER.

Normalization selects OBS lines exactly, preserving transaction, stage, rule ID, message, expanded logdata and order; no sorting or whitespace rewriting. Empty trailing logdata spaces preserved. Raw stdout/stderr retained including native rule log and Rust Debug data; native time/prose not equated to Rust formatting. Full native metadata, audit/error sinks, response phases, persistence and arbitrary selectors/operators/transforms outside projection. No comprehensive compatibility claim.

## Separate check ledger

* Native source build `c++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2122-native`: passed, native-build.log.
* Rust source build at baseline `cargo build --locked -p modsec --example t2122_pair --manifest-path /tmp/t2122-before/Cargo.toml`: passed, before-build.log. Normal Cargo resolution, not offline. Only scratch example added after clean checkout.
* Paired execution: all56 processes successful, ordered behavioral assertions17pass/11fail as above; before-summary.txt and before/comparison.json.
* Product regression tests, Clippy, formatting and production warnings-as-errors build: not run for this author measurement; not implied by client build.

Only allowlisted version/link/path/lock hash captured, not full environment or cache/credentials. No dependency changes; no broad ecosystem advisory scan claimed. No security testing, scenarios, corpus, external traffic, real policies or interventions. Synthetic ordinary fruit pass/log only.

## Reproduction

Restore source-only archive to `/tmp/t2122-evidence` (or another path; run.py uses its own directory). In a fresh disposable source clone checked out at exact baseline:

```sh
git clone --shared --no-checkout /workspace /tmp/t2122-repro
git -C /tmp/t2122-repro checkout --detach 2fc5c691b0d437336dee5658642154927083d941
test "$(git -C /tmp/t2122-repro rev-parse HEAD)" = 2fc5c691b0d437336dee5658642154927083d941
cp /tmp/t2122-evidence/client.rs /tmp/t2122-repro/crates/modsec/examples/t2122_pair.rs
c++ -std=c++17 /tmp/t2122-evidence/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2122-native-repro
cargo build --locked -p modsec --example t2122_pair --manifest-path /tmp/t2122-repro/Cargo.toml
python3 /tmp/t2122-evidence/run.py reproduced /tmp/t2122-repro/target/debug/examples/t2122_pair /tmp/t2122-native-repro
```

Use retained fixtures directly. Do NOT rerun prepare.py/extend.py on preserved physical fixtures; they document reconstruction only. Each actual argv is in before/comparison.json. AFTER must use exact requested production commit in a new disposable checkout and existing inputs/fixtures, then compare physical identities and semantic records. No AFTER result yet.
