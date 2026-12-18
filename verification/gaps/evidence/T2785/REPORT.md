# T-2785 ordinary action slice

## Design, baseline and root cause

Base da3a5173b552570f4a17e6f3c827643c5d0917cb. T2774 discovery:
b93c1fa7de77ba30d866b6e4c1e9f2d18b7d0bd6, PR1332; authorized checkout read at
f5e83cbf9e7936bcec9abb09949c43e4496ad29c. Baseline rejects ordinary allow and
executable block defaults. ACT-001 distinguishes absent disruption from block.

Production c3d0a71e3d85b38738275eea1f0a6b737b9853e0:
private typed allow scope lives in transaction-owned state, never shared rules.
An enabled matched action suppresses subsequent rules in the same phase.
Bare allow persists until logging; request allow through request body;
phase allow expires at the next invocation. Logging resumes.
DetectionOnly ignores disruptive allow; Off does not evaluate.
Non-disruptive actions, message delivery, phases and controls retain existing
paths. Last ordinary disruptive action wins in SecAction; SecRule allow clears
competing explicit deny/redirect/pass. Continuations reject disruptive allow.
Invalid parameters return typed Syntax LoadError. No new public API/dependency.

Default block is not itself disruptive. It can coexist with deny/pass;
block-only defaults still reject. Explicit block consumes the real phase
default; a match without it does not imply deny. Standalone deny/status/block
compile through the existing intervention path, making original controls real.

## Reproduction and measured results

Offline ordinary non-sensitive fixtures only. No traffic, external targets,
hooks, file actions, secrets or instrumentation. Native client copied unchanged
from authorized T2774 public API client. Each .conf is raw source, .frame exact
transaction input, .native unnormalized output including in-memory logs.
Random transaction tokens remain in raw debug; comparison does not consume or
normalize debug. Original rule texts and original predicates retained, but the
transaction is deliberately GET /path1?key=value, no headers/body, loopback.
This is NOT a complete official assertion run.

