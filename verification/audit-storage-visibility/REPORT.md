# Configured audit storage error visibility (T-2867)

## Design and disposition

Baseline `9385a10be2f8fd8e0063cb26f201f387f6025399` includes #1377.
The public #1375 follow-up at `76eb179f4bd72b3ab0df65c68835918d9baace9c`
(artifact `df243170-75a0-475e-972f-9266268f378c`) printed Rust's retained
structured errors but configured no native debug channel. Its silent native
stdout is **not evidence that native encountered no storage failure**.
No error is suppressed and no production writer change is needed on this baseline.

The new finite paired reproduction supplies identical absolute configuration,
recreates the same private tree between sides, and compares the actual native
parser error, phase returns, debug file and retained filesystem results. Rust's
typed API is checked separately from its debug file. This follows §6.1 rather
than deleting Rust error retention to equate unlike output channels.

| Fixture | Native initialization | Each eligible logging call | Debug level 1 | Rust typed view |
| --- | --- | --- | --- | --- |
| Healthy | accepted, no diagnostic | success; secondary index row/record | no storage failure | empty |
| File at StorageDir | accepted, no diagnostic | success; no row/record | one correlated ENOTDIR event | one transaction-local I/O cause |
| File blocking StorageDir parent | accepted with directory-creation diagnostic | success; no row/record | no runtime storage failure | initialization cause; no runtime cause |

For omitted debug destination and explicit level 0, both debug projections emit
no runtime failure text. Level 1 exposes the file-at-StorageDir failure for both
apple and pear. Native embeds the unique ID; Rust's established debug channel
uses distinct observer transaction IDs. Detailed wording and correlation-label
representation are not equated; identity separation and association are checked.
No native server callback message or stderr failure was observed in these cases.
The native parser error is empty for the storage-file case at every level.

The mechanism is consistent with passive reading of unmodified native
`Parallel::init`/`Parallel::write`, `utils::createDir`, and `AuditLog::saveIfRelevant`:
EEXIST is accepted at initialization; ENOTDIR while creating the day directory
is reported through a level-1 debug event. No instrumentation was used.

## Permanent reproduction and evidence

The 9-case matrix is three fixtures × debug omitted/0/1, two inert GET /garden
transactions per engine (18 per engine). Only private ordinary directories and
files are used; fixtures are created before initialization and never mutated
while a writer is live. `run.py` rejects unsuccessful phase returns, wrong init
versus runtime diagnostic placement, lost debug messages, merged transaction
association, changed fixture bytes or unexpected failure index rows. Healthy
controls check two identity-associated secondary rows and two record paths.
It does not compare complete healthy serialized bytes or record digests.
Two intentional missing-log corruptions, one on each side, must be rejected.

Author paired artifact: `8a6e3cb5-7f9f-4399-b433-4878d749337f`, SHA-256
`b99b4cd5261b66356f0ff0c8f64475a3cf236ec828b39396269ed985cc58bcd1`.
Contains config files, stdout/stderr, physical trees/debug files, versions and
inherited build settings. These observations used baseline production code and
the existing public Rust example. They are participating-author evidence, not
independent verification or whole-gap closure. The initial checker incorrectly
required an empty parser error also for the parent-file positive control; that
assertion was corrected to require the observed directory-creation diagnostic,
then all nine cases and both corruption controls passed. No original engine
assertion was relaxed.

Reproduce from a checkout in the supplied reference image:

```sh
mkdir -p /tmp/t2867-replay
c++ -std=c++17 -Wall -Wextra -Werror verification/audit-storage-visibility/reference.cc $(pkg-config --cflags --libs modsecurity) -o /tmp/t2867-replay/native
cargo build -p modsec --example audit_index_init_recheck --locked --offline
python3 verification/audit-storage-visibility/run.py /tmp/t2867-replay/results /tmp/t2867-replay/native target/debug/examples/audit_index_init_recheck
```

Permanent Rust regression in shared `audit_harness::concurrent`:
`configured_storage_file_diagnostics_are_retained_independently_of_debug_level`.
It covers all nine variants, three independent transactions, typed error/source
retention, successful logging, unchanged failure trees and debug correlation.
Existing repeated-call and explicit-sink tests remain unchanged.

## Checks, safety and limitations

Initial affected test command:
`cargo test -p modsec --test audit_harness configured_storage_file_diagnostics --locked --offline`
passed exactly one test (80 filtered). Formatting passed after the addition.
Required clean locked checks are scripted in `check.sh`; exact revision and
results are recorded on the PR separately for build, tests, example, fmt and
Clippy. No dependency, FFI, unsafe, ownership or synchronization change occurs.
Production changes are Rustdoc only. No self-written unsafe object is affected.

This resolves the diagnostic-channel discrepancy by paired exclusion evidence,
not a general claim of storage compatibility. #1377's existing writer behavior
is protected rather than changed. Independent confirmation remains required.
Serial/JSON, permissions, platform variants, partial writes, repeated native
logging side effects, recovery, durability, arbitrary IDs, official suites and
random verification remain outside scope. §2.2 has not been met. This is not
§6.4 safety proof or final coverage evidence; no line-coverage percentage is
claimed. No network, live-tree mutation, hooks, instrumentation or external
traffic was used.
