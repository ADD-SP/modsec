# Opal differential harness

Opal is an isolated verification workspace; production crates must not depend on it. The Rust executable is a differential harness. The reference adapter uses the public ModSecurity C++ API; no real Rust candidate adapter is available yet, so synthetic tests are plumbing-only and cannot establish compatibility.

## Adapter protocol

Run `opal-diff ACTUAL_ADAPTER REFERENCE_ADAPTER`. Both commands are started once and remain alive for the entire run. They read one v1 case JSON value per stdin line and emit exactly one compact JSON response per line on stdout; diagnostics belong on stderr. They must fail explicitly rather than omit observations. Preserve transaction order and use fresh engine state per case. Each result must include the request id, engine identity/version, load acceptance or rejection and reason, per-transaction lifecycle results, ordered semantic events (including logs/intervention), requested probes at phase boundaries, and persistent collection observations. Preserve raw observations alongside normalized observations. A malformed/unsupported observation is an error, never equality.

The harness accepts JSONL from stdin, retaining the parsed input in each output. Inputs are specified in the task transport contract; byte values are either UTF-8 strings or arrays of integers. The reference adapter links `/usr/local` ModSecurity with RUNPATH. Verify runtime linkage with `ldd` and identity with `whoAmI()`; `pkg-config` alone is insufficient. The reference supports per-phase `TX:key` collection observations via the public TX collection API. Do not use instrumentation or network targets.

## Differential output (v1)

Each input line produces one JSON object. `status` is `equal`, `different`, `inconclusive`, `unsupported`, `invalid_input`, or `execution_error`; only `equal` means both adapters returned complete outcomes that compare equal. Executable comparisons retain `input` (replayable original), `actual_raw`, `reference_raw`, `actual_normalized`, `reference_normalized`, and `category` (differing JSON-pointer paths). `minimized_input` is a replayable reducer candidate for confirmed `different`, otherwise null. Unsupported input, malformed/incomplete adapter replies, startup failures, and adapter failures never count as equality. `id` is echoed metadata, never a distinctness key.

Normalization compares load acceptance, ordered `transactions`, and `error` when present. Successful-rule counts and diagnostic prose are excluded from semantic equality; full rejection diagnostics remain in raw outputs. Joint rejections are classified only for a narrow shared public taxonomy: candidate `Compile: Directive` paired with reference `Invalid input:` means an unknown-directive rejection; corresponding syntax labels are also recognized. A known category disagreement is inconclusive, as are all unrecognized or ambiguous messages; matching prose alone never establishes equivalence. Acceptance disagreement remains a difference. Adapters must represent lifecycle returns, interventions, ordered logs/events, phase-boundary probes, and cross-transaction observations in those fields; the harness cannot infer omitted effects. Engine/version labels are excluded, while raw values are retained for audit. To run a corpus or replay a saved case, pipe its JSONL to `opal-diff ACTUAL REFERENCE`; save stdout as JSONL evidence and stderr separately. `tests/live-reference.sh` exercises the official reference plus synthetic discrepancy/reduction plumbing, not compatibility.

## Current status and known gaps

Implemented: JSONL driver, fail-closed transport checks, raw inputs/results, persistent adapters, semantic JSON comparison, structural reduction retaining the same discrepancy paths, C++ public-API reference adapter, phase-boundary TX collection probes, and an input-dependent synthetic candidate test. A real candidate bridge, richer normalization, evidence archive/replay, generated streams and corpus remain absent. The live test confirms reference behavior and harness plumbing only, never candidate compatibility. This is not ready for formal verification or review signoff. Candidate integration remains an external persistent JSONL adapter until the engine API crate is present in this checkout; do not fabricate lifecycle, audit-log, or persistent-collection observations where the public API cannot supply them.

## Development

From this directory: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo +nightly fmt --all -- --check`. Keep Cargo.lock committed. Record index.crates.io `pubtime` for every lockfile package and demonstrate each is older than 336 hours before accepting dependency changes.

## Dependency-age audit (2026-12-13)

Every registry package in `Cargo.lock` was checked against its exact `index.crates.io` sparse-index record (`pubtime`). All exceed 336 hours. Lockfile packages and release timestamps are: itoa 1.0.19 (2026-11-09), memchr 2.7.6 (2025-09-25), proc-macro2 1.0.107 (2026-07-19), quote 1.0.47 (2026-07-19), ryu 1.0.23 (2026-02-08), serde 1.0.220 (2025-09-13), serde_core 1.0.220 (2025-09-13), serde_derive 1.0.220 (2025-09-13), serde_json 1.0.145 (2025-09-14), syn 2.0.119 (2026-07-15), unicode-ident 1.0.27 (2026-10-12). Minimum age was over 833 hours.

`tests/live-reference.sh` tests batch/discrepancy/reduction plumbing with a synthetic candidate, not compatibility.

## Candidate bridge (author smoke only)

`candidate.rs` is an external adapter built against an explicitly supplied checkout using `OPAL_ENGINE_SOURCE=/path/to/checkout ./build-candidate.sh`. The bridge is not part of production crates. It runs as one persistent JSONL process, compiles each case into a fresh engine and preserves transaction order. The current API represents client/server IP and port and can expose selected `TX:key` values after each public phase. It cannot represent wait timing for expiry checks. The host API does not expose some reference lifecycle details, and cannot model cross-transaction persistent collections or official audit-log semantics, so outcomes are not sufficient for formal compatibility conclusions. Request/response body chunks are concatenated to the API's complete-body input. Synthetic runs are plumbing checks only.
