# T-2951 ordinary assignment percent handling

- ID: `SEM-SETVAR-LITERAL-PERCENT-001`
- Category/status: semantic difference / fixed in PR #1427; independent native confirmation pending.
- Scope: ordinary `setvar` right-hand-side retained expansion only. Does not address unknown-variable assignment compile-time behavior or collection readback projection APIs.
- Discovery: public finding ordinal 3, #1407 comment 7840154526; original record/addendum artifact `a4a73a40-4fd9-4653-b0ff-61f6418077c6`, archive `5d926295-e131-4ebb-8a55-d4505fc2248e`; reported fixed-main SHA `8dc3adb58cf80f21294495814787e83016c6e4a9`.
- Reproduced on task base `34a57e6dab24774e7535c28f57eaeeb60e622827`; implementation commits `39002b3e5b5e8342802baa1f8af3b3f9ee72a263` and `951c0a45c6342019498e5e00274eabed18065367`.

## Minimized case / regression

Original public reproducer (ordinal 3): `SecRule REQUEST_METHOD "@streq POST" "id:294202,phase:1,pass,nolog,setvar:IP.payload=100% literal"`, then `SecAction "id:294203,phase:1,pass,log,msg:ordinary,logdata:'left/%{IP.payload}/right'"` and `SecRule IP:payload "@streq 100% literal" "id:294204,phase:1,pass,log,msg:readback"`. Its request is POST /verifier with empty body and response empty, as recorded in the cited archive. Native v3.0.17 accepts (load return 4), completes phases with HTTP 200, logs data `left/100% literal/right`, and emits the readback message. Before the assignment-specific expansion fix, Rust accepted load then terminated during request_headers with typed `InvalidMacro("literal percent is not a runtime-string token")`.

Permanent end-to-end regression: `crates/modsec/tests/target_update_group/literal_percent_assignment.rs::ordinary_assignment_keeps_literal_percent_and_runtime_macros_expand` (selected by existing `target_update` integration target). It includes the exact public IP assignment/logdata/readback rules and checks their observed messages/data, plus a distinct TX runtime-macro assignment control. A temporary reversal to strict retained-text expansion produces the expected red failure at request_headers with the typed error above; restored implementation passes. The focused unit regression covers literal expansion independently.

## Root cause and fix

Assignment RHS incorrectly used retained-runtime text parsing, which rejects a bare `%` as malformed runtime macro syntax. Added assignment-specific expansion where non-`%{...}` percent bytes remain literal, while braced runtime tokens still expand. Other retained strings retain their original strict parsing/error behavior. No parser-wide rewrite or `compile.rs` change.

## Paired evidence / status

The public native observations are from addendum `a4a73a40-4fd9-4653-b0ff-61f6418077c6` and archive `5d926295-e131-4ebb-8a55-d4505fc2248e`; no fresh native replay is claimed. The existing end-to-end red/green evidence is on `01cafd4eca4bcaa995e672561c75b643fd4a83fa`: temporarily routing assignment expansion through strict retained-text parsing makes the public IP-assignment regression fail with typed `InvalidMacro`; the committed implementation passes. Clean-container locked verification on that SHA: focused `cargo test -p modsec --test target_update --locked literal_percent_assignment` (1 passed), full affected target `cargo test -p modsec --test target_update --locked` (155 passed). Earlier exact-lineage checks: `cargo test -p modsec --lib --locked` (348 passed), `cargo test -p modsec --test phase1 --locked` (131 passed), `cargo +nightly fmt --all -- --check`, and `cargo clippy -p modsec --locked -- -D warnings` passed. This task did not rerun the public native case or establish native behavior for old negative tests; both remain outstanding. No production unsafe/dependency changes.

Reproduction command: `cargo test -p modsec --test target_update --locked literal_percent_assignment` (clean container; assigned revision). The finding remains open pending independent native paired checks, legacy negative-case comparison, and review; this record is not a compatibility closure. The prior broad workspace command/job is not represented as a pass.
