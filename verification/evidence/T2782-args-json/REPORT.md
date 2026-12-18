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

## Implemented slice and fixed-source result

Fixed production and regression source: c8446a501b5c181d75aa1d1bb124c4c976e91ef8.
This includes main da3a5173b552570f4a17e6f3c827643c5d0917cb via merge checkpoint
2962f7761c0ccd3ce2e655a302b331e981ffc244. #1326's full-source name-group helper
is reused and renamed argument_context_indices; admitting bare ARGS leaves every
existing name-selector condition unchanged. T2754 author confirmed its ordinary
slash/append changes are disjoint from this no-update bare selector slice.
Contacting #1326's original author returned recipient unavailable; its merged
source and preserved regressions were inspected, not another task's checkout.

Root cause: the retained text path reused the first condition context instead of
the final successful source dictionary context. The same issue affects dynamic
msg and tag. A last-physical shortcut was rejected during development: source
names, including nonmatches, anchor caseless groups. The shared source-index
projection supplies a cloned final successful context solely to msg/logdata/tag
expansion. Physical matches, capture provenance, candidate traversal, TX replay,
operator invocation, controls and transformation execution remain unchanged.
Eligibility is structural: ordinary single bare ARGS with no target updates;
chains, multiMatch, unions, appended targets and keyed/pattern selectors keep separate paths.
Removal/exclusion controls are outside the measured scope, not claimed unchanged.

The final expanded matrix has 336 completed paired fixtures and 268 equal
callback/retained row projections. These are deterministic author fixtures, NOT
random/official totals and NOT complete §5.3 compatibility. Of the original 144
labels, 128 now agree versus 91 before (37 attribution differences repaired).
The 68 unequal expanded rows remain visible and OPEN; stable subscopes and exact
examples are in verification/gaps/T2782-ADJACENT-OBSERVATIONS.md. After-final raw
uses a third semantic column for ordered tags (semicolon terminator on inert
labels); baseline raw uses the older two-column msg/data format. Comparisons are
within each schema, not an attempted diff of incompatible serialization formats.
Final clients additionally call response body and logging, enabling phase-five
controls. Only request header/body phase outcomes are printed in this probe;
Rust errors in any invoked phase fail the client. Native later-phase return
values are not independently asserted: that part of phase outcome parity is HELD.

Permanent grouped regression uses 186 native-only full-row snapshots, including
empty/missed/fresh transactions, scalar types, nested/array leaves, reversed keys,
query/form mixtures, no-ctl/no-actions, uppercase, capture, negation, phases
1/2/3/5, dynamic msg/tag, callbacks and later TX witness. Active interleaved TX
scheduling cases are explicitly outside full-row assertions; no-action and phase-1
controls retain source-group attribution coverage. The complete measured matrix
retains those mismatches rather than weakening their observations. Invalid regex
load then valid fresh rules exercises an error/recovery boundary. Neither official
inputs nor official expected results were changed.

## Checks and provenance

All Cargo commands inherit supplied settings. Source/tests are the fixed-source
revision above; report-only changes may follow without invalidating those checks.

| Check | Command/configuration | Outcome |
|---|---|---|
| Focused regression | cargo test -p modsec --test request_count aggregate_args_retained --locked | 2 passed, including 186 transaction snapshots |
| Affected suite | cargo test -p modsec --test request_count --locked | 185 passed, none ignored |
| Shared helper | cargo test -p modsec --lib bare_name_context_tests --locked | 2 passed, 322 filtered |
| Formatting | cargo +nightly fmt --all -- --check | passed |
| Probe controls | python3 verification/evidence/T2782-args-json/run.py --self-test | known-answer, changed-value, rejected-load, failed-phase, failed-client controls passed |
| Clean build | cargo --config 'source.crates-io.replace-with="vendored-sources"' --config 'source.vendored-sources.directory="/tmp/t2782-vendor"' build -p modsec --locked --offline | passed in clean=true scratch, no preheat/shared sccache |
| Workspace | cargo test --workspace --locked | passed at 1e50642fbccabc984a12ce2e9a877598a9c4f15f, job-0000000000004810 |
| §2.1 example | cargo run -p modsec --example three_transactions --locked | passed in same job/revision |
| Exact paired replay | native/client build; python3 verification/evidence/T2782-args-json/run.py /tmp/t2782-matrix; cmp after-final/comparison.json against replay | passed, same job/revision; all 336 observations reproduced |
| Clippy | cargo clippy -p modsec --all-targets --locked -- -D warnings | initial job failed on constant chunks_exact in new test; fixed with as_chunks; retry passed at 07514188f858cb247454962e660750379e5cb1ce |
| Focused regression after lint fix | cargo test -p modsec --test request_count aggregate_args_retained --locked | 2 passed, 183 filtered, at 07514188f858cb247454962e660750379e5cb1ce |
| Nightly fmt after lint fix | cargo +nightly fmt --all -- --check | passed at 07514188f858cb247454962e660750379e5cb1ce |

