# T2804 ordinary single-collection argument metadata

Author evidence only; independent review/reproduction and Gap closure remain pending.
Baseline: 44ccd12406e7d321eedbd58e27714ca4a108b81d.
Production source: 6fec1df5b8ff8dc7f10c6294ad1a84b363508e79.
Reference: unmodified installed ModSecurity v3.0.17. Versions, archive checksum,
link flags and allowlisted Cargo environment are in versions.txt. The reference's
runtime version is preserved in each raw stderr record. No instrumentation,
external traffic, official-source/input/expectation edits, or sensitive data.

## Design and scope

The public variable producer already supplies physical keys for both collections.
The evaluator dropped GET's family outside phase one and dropped POST's key
entirely. It also treated bare POST as a scalar for retained text; repeated form
names did not use the complete source dictionary's first-seen caseless groups.

Ordinary positive, unmodified, single bare GET/POST selectors now qualify their
physical key with canonical family, independent of phase and transformations.
The preexisting phase-one GET chain qualification gate is preserved. POST uses
the existing safe source-index projection for singular context, capture pairing,
retained msg/data/tag and per-candidate ordinary TX writes. An early nonmatching
field still anchors its source-name group. Bare POST must not accidentally enter
the keyed-query reversal heuristic after its names become qualified. No operator
invocation or transformation count is changed; physical occurrence vectors remain
available for their existing plural metadata projection.

Appended target work in #1345 is excluded, coordinated directly with its author.
No target_list changes, appended-selector gates, dependency/API/ownership changes,
JSON parser edits or native source changes. Chains, unions, exclusions, target
updates, multiMatch, generalized plural/capture semantics, negated bare selectors,
large dictionaries and malformed body conformance are not newly claimed here.
The selected JSON/query collision, combined-ARGS interleaved TX replay and
multiMatch delivery Gaps remain OPEN. No self-closure is requested.

## Evidence and reproduction

The unchanged public clients are ../T2782-args-json/native.cpp and client.rs.
run.py adapts the already retained T2782 benign generator; it emits physical
shared local rule/body files in inputs/ and preserves subprocess outputs including
stderr in raw.json. Known-answer, changed-value, rejected-load, failed-phase and
failed-client controls run on every execution. Failed clients cannot count as
completed comparisons. It compares full ordered callback and retained message,
logdata and tag rows; native integer phase success and Rust typed Continue are
validated separately, not called identical ABI values. All phases are invoked;
only request-header/body returns are serialized by these inherited clients.
Native later phase outcome parity, logging/audit/persistence and exhaustive §5.3
compatibility remain unclaimed. Readback text is retained raw but not compared
across differing API representations.

```
g++ -std=c++17 verification/evidence/T2782-args-json/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2782-native
cp verification/evidence/T2782-args-json/client.rs crates/modsec/examples/t2782_client.rs
cargo build -p modsec --example t2782_client --locked
python3 verification/evidence/T2804-argument-context/run.py /tmp/t2804-replay
cmp verification/evidence/T2804-argument-context/after/comparison.json /tmp/t2804-replay/comparison.json
rm crates/modsec/examples/t2782_client.rs
```

Run at the baseline for before/ and fixed production for after/. Baseline replay
used a default isolated container verified at the baseline SHA, with the identical
script and unchanged clients copied in; no source modifications were made there.
Of 500 deterministic paired fixtures, baseline has 373 equal log projections;
fixed source has 500. These are not random/official test counts. All 500 native-only
snapshots are permanent regressions, including empty/missed/fresh transactions,
GET/POST phases 1/2/3/5, case-insensitive family spelling, equal/caseless/interleaved
source names, early nonmatches, empty key, captures, uppercase, msg/tag and no-action
controls, scalar string/number/boolean/null JSON, nested/array JSON and query/form
isolation. Invalid-regex rejection then valid empty form tests load-error recovery.
No assertion is generated from the Rust result.

original-before/ and original-after/ retain a replay of the exact original 336
T2782 fixture labels at this assignment baseline/fixed source. Equality increases
from 268 to 278; none of the 268 equal cases regresses. All ten repaired original
GET/POST examples remain addressable by their original labels. The other 58
unequal observations remain visible and OPEN, not removed to improve a total.

## Checks and limitations

Focused test command: `cargo test -p modsec --test request_count bare_argument_context --locked`.
Two tests passed, including the full snapshot matrix; no ignored tests.
An intermediate compile failed after renaming the retained-selector flag without
updating its tag caller; corrected and rerun. Lowercase-family variants then found
POST's earlier pattern branch preserving lowercase family; bare POST is now routed
to the canonical-family branch and all 500 paired fixtures agree. These failures
are not counted as passes. Final affected suite, clean locked build, §2.1 example,
nightly formatting and all-target affected Clippy results will be appended when
available. Workspace-wide tests are coordinated rather than duplicated.

