# T2782 aggregate argument retained attribution

Author observations, not independent validation. Baseline:
1971a30c0afbe6a652c2d2a6c4ca2629a20ddc66. Reference: unmodified installed
ModSecurity v3.0.17, archive checksum and build/tool versions in versions-before.txt.
No instrumentation, network, sensitive data, official input edits or expectation edits.

## Baseline

Shared physical configurations/body files in inputs; native.cpp and client.rs use
public APIs. run.py executes both endpoints (144 deterministic fixture executions).
before/raw.json preserves stdout/stderr, comparison.json preserves exact semantic
callback/retained rows, and summary.txt enumerates differences. No phase return
normalization or blanket compatibility claim: native returns integer phase success,
Rust returns typed Continue. Both clients invoke request headers/body and response
headers. No explicit logging/audit phase is exercised.

91/144 cases have equal callback and retained rows. The reduced counterexample is
base.conf and object.body with URI /grove and Content-Type application/json:
native hit data `ARGS:json.berry|plum|ARGS:json.berry|plum|2`,
Rust `ARGS:json.apple|pear|ARGS:json.berry|plum|2`.
Both later TX witnesses agree. One-member object and scalar-root controls agree.
Reversing object members reverses first/final attribution; two-element array also
differs. Ordinary query-only and URL-encoded form bare ARGS reproduce the same
first-versus-final text mismatch. No-ctl and text controls isolate body activation.
Phase 3, uppercase transformation, capture and no-action variants distinguish
retained text selection from action replay and transformation storage.

Adjacent observations deliberately remain separate: selected ARGS colliding query
and JSON changes TX final value; bare ARGS_GET phase-two names omit prefix in Rust;
bare ARGS_POST form names omit key; multiMatch emits different per-round logs.
These are not established as the same root cause. Their exact outputs remain in
before/comparison.json. Single/multi-member JSON, arrays and scalar roots are not
evidence of complete JSON conformance.

## Reproduction

From repository root:
```
g++ -std=c++17 verification/evidence/T2782-args-json/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2782-native
cp verification/evidence/T2782-args-json/client.rs crates/modsec/examples/t2782_client.rs
cargo build -p modsec --example t2782_client --locked
python3 verification/evidence/T2782-args-json/run.py before-rerun
rm crates/modsec/examples/t2782_client.rs
```
Use original baseline checkout for BEFORE. Only temporary Rust client glue is
copied; production never depends on native reference. Normal native runtime
version text is retained on stderr. Case IDs remain distinct; no random IDs or
timestamps are collapsed.

## Pending / HELD

Implementation, fixed-head checks, independent validation, arbitrary JSON grammar,
Unicode, large/deep/duplicate objects, malformed partial JSON, chains, target
updates, unions/exclusions, plural metadata, audit delivery, phase 5, official/CRS
suites and formal random comparison are HELD, not passed or compatible.
