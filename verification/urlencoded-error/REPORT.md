# T-2814: URLENCODED_ERROR

Participating-author evidence, not independent review or acceptance. Original
Gap `REG-VARIABLE-URLENCODED-ERROR-001` remains **open**. Measured implementation:
`0c8aab1c64c99d29a470a4add6878c1fe5a603d7`, based on
`44ccd12406e7d321eedbd58e27714ca4a108b81d`.

## Selection, design and boundaries

T2791 / #1342 measured seven original native-accepted/Rust-rejected records in
`variable-URLENCODED_ERROR.json`. This is the largest single missing ordinary
variable entry in `REG-ORIGINAL-SLICE-002.json`. Preserve the original evidence
and expectations; no self-closure. AUTH_TYPE, REMOTE_USER, OUTBOUND_DATA_ERROR,
GEO, actions, modes and argument selectors are excluded. Body/argument peers
confirmed the narrow scalar tracking does not overlap their functional work.

Previously compilation lacked admission, and transactions lacked the marker.
Add one monotonic boolean to transaction state, initially false. A no-allocation
byte scanner checks raw argument values once, using the configured separator;
query initialization strips fragments before finding `?`. Form processing at
phase 2 can set the marker. Native extractArguments overwrites its name-decoder
invalid count with its value-decoder count, so malformed names alone do not set
it. Values are still decoded by the unchanged ordinary decoder; no argument
membership, order, content, parser selection or body-policy change.

The scalar, count (one), retained messages, TX assignments and host readback use
one status. Built-in name reservation prevents extension shadowing. Key/pattern
selectors are rejected; recognized invalid scalar selection is syntax rather
than a missing-variable capability. Unrelated missing AUTH_TYPE still yields
Unsupported, while malformed rules yield Syntax. No new public API is needed;
existing readback Rustdoc and English/Chinese user documentation are extended.

A new benign synthetic boundary exposed an initially incorrect assumption:
with body access Off, native still processes form encoding, skips phase-2
rules, and publishes status to later phases. Preserve this actual mismatch in
`before-body-off-fix/` (case 20, measured 4432a29ab89743daab2a489f37aea14992a8cd0d).
Commit 5dd152dc fixes scalar tracking only; ordinary form-argument behavior and
phase-2 rule suppression are unchanged. This case is permanent in minimized.json
and the integration test. Initial self-test fixture also omitted response-body
access, so phase-4 rules did not run; corrected fixture explicitly enables the
body and supplies a MIME header and body. No assertions were removed.

## Actual results and limitations

Clean container `e9038d78-cd6e-40ac-9ba8-d903aba286cd`, clean=true,
preheated_from=null; no shared sccache. Exact revisions imported with Git bundles,
verified with git rev-parse HEAD; scratch target retained between focused edits.

- Seven unchanged original pairs: native 7 original assertions passed; Rust 7
  HELD because the required complete debug stream is not exposed. All seven
  accept loading, complete phases, and agree on interventions, final status and
  ordinary retained messages. Rust explicit HTTP predicates: 7 passed, explicit
  debug predicates: 7 HELD; upstream-default predicates: 21 passed. No original
  assertion was weakened. Other 773 original records are unselected/HELD.
- Twenty synthetic pairs: both sides' explicit assertions passed. Sixteen
  accepted cases agree on phase interventions/status and ordinary retained
  message phase, rule ID and payloads. These expose direct values, macro values,
  TX assignment/readback, count, phase transitions, invalid/short percent
  escapes, valid escapes, malformed names, fragments and body access Off.
  Four invalid scalar selector cases agree on load rejection. Diagnostics are
  retained, not claimed textually identical.
- Native counter, persistent-error behavior and body-access-Off behavior are
  tested through public rule effects, not internal native instrumentation.
  Rust host readback, case-insensitive selection, configured separator and
  transaction isolation have substantive permanent regression assertions.
- No complete debug/error/audit, disruptive-record metadata, unrelated
  collections, separate native connection/URI return-value equivalence or full
  compatibility claim. Rejected/partial body-limit combinations and forced
  processor changes remain outside these measurements; existing contracts are
  unchanged. The Gap is not closed. No random campaign or workspace-wide test
  is represented by these targeted checks.

## Reproduction, versions and evidence

`paired-evidence.tar.gz` SHA-256:
`81c1b0998da5aa7431cb74b03519cb0c6eeb384c9f49b008d461db04744dbf96`.
Archive contains original and minimized inputs, exact frames, raw outputs,
predicate subjects, result records, manifests, source-only clients, all check
logs, versions, and the earlier body-access-Off counterexample. Binaries omitted.
Native v3.0.17 is the unchanged Appendix A installation, runtime whoAmI and ldd
in each manifest, pkg-config 3.0.17. Source archive SHA-256 is
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
Native optional linkage/config macros are retained, including MSC_WITH_CURL;
no external resource or traffic is used. Both clients receive identical inert
local inputs. Native sources/inputs/expectations unchanged; no instrumentation.

