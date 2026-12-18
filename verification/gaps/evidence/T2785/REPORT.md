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
