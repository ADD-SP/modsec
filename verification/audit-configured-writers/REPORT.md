# Configured Serial/JSON writers (T-2846)

Status: author implementation and finite paired checks; independent review pending.
No Gap is closed by this report.

## Design and baseline

Fresh implementation branch descends from main
`18cdda9eef2608c349c956f50ba6fffc28e1704b` (including T-2817). It incorporates
main `02fdcf7010ec4728f1a38ed8cd1c4556fe07f853` and subsequently
`cc97d6ab82c8134017e0fa09f2a665bfe899afbe`. No old task history or receipts
were imported. Only source/test/doc work was retained; all evidence here was
regenerated on private synthetic fixtures. No dependencies changed.

A private writer enum dispatches Serial append or the existing Concurrent store.
Serial serializes before locking, then locks one complete record append/flush;
ruleset clones share this lock. Concurrent keeps its established record/index
layout, length/hash and failure behavior. Both reuse existing serializers and
selection. No Native placeholder implementation or Concurrent initialization
error implementation is duplicated. Serial log-open failures reuse the typed
nonfatal initialization diagnostic contract. Public explicit-context JSON output
is unchanged; only configured delivery supplies native-style protocol/time facts.

## Reproduction and evidence

From a clean checkout with the reference image's inherited Cargo settings:

```sh
bash verification/audit-configured-writers/self-check.sh
```

The script runs locked affected library/audit tests, the §2.1 example, locked
workspace all-target Clippy with `-D warnings`, nightly format check, and a locked
example build. It compiles `reference.cc` against the installed pristine v3.0.17
public API. Official sources/inputs are not edited or instrumented. No requests
are sent anywhere. `run.py` uses only private ordinary files and inert transactions.

Initial source tested: `9be2192afbc944aadf3958512c71f8d2320e5343`.
Job `job-0000000000004940` passed all commands. Allowlisted metadata artifact:
`4c7f49ee-62e1-4587-bcaa-b2412583a696`. Native reports v3.0.17; source tarball
SHA256 is `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
Toolchains: rustc 1.100.1 / cargo 1.100.1. Probe locale C, timezone :UTC.
Initial inspected paired export: `965e8c19-a1e0-4f8a-aafa-fcf74e1ae33b`;
summary `2260b9e2-e522-445f-a06d-91c1f7ac5773`. These are author checks,
not independent results. A final integration rerun is recorded on the PR.

Eleven finite configuration pairs: Serial Native AZ/ABZ, Serial JSON AZ/ACEZ,
Concurrent JSON AZ/ACEZ, Serial ignored-secondary, missing-parent and
directory-as-log, Off, and unselected RelevantOnly. Each pair loads the same
complete configuration and runs apple then pear twice, reopening the retained
files between process invocations (four transactions per side). Bodies are
synthetic `apple\r\npear` and `plum\nfig`. Hostname is explicitly provided to both
engines. Native phases return 1; Rust phases Continue. Initialization errors
accept configuration, diagnose and produce no records. Healthy pairs produce four
ordered records; selection controls produce none. Creation modes match.
Concurrent rows are checked against actual bytes, segment lengths, offsets and
MD5 digests, including append-to-same-name segments.

Native framing and payload bytes are compared, with only frame boundary and
creation time normalized. JSON is parsed, retaining all payload fields, order and
transaction identities; only timestamp and server label are normalized. The
checker verifies server label consistency within each process invocation, but
explicitly does not claim native machine fingerprint parity. Fault controls
ensure identity/body changes do not disappear. Raw machine fingerprints and
private temporary paths never enter the exported evidence. Exported observations
are synthetic records, fixed phase returns, diagnostics with `<PRIVATE>` paths,
configurations and equality booleans; no environment/configuration dumps are used.

Permanent unit regressions additionally cover exact readback, reopen, JSON
protocol/hostname, sticky typed serialization/write errors, disabled subsequent
writer behavior, authorization rejection, nonfatal Serial initialization, selection,
idempotency and shared-clone threaded complete appends. Existing audit harness
regressions remain. A read-only handle injected into test-owned writer state
exercises write errors without special files or writer-live filesystem mutation.

## Bounded remaining scope

JSON retains A/C/E/H/Z support; default unsupported sections remain typed errors.
Intervention/failed inspection, arbitrary bytes/IDs, locale/timezone variants,
independent processes, rotation, crash recovery, partial writes, fsync and replay
remain held. Rust's default logging is intentionally idempotent; native repeated
processLogging side effects are not claimed. Native machine fingerprint persistence
and default-hostname projection remain differences, not normalized compatibility
claims. Runtime write-error behavior is protected as a Rust typed contract, not
claimed as native paired parity. Native initialization error wording need not match.

No new unsafe code or FFI is introduced. Existing clock timezone projection is
reused; its new JSON timestamp caller and configured writer sharing are indirectly
affected objects for independent Safety Agent scope determination. Ordinary threaded
checks are not a substitute for that independent safety report. Coverage percentage
was not measured; no coverage or full compatibility claim follows.
