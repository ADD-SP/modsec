# Opal differential harness

Opal is an isolated verification workspace; production crates must not depend on it. The Rust executable is a differential harness. The reference adapter uses the public ModSecurity C++ API; no real Rust candidate adapter is available yet, so synthetic tests are plumbing-only and cannot establish compatibility.

## Adapter protocol

Run `opal-diff ACTUAL_ADAPTER REFERENCE_ADAPTER`. Both commands are started once and remain alive for the entire run. They read one v1 case JSON value per stdin line and emit exactly one compact JSON response per line on stdout; diagnostics belong on stderr. They must fail explicitly rather than omit observations. Preserve transaction order and use fresh engine state per case. Each result must include the request id, engine identity/version, load acceptance or rejection and reason, per-transaction lifecycle results, ordered semantic events (including logs/intervention), requested probes at phase boundaries, and persistent collection observations. Preserve raw observations alongside normalized observations. A malformed/unsupported observation is an error, never equality.

The harness accepts JSONL from stdin, retaining the parsed input in each output. Inputs are specified in the task transport contract; byte values are either UTF-8 strings or arrays of integers. The reference adapter links `/usr/local` ModSecurity with RUNPATH. Verify runtime linkage with `ldd` and identity with `whoAmI()`; `pkg-config` alone is insufficient. The reference supports per-phase `TX:key` collection observations via the public TX collection API. Do not use instrumentation or network targets.

The reference adapter's byte serializer has a local native self-test. Build with `g++ -std=c++17 -Wall -Wextra -Werror reference.cpp -o /tmp/opal-reference-selftest $(pkg-config --cflags --libs modsecurity) -lyajl -Wl,-rpath,/usr/local/lib`, then run `/tmp/opal-reference-selftest --quote-self-test`. It checks that valid UTF-8 survives JSON parsing and malformed byte sequences are tagged and preserved exactly as lowercase hex; it makes no transactions or network requests.

## Differential output (v1)

Each input line produces one JSON object. `status` is `equal`, `different`, `inconclusive`, `unsupported`, `invalid_input`, or `execution_error`; only `equal` means both adapters returned complete outcomes that compare equal. Adapter requests have bounded deadlines. On Unix adapters run in private process groups; a failed/timed-out worker is killed and replaced, including descendants, to release inherited pipes. Malformed replies, timeouts, and adapter failures are `execution_error`, never behavioral differences or equality. Executable comparisons retain `input` (replayable original), `actual_raw`, `reference_raw`, `actual_normalized`, `reference_normalized`, and `category` (differing JSON-pointer paths). `minimized_input` is a replayable reducer candidate for confirmed `different`, otherwise null. Unsupported input and incomplete adapter replies never count as equality. `id` is echoed metadata, never a distinctness key.

Normalization compares load acceptance, ordered `transactions`, and `error` when present. Successful-rule counts and diagnostic prose are excluded from semantic equality; full rejection diagnostics remain in raw outputs. Joint rejections are classified only for a narrow shared public taxonomy: unknown directive, syntax, configuration, and compilation failures. A same-class known rejection pair can compare equal despite wording differences; distinct known classes compare different. Any unrecognized or ambiguous rejection is `inconclusive`, never equality, even if both adapters reject. The classifier recognizes documented adapter diagnostic prefixes only; it is not evidence that the underlying failures have identical causes. Acceptance disagreement remains a difference. Adapters must represent lifecycle returns, interventions, ordered logs/events, phase-boundary probes, and cross-transaction observations in those fields; the harness cannot infer omitted effects. Engine/version labels are excluded, while raw values are retained for audit. To run batches or replay a saved case, pipe JSONL to `opal-diff ACTUAL REFERENCE`; save stdout as JSONL evidence and stderr separately. `tests/live-reference.sh` exercises the official reference plus synthetic discrepancy/reduction plumbing, not compatibility.

## Current status and known gaps

Implemented: JSONL driver, fail-closed transport checks, raw inputs/results, persistent adapters, semantic JSON comparison, structural reduction retaining the same discrepancy paths, C++ public-API reference adapter, phase-boundary TX collection probes, and an input-dependent synthetic candidate test. Richer normalization, generated streams and corpus remain absent. The live test confirms reference behavior and harness plumbing only, never candidate compatibility. This is not ready for formal verification or review signoff. Candidate integration remains an external persistent JSONL adapter; do not fabricate lifecycle, audit-log, or persistent-collection observations where the public API cannot supply them. `evidence/persistent-state-gap.jsonl` preserves an accepted two-transaction IP-counter case where candidate logs are absent but reference logs exist; reduction removes an unrelated rule while retaining the discrepancy. The candidate rejects the associated `initcol`/`setvar:ip.*` syntax, so cross-transaction persistent state behavior remains untested on that candidate and is an actual gap, not a pass.

