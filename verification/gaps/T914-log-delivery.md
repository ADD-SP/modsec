# T914 host log delivery observation

## Scope and native evidence

This bounded check uses synthetic `REQUEST_METHOD` rules, phase 1 only, on the unmodified v3.0.17 public API. It makes no full serializer or general compatibility claim. The complete reproducible client, five rule fixtures, raw outputs, environment record, and SHA-256 are preserved in artifact `daeee7e7-936b-43af-a389-c95230f4ebc8`; the plain-text report is artifact `04bdde3e-0437-4665-b9d6-e6115474648c` (agent-2164, measured 2026-12-15). The fixture source captures separately `ModSecurity::setServerLogCb` callback records, `Transaction::m_rulesMessages`, and `Transaction::intervention`; it verifies transaction pointer identity and does not construct callbacks from intervention logs. Build and runtime are v3.0.17 and source/header comparison is byte-identical to the published archive. Only synthetic in-memory public API transactions were used; no sockets, network, or live destinations.

Native findings (POST /apple, then a fresh GET /apple on each ruleset):

| Fixture | Host callback | Retained IDs | Intervention |
| --- | --- | --- | --- |
| pass/log ID 91401 | 91401 | 91401 | absent; 200 |
| deny/log ID 91402, status 409 | none | 91402 | present; disruptive status 409; log present |
| pass/log IDs 91403, 91404 then deny/log 91405 status 409 | 91403, 91404 | 91403, 91404, 91405 | present; disruptive status 409; log present |
| pass/nolog ID 91407 | none | none | absent; 200 |
| deny/nolog ID 91408 status 409 | none | none | present; disruptive status 409; log present |

Each fresh GET control had zero callbacks, zero retained messages, no intervention, status 200. `processConnection`, `processURI`, and `processRequestHeaders` returned 1; `processLogging` returned 1 and added no callbacks or retained records. In the multiple-warning fixture, the fourth rule after the denial (ID 91406) does not appear. These data establish distinct channels: disruptive denial's log is available through `intervention`, not `setServerLogCb`; host callback count cannot be derived from retained message count. In particular, retaining deny/log ID 91402 does not imply host callback delivery.

## Rust mapping and regressions

`cargo test -p modsec --test observer_tx_assignment --locked host_log_delivery_is_correlated_and_nolog_is_not_delivered` and `... host_log_delivery_does_not_require_retained_message` cover public `Observer` behavior. Rust mapping asserts `pass,log` warning plus retained record, status-409 `deny,log` retained record and outcome with no warning event, and `nolog`/fresh miss without warning. A logged `SecAction` without a retained `msg` is a Rust negative control: it produces neither retained record nor mapped callback; native evidence does not claim no-record callback behavior. Existing message callback tests continue checking its retained-record semantics. In this bounded mapping, warning events always point to retained records; the measured distinction is that a deny/log retained record does not produce a `setServerLogCb` warning. No no-retained-message delivery behavior is claimed. The disruptive outcome remains represented by the existing transaction result and retained-message path.

This is self-contained evidence of bounded native observations and the corresponding Rust regression; it is not an independent verification of Rust and does not close any general compatibility gap. No typed callback error is invented: `Observer` hooks are synchronous and infallible by established API convention; panics are contained during unwind, and borrowed event data is valid for the callback only.

## Limits

No full callback serializer comparison, arbitrary sink, I/O, audit-log behavior, redirect path (#505), cross-phase or chain claim is made. The native report itself records the published source checksum, runtime version, compile/run command and limitations; use the referenced artifacts for exact commands/raw output. No production dependency or unsafe/FFI change is part of this work.
