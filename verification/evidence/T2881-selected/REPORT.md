# T2881 selected combined argument collisions

Author investigation; no independent conclusion or Gap closure. Baseline
`960803a7f41c46230d80b8ed88a07e58c821bc21` contains #1368 (`6a8044793`).
Pristine installed ModSecurity v3.0.17 public API; no upstream changes or
instrumentation, network/target traffic, credentials, or official fixtures.
Allowlisted versions, compiler flags and reference archive checksum: versions.txt.

## Design and measured scope

`ARGS:json.apple`, query `json.apple=quince`, JSON body
`{"apple":"pear","berry":"plum"}`. The native ordinary TX trace is
`/pear:pear/quince:quince`, Rust baseline `/quince:quince/pear:quince`.
Both count two hits. Capture RHS snapshots in Rust incorrectly reuse the first
capture for later physical candidates. Direct singular metadata selects quince
already, independently of TX action traversal. Mixed-case source identity also
incorrectly uses the declared selector spelling in some cases.

The fix retains the physical matched vector and per-hit capture provenance.
Only ordinary literal combined ARGS uses reverse successful-candidate TX replay;
its final capture is the first successful physical snapshot, even without TX
actions. Metadata uses the candidate's physical key. Selection, transformations,
operator execution, query/body storage and public host argument order are not
reordered. Eligibility excludes chain, multiMatch, negation, pattern/bare/union,
updated targets and custom variable/exclusion shapes. No bare/multiMatch work is
redone. Concrete evaluate.rs overlap notification was sent directly to
ArgsRoundsDesign2882 (agent-7030); its response is pending, not a dependency on
unrelated work.

The paired matrix has 108 deterministic cases: query/JSON collisions, duplicate
query values, query-only, body-only, missing and empty fields, repeated equal
values, case spelling, URL-encoded form collisions, non-parsed text control;
ordinary regex, captures, uppercase captures, individual query/body string hits,
phases 1/2/3/5 and capture without TX actions. Baseline: 72/108 exact ordered
callback/retained message, logdata and tag row matches. Fixed source: 108/108.
The native-only snapshot table is asserted by two grouped Rust regressions,
including all 108 snapshots, public TX readback, rejected regex and fresh
transaction isolation. The first test run failed because the test used dot TX
readback syntax; corrected to the actual colon public API and both tests passed.
No failed engine assertion was removed.

`before/` and `after/` preserve raw stdout/stderr and exact semantic rows. Raw
Rust readback is additional evidence, not normalized into native output. Native
integer request-phase success and Rust typed Continue are validated separately.
Both clients also call response headers/body and logging; native later phase
return values are not asserted, so complete phase-outcome parity remains HELD.

## Reproduce

From the repository root at baseline for BEFORE or fixed revision for AFTER:

```sh
g++ -std=c++17 verification/evidence/T2881-selected/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2881-native
cp verification/evidence/T2881-selected/client.rs crates/modsec/examples/t2881_client.rs
CARGO_NET_OFFLINE=true cargo build -p modsec --example t2881_client --locked
python3 verification/evidence/T2881-selected/run.py --self-test
python3 verification/evidence/T2881-selected/run.py after
rm crates/modsec/examples/t2881_client.rs
CARGO_NET_OFFLINE=true cargo test -p modsec --test request_count selected_combined --locked
```

Use a new directory name instead of `after` to avoid replacing the permanent
snapshot table. The runner has actual known-answer, changed-value, rejected-load,
failed-phase and nonzero-client controls. It compares ordered observable rows,
not status-code-only success. Clients are temporary public-API research glue,
not production dependencies or a formal random acceptance tool.

## Limits and §6 scope

No complete JSON grammar claim, malformed/partial JSON, Unicode, depth/size,
duplicate JSON keys, plural metadata generalization, custom operators/variables,
chains, target unions/updates/exclusions, negation, multiMatch, disruptive actions,
audit/persistence, official/CRS campaigns, formal random counts or coverage claim.
§2.2 is NOT met. The stable Gap remains OPEN pending independent confirmation.
No manifest/lockfile/dependency version or feature change; §6.2 admission is N/A.

Changed production objects: private safe
`modsec::evaluate::ordinary_literal_combined_values`, and
`modsec::evaluate::request_headers` (capture snapshot eligibility, matched name,
final capture projection and ordinary TX schedule). All new code uses safe
slices, clones and iterator projections; no new/modified unsafe fn/block/impl,
ABI, ownership, Send/Sync, resource lifetime or pointer invariant.

Per-object indirect inventory: project detector safe wrappers
`modsec::detector::{detect_sqli,detect_xss}`, their unsafe extern declarations
`modsec_detect_sqli`, `modsec_detect_xss`, and `detector_abi.c` bridges have
unchanged operator inputs, invocation order/count, contracts and lifetimes.
Capture snapshots and replay operate after the same operator calls. Dependency
PCRE2 wrappers receive unchanged subjects/configuration/capture bounds; only
owned successful snapshots are projected differently after evaluation.
XML parser, transformations and clock paths have unchanged call inputs and
lifetime/resource assumptions. No project unsafe impl exists. No project-owned
§6.4 object is identified as directly or indirectly affected; independent Safety
must assess this inventory. Ordinary tests are not an unsafe safety proof.