Commands from repository root:

    g++ -std=c++17 -Wall -Wextra -Werror verification/gaps/evidence/T2785/native.cpp -o /tmp/t2785-native $(pkg-config --cflags --libs modsecurity)
    python3 verification/gaps/evidence/T2785/probe.py
    cargo run -p modsec --example action_flow_probe --locked -- verification/gaps/evidence/T2785/*.conf > verification/gaps/evidence/T2785/rust.stdout
    python3 verification/gaps/evidence/T2785/compare.py
    cargo test -p modsec --test default_action_groups executable_block_allow --locked

38 pairs measured: 36 equal loading/phase-intervention/message phase/ID/text/data
projections; two held missing ctl On/Off controls. Includes four original accepted
rule texts, block-only rejection, request/phase/bare allow, case boundary,
malformed parameters, modes, mixed actions, SecAction defaults, ACT-001
operators with/without block, and following rules. Original allow yields no
denial / phase3 500 / phase3 500; original block#2 yields phase1 400.
Seven permanent grouped tests include fresh transaction isolation.
Comparator wrong-message and wrong-load negative controls passed.
It is not a general official assertion adapter.

## Held scope

OPEN pending independent current-head verification; no closure/full parity claim.
HELD: unchanged original transaction/complete assertions (debug predicate and
parser-error regex included); error/audit delivery and disruptive classification;
body-enabled phase4 variants; all-phase/chain/multiMatch/extension combinations;
default allow, action-update allow, multi-disruptive defaults; ctl On/Off;
random/CRS/official completeness and coverage percentages.
Original predicates are retained, not edited/waived. Rust example does not feed
intervention status back into response inputs; no compared fixture depends on
response status. Native connection/URI returns retained but not equated to Rust.

## §6.2 dependencies and complete §6.4 affected inventory

Cargo.lock unchanged; no direct/transitive/build/dev version admission.
Pristine installed libmodsecurity is verification-only, not linked by production.
Environment records allowlisted versions/build flags/archive hashes only.

Direct affected project-authored Rust unsafe fn/method, safe-internal-unsafe,
unsafe impl, FFI wrapper/contract: NONE. New enum/state/parsing are safe.
Indirect inventory: existing regex compile/match wrappers, XML document/selector
wrappers, detector is_sqli/is_xss, process CPU clock and their Send/Sync/resource
contracts unchanged. New flow suppresses safe evaluator calls; it changes no
bytes/lifetimes/ownership passed into wrappers and adds no reachable unsafe
invariant. RuleSet remains immutable; state remains transaction-owned.
Native evidence client uses public C++ ModSecurity/RulesSet/Transaction/debug
callback interfaces, RAII and explicit intervention free, no Rust FFI.
No changed production unsafe object identified. This is a scope assessment,
not independent Safety evidence/proof; route Safety if review identifies one.
No exhaustive live advisory claim; no dependency added or upgraded.

## Separate engineering checks

At 7141a6c22ae1e3f219b564deb880d02144273cc8, background job
job-0000000000004809:
- cargo test --workspace --locked: PASS, 37 result blocks, raw log artifact
  eba5beee-2014-403b-a328-605d76414c4e.
- cargo +nightly fmt --all -- --check: PASS (empty log).
- cargo run -p modsec --example three_transactions --locked: PASS;
  artifact dc7bd0bf-3449-4403-8f45-d55c174a6d92.
- cargo clippy -p modsec --all-targets --locked -- -D warnings:
  initially failed single_element_loop in new test only, artifact
  4999901f-2574-42e2-9b68-f72cd49a53d6.
  Fixed without assertion removal at 1c2c2abef7c1c6e4aa0285fa8020294e160b44c4;
  affected all-target Clippy then PASS. Focused 7 tests and nightly fmt rechecked.

Clean container (clean=true, preheated_from=null, no shared sccache):
cargo build -p modsec --lib --locked PASS, 33.53s. Exact source patch against
base has SHA256 433c2b6abf68c32bc8839e34e9d8ff3eaf6ef1318015f0f69b0d06a4024b437e,
identical staged clean-container diff to 7141a6c2. No production changes since.
Raw artifact 23f2fc5d-6057-4aaf-ba33-cd3b153b2c40.
An earlier clean all-target build exceeded the 120-second container command
limit and its container was released; not passed. Narrow clean lib build
replaced that attempt; all targets separately compiled by workspace tests and
Clippy. Inherited Cargo flags retained throughout; no target deletion.
Coverage percentages not measured. Source/archive comparison in pristine-check.txt.

## Current-main reconciliation and repeated checks

Merged main `bee571d986e1784751c9578ff6589fa0de8c2e88` into the implementation
at `ccf2e41cee3fe65e29c1afda1289a77bcad971b0`. Manual conflicts were confined
to ACT-001 and the two REG-ACTION gap records; both discovery and implementation
evidence were retained. No manual production conflict resolution was needed.
The affected inventory above is relative to this merged main baseline: upstream
configured-audit changes are not new action changes or independent Safety evidence.

On that exact merged revision, job `job-0000000000004820` completed with all
six command exit codes zero, inherited flags and locked dependencies:

| Check | Command / result | Raw artifact |
| --- | --- | --- |
| Regression | `cargo test --workspace --locked`: 2450 passed, 15 ignored, 38 result blocks | `a012ecf5-c37d-427c-9362-31816e30abfe` |
| Format | `cargo +nightly fmt --all -- --check`: PASS | `6208b024-59d0-4873-824b-23e15c5fde81` |
| Lint | `cargo clippy -p modsec --all-targets --locked -- -D warnings`: PASS | `cab0fa64-4c00-48d5-88d2-fcad9fb818f8` |
| §2.1 | `cargo run -p modsec --example three_transactions --locked`: PASS | `a7cfc8f8-f78b-415f-be28-1fab24c40037` |
| Ordinary probe | `cargo run -p modsec --example action_flow_probe --locked -- verification/gaps/evidence/T2785/*.conf`: PASS; output byte-identical to retained rust.stdout | `10592b17-8b0c-4204-b866-f3d5d324e3e8` |
| Comparison | `python3 verification/gaps/evidence/T2785/compare.py`: PASS; same 36 equal / 2 held, negative controls passed | `d6e54f12-0feb-4f87-9d78-85f73e5abba1` |

Also rebuilt that exact revision in a fresh `clean=true`, `preheated_from=null`
container with no shared sccache: `cargo build -p modsec --lib --locked` PASS
in 41.82s. Full raw log: `d42a4eca-3877-4f67-8170-e405547953c0`.
These repeat checks supersede earlier revision checks where applicable; they do
not expand the measured semantic projection or lift any HELD scope above.
