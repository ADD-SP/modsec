# Omitted request action (T-2815)

Baseline: 44ccd12406e7d321eedbd58e27714ca4a108b81d.
Only local inert form input `a=pear`; no traffic or instrumentation.

Commands:
```sh
g++ -std=c++17 verification/body-defaults/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/body-defaults-native
/tmp/body-defaults-native > verification/body-defaults/native.raw 2> verification/body-defaults/native.stderr
cargo test -p modsec --test request_body_contracts omitted_limit_action --locked -- --nocapture
```
Native program retains full config construction and input. environment.txt records
compiler/runtime versions, official build configuration, and the Appendix A
archive hash. The installed untouched v3.0.17 is the reference.

Native matrix uses identical six-byte form input for omitted/Reject/ProcessPartial,
On/DetectionOnly/Off, total=4 vs no-files=4. It records load, headers, append,
intervention immediately after append and after phase, retained body, and message
count. Native omitted action does not reject total overflow; it discards the
oversized chunk, sets INBOUND_DATA_ERROR, and executes the phase-two flag rule.
Explicit Reject differs only by the On-mode append intervention. Partial retains
a four-byte prefix with append=false. No-files overflow occurs during phase
processing, not append. The error flag is observed by a public rule; the retained
stream and rule messages are public host data. Raw native diagnostics are
retained unchanged; timestamps/IDs are not compared.

Rust regression program is the permanent omitted_limit_action module. Its paired
total-overflow input and action/mode configurations are the same, but uses a
phase marker because direct INBOUND_DATA_ERROR projection is pending #1335 on
this baseline; BodyDecision exposes the flag. Rust attaches the complete borrowed
body rather than calling an append API: append outcomes are intentionally NOT
claimed equivalent. Before this change omitted action resolved to Reject, so
the On/omitted total-overflow phase returned RequestBodyRejected and suppressed
phase rules. After correction it returns Continue, empty inspected bytes, flag
true and one phase marker. Raw successful Rust observations: rust-after.raw.

Design: preserve the third upstream policy state with Unspecified, not an alias
for Reject or Partial. No changes to the two explicit actions. Shared response
enum match in concurrent_audit handles the new variant defensively; response
loading still defaults to ProcessPartial and cannot load Unspecified.

Coordination: #1331 owns scalar projection/readback (agent-6649 confirmed no policy
edits); #1335 owns explicit submit API (agent-6666 confirmed no default edits).
Its submit intervention predicate must become explicit Reject, not !partial,
before combining with this new default. Modes T-2803 owns effective-mode work.
These are concrete integration boundaries, not completion claims.

Limitations/open gaps: explicit append integration pending #1335; no-files
processor error details and full scalar values not reconciled; Off append still
enforces total limit natively but existing Rust policy disables it. Transaction
ctl mode transitions are not changed. No broad processor or log equivalence
claim. See REQUEST-BODY-OMITTED-ACTION-001; do not self-close.

Dependency inventory (§6.2): Cargo manifests and Cargo.lock unchanged; no added,
upgraded or removed direct/transitive/build/dev dependencies. Existing optional
native surfaces are unchanged: PCRE2 via pcre2, vendored libinjection C, GeoIP
shim (build configuration unchanged). No new admission/version/license issue.

Safety inventory (§6.4): no direct unsafe fn/block/impl added or modified.
Indirect: allowing phase-two evaluation after omitted-action overflow can reach
crate::detector::detect_sqli, crate::detector::detect_xss and
crate::geo::GeoDatabase::lookup (including its raw-slice conversion), and the
existing GeoDatabase Send/Sync/drop lifetime guarantees if configured.
Regex uses the third-party safe pcre2 API; no project unsafe wrapper there.
XML projection and other body processors remain gated off by the size error.
Ordinary native wrappers' signatures/contracts/ownership and dependency versions
are unchanged; dedicated independent Safety evidence is requested, not claimed
by these functional tests. No public unsafe functions exist in the edited path.

## Baseline and corrected public Rust replay

`rust.rs` is a temporary public-API observation program, not a production tool or
compatibility oracle. It repeats the three modes × three actions × two limits
matrix, reports both phase results, BodyDecision and message count, and uses only
`a=pear` plus the form content type. Its unconditional phase marker differs from
the native flag rule deliberately: scalar projection is outside this correction.
No assertion or observation equates complete-body attachment to native append.

Replay in a disposable checkout at either SHA from `rust-before.version` or
`rust-fixed.version` (the source program must be retained across checkout):
```sh
cp /path/to/retained/rust.rs crates/modsec/examples/body_defaults_probe.rs
git rev-parse HEAD
cargo run -p modsec --example body_defaults_probe --locked
```
Files `rust-before.{version,raw,stderr}` and `rust-fixed.{version,raw,stderr}`
preserve exact revisions and unnormalized output. Both commands exited zero.
The only changed observation among 18 inputs is On / omitted / total: baseline
403 and zero phase messages becomes Continue and one message. Explicit values,
DetectionOnly, Off and no-files observations are unchanged. This confirms the
minimal original difference directly rather than inferring it from source.
Existing Off total-retention and explicit append/phase differences remain open;
this replay does not claim they are resolved. Raw regression output is separately
retained in `rust-after.raw`.

## Integration after #1335

Merged main cc97d6ab82c8134017e0fa09f2a665bfe899afbe (including #1335,
#1331 and Modes). The only merge conflict was the shared request-body test
module list; all modules were preserved. The actual submission predicate used
!ProcessPartial, which would incorrectly give Unspecified an immediate 403.
It now requires explicit Reject. No duplicate Reject handling was introduced.

Permanent submitted_omission_preserves_append_and_phase_distinctions regression
covers three modes × three actions × empty/exact/oversized inert chunks:
append bool, immediate intervention, retained bytes, no rules before phase,
optional phase continuation, size-error projection and phase suppression in Off.
The native matrix already records this identical oversized input and all modes;
its sources/inputs/expectations are unchanged. Existing native raw results remain
the reference. Existing explicit Reject regressions remain selected in the full
request_body_contracts target. Complete-body Off retention, processor-specific
no-files detail and broad phase/log equivalence are still not newly corrected.
