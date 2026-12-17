# Ordinary whole-TX and literal query projections with TX exclusions

Original pin: **8c79a8a8de88367c51cfaf3b90aae293eb56901a**. Public discovery:
#1240 comment 7822493644, T2584-001/002 (original evidence labels). These are
tracked separately as T2586-001/002; no shared root is presumed from diagnostics.
Strict original selectors are in original-{bare,query}-dot.conf, plus colon controls.
Original native admission receipt is already public; fresh clients also exercise
populated effects and later phase-5 consumers, not only load acceptance.

Fresh C++ and Rust public high-level clients use offline synthetic fruit labels.
26 configurations (13 dot/colon pairs), POST/GET/POST/GET on each shared ruleset:
104 transactions per repaired engine agree on complete ordered retained msg/data.
Native callback records equal its retained records. Observable trail writes expose
candidate order, including duplicate query values; later rules expose untouched
Melon/Fern and final echo, and Rust host readback independently records them.
No native private collection reads or callback timing equivalence is claimed.
Controls (bare, query, prior mixed pattern) are byte-for-byte unchanged in Rust.

`before/` uses the original engine source (checkpoint a4c6d2b8 changes evidence
only), after correction of a pilot syntax error: the pilot used an unquoted `=`
inside a setvar value, rejected by both engines. That invalid pilot and its raw
outputs remain in commit a4c6d2b867a9ab7042486585d083f86539722f82, excluded from
all compatibility counts. Corrected fixtures use `|` and native admits all.
Baseline admits 6 controls (24 transactions); rejects the other 20 configurations.
`after/` is the repaired engine; comparator checks all 26 strictly, without
continuing after a rejected load. Permanent tests never skip failed loads.

## Reproduction

From the repository root, inherited Cargo settings, offline:

```sh
cp Cargo.lock verification/tx-bare-query-exclusion/client/Cargo.lock
# One initial offline lock alignment preserves existing dependency versions.
cargo build --offline --manifest-path verification/tx-bare-query-exclusion/client/Cargo.toml
cargo build --locked --offline --manifest-path verification/tx-bare-query-exclusion/client/Cargo.toml
c++ -std=c++17 verification/tx-bare-query-exclusion/client.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2586-native
# For each explicit *.conf fixture, run each binary with that file argument.
# Rust binary: verification/tx-bare-query-exclusion/client/target/debug/tx-bare-query-client
# Capture native/ and before/ on original pin; after/ on repaired pin.
python3 verification/tx-bare-query-exclusion/compare.py
cargo test -p modsec --locked --test label_semantics tx_bare_query_exclusion::original_bare_and_query_reductions_accept_without_rewriting_selectors -- --exact
cargo test -p modsec --locked --test label_semantics tx_bare_query_exclusion::whole_and_query_projections_preserve_effect_order_exclusions_and_isolation -- --exact
```

versions.txt contains allowlisted tool/native provenance and Appendix A archive
hash; dependencies.txt lists only exact names/versions, verified against root lock.
No dependency additions/upgrades. No source instrumentation, security/detector
execution, traffic, external inputs, whole suites or broad tests. Finite pass/log
scope only; no chains/multiMatch/audit-sink byte parity/universal claim. Existing
error assertions remain; new malformed-input execution is outside authorization.

Design: the existing eligibility predicate conflated positive TX with patterned
TX (bare reduction), and required exactly one positive TX (query-only reduction).
Extend the respective predicates independently; use explicit whole-TX projections.
An empty projection after query exclusions means nothing, never fallback whole TX.
No public API/FFI/unsafe/dependency edits. Four indirectly reachable detector
objects were notified to Driver; functional results are not §6.4 evidence.
#1241 merged at d2d5e8b7f6d48d39554e160c28b7046f833666dc. Reconciliation
keeps its ordered Pattern/Literal/Query enum and adds an explicit Whole variant.
The combined eligibility predicate keeps standalone scalar TX lowering and the
distinct slash-delimiter check, admits bare positive TX and query-only positives
with named TX exclusions, and does not reintroduce the single-positive-TX limit.
Empty explicit projections still select nothing. Both grouped regression modules
remain individually selectable. Existing original-pin/native receipts remain
applicable; exact reconciled-head checks and incremental independent review are
separate from those earlier receipts. Other imported main changes are not claimed
as authored or independently verified by this increment.
