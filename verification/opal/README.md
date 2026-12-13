# Opal differential harness

Opal is an isolated verification workspace; production crates must not depend on it. The current Rust executable is a **harness skeleton**, not a compatibility verifier: the reference and candidate adapter programs specified below have not yet been implemented. Never report equality as evidence until both adapters have been independently checked against their engines.

## Adapter protocol

Run `opal-diff ACTUAL_ADAPTER REFERENCE_ADAPTER`. Both commands are started once and remain alive for the entire run. They read one v1 case JSON value per stdin line and emit exactly one compact JSON response per line on stdout; diagnostics belong on stderr. They must fail explicitly rather than omit observations. Preserve transaction order and use fresh engine state per case. Each result must include the request id, engine identity/version, load acceptance or rejection and reason, per-transaction lifecycle results, ordered semantic events (including logs/intervention), requested probes at phase boundaries, and persistent collection observations. Preserve raw observations alongside normalized observations. A malformed/unsupported observation is an error, never equality.

The harness accepts JSONL from stdin, retaining the parsed input in each output. Inputs are specified in the task transport contract; byte values are either UTF-8 strings or arrays of integers. The reference adapter must link `/usr/local` ModSecurity and pin runtime resolution to the verified v3.0.17 library (e.g. executable RUNPATH); `pkg-config` alone does not establish which shared object was loaded. Do not use instrumentation or network targets.

## Current status and known gaps

Implemented: JSONL driver, fail-closed version/basic shape checks, raw-input and raw-result retention, exact semantic JSON equality, and persistent adapter process reuse. Tests use `/bin/cat` protocol fixtures only. They do not demonstrate ModSecurity compatibility. Not implemented: strict full transport validation/defaults, reference C++ public-API adapter, candidate bridge, meaningful normalized semantic model, evidence archive/replay, generated streams, discrepancy-preserving reducer, fixture corpus, bilingual guide, dependency age evidence, audit/deny, llvm-cov run, or nightly formatting verification. Consequently this version is not ready for formal verification or review signoff.

## Development

From this directory: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo +nightly fmt --all -- --check`. Keep Cargo.lock committed. Record index.crates.io `pubtime` for every lockfile package and demonstrate each is older than 336 hours before accepting dependency changes.

## Dependency-age audit (2026-12-13)

Every registry package in `Cargo.lock` was checked against its exact `index.crates.io` sparse-index record (`pubtime`). All exceed 336 hours. Lockfile packages and release timestamps are: itoa 1.0.19 (2026-11-09), memchr 2.7.6 (2025-09-25), proc-macro2 1.0.107 (2026-07-19), quote 1.0.47 (2026-07-19), ryu 1.0.23 (2026-02-08), serde 1.0.220 (2025-09-13), serde_core 1.0.220 (2025-09-13), serde_derive 1.0.220 (2025-09-13), serde_json 1.0.145 (2025-09-14), syn 2.0.119 (2026-07-15), unicode-ident 1.0.27 (2026-10-12). Minimum age was over 833 hours.

`tests/live-reference.sh` tests batch/discrepancy/reduction plumbing with a synthetic candidate, not compatibility.
