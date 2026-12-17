# T-2244 participating Designer BEFORE evidence

Author-side measurement by agent-5312, NOT independent review or verification. Product untouched; standalone public C++ client and scratch-only Rust example compiled from source. The task workspace.base from get_task and locally verified Git object are abf35202bc2eca5561250d2e1a66e056caae4e34. `git archive` of exactly that object was extracted to a clean disposable `/tmp/t2244-pairs/src`; the sole scratch addition is `crates/modsec/examples/t2244_pair.rs`. No instrumentation, interventions, network requests, corpus, official suite, security research or production libmodsecurity.

## Provenance and inputs

Read all 14 full public #1070 discussion bodies via read_discussion, next_offset=null. Exact comment #7799699638 retained in public-comment.txt (standalone artifact 700c06e8-9583-49ed-8b7e-f752d00a7a67). Its client.rs/native.cpp are reproduced from that public comment, source-compiled locally; their earlier author's results are NOT reused as our measurements. Original exact prefix_plain/literal_plain/counts_numeric + new.tsv reproduce the public Crate_64 observation. Original public_plain/public_msg/public_literal + public.tsv reproduce the cited earlier DAMSON example bytes as exposed in #7799699638. No mixed update/order, capture, unsupported count @rx or other configs were run. Newly authored make_controls.py supplies QUINCE/PLUM with IDs 224400–224406 and lower/upper/mixed prefix selectors and literal control.

Each of 10 configs is loaded once per engine then reused for fresh ordered transactions, 105 paired transactions total. Native runtime and pkg-config confirm installed unmodified v3.0.17. Both consumers sequentially open the SAME physical config/input files, not copies: raw-before/summary.json retains before/after SHA256, device and inode, asserts unchanged. Preserve these physical files for AFTER. Host fruit.invalid, connection loopback values are bound as API inputs only; nothing is sent. Both prepare URI/method/HTTP1.1 correctly (native processURI(uri,method,version)), bind Host and process connection, request headers, request body; no response or phase-5 calls.

Raw native m_rulesMessages/m.log() and full Rust tx.messages() Debug, returns, load result, stdout/stderr are retained. Normalized OBS projects ordered transaction index, invoked phase, rule ID, message and logdata, without sorting or rewriting any deterministic payload. Excluded native prose, timestamps/random IDs/address formatting are retained raw. Native return 1 and Rust Continue are observed separately, not asserted equal. Intervention/status and complete audit/error sink semantics are unmeasured. Count message configured selector metadata is distinct from selected-key value message metadata.

## Actual results

All 10 accept/load and execute (native/rust exits 0). Exact ordered OBS equality 59/105 transactions, not a conformance pass:

|config|exact equal|native/Rust event count|
|---|---:|---:|
|altered_literal|6/12|59/59|
|altered_lower|2/12|60/50|
|altered_mixed|2/12|60/48|
|altered_upper|2/12|60/49|
|counts_numeric|12/13|54/54|
|literal_plain|12/13|46/46|
|prefix_plain|5/13|47/46|
|public_literal|6/6|10/10|
|public_msg|6/6|10/10|
|public_plain|6/6|8/8|

Public original transaction 8 `/pantry?Crate_64=PERSIMMON&Reserve=PERSIMMON`: prefix_plain native emits 223603 data ARGS_GET:Crate_64|PERSIMMON then later 1|PERSIMMON|ARGS_GET:Crate_64. Rust omits 223603 then emits later 0|empty|empty. Numeric original native later 223614 is 1|1|1, Rust 1|0|1; literal and reserve numeric counts agree, pattern count differs. Actual public counterexample reproduced, not just a similar fixture.

Altered lower/upper/mixed selectors: native matches Crate_64, crate_64, CRATE_64, cRaTe_64 regardless of selector case. Rust only matches same case prefix. E.g lower selector transaction 0: native later 1|QUINCE|ARGS_GET:Crate_64|1 vs Rust 0|empty|empty|0. Mixed selector transaction 1: native 1|QUINCE|ARGS_GET:crate_64|1 vs Rust 0|empty|empty|0. Duplicate same-name positive transaction 7 native later 2|QUINCE|ARGS_GET:Crate_64|2 with two-fields witness; Rust lower selector gives 0|empty|empty|0 and omits witness. Cases 8/9 reverse positive/negative values and mixed-case duplicate names; actual ordered records retained.

Separate existing name-metadata residual: lower selector transaction 1 both match/count one but native value name ARGS_GET:crate_64, Rust ARGS_GET:/^crate_/. Literal transaction 0 both match/count one; native value name Crate_64, Rust configured crate_64. Native count name stays configured ARGS_GET:crate_64; this is NOT evidence count metadata should track selected spelling. Do not close these residuals based on case-selection repair alone.

Assertions are separately retained in assertions.json: 155/155 known-answer/control assertions pass (both method then URI controls in each altered transaction, fresh miss/repeated final transaction, native expected hit/count matrix, original three public ordered-equality checks). These are not 155 compatibility passes. A separately named limited non-name-metadata comparison retains identity/order/message/count/value and removes ONLY value/later selected-name fields: lower 3/12, mixed 2/12, upper 3/12, literal 12/12. This explains selection/count failures versus name residual, never substitutes for full OBS equality.

## Build/check tracking and reproduction

C++17 build via pkg-config and `cargo build --locked -p modsec --example t2244_pair` passed on exported exact base. No separate product tests, workspace suite, Clippy, formatting, warning-denied build, Safety or performance runs claimed; author owns product edits/checks. Python control assertions passed. An auxiliary source-hash command first referenced obsolete compile.rs and failed after successful measurements/assertions; fixed to real lib.rs and reran hash recording. No paired execution was invalidated.

Versions and narrow allowlisted settings: environment.txt. Build outputs: native-build.log, rust-before-build.log. No full environment, credentials, caches or binary files included in evidence archive.

From any clean checkout containing the exact base object, recreate disposable source and compile clients (ROOT below is extracted evidence directory; preserving original ROOT keeps physical fixtures):

```sh
ROOT=/tmp/t2244-pairs
mkdir -p "$ROOT/src"
git archive abf35202bc2eca5561250d2e1a66e056caae4e34 | tar -x -C "$ROOT/src"
cp "$ROOT/client.rs" "$ROOT/src/crates/modsec/examples/t2244_pair.rs"
c++ -std=c++17 "$ROOT/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$ROOT/native"
(cd "$ROOT/src"; CARGO_TARGET_DIR="$ROOT/target" cargo build --locked -p modsec --example t2244_pair)
python3 "$ROOT/run.py" before "$ROOT/target/debug/examples/t2244_pair"
python3 "$ROOT/analyze.py" before
```

Use retained fixtures, do not regenerate for AFTER. AFTER requires exact production checkpoint request, clean `git archive EXACT_SHA` disposable source, same example and preserved native binary/fixtures; record provenance separately. Author must retain input, clients, commands and both measured endpoints in Git. This is bounded ordinary query-field author evidence, not broad compatibility or independent acceptance.
