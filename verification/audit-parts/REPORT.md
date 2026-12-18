# T-2817 Native part selection increment

## Baseline, design, scope

Actual fetched main and assigned branch initially matched
`be2847dcc4b1294b7461e124f4f28122ef41f6be`. #1346 already contains the H fix and
preserved original AHZ counterexamples; this task does not duplicate or close it.
At that main, recommended ABIJDEFHZ still fails `UnsupportedSection(D)`.
Unmodified v3.0.17 emits empty framed D/G/I/J/K sections (source TODOs), rather
than rejecting them or supplying documented hypothetical content. The Native
Serial renderer now admits them and inserts the unconditional post-F separator
at its actual position. Existing A/Z mandatory selection, canonical order, H
retention and body octets remain unchanged. Legacy text/JSON admission is unchanged.
No concurrent destination initialization/error policy change: T-2818 owns that.
Only its last unit regression changes from unsupported G to missing F facts,
since Native G is now a supported empty section. No assertion was silently removed.

## Public paired observations

`reference.cc` calls only pristine v3.0.17 public APIs on in-memory synthetic
zero-rule GET /garden transactions; `audit_parts_garden` uses Rust public APIs
with identical configuration/connection/request/response facts and identity.
No network, hooks, credentials, production paths, instrumentation or official
input/source edits. Native version/runtime, archive hash and build environment
are in environment.txt/native.stderr. Native phase returns are 1; Rust reports
actual Continue results. Native connection/URI have no separate Rust execution
phase equivalent. Eight cases cover AHZ, each new placeholder, recommended
ABIJDEFHZ and reverse-order full parts. Raw full records are native.txt/rust.txt.
`compare.py` compares every byte after normalizing only A's clock/offset; fixed
boundary and explicit identity remain unchanged. Its known-answer and changed-H
fault controls are finite local checker self-tests, not a random platform.

Commands (from repository root, inherited Cargo settings):

```sh
c++ -std=c++17 -Wall -Wextra -Werror verification/audit-parts/reference.cc $(pkg-config --cflags --libs modsecurity) -o /tmp/audit-parts-reference
/tmp/audit-parts-reference > verification/audit-parts/native.txt 2> verification/audit-parts/native.stderr
cargo run -p modsec --example audit_parts_garden --locked --offline > verification/audit-parts/rust.txt
python3 verification/audit-parts/compare.py
```

The first scratch native flag encoding incorrectly used zero-based letter bits;
header inspection caught it before use and both raw files were regenerated with
native's actual constants (A=2, B=4, ..., K=2048, Z=4096). No result from that
attempt is claimed. An initial new persisted-body regression used a nonexistent
builder method; corrected to with_request_body and rerun. Existing unsupported-G
regressions were updated explicitly to reflect newly supported Native behavior;
legacy unsupported-section/error assertions remain in place.

## Permanent regressions and limitations

Shared audit_harness::serial_parts tests assert exact placeholder bytes, canonical
order, recommended configuration bytes and unchanged legacy errors. Existing H
and body/framing/error tests remain. concurrent::configured_recommended_and_placeholder_parts_have_byte_exact_readback
asserts private-file bytes, non-UTF-8/NUL request body preservation, index length,
ordered empty sections, and no duplicate write on repeated process_logging.

This finite observation adds no complete compatibility claim. Configured Serial
or JSON writers, failed/intervened transactions, incomplete host facts, alternate
protocol selection, complex message explanations, cross-process writers and
replay semantics remain held. The parent Gap remains open for independent
reverification and remaining scopes. Original counterexamples/artifacts remain
preserved in verification/audit-storage-residuals/T2795.md.

## Section 6.2 dependency inventory

No Cargo manifest, lockfile, direct/transitive/build/dev dependency or native
library changes. No new dependency admission or upgrade. Existing dependency
versions/provenance and FFI requirements remain unchanged.

## Section 6.4 affected inventory

Direct production objects: Transaction::serialize_audit_serial and private
Transaction::serialize_audit_text_with_native_f_protocol. Both are safe Rust,
using existing Vec/borrowed slice operations. No unsafe function/block/impl added
or modified; public contracts, lifetimes and automatic Send/Sync derivation are
unchanged. concurrent_audit.rs diff is unit-test-only.

Indirect paths assessed: Transaction::audit_sections/finalized_audit_record;
ConcurrentAuditStore::persist and existing safe file/index sinks reuse the new
record; H's audit_h_text and header-order/body-retention helpers are unchanged.
No evaluator, operator or transformation semantics, FFI invocation/input or wrapper
ownership/lifetime contract changes. PCRE2, libinjection and XML wrappers remain
unmodified and no new path into them is introduced. Native client is verification
only. This author impact assessment is not an independent Safety conclusion.

Checks are tracked separately in the PR; evidence applies only to its stated
revision/configuration. No workspace-wide test repetition is claimed or needed
for this bounded serializer-only change. No coverage percentage is claimed.

## Current-main reconciliation after merger feedback

Integrated actual fetched main `e0035e6de513a1bda8e0ce8feb2b445b5e95dea2`
(previous integrated main `7c9afeb7a35839980eb7bf6f834360c0078a5de4`).
The merge was clean. `git diff 7c9afeb7..e0035e6 --stat` contains only the
CRS source-reader verification profile/docs/tests and its new Gap (five files).
`git diff 7c9afeb7..e0035e6 -- crates/modsec/src/lib.rs
crates/modsec/src/concurrent_audit.rs
verification/gaps/AUDIT-CONFIGURED-RUNTIME-RESIDUALS-001.md` is empty.
The serializer, concurrent regression and audit Gap trees on current main are
identical to the previously integrated base; main has not introduced a competing
serializer revision or deleted this branch's Gap entry. A direct comparison
between main and this branch displays this task's intended not-yet-merged delta,
not subsequent main edits. The helper-contract, placeholder and separator
changes are that delta. Main therefore neither supersedes nor conflicts with
selected empty placeholder serialization. Both existing main behavior and this
branch's regression assertions are retained without reconciliation edits.

The merge changes no production/test code or audit evidence relative to prior
reviewed head `162f5467d95179322731eeeec6fdece9dfbfb188`. Prior clean-container
locked compilation remains equivalent for the affected source and dependency
configuration. Fresh exact-head affected tests, build, formatting, Clippy,
section-2.1 example and finite public-API paired evidence are tracked separately
in PR discussion. The dependency/unsafe inventories above remain unchanged.
No Gap is closed and no independent review/Safety conclusion is self-issued.
