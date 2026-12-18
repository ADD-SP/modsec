# T2681-QUERY-TX-APPEND-001

Category: missing functionality. Status: implemented; independent confirmation pending.
Discovery revision: `194a6a9220123d562d50b0b95897dc3f5bf896ce` (also the mounted T-2678 baseline).

Fresh public-API clients and shared benign fixtures in this directory demonstrate that
v3.0.17 accepts an ordinary ByMsg `TX:LeAf` addition to `ARGS_GET:tree`, whereas Rust
rejects at loading. Native emits `TX:LeAf|maple|ARGS_GET:tree|cedar` and TX-backed
readback `maple|2|TX:LeAf|maple|ARGS_GET:tree|cedar`. Rust's error and native output
are retained in `rust-before.txt` and `native-first.txt`. This is author evidence,
not independent confirmation. Scope is local synthetic plant labels and TX assignments.

The Rust client is `crates/modsec/examples/query_tx_append.rs`. Reproduce:

```
c++ -std=c++17 verification/gaps/T2681-query-tx-append/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2681-native
/tmp/t2681-native verification/gaps/T2681-query-tx-append/updated.conf '/plants?tree=cedar'
cargo run --locked -p modsec --example query_tx_append -- verification/gaps/T2681-query-tx-append/updated.conf '/plants?tree=cedar'
```

The initial native client compile lacked the public RuleMessage header; adding that
header fixed this client-only error before observations were collected.

## Implemented step

The loader accepts positive literal ASCII identifier/numeric TX additions for
ordinary positive ARGS_GET string/regex rules (including original query patterns).
It preserves TX member spelling for metadata and resolves values case-insensitively
from current transaction state. Request selector compilation and its exclusions are
retained. Each TX selector snapshots bytes after preceding selectors' ordinary
TX effects; the common evaluator applies operators/transforms and assignment
replay to every hit (see the review follow-up below).
Appended hits determine singular match context; original hits determine retained
plural context, falling back to the appended hit only when no original matched.
Repeated original pattern occurrences retain their distinct action ordering.

No dependencies, public APIs, unsafe blocks, FFI contracts, layout, Send/Sync
implementations or host lifetimes change. Pattern TX selectors, TX counts,
exclusions, multiMatch, chains, negated operators, numeric/custom operators and
non-query original rules remain explicitly unsupported for this new addition.
Existing supported ByMsg argument/header/RESOURCE and other update paths remain.
This is not a full directive implementation.

## Author comparison

`provenance.txt` records archive hash verification, 1449 pristine C/C++ source/header
members compared with the official archive, installed/build-tree library identity,
runtime version, compiler versions and pkg-config flags. No native modifications
or instrumentation. Production Rust does not link libmodsecurity.

`compare.py` regenerates 48 shared configurations and runs 240 local transactions
through both freshly compiled public API clients. It covers literal/pattern query
selectors, string/regex operators, original/added hit and miss, empty TX via missing
macro expansion, missing TX, missing/repeated query fields, unchanged controls and
nonmatching message selectors. All 80 effective-update transactions agree on ordered
message labels/data including subsequent TX-backed readback. A known-answer witness
also checks exact expected output, independently of equality. Native phase 1 returns
1; Rust returns Continue. Both accept all 48 final fixtures. No HTTP intervention,
audit logging, full message metadata, concurrency or complete directive parity claim.

The initial empty-TX fixture used a syntactically empty assignment, rejected by both
engines. It was corrected to runtime empty macro expansion before final measurement;
this was a fixture error, not a product discrepancy.

16 repeated-query control transactions still differ in TX-assigned plural readback;
none has an effective addition. Raw results and all exact inputs are retained in
`native-after.txt`, `rust-after.txt`, `paired/`, and `differences.txt`. The new scope
does not claim to fix those existing original-only metadata paths. See residual
record below; independent confirmation of this fix remains pending.

Reproduce after building the Rust example and native client above:

