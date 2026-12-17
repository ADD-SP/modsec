# Ordinary cross-channel diagnostic chronology (T-2554)

## Reproduce

Offline, unmodified public ModSecurity 3.0.17 APIs and the public Rust Observer:

```sh
python3 verification/diagnostic-chronology/run.py
python3 verification/diagnostic-chronology/compare.py
cargo test -p modsec --test message_logging --locked diagnostic_chronology
```

`run.py` creates a private temporary directory, uses only the fixed `garden.debug`
filename there, and deletes its own directory on exit. All rules/requests are
ordinary synthetic garden labels in memory. No external traffic, real data,
native edits, instrumentation, hooks or special policies. Versions and release
archive hash are allowlisted in `evidence/versions.txt`; inherited Cargo settings
are unchanged. C++ compilation: `g++ -std=c++17 -Wall -Wextra -Werror` plus
`pkg-config --cflags --libs modsecurity`; reduced case adds `-DREDUCED`.

## Observation and reduced counterexample (§5.5)

Public report: #1225 comment 7820074512. Fresh reproduction base:
`a22b9436d463fe9cc5e6675b9a810b471bf0cc52`. No prior artifacts were used.
Both clients load the same complete rules (`garden.conf`, or `reduced.conf`),
then independently run GET/POST/GET at `/garden`. The C++ literal additionally
configures the fixed private destination and level 9; Rust uses the corresponding
post-load `RuleProcessing` Observer threshold with no file destination.

The native log callback reads **only that private diagnostic file** at callback
entry. A second read follows the header-phase return. It emits only newly seen
lines, making delivery relative to the existing native diagnostics observable
without instrumentation or assuming a retained message is a callback. Diagnostic
file reads do not trigger engine calls. `at_log` and `at_finish` are observation
boundaries, not invented native event types.

The two-rule minimum is one configured-removed iris followed by one active fern
pass/log rule. On GET the native debug skip and evaluation are already visible
when the fern callback runs. Baseline Rust delivers fern first, then replays skip
and evaluation after the evaluator returns. The normal case adds a trailing
removed lily to distinguish before/after positions. All raw output is retained;
`normalized.json` contains semantic tuple sequences preserving cross-channel
order and transaction ordinal while excluding nondeterministic native prefixes.

`rust-before*.raw` was freshly generated on the base in an isolated container,
with only the public client and constant fixtures added (not engine changes):
`cargo run -p modsec --locked --example diagnostic_chronology [-- --reduced]`.
The first client version stopped after headers; the current client additionally
prints four later phase results. This does not change the measured header
chronology. After repair, both fixtures agree on skip/evaluation/delivery order;
all five current-client phase calls continue and retention is unchanged.

## Repair, permanent coverage, and limits

`RuleDebugTrace` now dispatches at its existing evaluator boundaries, sharing the
same writer as phase diagnostics. Removed rules remain non-executable. Matching,
actions, retention and actual delivery are not replayed. The first diagnostic
write failure is retained for the phase caller; evaluation is not retried.
Callback unwinds remain contained. Existing debug-only order is unchanged.

The typed `message_logging::diagnostic_chronology` module checks phases 1–5,
ID/tag/message removal, four thresholds, log/nolog, GET/POST/GET isolation,
continuation, callback/retention identity and no duplicate finalization effects.
Response-body evaluation is explicitly enabled in that Rust matrix. Existing
#1225 tests remain intact (all-removed, empty/off, repeated calls, malformed input,
callback unwinds and connection-order controls). Native pairing here is narrower:
header-phase garden tag removal only, not runtime pairing of that entire matrix.

This is not full native level-9 diagnostic parity: value/operator details,
chains, control/multimatch/custom-action diagnostics, connection-phase evaluation,
native repeated-evaluation semantics and mixed runtime skip/marker behavior
remain outside scope. Retention summaries still describe retained messages at
phase end; they are not actual delivery events. This author comparison does not
replace independent review or integration confirmation.

§6.4 direct/indirect inventory: no affected unsafe object identified. Changes
are safe diagnostic dispatch/metadata, with unchanged FFI arguments, ownership,
lifetimes, invariants, generic bounds, dependencies and unsafe contracts.
