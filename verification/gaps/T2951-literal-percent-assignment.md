# T-2951 ordinary assignment percent handling

- ID: `SEM-SETVAR-LITERAL-PERCENT-001`
- Category/status: semantic difference / fixed in PR #1427; independent native confirmation pending.
- Scope: ordinary `setvar` right-hand-side retained expansion only. Does not address unknown-variable assignment compile-time behavior or IP projection.
- Discovery: public finding ordinal 3, #1407 comment 7840154526; original record/addendum artifact `a4a73a40-4fd9-4653-b0ff-61f6418077c6`, archive `5d926295-e131-4ebb-8a55-d4505fc2248e`; reported fixed-main SHA `8dc3adb58cf80f21294495814787e83016c6e4a9`.
- Reproduced on task base `34a57e6dab24774e7535c28f57eaeeb60e622827`; implementation commits `39002b3e5b5e8342802baa1f8af3b3f9ee72a263` and `951c0a45c6342019498e5e00274eabed18065367`.

## Minimized case / regression

`SecRule REQUEST_METHOD "@streq POST" "id:294202,phase:1,pass,nolog,setvar:TX.payload=100% literal"` followed by a rule matching `TX:payload` against `100% literal`.

Permanent end-to-end regression: `crates/modsec/tests/target_update_group/literal_percent_assignment.rs::ordinary_assignment_keeps_literal_percent_and_runtime_macros_expand` (selected by existing `target_update` integration target). It asserts literal `%` survives assignment/readback and logdata while `%{REQUEST_METHOD}` still expands at runtime. Unit regression covers literal assignment expansion.

## Root cause and fix

Assignment RHS incorrectly used retained-runtime text parsing, which rejects a bare `%` as malformed runtime macro syntax. Added assignment-specific expansion where non-`%{...}` percent bytes remain literal, while braced runtime tokens still expand. Other retained strings retain their original strict parsing/error behavior. No parser-wide rewrite or `compile.rs` change.

## Paired evidence / status

The reported public observations are recorded in the cited addendum/archive. This revision's Rust regression verifies the reduced case; native v3.0.17 pairing is not claimed here. Existing negative test comparison against native remains outstanding. Clean locked workspace test is queued as job `job-0000000000005118` for SHA `951c0a45c6342019498e5e00274eabed18065367`.

Reproduction command: `cargo test --workspace --locked` (clean container, task revision). Findings remain open pending native paired checks and final verification; this record is not a compatibility closure.
