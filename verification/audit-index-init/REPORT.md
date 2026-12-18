# Configured audit initialization diagnostics (T-2818)

## Scope, baseline and design

Actual fetched main and initial clean branch were both
`be2847dcc4b1294b7461e124f4f28122ef41f6be` (#1346). Production fix:
`98a5d2cd1`; tested source checkpoint `c860c46de440c1434b9224b10af6acac83f7aa8e`.
Later report/collector formatting changes do not change library/test sources.

Native `Parallel::init` opens primary then secondary, then calls single-level
`createDir`. Any failure prevents writer installation, but the public loader
accepts the configuration with a diagnostic. Rust had generalized only ENOENT
index failures; other open failures and storage initialization failures rejected
host authorization. Now all actual index opens and storage-directory creation
failures retain a nonfatal `ConfiguredAuditDiagnostic` (path, operation, original
`Arc<io::Error>`), accept authorization, and leave the writer absent. No partial
writer is published. Already opened index files may remain empty. No retry occurs
unless the host explicitly re-authorizes. Missing parents are not created.

A regular-file ancestor cannot contain an existing descendant symlink under the
exclusive-tree contract. `authorized_path` therefore allows ENOTDIR to reach
initialization rather than treating it as a path-inspection authorization failure.
All paths are still validated before any file opens. Symlinks, lexical escapes,
configuration errors, inaccessible/uninspectable paths and invalid private parents
remain fatal. Parsing still performs no audit I/O. No runtime dispatch, serializer,
record/index schema, permissions, locks, identity, timing or replay behavior changes.
Coordination: T-2817 owns serializer/part support and its independent cfg(test)
update; T-2818 does not edit those behaviors.

## Original receipts and minimized counterexamples

Original author observations on the baseline are permanently retained in artifact
`a9f9d6cd-3b8e-44d2-a32a-f59316eebaaa`, SHA-256
`75d831a2a806142e4c6cc1e6019f07e86fe0c951c42e1941f6a86491dd27be81`.
Original #1346/T-2795 artifacts remain referenced in the parent Gap; nothing is
closed, relabeled as independent verification or discarded.

Minimal common rules, with ROOT replaced by an isolated, existing host-owned
private temporary directory (identical absolute input supplied to both engines):

```apache
SecRuleEngine On
SecAuditEngine On
SecAuditLogType Concurrent
SecAuditLogParts AZ
SecAuditLog ROOT/index.log
SecAuditLogStorageDir ROOT/records
```

One zero-rule GET /garden request is sufficient to distinguish failure handling.
The retained matrix runs two independently identified transactions (apple, pear),
HTTP/1.1, client 192.0.2.1:1234, server 192.0.2.2:80, no body or rule messages.
The directory-primary minimum precreates only ROOT/index.log as a directory.
Directory-secondary adds `SecAuditLog2 ROOT/second.log` and precreates that directory.
Missing-storage-parent changes StorageDir to ROOT/missing/records. The blocked
variant uses ROOT/blocked/records with ROOT/blocked containing exactly `garden\n`.
Prior missing-primary/secondary cases use an absent index parent. No permissions,
system paths, native sources or live services are modified.

| Case | Native load / phases | Baseline Rust authorization | Fixed Rust / retained tree |
| --- | --- | --- | --- |
| Healthy | accepted, no diagnostic; success | success | success, two indexed AZ records |
| Missing primary parent | accepted, diagnostic; success | nonfatal diagnostic | same; empty tree |
| Missing secondary parent | accepted, diagnostic; success | nonfatal diagnostic | same; empty primary index |
| Directory primary index | accepted, diagnostic; success | fatal IsADirectory | nonfatal; original directory only |
| Directory secondary index | accepted, diagnostic; success | fatal IsADirectory | nonfatal; directory + empty primary |
| Missing storage parent | accepted, diagnostic; success | fatal NotFound | nonfatal; empty primary only |
| File-blocked storage parent | accepted, diagnostic; success | fatal NotADirectory inspection | nonfatal; original bytes + empty primary |

After matrix artifact `06a441e8-faa6-4dbd-a3c0-e27192357b58`, SHA-256
`0bc493e9905755c237a03ecd1c014894a093ab7c6ff61a5df7836aa09517e1c5`, includes
before/after full inputs, public client programs, external client manifest/lock,
raw stdout/stderr, full per-side filesystem snapshots, environment, commands,
checks and `reproduce.sh`. No instrumentation. Native parallel.cc is byte-equal
to the Appendix A archive. Archive hash is the required
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`;
pkg-config and runtime both identify 3.0.17. Runtime component linkage is retained
in the environment receipt. No optional component is needed for these zero-rule
transactions. No official test failure is interpreted as a pass.

`check.py` checks all seven cases, phase returns, initialization diagnostics and
exact failure-tree contents. Healthy rows independently validate their own record
path, length, offset, MD5 and distinct transaction identity before comparing full
HTTP prefixes and full AZ bytes. Only generated boundaries and time labels are
normalized; transaction IDs remain distinct. Fault controls reject wrong hashes,
length/content changes and swapped path identity; an exact normalization known
answer and independent standard MD5 known answer run on every invocation. This is
a finite author receipt checker, not a random generator or official-suite adapter.

## Reproduction and checks

The artifact's standalone script preserves the external client manifest/lock and
runs from /workspace without fetching dependencies. Core commands:

```sh
c++ -std=c++17 -Wall -Wextra -Werror verification/audit-index-init/reference.cc $(pkg-config --cflags --libs modsecurity) -o /tmp/t2818-reference
# External path-dependency client: see preserved manifest/lock and reproduce.sh.
cargo build --manifest-path /tmp/t2818-client/Cargo.toml --locked --offline
python3 verification/audit-index-init/run.py /tmp/t2818-after /tmp/t2818-reference /tmp/t2818-client/target/debug/audit-init-pair
python3 verification/audit-index-init/check.py /tmp/t2818-after
```

Checks on the source checkpoint, inherited Cargo configuration, rustc/cargo
1.100.1, Linux GNU (no RUSTFLAGS override, no target deletion):

- Clean locked affected build: `cargo build -p modsec --lib --locked --offline`,
  passed in `create_container(clean=true)` with no preheating/shared sccache. Base
  was the exact initial SHA; only the two changed source/test files were copied;
  their SHA-256 matched the tested checkout. Initial offline attempt lacked the
  registry index; transferring only the existing registry cache fixed that
  environmental failure. Final raw build artifact:
  `0a3bb08d-9ef7-43af-b149-3fe673d30050`. No dependency updates.
- `cargo test -p modsec --test audit_harness concurrent:: --locked --offline`:
  18 passed (57 unrelated filtered), intended module ran.
- `cargo test -p modsec --lib concurrent_audit --locked --offline`: 4 passed;
  subsequent complete `cargo test -p modsec --lib --locked --offline`: 329 passed.
- `cargo test -p modsec --test audit_harness --locked --offline`: 75 passed,
  none ignored/filtered. New permanent matrix regression covers four additional
  failures, retained typed causes, repeat logging, no writes and original bytes.
  Existing missing-parent retry, opt-in/authorization, Off/RelevantOnly, modes,
  secondary routing, clone/thread identity, index failure and serializer tests pass.
- `cargo run -p modsec --example three_transactions --locked --offline`: expected
  GET Continue / POST 403 / GET Continue. An initial attempt used nonexistent
  example name `minimal`; corrected command passed, no engine failure hidden.
- `cargo test -p modsec --doc concurrent_audit --locked --offline`: targeted
  executable authorization example passed (1 test).
- `cargo +nightly fmt --all -- --check`: passed; rustfmt
  1.12.0-nightly (2026-12-11). Standalone client also separately checked.
- `cargo clippy -p modsec --all-targets --locked --offline -- -D warnings`: passed;
  Clippy 0.1.100. Build-script provenance messages are existing cargo warnings,
  not Rust/Clippy lint failures.
- Python collector/checker syntax compilation and known-answer/fault controls pass.
  No workspace test duplication, coverage or random/official-suite claim.

## Section 6.2 direct and indirect dependency inventory

No direct, transitive, build, dev or native dependency is added, removed or upgraded.
All Cargo manifests and Cargo.lock are byte-unchanged from main. New production
uses are existing safe std filesystem/I/O/path and Arc retention. Existing runtime
logos/peg, sha1/md-5, pcre2, json-event-parser, roxmltree, nix and tz-rs and build
cc remain locked and unmodified. No new version-age/license/source/vulnerability
admission event occurs. Verification-only C++ uses the existing pristine native
library; Python uses only its standard library. Production does not depend on the
reference implementation or verification code.

## Section 6.4 direct and indirect affected-object inventory

Direct: `concurrent_audit::authorized_path`, `RuleSet::with_configured_audit`,
`RuleSet::configured_audit_diagnostics`, `ConfiguredAuditDiagnostic` fields and its
Display/Error implementations. All are safe Rust. No project-written unsafe fn,
unsafe block or unsafe impl is new, modified or reached via a changed unsafe
contract. Struct auto Send/Sync remains derived from PathBuf, &'static str and
Arc<io::Error>; no manual trait implementation or caller safety obligation exists.

Indirect: ConcurrentAuditStore construction/drop, append_file and DirBuilder /
OpenOptions failure paths, RuleSet clone/drop and Transaction::process_logging's
existing absent-writer branch. These retain safe owned File/Arc/Mutex lifetimes;
no FFI, raw pointers or threading/ownership contract change. The healthy writer,
clock projection, Serial serializer and MD5/index paths are unchanged. Native
reference linkage is verification-only. Existing project unsafe PCRE2,
libinjection, XML and Geo wrappers are not modified or newly invoked by these
changes; no operator or transformation is invoked by the finite zero-rule probes.
No affected project §6.4 object is identified; this author inventory is not an
independent Safety conclusion or UB-freedom proof.

## Exclusions and open Gap

No claim covers runtime filesystem write-failure parity (native diagnostic-only
versus Rust typed/sticky errors), existing regular-file StorageDir itself,
inaccessible path inspection, external mutation, multiprocess/index locking,
rotation/recovery/durability, repeated native logging, other serializers/parts,
intervened/failed inspection or whole-engine compatibility. Existing root-file
behavior is not changed. T-2817 owns serialization. The structured parent Gap stays
Open pending independent re-verification and remaining scopes. No self-closure.
