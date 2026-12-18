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