```
cargo build --locked -p modsec --example query_tx_append
python3 verification/gaps/T2681-query-tx-append/compare.py
```

## Residual T2681-ORIGINAL-REPEATED-READBACK-001

Category: semantic difference; status: open, independently unconfirmed.
Measured implementation endpoint: `d8c2de4fc0bd0d534d8d36c73a25cfcab9b198a2`.
Minimal input: `paired/000.conf`, `/plants?tree=cedar&tree=maple`.
Native primary message agrees with Rust, but subsequent TX readback ends in
`ARGS_GET:tree|maple` natively and `ARGS_GET:tree|cedar` in Rust. The pattern
control `paired/006.conf` retains the converse association. The 16 exact differing
rows are indexed in `differences.txt`. These controls have no effective update;
no closure or general original-selector compatibility is claimed.

## Review follow-up: selector-local TX effect visibility

Category: semantic difference; status: implemented, independent confirmation pending.
Counterexample endpoint: `6f6f19eb406a5bb1dd42f3d41ebfe7c4462fbb90`.
Permanent witness: `review-cases/replay-8.conf`,
`/plants?tree=cedar&tree=maple&tree=cedar`.
The primary rule assigns `TX.leaf=birch` for each original hit and has two
`TX:LeAf` additions. Native resolves each addition after earlier selector effects:
the three original hits change leaf to birch, so neither addition matches.
The initial Rust implementation prematurely copied maple into both additions
and counted five hits. `rust-review-before.txt` preserves that failure against
the native results (the replay-8 section of `native-review.txt`).

The fix plans ordinary built-in TX assignments on an isolated transaction-state
clone after each selector. Each appended selector reads the resulting state.
Physical candidate ordering, captures and selector-local plural projections are
retained for the real action scheduler, which publishes each assignment once.
This replaces the cross-TX-specific pattern reversal with explicit selector
effect order. No production native calls or new dependencies are introduced.
Custom actions, registered assignment providers and non-TX setvar actions remain
explicitly unsupported with this new cross-collection addition: they cannot be
speculatively invoked without side effects. Other update paths are unchanged.

`review_cases.py` runs 26 additional bounded ordinary configurations/transactions
using the same fresh public API clients and verified pristine native library.
All agree on ordered message labels/data and later TX-backed readback:
numeric-only (`0`), leading-digit (`7leaf`), underscore and mixed-case TX members;
same/case-variant assignment names; three repeated query hits in nonsymmetric
orders; original hits followed by appended misses; original misses followed by
an appended hit that changes the next addition; two original rules with a
shared message, repeat additions and an intervening assignment; regex capture
RHS effects; literal original unions and query patterns with plural RHS effects.
The admitted TX key class is precisely nonempty ASCII `[A-Za-z0-9_]+`; lookup
folds member case while match metadata retains the update spelling.
An exploratory unquoted regex alternation fixture was rejected by both loaders;
it was replaced with an ordinary all-key pattern before the final 26-case run,
not counted as a passing transaction. No new compatibility claim outside this
bounded scope, nor closure of the original-only residual, is made.

Reproduce:

```
c++ verification/gaps/T2681-query-tx-append/native.cpp -o /tmp/t2681-native $(pkg-config --cflags --libs modsecurity)
cargo build --locked -p modsec --example query_tx_append
python3 verification/gaps/T2681-query-tx-append/review_cases.py
cargo test --locked -p modsec --test target_update query_tx_append
```

The cross-TX planner also groups interleaved original pattern occurrences by
first-seen member, reusing the existing safe bare-name grouping helper.
`grouped-before-observation.txt` records a second author-observed metadata
counterexample on `8add0b629cdfd7111680555b147fc91fe4f02d77`; final raw native
and Rust results and the strengthened nonsymmetric trace fixture are preserved.
This change is restricted to query rules with TX additions and does not modify
the parallel original-query-only ordering work.
