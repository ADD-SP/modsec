# NAMED-PHASE-ALIASES-001

- Category: compatibility difference / bounded behavior
- Status: named aliases implemented; implicit rule scheduling corrected to measured native behavior
- Scope: named `REQUEST`, `RESPONSE`, and `LOGGING` phase spellings in the tested rule/action parsing paths.
- Found at: `273f3d4918206754e091ef70acaabd571b4470c9`
- Evidence: `verification/probes/named_phase_native.cpp` and `verification/probes/named_phase_native.raw`; Rust regression coverage in `crates/modsec/tests/default_action_crs.rs`.

Unmodified local libmodsecurity v3.0.17 public-API probes used ordinary logged
fruit-label rules and retained `Transaction::m_rulesMessages` counts at each
actual stage. The tested uppercase/lowercase `REQUEST` cases first logged at
request-body, matching numeric phase 2; tested `RESPONSE` first logged at
response-body, matching numeric 4; tested `LOGGING` first logged at logging,
matching numeric 5. Numeric phases 1–5 each loaded and appeared at their
respective measured slots; numeric 6 was rejected. `SecRule phase:0` loaded but
produced no message during the measured stage calls. A separate `SecAction`
matrix also loaded `phase:0`; that action first logged at request headers.
Numeric 6 was rejected for both tested SecRule and SecAction forms. The two tested uppercase spellings
`REQUEST_BODY` and `RESPONSE_BODY` were rejected. Unknown `bogus` was rejected.
These are only the tested forms and scenarios, not general alias compatibility.

Separate native `SecDefaultAction` probes covered tested name case variants,
numeric 0–5, numeric 6, unknown name, and the two uppercase underscore names.
Accepted values loaded, and a rule with no own `phase` action but inherited
`pass,log,msg` produced its first message at request headers for all accepted
default-action values. This establishes the measured scheduling boundary for
that implicit-rule scenario; it does not imply that a rule explicitly assigned
to another phase should be scheduled at headers. Preserve the raw output as
evidence; do not infer default-action semantics from SecAction.

The Rust implementation maps the three supported names through the same typed
`Phase::parse` path used for phase resolution and default-action interpretation.
Rust integration tests assert REQUEST at request body and explicit named and
numeric RESPONSE rules at eligible response-body processing, with each
inheriting the phase-4 default. An implicit rule inherits its named RESPONSE
default's message/logging actions but is first observed at request headers,
matching the separate native default-action probe. A regression also keeps
phase-default selection distinct from scheduling: explicit rules in phase 2
use that phase's defaults, while omitted rule phases do not get scheduled in
the latest declared phase. Unsupported underscore aliases and unknown names
are rejected by parser tests. Numeric phase 0 was not broadened.

Remaining limitation: native selection behavior for other rule shapes and
default-action side effects beyond the tested logged message is not established
here. Other known gaps remain separately indexed in this directory; this entry
and its tests do not establish broad phase compatibility.
