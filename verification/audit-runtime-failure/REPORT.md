# Ordinary configured audit record-creation failures (T-2827)

## Scope and design

Fetched main and the initial branch were both
`805fc99e3aa21e535d4261e0041a30a066767040`, including merged #1346 and #1362.
Source checkpoint tested: `2175b6250e8629c5cd027583513af50175bd8555`.
Subsequent commits change only documentation and retained verification programs.

Successful configured concurrent Native initialization did not imply successful
record creation. Native reports a directory/file creation failure at debug level 1
but returns success from `processLogging`; Rust propagated a fatal phase error.
The fix handles the general pre-delivery `create record directory` and
`create record` I/O operations, not errno, rule ID, fixture or expected output.
The transaction retains the original `ConcurrentAuditError::Io` operation/source
in `configured_audit_runtime_diagnostics()` and emits a correlated level-1 debug
event. No record/index success is asserted. Its repeated logging call succeeds
without retry or a second diagnostic; subsequent independent transactions still
attempt delivery. The store's existing locking and initialization are unchanged.

Explicit host-owned sink errors, serialization, identity/clock errors, record
writes, index writes and poisoned-index failures remain unchanged. Partial writes,
recovery, native repeated-logging side effects, arbitrary IDs, Serial/JSON and
multiple independent writers remain held. Authorization still requires an existing
private parent, rejects escapes/symlinks and does not grant rule-text authority.
No tree mutation while a writer is alive is required or performed. No system
files, special destinations, permissions changes, external traffic or hooks occur.
No compatibility Gap is self-closed.

## Permanent originals and paired evidence

Artifact `0ccf43fc-5143-4cf7-a057-260d8c08d961`, SHA-256
`3cc1104dd15f6e5bbc1fbe36ed58520fde77047319933f5d8f9839306f6370f7`, contains
original and fixed programs, identical per-case configuration, complete raw
stdout/stderr, snapshots of both trees, manifests/lock, inherited configuration,
versions, commands and check logs. Baseline observations are not overwritten.

Minimal rules (ROOT is a fresh exclusively owned temporary directory):

```apache
SecRuleEngine On
SecAuditEngine On
SecAuditLogType Concurrent
SecAuditLogParts AZ
SecAuditLog ROOT/index.log
SecAuditLogStorageDir ROOT/records
SecDebugLog ROOT/debug.log
SecDebugLogLevel 1
```

Minimal transaction: GET /garden HTTP/1.1, ID apple, client 192.0.2.1:1234,
server 192.0.2.2:80, no headers/body/rules. The paired matrix also sends ID pear.
Before initialization, create `records` and one ordinary fixture:

- day failure: `records/YYYYMMDD` is a file containing `garden\n`;
- minute failure: day is a directory, `YYYYMMDD-HHMM` is that ordinary file;
- record-open failure: day/minute are directories, `YYYYMMDD-HHMMSS-apple` is an
  empty directory. The next ID pear is not blocked.

The runner precreates a finite +/-60-second clock window before either engine
initializes, reusing identical names/configuration for both sides. It aborts if
the window is exhausted. No clock manipulation or official instrumentation occurs.
The deterministic unit regression uses a fixed private transaction creation instant;
paired public-API clients use the real clock without overrides.

| Case | Native logging | Baseline Rust logging | Fixed Rust | Indexed records per engine |
| --- | --- | --- | --- | --- |
| Healthy | 1 / 1 | success / success | success / success; no diagnostic | 2 |
| File at day | 1 / 1; diagnostic each | fatal ENOTDIR / fatal ENOTDIR | success / success; typed diagnostics | 0 |
| File at minute | 1 / 1; diagnostic each | fatal ENOTDIR / fatal ENOTDIR | success / success; typed diagnostics | 0 |
| Directory at apple record | 1 / 1; apple diagnostic | fatal EISDIR / pear success | success / success; only apple diagnostic | 1 (pear) |

Initialization succeeds without diagnostics in every case. Native and fixed Rust
retain fixture bytes and have no index row for failed delivery. The checker
asserts phase returns, failure counts, level-1 correlated messages, index counts,
record framing, exact segment lengths and MD5. Fault control clears the healthy
native index in a separate temporary evidence copy; the checker rejects it.
Failed apple logging is called again: native emits another diagnostic, Rust
retains one without retry, intentionally preserving the existing idempotent Rust
lifecycle. This repeat-diagnostic difference remains held, not claimed identical.
Debug wording is not byte-compared: native includes its path; Rust preserves the
operation and original typed OS error with its transaction association. Raw
paths, timestamps, IDs and records remain in the artifact; no data is normalized
away to determine the stated phase/file outcomes.

Reproduce from artifact root with its `reproduce.sh`, or build the checked-in
clients using the retained external manifest and lock:

```sh
cargo build --manifest-path /tmp/t2827-client/Cargo.toml --locked --offline
c++ -std=c++17 -Wall -Wextra -Werror verification/audit-runtime-failure/reference.cc $(pkg-config --cflags --libs modsecurity) -o /tmp/t2827-native
python3 verification/audit-runtime-failure/run.py /tmp/t2827-after /tmp/t2827-native /tmp/t2827-client/target/debug/audit-runtime-pair
python3 verification/audit-runtime-failure/check.py /tmp/t2827-after
```

