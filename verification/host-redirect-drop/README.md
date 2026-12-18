# Inert host redirect/drop author evidence

This is bounded compatibility work, not an independent verdict or Gap closure.
All native calls use the pristine installed v3.0.17 public API. Destinations are
returned as inert strings, never fetched. No source instrumentation or original
fixture changes are used. No dependency or unsafe contract is changed.

```sh
cargo build -p modsec --example host_redirect_drop --locked
c++ -std=c++17 verification/host-redirect-drop/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/host-redirect-native
python3 verification/host-redirect-drop/run.py --native /tmp/host-redirect-native \
  --rust target/debug/examples/host_redirect_drop --output /tmp/host-redirect-pairs
cargo build -p modsec-reference-regression-replay --locked
python3 verification/modsecurity-regression/paired.py \
  /opt/modsecurity-3.0.17/test/test-cases/regression \
  --execute-file actions.json --execute-file action-disruptive.json \
  --rust target/debug/modsec-reference-regression-replay --output /tmp/host-originals
```

The fixed matrix compares load acceptance and host intervention presence,
status, disruption and destination bytes on 51 cases: ordinary/SecAction drop,
status fallback, explicit disruptive selection, absolute/scheme-relative/bare
redirect data, supported macros, empty/missing operands, invalid arguments,
engine modes, default status, and unchanged rule texts from the three original
counterexamples. That matrix uses a synthetic GET; it does not replace the full
original transactions. The paired original runner separately preserves exact
original transactions, assertions, source hashes and partial observation limits.
Its exit 1 denotes scored assertion failures, not necessarily host differences.
Full debug/error/audit text, complete disruptive messages and unexposed collection
state are not covered by the fixed matrix. Unsupported macros still reject;
arbitrary binary URL bytes are limited by the existing UTF-8 public API.

Raw outputs, inputs, manifests and toolchain provenance are archived with the PR.

## Measured results

At code checkpoint `6883a88f9a5b0fba862138f4fbfba0f03ce30aa8`, all 51 fixed
host projections match. At tool checkpoint
`f722309919a69b0e3d790c4e6e411880f7d65172`, all three original cases now match
load acceptance, phase interventions/destination bytes and final HTTP status.
Drop original #6 also matches the bounded retained-message projection. Redirect
originals #2/#3 differ in classified disruptive retained messages; their original
Rust debug assertions fail. These are preserved, not waived or reported passed.
The broader two-file paired command exits 1; see unchanged inputs, actual records
and predicates in `evidence/paired-evidence.tar.gz`. `original-summary.json`
indexes the three scoped originals. The archive omits compiled executables.

Checks (inherited Cargo settings, locked dependencies):

| Check | Revision | Outcome / evidence |
|---|---|---|
| `cargo build -p modsec --locked` | 6883a88f | pass; clean base container, no preheat/shared sccache; `evidence/clean-build.log` |
| `cargo test -p modsec --locked` | 6883a88f | pass, all unit/integration/doc tests incl 10 redirect tests and §2.1; job-0000000000004943, artifact 207fa3db-3caf-494b-907a-2aec14387d1f |
| `cargo clippy -p modsec --all-targets --locked -- -D warnings` | 6883a88f | pass, same job; artifact 92093bcf-d5e3-4f86-8955-571990088c58 |
| `cargo +nightly fmt --all -- --check` | 6883a88f | pass, same job; no subsequent Rust changes |
| `cargo build -p modsec-reference-regression-replay --locked` | f7223099 | pass; archive build.log |
| Python reference-regression `test_rust_batch.py` | f7223099 | 58 tests pass; archive python-reference.log |
| Python modsecurity-regression `test_*.py` | f7223099 | 50 tests pass; archive python-paired.log |

481 source/header files under native src/headers match the official tar archive;
`evidence/pristine-source.json` lists each comparison. This is not a claim about
all generated build files. Archive SHA matches Appendix A. No instrumentation,
original-input edits or network traffic. No coverage percentage is claimed.

T2839/#1374 independently changes Redirect representation/evaluation; integration
must retain expansion for both ordinary and update destinations and preserve its
bounded update admission. Actual overlap is tracked for reconciliation, not an
unrelated publication dependency. No new unsafe/FFI object is introduced or edited;
the existing state macro helper is newly called for ordinary redirects. Reviewers
must assess indirect unsafe scope; author checks are not Safety clearance.

## Integration follow-up

[INTEGRATION](INTEGRATION.md)