## §6.2 dependency inventory

No Cargo.toml/Cargo.lock/feature/build-script changes; no direct, transitive,
build, development or native dependency/version changes. Existing dependency
admission, licenses and sources are unchanged; no new admission is requested.

## §6.4 direct and indirect inventory

Changed safe production objects in modsec::evaluate: argument_context_indices,
new private ordinary_bare_form_values, and request_headers (candidate labels,
POST capture/singular projection, retained metadata/tag context and action replay).
No public API, unsafe fn/block/impl, ABI, pointer, resource lifetime or Send/Sync
contract is added or modified. No unsafe impl is added or affected by this change.
Existing `modsec::geo::GeoDatabase` unsafe Send/Sync impls and GEO FFI are outside
the changed argument-metadata path: GEO lookup remains selected by its separate
operator/collection path, and this patch changes neither database ownership nor
lookup inputs, resource lifetime or thread-sharing contracts.

Conservative indirect inventory: corrected POST TX values may be consumed by a
later rule invoking modsec::detector::detect_sqli or detect_xss, each a safe byte
slice wrapper containing its existing unsafe call to modsec_detect_sqli or
modsec_detect_xss. Those extern declarations, detector_abi.c bridge entrypoints,
and vendored libinjection paths are unchanged. No pointer validity, buffer length,
allocation, call lifecycle or thread-safety invariant changes; however new downstream
byte values are possible, so Driver was notified for dedicated Safety/second-review
assessment rather than treating ordinary functional tests as safety evidence.
PCRE2 wrappers/regex execution, XML parser and nix clock paths likewise retain
contracts, lifetimes and call mechanisms; downstream operands can change through
TX but remain ordinary owned/borrowed byte slices. No unsafe operation consumes
source indices. No ordinary test is claimed as independent Safety certification.

### Clean locked affected build

Passed in clean=true container (no preheat or shared sccache), using a full source
archive of 3cef216599bfa2a481761661802df45ce41e4df2 extracted into a NEW empty
directory and locked offline `cargo vendor` transport. No warmed target was deleted
or redirected. Command, from the extracted source:

```
cargo --config 'source.crates-io.replace-with="vendored-sources"' --config 'source.vendored-sources.directory="/tmp/t2804-vendor"' build -p modsec --locked --offline
```

Build passed in 29.38s. Source archive SHA-256:
923c4dd771819b14f23b0f970d6974084509003b5962ac33976238cec03fb0f5;
vendor archive SHA-256:
a7582e2703220a6447ff218e1d41573b7d78ae161b8839729bf37b5380b5d462.
Raw build artifact: 3e3e6cfc-61b6-410d-86db-4fa319ccf5c0, SHA-256
23acb09613d41f49fde4f486b3b5469ef8401fd857265574544b4f60dc1b0eaa.
Subsequent report-only commits do not change checked production/dependencies.

### Final affected checks

Job `job-0000000000004851` tested production head
`5860e59c94262ccb89fe4f8616523bc049a66131`, exit 0. Raw output is
`checks.log` (artifact `0506cbbb-67bc-4730-9abe-dfc334c6e73b`, SHA-256
`cdfc38fc8d28984494f94a87d01c8b2b70fdb5560b9db8a16018cc58f3f34ae8`).
Commands executed sequentially with `set -eu`, inherited Cargo settings:

```
cargo test -p modsec --test request_count --locked
cargo test -p modsec --lib bare_name_context_tests --locked
cargo run -p modsec --example three_transactions --locked
cargo +nightly fmt --all -- --check
cargo clippy -p modsec --all-targets --locked -- -D warnings
```

Results: request_count 187 passed, 0 failed/ignored; private helper tests 2 passed,
327 filtered, 0 failed/ignored. The §2.1 example reports GET Continue, POST Deny
403 rule 1001, GET Continue. Nightly formatting and affected all-target Clippy
passed separately. Cargo build-script provenance notices are present in raw output;
no Rust/Clippy warning was suppressed. No workspace-wide run was duplicated.

The same job copied the unchanged T2782 Rust client into an ephemeral example,
built it with `cargo build -p modsec --example t2782_client --locked`, compiled
`native.cpp` with `g++ -std=c++17` and `pkg-config --cflags --libs modsecurity`,
and ran both documented Python replay programs. Their comparison.json files were
byte-identical to committed `after/comparison.json` (500/500) and
`original-after/comparison.json` (278/336). The 58 excluded observations remain
OPEN; a successful replay is not a claim that those differences passed. Temporary
example cleanup used an EXIT trap. No official sources or inputs were modified.

This following report/log-only commit does not change the tested production or
dependency tree. Independent review, Safety scope decisions and Gap closure remain
external to these self-tests.