The external client uses `/workspace/crates/modsec`; its registry versions and
checksums are a subset of this workspace lock (asserted). The first direct rustc
attempt used the obsolete target/debug/deps layout and failed to resolve modsec;
the locked Cargo client replaced it. No missing result is counted as passing.

## Environment and separate checks

Appendix A archive SHA-256 is
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
`pkg-config` and runtime `whoAmI()` identify `/usr/local` v3.0.17, Linux.
456 release src C++ headers/sources byte-compare unchanged against the archive.
Pristine-source/optional-configuration receipt: artifact
`734cf070-eff3-4699-a170-35019044015f`.
Runtime dependencies/configuration are retained; optional linked libraries include
PCRE2, libxml2, YAJL, curl, GeoIP, Lua, ssdeep and MaxMindDB. LMDB is not enabled. No native instrumentation
or source/input/expectation modification. Rust coverage below is a separate,
mandated developer check, not a native behavioral oracle.

rustc/cargo 1.100.1; nightly rustfmt 1.12.0; Clippy 0.1.100; C++ Debian 14.2.0.
Inherited GNU `-D warnings`, linker flags, jobs=2 and RUST_TEST_THREADS=2 preserved.
No RUSTFLAGS replacement, cargo clean, target deletion or workspace-wide rerun.

- Clean locked build: `cargo build -p modsec --lib --locked --offline` passed in
  `create_container(clean=true)` (no warmed artifacts/shared sccache). Its baseline
  checkout received only the two changed source files; both SHA-256 match tested
  source. Existing registry cache copied for offline access, no dependency edits.
  Raw build artifact: `c4eeaf25-d5b1-4387-81de-0e9a4504bc3f`.
- Targeted new regression: `cargo test -p modsec --lib configured_runtime_creation_failures --locked --offline`: 1 passed, 329 filtered.
- Affected existing library regressions: `cargo test -p modsec --lib --locked --offline`: 330 passed, none ignored/filtered.
- Audit integration: `cargo test -p modsec --test audit_harness --locked --offline`: 75 passed, none ignored/filtered. Healthy creation, selection, authorization,
  initialization failures, serializers, HTTP/TSV dispatch, index failure and sticky
  error controls retained.
- §2.1: `cargo run -p modsec --example three_transactions --locked --offline`:
  GET Continue, POST Deny 403 rule 1001, GET Continue.
- Rustdoc: targeted `cargo test -p modsec --doc concurrent_audit --locked --offline`:
  1 passed; complete `cargo test -p modsec --doc --locked --offline`: 73 ordinary
  doctests and 1 compile-fail test passed.
- Formatting: `cargo +nightly fmt --all -- --check` passed; standalone retained
  client also passes `rustfmt +nightly --check --edition 2024`.
- Clippy: `cargo clippy -p modsec --all-targets --locked --offline -- -D warnings`:
  passed, separate from build/tests/fmt. Build-script provenance warnings are not
  compiler lint exemptions.
- Coverage: `cargo llvm-cov -p modsec --lib --locked --offline --summary-only -- configured_runtime_creation_failures`: 1 regression passed. A first misplaced
  filter argument was rejected by the tool; corrected command passed. This focused
  run reports concurrent_audit.rs lines 59.20%, lib.rs 13.89%, total 6.00%; it is
  intentionally not project/final coverage and excludes no low-covered files.
  Unexecuted serializer/sink/general engine paths remain visible as uncovered.

## §6.2 dependency and §6.4 affected inventory

No Cargo.toml/Cargo.lock, dependency version, feature, build input or native link
change. Direct production dependency inventory remains logos, peg, sha1, md-5,
pcre2, json-event-parser, roxmltree, nix and tz-rs; cc remains build-only. Their
locked direct/transitive/build versions, sources, licenses and previously accepted
admission remain unchanged; no newly introduced versions require a 336-hour check.
External probe manifests are verification-only, not production dependencies.

Changed direct objects: `Transaction::process_logging_inner` (safe dispatch),
`Transaction::configured_audit_runtime_diagnostics` (safe borrowed accessor),
private transaction Vec initialization/storage. Indirectly affected safe behavior:
`Transaction::process_logging` / lifecycle observer success classification,
`ConcurrentAuditStore::persist`, `ConcurrentAuditSink::write_record`,
`Transaction::write_debug_event_at` / safe observer callbacks. Existing serializer,
MD5 and store-local Mutex/file ownership are reused with identical arguments and
lifetimes. Other errors still propagate, including debug-sink errors.

Added/modified unsafe fn/method, unsafe block, unsafe impl, FFI boundary or safety
contract: **none**. Existing clock projection (`clock::audit_stamp_at` and its
native local-time boundary), regex evaluation (PCRE2), libxml2, libinjection and
nix calls are neither edited nor newly exposed to a different argument, lifetime,
threading or resource invariant by this error-classification change. No affected
§6.4 unsafe object identified, directly or indirectly; this is an impact inventory,
not an independent safety proof. Reviewer/Merger must independently confirm it.
Independent compatibility/review conclusions and Gap closure are not author claims.
