# T-2882 argument-name round repair

## Scope and design

Baseline: `960803a7f41c46230d80b8ed88a07e58c821bc21`; production/test checkpoint:
`812b2aad292fc66d8e73ea2cc03c311281ad1856`. The first remaining confirmed root
is T2794-NAME-MULTIMATCH-001: unchanged adjacent transformations incorrectly
create another successful operator/action round for argument-name subjects.
Reuse the existing method/header gate for all three argument-name families,
including selected spellings; state stays local to one physical occurrence.
No count, ArgsSelected ordering, or value/JSON replay code is changed.

## Paired evidence

Artifact `4dd5a3d1-42bf-4936-a7a9-c9e040032ccf`, SHA256
`247463bf8c9ef5d2781d0b004d387ff2553f24dc36863f19bb4af4967adeaa84`, contains
actual before/after stdout/stderr, full generated rule inputs, transaction inputs,
exits, manifests and commands (binary paths are reproducible via the script).
Pristine local v3.0.17 public API only; no upstream source edits/instrumentation.
Original four public name reductions differ in three cases before, all agree after.
Expanded 21 pairs improve 9/21 to 21/21 with no equal-case regression. These are
author self-tests, not independent confirmation or Gap closure.

Every pair runs two transactions on one immutable ruleset through five phases.
We compare the complete ordered ordinary callback stream and retained messages,
including TX count, MATCHED_VAR, MATCHED_VAR_NAME, phase outcomes/intervention,
and empty second-transaction state. Inputs cover each name family, raw/lowercase
unchanged, changed uppercase input, uppercase then lowercase return, duplicate
physical occurrences, no arguments, nonmatching subjects and negation. Tests
assert callback/retained snapshots, no state leak, and unknown-transform rejection.
Native stdout snapshots are permanent; neither inputs nor native expectations
were altered to make Rust pass. Native stderr records runtime version.

```sh
CARGO_NET_OFFLINE=true OUT=/tmp/name-rounds-replay bash verification/argument-name-rounds/reproduce.sh
python3 verification/argument-name-rounds/test_replay.py
CARGO_NET_OFFLINE=true cargo test -p modsec --test request_fields argument_name_rounds --locked
# Original public reductions:
CARGO_NET_OFFLINE=true OUT=/tmp/original-name-replay bash verification/appended-args-semantics/t2787-followup/reproduce.sh
```

Versions: rustc 1.100.1 (20ddd0171 2026-11-25), cargo 1.100.1, nightly rustfmt
1.12.0 (cb1dc3302d 2026-12-11), Debian c++ 14.2.0, pkg-config modsecurity 3.0.17.
Archive SHA256 is the mission's `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
Inherited Cargo flags; locked offline builds; local isolated synthetic data only.
The temporary runner has known-answer and fault controls for changed/missing
output, rejected loads, incomplete stages and nonzero process exits. Two tests
actually pass. Baseline differing pairs also exercise its difference detection.
The native client uses `RuleMessageLogProperty`; Rust uses `on_log_delivery`.

## Limits and engineering scope

Original T2782 argument-value/JSON multiMatch delivery remains OPEN, as do broader
chains, unions, target updates/removals and selected-name traversal compatibility.
The three-family fix is a round gate, not an argument ordering rewrite. Existing
count fixes #1386/#1389 and ordinary selected ordering are explicitly excluded.
No new API, unsafe code, dependencies or lockfile changes; §6.2 new-version age
review is not applicable. The changed safe evaluator calls existing transforms
and operators with unchanged ownership/bytes; skipping an unchanged round adds
no new FFI preconditions. Indirect regex/transformation safety scope must still
be independently assessed against the final head under §6.4.

Targeted check: 2 tests passed on source later committed as `812b2aad...`; normal,
boundary and error coverage above. Build, broad regression, Clippy and formatting
results are recorded separately in the PR/check evidence. No coverage threshold
or final-acceptance/§2.2 completion is claimed.
