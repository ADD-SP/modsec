# Ordinary query-name identity (T-2608)

## Scope and result

Baseline `ef0004b1564320407327178b85692397eb3a2b65`. Production is unchanged in the first fixture checkpoint `c6d47249be3b2dab9bf28c56ccf39111f958760a`. Released unmodified ModSecurity v3.0.17 is the reference. `versions.txt` records only allowlisted tool/runtime versions and release archive digest. Inherited Cargo flags are used unchanged; no dependency changes.

For ordinary positive standalone phase-1 bare `ARGS_GET`, the engine now retains canonical `ARGS_GET:` plus the selected source key in `MATCHED_VAR_NAME`. The physical key, not a transformed value or value search, supplies identity. Same-rule logdata and TX assignment/later readback agree for the minimized `Dill=pear` case. No public API change. Chains, multiMatch, negation, target updates, later phases, bare ARGS, keyed replay and reference metadata are unchanged.

`rules.conf` and `uris.txt` contain ten labelled transactions, including minimum, distinct/interleaved/reversed groups, equal repeats, unrelated/empty/missing and fresh-transaction controls. Native/Rust clients load identical complete rules, use a standard Host header and fresh public in-memory transactions. `native.out`, `before.out`, `after.out` retain raw ordered rule-ID/logdata observations. No normalization is applied. `before.out` was collected before production modification; `after.out` is the name-only endpoint, reproduced by final exact-head checks. Native initially emitted default server-log warnings; the retained client installs a no-op public callback to silence redundant output. Observation uses the public message collection, not instrumentation.

Ten RX pairs repair fourteen message records' name fields (including stored names). Captures, value order, matched values and TX effects are preserved. **Two distinct-value transactions still differ in final capture** (native last traversal vs Rust first capture); four message records retain this residual. See `verification/gaps/T2608-bare-query-capture.md`. Twelve string controls (`bare`, lowercase family, literal key) agree exactly. Four pattern controls retain an existing name residual in two matching transactions: native `ARGS_GET:Dill`, Rust `ARGS_GET:/^Dill$/`. No pattern repair or closure is claimed. The comparator explicitly checks rather than hides each residual. The stable name gap discovered publicly in PR #1254 is continued by `verification/gaps/T2608-query-name.md`; this is not a duplicate discovery.

## Reproduce

Run from repository root (finite local garden inputs only):

```sh
c++ -std=c++17 verification/query-singular-name/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/query-singular-native
/tmp/query-singular-native --version
/tmp/query-singular-native verification/query-singular-name/rules.conf verification/query-singular-name/uris.txt > /tmp/query-native.out
cargo run --locked -q -p modsec --example query_singular_name -- verification/query-singular-name/rules.conf verification/query-singular-name/uris.txt > /tmp/query-rust.out
# For each of bare/lower/literal/pattern, substitute <kind>.conf and controls.uris.
python3 verification/query-singular-name/compare.py
cargo test --locked -p modsec --test ordinary_macro_setvars query_singular_name::
cargo test --locked -p modsec --test ordinary_macro_setvars standalone_argument_candidate_setvar::bare_query_evaluation_groups_repeated_keys_and_retains_final_metadata -- --exact
cargo test --locked -p modsec --test phase1 section_2_1_get_post_get_ruleset_is_transaction_local -- --exact
cargo +nightly fmt --all -- --check
cargo clippy --locked -p modsec --all-targets -- -D warnings
```

`compare.py` checks retained pairs, not a fresh native execution. The final check job separately reproduces current client outputs and compares bytes with retained records. Tests initially caught an incorrect test expectation for the *unchanged* pattern selector; the expectation was corrected to baseline behavior, with the native difference retained. No production change was made for that control. Earlier failed fixture loads (embedded equals in assignment) were corrected before observations and are not counted as pairs. Code changes qualify names only. Evidence is participating-author QA, not independent confirmation, general compatibility proof or gap closure. No broad workspace test, detector/security test execution, external traffic or instrumentation is authorized here.

## Safety inventory

No unsafe block, FFI, dependency or thread/lifetime contract changed directly. Changed observable label bytes can indirectly reach later operator operands through macros/TX. Driver was alerted for independent §6.4 assessment of existing safe wrappers `modsec::detector::{detect_sqli,detect_xss}` and extern declarations `modsec_detect_sqli`, `modsec_detect_xss`. Ordinary functional tests here do not substitute for Safety evidence or authorize detector execution.

### Retained order regression and routing correction

Exact-head job `job-0000000000004663` exposed a real intermediate regression: a qualified name was mistaken by `same_keyed_query_contexts` for evidence that the selector itself was keyed, reversing two distinct values under one bare key. The retained order test failed and was not weakened. The follow-up excludes a declared standalone bare ARGS_GET selector from that keyed-origin route; keyed selectors' replay logic remains unchanged. `order.conf`/`order.uris` reproduce the existing six corrected-label cases plus no-hit control. `order.native.out` and `order.rust.out` agree exactly for all seven; values/order and same-rule/subsequent logdata are all retained. This is additional paired evidence for correcting the former `direct key=value` expectations to `direct ARGS_GET:key=value`. Use the same client commands with `order.conf` and `order.uris`. Earlier successful checks remain attributable to their own revision; affected checks are rerun on the updated head.
