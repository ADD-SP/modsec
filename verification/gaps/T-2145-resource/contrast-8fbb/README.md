# T-2145 author/participating-Designer BEFORE evidence

Actual Rust task workspace.base and clean disposable source endpoint:
`763d7dc245c96f0c47c5d949d7848ad4d4161c1e`.
No product edits, implementation commits, instrumentation, network transactions,
intervention calls, official/CRS suites, randomized corpus or Safety work.
This is not independent verification.

## Actual observations

Native unmodified installed public ModSecurity v3.0.17 accepts ordinary unbound
RESOURCE assignment and stores a value, not a silent ignore. Literal and TX RHS
produce `juice=plum` and selected count1 immediately, in later phases and in a
fresh GET transaction. Unbound `pulp=pear` followed by colon/dot RESOURCE RHS
produces `juice=pear`, persistent in subsequent transactions. Missing RESOURCE
RHS produces empty juice but count1 (present empty is not absence).
A later nonempty `initcol:resource=fruit-box` changes the visible namespace:
plum before binding, empty afterwards. Subsequent fresh transaction before
binding again sees the unbound plum. POST-unbound / GET-unbound / PUT-bound /
GET-unbound similarly reads plum/plum/empty/plum. Bound controls agree on both
engines. Rust BEFORE returns typed InvalidSetVar on unbound assignment then
PreviousExecutionFailed in remaining phases, including the public tracked case.

Computed empty via `%{TX.absent}` loads on both but native completes whereas
Rust fails with MissingVariable(absent), not InvalidSetVar. These measurements
are explicit limits, not required support for this task. Literal empty key
and direct empty TX setvar are both rejected by both engines; no successful
explicit literal-empty binding comparison is claimed. The host-only Rust
public `bind_resource("")` independently returns typed EmptyKey and leaves the
rule binding None; it is not compared to a nonexistent C++ host API.

Native message snapshots are read from public `tx.m_rulesMessages`, Rust from
`tx.messages()`. Snapshot records preserve order, phase, transaction index,
rule ID, message and logdata including duplicates. Phase returns/load and typed
errors are retained separately, not erased during normalization. No timestamps
or transaction IDs appear in these allowlisted fields, so no value
normalization is needed. `comparison-before.json` compares ordered messages
and requires completion as well as accepted loads for executable parity.
Matching syntax rejection is reported separately, not as executed parity.
`observation-assertions-before.json` verifies actual native observations;
assertions passing do not turn differences into compatibility passes.

## Provenance and boundaries

Public #1039 comment #7794122010 was retrieved in full by read_discussion;
all eight discussion items were returned with next_offset null. The complete
public comment is retained alongside this report. `cases/public-unbound.conf`
and `public-inputs.txt` are exact copies of tracked T2119 AFTER unbound.conf and
inputs.txt at the measured baseline. They reproduce the reported failure class,
but original physical fixtures behind #7794122010 were not available here:
this is a tracked reconstruction replay, not a literal original-fixture replay.
Both clients read the SAME preserved physical files under this directory.
Other files are finite ordinary fruit-label pass/log measurements, not security
or traffic examples. No behavior outside these inputs is claimed.

Rulesets reused in-process for ordered fresh transactions, processes isolated
per configuration. Connections 127.0.0.1:12345 to 127.0.0.1:80; no socket opened.
Empty request/response headers/bodies, response status200 HTTP/1.1. Both clients
process connection then URI metadata then request headers/body, response
headers/body and logging. Native processURI(uri,method,version) is in source.
Versions, pkg-config flags and official release archive checksum only are
allowlisted in versions.txt. No full environment/cache/credentials collected.

## Reproduction

Preserve or unpack this directory as /tmp/t2145-pairs, and create a fresh source
clone at /tmp/t2145-before checked out to the exact Rust SHA above. The source
checkout was clean; the external consumer uses a path dependency and a local
locked build. No production code or dependency graph is changed.

```
c++ -std=c++17 /tmp/t2145-pairs/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2145-native
cargo build --locked --manifest-path /tmp/t2145-pairs/Cargo.toml
bash /tmp/t2145-pairs/run.sh
/tmp/t2145-pairs/target/debug/host > /tmp/t2145-pairs/host-before.txt
python3 /tmp/t2145-pairs/compare.py
```

Source built successfully; locked build separately passed. Default shared build
caches may be reused: clean SOURCE checkout, not an uncached environment claim.
Tests, Clippy, formatting, workspace checks and Safety checks were not run by
this Designer (not product-change validation). Existing tests were only read.
No independent conformance or full audit/error-log parity claim.

Physical source/rule/input files will be retained unchanged across turns.
AFTER Rust measurement will use a separate disposable checkout of the exact
production checkpoint requested by the Engineer with this same physical input.