The clean container starts at assignment baseline, so a full git archive of
c8446a501b5c181d75aa1d1bb124c4c976e91ef8 was extracted into a NEW empty directory,
not over an old checkout. Archive SHA-256:
3db673ca267492bf2c9b49cca3797f3f7d8f73aef3890adda0afaf271b65c9d8.
Locked offline cargo vendor output was supplied separately (archive SHA-256
106eb52f53c7de0952dc17263b5605ee29b64f729d622c05ddb9af483119abcd).
Build completed in 33.27 seconds with rustc 1.100.1 (20ddd0171), cargo 1.100.1;
clean log artifact 2385794b-02ea-423c-b562-d4a5a6fe42c1 (SHA-256
84883c011ed47f9ecb4334448a293d55ee606c846db5036ec9d6f17ce0159ab7). No warmed target was removed or reassigned.
The vendor directory and source archives are temporary transport, not dependency
changes or committed build artifacts. Reproduce with git archive of the exact
revision, cargo vendor --locked --offline, and the command above in a clean image.

Initial new regression compilation failed before its native snapshot was generated
and because the test observer omitted required on_phase; both were fixed before
successful tests. An intermediate Python edit command had a quoting SyntaxError;
no engine result was inferred from it. Intermediate author measurements are
retained in artifact f8547bb8-89c4-4f97-94dc-111dcb4f36b3,
SHA-256 6d806c28ddd011387bff6c193692ffb3f4f18221af3c3582e3d64628bf1df711.
These uncommitted prototype iterations are diagnostics, not revision-bound
acceptance evidence. Baseline-source retains the exact original public clients
and generator from the baseline-evidence commit; current sources are expanded.

## §6.2 and complete §6.4 impact inventory

No manifest, Cargo.lock, direct/transitive/build/dev dependency, native source or
feature changes. No new dependency admission or version upgrade is requested.

Changed production objects: evaluate::argument_context_indices (private safe
helper renamed and extended), evaluate::request_headers (retained metadata and
tag context selection). All new operations are safe Rust references, indices,
clones and existing BTreeMap/stable index sorting. No unsafe block/fn/impl is
added or modified; no pointer, ABI, resource lifetime, ownership or Send/Sync
contract changes. Names-source callers differ only by helper rename.

The complete project-owned unsafe inventory at this source is in detector.rs:
unsafe extern declarations modsec_detect_sqli and modsec_detect_xss; safe wrappers
modsec::detector::detect_sqli and detect_xss, each with one unsafe call. No unsafe
impl exists in project Rust source. Both wrappers and crates/modsec/detector_abi.c bridge
functions, vendored libinjection entry paths, and all caller input slices/order
are unchanged: detectors execute during candidate operator evaluation BEFORE
retained-text projection. Thus none is directly or indirectly affected by this
change. PCRE2 safe wrappers in regex.rs, XML/roxmltree parsing, process-clock/nix
calls, transformation execution and their dependency FFI have unchanged inputs,
invocation counts, capture storage and lifetimes. The former collection-order
CXX bridge is absent; the reused source-index helper is pure safe Rust.
Observer delivery gets corrected owned text through unchanged safe interfaces;
no project unsafe operation consumes newly projected text. Existing regex calls
used by fixture operators precede the changed selection. No dedicated Safety
result or safety proof is claimed from ordinary tests; Driver/independent review
must reassess this inventory if an affected object is identified.

## Remaining HELD scope (supersedes initial pending list)

The declared retained-text slice is implemented and author-tested; independent
review/reproduction, broad JSON conformance (including malformed partial input,
Unicode/duplicate keys/depth/limits), chains, multiMatch, unions/exclusions/updates,
generalized plural/capture semantics, audit/persistence, full native phase-outcome
parity, official/CRS suites, coverage percentages and formal random campaigns
remain HELD. Adjacent recorded semantic differences remain OPEN. No gap is closed
by author evidence, and no claim of full compatibility or safety certification is
made. User-facing scope notes are bilingual aggregate-args-retained.md and its
.zh-CN counterpart.

## Final check delta

Job-0000000000004810 exited 1 solely because Clippy rejected a constant-size
chunks_exact loop in the added test. Its workspace tests, example, fmt, native
and Rust client builds, paired replay and byte-for-byte comparison all passed.
Raw status artifact: 8895fdec-5443-40ff-9205-5bbaf1d60275; workspace log:
e0a95970-c9a4-4f47-9d68-fa30adae574f; paired archive:
68942f5e-0cf3-44e2-9319-8d57debe63ef. The only subsequent code change is
chunks_exact(3) to as_chunks::<3>().0 in the regression fixture reader; fixture
length is already asserted as 10. Production, inputs, expectations and clients
are unchanged. Reused clean build/workspace/replay evidence therefore covers the
unchanged production paths; focused regression, all-target Clippy and nightly fmt
were rerun successfully for the test delta. No failed check is represented as a
pass, and independent review remains HELD.
