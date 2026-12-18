# T2866: redirect update followed by pass

## Design and provenance

Original report: PR #1374, fixed main `dc536386006fdfc4109e6bc54229b15a894605eb`,
public artifact `895fd834-93c7-4bcb-8390-2251f12d836b`
(SHA-256 `5a6aa68e40a1f04820c563cf2d9b89152eaa325fa7eac2114e0d1ebd6b860ab2`).
Earlier Gap `REG-UPDATE-ACTION-MESSAGE-001` retains its original discovery and evidence.
The original ordinary example is permanently copied unchanged as `cases.json#9`.
Fresh author measurements use initial checkout `9385a10be2f8fd8e0063cb26f201f387f6025399`
and engine fix `90dafad7b9f95872694046e2ab4035daaaf45bb9`.
KAT-only follow-up: `fa796e6c6d5bdc02a81d5fca7e639cf470398406`.

Public native observations confirm an engine difference, not merely incomplete
replay: redirect marks the message disruptive, then pass clears the intervention
but leaves that marker intact. The effective retained message includes declared
setvar effects (`fruit-pear`, `value=pear`); the following rule runs and sees pear.
Only the following ordinary record is delivered to the native server callback.
Reading unmodified `src/actions/disruptive/{redirect,pass}.cc` confirms this;
no instrumentation was used.

Lowering now preserves the historical marker independently of the surviving
intervention. Evaluation applies it only in On mode, retains the effective
expanded message, marks audit facts, and suppresses server callback delivery.
Legacy contexts use `RuleMessageDecision::CanceledRedirect` with no status.
This new public enum variant requires downstream exhaustive matches to be updated.
The new indexed `Transaction::retained_message_is_disruptive` exposes the actual
per-occurrence marker even when audit-only records have no legacy context.
Replay reads that marker instead of inferring classification from payload equality
and callback association. No rule IDs, fixture names or expected text are special-cased.

## Fresh pairs

Command (offline; destinations are inert strings, never followed):

```sh
cargo build -p modsec-reference-regression-replay --locked
python3 verification/modsecurity-regression/paired.py \
  verification/gaps/evidence/T2866/inputs \
  --selection verification/gaps/evidence/T2866/selection.json \
  --rust target/debug/modsec-reference-regression-replay --output /tmp/t2866-pairs
```

Archive `paired-evidence.tar.gz` preserves raw JSONL, manifests, adapter source
snapshots, build/test logs and environment. Before has fresh cases 1–8; after
has all 12 cases. Native runtime is 3.0.17 (`pkg-config` and runtime banner);
official tarball SHA-256 is
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.

| Cases | Coverage | Result after fix |
| --- | --- | --- |
| 1,4,5 | redirect then pass; repeated redirects/pass | Matching interventions, retained payload/order/classification |
| 2 | pass only | Matching ordinary marker and payload |
| 6,7 | DetectionOnly; nonmatch | Matching ordinary/no-source record |
| 8 | nolog,auditlog | Matching retained disruptive marker without legacy message |
| 9 | original fixed-main reproduction | Matching retained payload/order/classification |
| 10,11 | updates after declaration; grouped action list | Matching retained payload/order/classification |
| 12 | explicit empty msg/data error path | Both reject loading; diagnostics need not match |
| 3 | reversed pass then redirect | Interventions match; active redirect retained-message difference remains |

The old report's `/first` and `/last` destinations caused incomplete Rust replay
observations because its parser admits only `/fruit/` destinations. This is an
adapter scope limit, not evidence of engine rejection. New order controls use
`/fruit/pear`, avoiding any admission change. PR #1378 admission work is excluded.
The active redirect residual is separately preserved as
`REG-UPDATE-ACTIVE-REDIRECT-RETAINED-001`; this PR does not claim to fix it.

## Checks (author, not independent)

All use inherited Cargo flags and locked dependencies; no dependencies changed.
Logs in the archive identify exact commands/configuration. Production code is
identical between the engine fix and the KAT follow-up.

- Clean locked build: `cargo build -p modsec -p modsec-reference-regression-replay --locked`,
  clean=true container, no preheating/shared sccache, initial checkout plus exact
  binary Git patch to `90dafad7`; passed. No routine target deletion.
- Normal/boundary/error regressions: `cargo test -p modsec --test target_update
  --test message_logging --test phase1 --locked`: 141 + 295 + 131 passed,
  including both new permanent reproductions, existing invalid-update paths,
  callback records, transaction reuse, and mission §2.1 GET/POST/GET.
- `cargo test -p modsec --lib --locked`: 336 passed.
- `cargo test -p modsec-reference-regression-replay --locked`: 9 passed at KAT follow-up,
  including ordinary/deny/unknown marker KAT and canceled audit-only replay KAT.
- `python3 -m unittest discover -s verification/modsecurity-regression -p 'test_*.py'`:
  57 passed (adapter KAT/regressions).
- `cargo clippy -p modsec -p modsec-reference-regression-replay --all-targets --locked -- -D warnings`:
  passed at engine fix; affected replay crate rechecked after KAT addition.
- `cargo +nightly fmt --all -- --check`: passed, rechecked after KAT addition.
- `cargo llvm-cov -p modsec --test target_update --test message_logging --test phase1
  --locked --summary-only`: passed; affected-suite engine-wide line coverage
  57.33% (regions 56.40%). Not whole-project or final-acceptance coverage;
  unselected modules include XML and numerous unrelated operator paths.

No unsafe blocks/impls/functions, FFI interfaces, dependencies or resource
lifetimes changed. Added marker state, indexed access and control gates use safe
Rust. Existing operator/FFI calls and observer panic boundaries are unchanged;
independent review must assess indirect scope rather than assume a safety proof.

