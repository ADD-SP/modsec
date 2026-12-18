# SecAction order and host observation reconciliation

Author evidence only; no independent verdict or Gap closure. Base:
`64959e3d4ecbd8db89079f006cc0b59e92613892`. #1400 owns active redirect
message retention (`evaluate.rs`); this change touches only SecAction default
assignment placement in `compile.rs`. No dependency, FFI or unsafe code changes.

## Correction of public #1364 comment 7837487535

The original rules (case 289302), native/Rust raw records and artifact identities
are preserved in `evidence/original*`. The reported native observations contain
stage returns, **not an intervention query**. Native `processRequestHeaders()`
returning 1 means the call succeeded; it does not mean no intervention. With the
unchanged original source, explicit `intervention()` immediately after each
stage returns disruptive 403 at request headers in both fresh transactions,
matching Rust's `Deny { status: 403, rule_id: 289302 }`. Subsequent stages run on
both sides in this deliberately complete schedule, not a host short-circuit.
The native intervention object is initialized to status 200 each time and its
allocated URL/log fields are freed after observation. Destinations remain inert.

`corrected-{native,rust}.txt` retain all stage observations. The matched schedule
uses connection, POST URI/query, ordinary headers/cookie, request headers, form
body append/process, response headers, response body append/process, logging.
Rust URI and header attachment APIs are distinct from native stage return APIs;
numeric stage returns are not compared to Rust outcomes. Native success returns
and interventions are both retained. Original native/Rust harness artifacts
382cdaec-6971-493d-9db9-e73fd62688d9 and bf9b995d-4b61-439c-aa8e-4d46c9abb515
were unavailable through the artifact API, so no claim is made to have audited
those programs. The narrower original recorded output lacks an intervention
query; the new public-API execution resolves that missing observation directly.

## Real missing effective action semantics

A separate ordinary SecAction control exposes a real difference: phase defaults'
TX assignments were appended *after* the effective disruptive action. Early
Deny/Redirect/Allow host returns lost those assignments. Native executes explicit
assignments, then phase-default assignments, before the disruptive action. The
fix inserts default assignments before that final action for SecAction only.
Conditional SecRule lowering is unchanged. The retained pre-fix regression fails
with fruit=apple instead of pear. No ID/input special cases are used.

The fixed matrix covers original/reduced redirect/drop order and inactive
controls, plus deny/drop/redirect/three allow scopes/pass with early and late
phase defaults: 20 rulesets, two fresh transactions each. Native logging-phase
readback and Rust logging-phase readback retain fruit=pear/count=1 after the
action. The permanent Rust regression checks public TX values and host outcomes.
This is bounded evidence, not complete message/logger/audit parity. Default
assignment ordering relative to arbitrary custom runtime actions, conditional
rules' disruptive defaults, and all action-update combinations are excluded.

## Reproduction (offline, locked)

```sh
export CARGO_NET_OFFLINE=true
cargo build -p modsec --example secaction_order --locked
c++ -std=c++17 verification/secaction-order/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/secaction-native
python3 -m unittest discover -s verification/secaction-order -p test_run.py
python3 verification/secaction-order/run.py --native /tmp/secaction-native \
  --rust target/debug/examples/secaction_order --output /tmp/secaction-pairs-new
cargo test -p modsec --test default_action_groups \
  secaction_default_assignments_precede_effective_disruption --locked
```

The receipt asserts explicit intervention presence/status/disruption/destination,
not stage success as a proxy. Known-answer controls distinguish successful stage
calls with/without intervention; malformed, missing and truncated observations
fail closed. Processes use `check=True`; load and version observations are checked.
`evidence/paired-results.json` preserves inputs' names, actual commands, exits and
raw stdout/stderr. Native v3.0.17 is the pristine installed public library; source
archive digest/tool versions are in `environment.txt`. No network, upstream
fixture changes or oracle instrumentation. The C++ probe adds only local
synthetic transactions; it is not linked into production.

Checks are recorded separately on the PR with revision/command/config/outcome.
§2.2 is not met. Gaps remain open pending independent/integrated verification.