## Development

From this directory: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo +nightly fmt --all -- --check`. Keep Cargo.lock committed. Record index.crates.io `pubtime` for every lockfile package and demonstrate each is older than 336 hours before accepting dependency changes.

## Dependency-age audit (2026-12-13)

Every registry package in `Cargo.lock` was checked against its exact `index.crates.io` sparse-index record (`pubtime`). All exceed 336 hours. Lockfile packages and release timestamps are: itoa 1.0.19 (2026-11-09), memchr 2.7.6 (2025-09-25), proc-macro2 1.0.107 (2026-07-19), quote 1.0.47 (2026-07-19), ryu 1.0.23 (2026-02-08), serde 1.0.220 (2025-09-13), serde_core 1.0.220 (2025-09-13), serde_derive 1.0.220 (2025-09-13), serde_json 1.0.145 (2025-09-14), syn 2.0.119 (2026-07-15), unicode-ident 1.0.27 (2026-10-12). Minimum age was over 833 hours.

`tests/live-reference.sh` tests batch/discrepancy/reduction plumbing with a synthetic candidate, not compatibility.

### Phase-stop paired evidence replay

Regenerate all phase-stop captures and run their paired differential check with:

```sh
cd verification/opal
OPAL_ENGINE_SOURCE=/tmp/engine ./tests/phase-stop-paired.sh
```

The authorized separate candidate checkout is fixture73, ModSec development base73 at `313d912869d02baca0c2c8e20fcf876cc4aad9c2`, artifact `7b1b4cc8-fe42-4125-b6fb-8a844fe29b64` (SHA-256 `f5cfaa52c1bf174f6ce4b63c5674b8a6ccab92e20eb760f3ede51d621ed18c46`), unpacked under `/tmp/engine`; build it with `cargo build --locked` before replay. The reference side requires `pkg-config --modversion modsecurity` = `3.0.17` and runtime linkage to `/usr/local/lib/libmodsecurity.so.3`; the script compiles `reference.cpp` with `g++ -std=c++17` and links system YAJL. The candidate is built with `cargo build --release --locked` by `build-candidate.sh`; its harness uses the exact checked-in `verification/opal/Cargo.lock`. No production files are changed.

The two JSONL files under `evidence/phase-stop-{reference,candidate}.jsonl` are regenerated from raw adapter observations. `tests/compare-phase-stop-evidence.py` reports each side's raw `phase_ids`, callback `returns`, and phase-boundary `probes`, then compares normalized lifecycle, intervention, audit interruption/messages, and logs. On fixture73 both disruptive phase-stop cases compared equal, including IDs/counts of probes and callback returns; case 0's isolated flipped-bit negative check still confirms `audit_interrupted` alone reports inequality. The run initially failed because the comparator wrongly required case 1 to differ; it now treats captured evidence as observations and asserts equality for this fixture. This two-case author smoke is not formal compatibility credit. Raw reference IDs/timestamps and prose are retained; nothing is normalized away to force equality.

## Candidate bridge (author smoke only)

`candidate.rs` is an external adapter built against an explicitly supplied checkout using `OPAL_ENGINE_SOURCE=/path/to/checkout ./build-candidate.sh`. It is not part of production crates. It compiles one engine per case, runs transactions in order on that same engine, and preserves client/server endpoint metadata and bounded waits. In addition to phase-boundary TX probes, persistent collection behavior is observed through actual rule-triggered server log events (never by reading private store internals). `tests/ip-views-sequence.sh` exercises create, increment, a later read matching the accumulated value, delete, and post-delete absence on both adapters. `tests/ip-expiry-sequence.sh` checks present-before-expiry, absent-after-expiry, and a retained non-expiring control on both adapters. Raw events remain in adapter outcomes and are retained beside normalized observations by the comparator. These focused synthetic tests establish working adapter coverage for the tested sequences only; they are not formal compatibility verification. `evidence/persistent-state-gap.jsonl` is historical evidence from an earlier candidate revision, not a claim about this candidate build. Request/response body chunks are concatenated to the API's complete-body input.

### Runtime JSON dependency

The verifier pins `serde_json` to `=1.0.28`. RustSec advisories RUSTSEC-2026-0650, -0649, and -0659 list this version in their unaffected ranges (`<1.0.29`, `<1.0.131`, and `<1.0.105`). The exact release was published on crates.io on 2018-09-19 05:03:12 UTC, so it meets the 14-day age rule without a waiver. The fixed release 1.0.157 was published 2026-12-07 03:08:15 UTC; reassess upgrading after 2026-12-21 03:08:15 UTC. `cargo audit` must still check all advisories; none are ignored. Run `cargo deny check` for license and source policy. The lockfile pins this dependency graph.