## Limits

Pairs remain partial, not full compatibility: complete audit/error/debug wording,
all metadata, chain interactions, mixed allow scopes, binary redirect expansion,
CRS/official suite completion and randomized integration are not established here.
Server callback suppression is permanently checked through the Rust public Observer
and native raw callback output. No external traffic, hooks, instrumentation,
credentials or external redirect execution. The Gap remains open pending independent
integrated retest; rapid §2.2 transition criteria remain unmet.

## Current-main integration follow-up

Merged main `40020e2d6116b3ef74dfcc33df7f792d57ee235e` into this branch
as `659fafcd8d404040d51172e2bea01b2a454a7774`. The affected engine tests
(target_update, message_logging, phase1) and library tests passed there.
A clean=true container locked affected build passed; raw build log is artifact
`3429c774-9cc9-454f-81b5-a98221c716c3`. Inherited Cargo settings were preserved.

Integration exposed an obsolete replay KAT expectation: main's session support
now accepts unbound session setvar. Commit
`d0cd4a1dfe6ad270103085311b5825dc4a20d608` changes only the fixture to an
unbound resource expirevar, preserving typed State-error and later-phase-skip
assertions. The original failure and preceding successful affected checks remain
in artifact `d71797e9-537b-4ed8-925b-8210a2918385` (job 4977).
No production change followed the clean build.

At d0cd4a1d, job `job-0000000000004981` passed each separate step:
- Tests: `cargo test -p modsec-reference-regression-replay --locked`.
- Integrated regressions, including §2.1: `cargo test --workspace --locked`.
- Clippy: `cargo clippy -p modsec -p modsec-reference-regression-replay --all-targets --locked -- -D warnings`.
- Format: `cargo +nightly fmt --all -- --check`.

Raw logs: artifact `d8385179-b181-4c66-88a8-e1063f1415f0`.
These author checks do not replace exact-head independent reassessment or the
pending integrated native differential retest. Both documented Gaps remain open.

## Second baseline refresh

Merged requested main `4e0e1dbd0e5932818f38956d6496db51ea15131a` cleanly
as `1baa89d33d8d1cab8cfdc903c0ef221cf280c42e`; no additional production edits.
At that revision, inherited Cargo configuration and locked dependencies:

- Clean affected build (`cargo build -p modsec -p modsec-reference-regression-replay --locked`): PASS, clean=true container without preheat/shared sccache, exact binary source patch; log `7b61c2d8-b09f-44c1-8448-8d43681ebb59`.
- Affected tests (`cargo test -p modsec --test target_update --test message_logging --test phase1 --test request_body_contracts --locked`): PASS; log `fc8af8b3-d4a5-4fb3-8ea1-f60769432fd6`.
- Replay tests (`cargo test -p modsec-reference-regression-replay --locked`): PASS; log `39f13a1c-9aa8-43cf-9162-ef9e75649ff4`.
- Integrated regressions (`cargo test --workspace --locked`, including §2.1): PASS; log `a4071e71-60e6-4a3a-a1fc-9bbdb7c723bf`.
- Clippy (`cargo clippy -p modsec -p modsec-reference-regression-replay --all-targets --locked -- -D warnings`): PASS; log `3af60b78-4739-43de-bbc6-f15ffd3a2acc`.
- Formatting (`cargo +nightly fmt --all -- --check`): PASS; empty log `671b34ee-8138-4c68-9ca6-e2270b9520e3`.

Job `job-0000000000004986` records the final four checks separately. This
follow-up only documents results; earlier paired/coverage claims retain their
original revisions and limits. Both Gaps remain open; exact-head independent
review and safety-impact reassessment are still required.

## Third baseline refresh

Merged requested main `6a80447937418b818a616455c7480b0e03f6a6d8` cleanly
as `d694c4306a18acdbb74337e8b821fd3adb3c275d`; no extra production edits.
At that revision, with inherited Cargo configuration and locked dependencies:

- Clean affected build: `cargo build -p modsec -p modsec-reference-regression-replay --locked` PASS, clean=true container without preheat/shared sccache, exact binary source patch; log `1681e7dd-2b3c-435e-9740-5255488c294d`.
- Affected tests: `cargo test -p modsec --test target_update --test message_logging --test phase1 --test request_fields --test request_count --locked` PASS (141, 295, 131, 171, 206 respectively); log `e0bafbc8-717e-4210-9c1f-bebc89266ae7`. Initial invocation incorrectly named the grouped `arguments` module as a test binary and ran no tests; failure preserved in `6a624632-444c-406d-8dd8-2b7ae72e7394`. Corrected to its actual `request_fields` binary and reran successfully, without code changes.
- Replay tests: `cargo test -p modsec-reference-regression-replay --locked` PASS (10); log `e02696ff-9ada-4181-877b-1861a0fc977b`.
- Integrated regressions: `cargo test --workspace --locked` PASS, including §2.1; log `495c596e-68d5-4aa2-934a-dc1a47199400`.
- Clippy: `cargo clippy -p modsec -p modsec-reference-regression-replay --all-targets --locked -- -D warnings` PASS; log `055fee01-efc2-4b4c-8b7f-c267deffe123`.
- Formatting: `cargo +nightly fmt --all -- --check` PASS; empty log `90907e52-599b-4d5b-a05e-cf023a77e777`.

Job `job-0000000000004993` records the latter four successes separately
despite its combined nonzero result from the incorrect initial test target.
No new native pairs or coverage claim; earlier results keep their original
revision and limitations. Both Gaps remain open. This documentation-only
follow-up does not replace exact-head independent review or safety assessment.
