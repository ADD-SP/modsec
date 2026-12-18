# T2681-QUERY-TX-APPEND-001

Category: missing functionality. Status: confirmed; implementation and independent confirmation pending.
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
retained. TX bytes are snapshotted before action execution; the common evaluator
applies the operator/transforms and ordinary TX assignment replay to every hit.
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