Rust 1.100.1, Cargo 1.100.1, nightly rustfmt 1.12.0, Clippy 0.1.100,
GCC 14.2.0, Python 3.13.5; complete versions in checks/versions-current.log.
Manifests retain commands, source hashes, native linkage, Cargo.lock hash and
only allowlisted environment. Native nondeterministic transaction IDs remain
raw; comparison is restricted to explicit public projections, not full logs.

```sh
cargo build -p modsec-reference-regression-replay --locked
printf '["variable-URLENCODED_ERROR.json"]\n' > /tmp/url-status-selection.json
python3 verification/modsecurity-regression/paired.py \
  /opt/modsecurity-3.0.17/test/test-cases/regression \
  --selection /tmp/url-status-selection.json \
  --rust target/debug/modsec-reference-regression-replay --output /tmp/url-original
python3 verification/modsecurity-regression/paired.py verification/urlencoded-error \
  --execute-file minimized.json --rust target/debug/modsec-reference-regression-replay \
  --output /tmp/url-minimized
```

Both commands exit 0; inspect the manifest's holds and comparison scope rather
than interpreting that exit as complete compatibility. Official original
preservation/source hashes are included; synthetic cases never count as originals.

## Separate engineering checks

At 0c8aab1c64c99d29a470a4add6878c1fe5a603d7 unless noted:

| Check | Command | Result |
|---|---|---|
| locked affected build | `cargo build -p modsec --locked` | passed; initial uncached build also retained |
| affected self-tests/regressions | `cargo test -p modsec --lib --test request_body_contracts --test request_fields --locked` | 329 + 59 + 171 passed; 4 new grouped tests actually executed |
| section 2.1 example | `cargo run -p modsec --example three_transactions --locked` | GET Continue / POST 403 / GET Continue at 5dd152dc; later changes only scalar-invalid-target diagnostics, test assertions and Rustdoc |
| formatting | `cargo +nightly fmt --all -- --check` | passed |
| affected all-target lint | `cargo clippy -p modsec --all-targets --locked -- -D warnings` | passed |
| paired client build | `cargo build -p modsec-reference-regression-replay --locked` | passed |
| native client | manifest's g++ command with `-Wall -Wextra -Werror` | passed |
| partial coverage | `cargo llvm-cov -p modsec --lib --test request_body_contracts --locked --summary-only` | d317c4ab: line 67.06%, no excluded files; not final acceptance coverage |

Inherited Cargo settings, including denial of Rust warnings, were preserved.
Coverage is a partial-test measurement across the crate, not a claim of meeting
final six-category thresholds. Tool versions and all raw tables are archived.
Verification tools were unchanged; no new tool decision logic or dependency.

## Section 6.2: complete direct/indirect dependency inventory

Added, removed or upgraded production/runtime, transitive, build and dev
crates: **none**. Cargo.toml and Cargo.lock are byte-identical to base. No new
system linkage. Installed libmodsecurity is verification-only; production does
not link or call it. Existing PCRE2/libinjection/XML/etc. dependencies remain
unchanged; this change does not alter their version, source, license, security
admission, build options or resource/threading contracts.

## Section 6.4: complete direct/indirect affected inventory

New/modified unsafe fn or method: **none**. New/modified safe entry point
containing unsafe: **none**. New/modified unsafe impl, including generic/Send/Sync
impls: **none**. All six changed production modules contain no unsafe blocks.

Safe changes are compile::compile (scalar admission and syntax rejection),
fields::{query_urlencoded_error,urlencoded_error} (bounded byte scans),
state::TransactionState::{default,record_urlencoded_error,urlencoded_error,
expand paths} (boolean/status text), variables::RequestVariables resolution
and RequestVariableContext, evaluate::request_headers (context propagation),
RuleSet::transaction, Transaction::{process_request_body_evaluate,readback}.
No pointer, ABI, ownership, borrowing, destructor, callback, resource-lifetime,
thread transfer/share invariant or FFI precondition changes. No project FFI
wrapper/unsafe object is indirectly modified: existing operator/regex wrappers
already accept arbitrary byte subjects, and passing static `0`/`1` through the
unchanged safe evaluation path adds no requirement or invariant. Existing
clock/identity/native helpers called by transaction setup are unchanged; the
new scan does not change their contracts or ordering relative to host state.
No affected section-6.4 object requiring dedicated Safety/second FFI review is
identified. This inventory is not an unsafe safety proof or waiver.

## Integrated follow-up

See [COMPOSITION.md](COMPOSITION.md) for the integrated revision, new grouped
regression, refreshed paired observations and explicitly preserved baseline
mode-test failures. Its current results supersede historical assertion counts
only for that newer revision.
