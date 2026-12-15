# NAMED-PHASE-ALIASES-001

- Category: compatibility difference / bounded behavior
- Status: implemented aliases; remaining native default-action behavior documented, not claimed as compatible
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

Separate native `SecDefaultAction` probes covered the listed name case variants,
numeric 0–5, numeric 6, unknown name, and the two uppercase underscore names.
Accepted values loaded, but a rule without its own `phase` action logged at
request headers for all accepted default-action values. The probe therefore
does not establish that the `SecDefaultAction` phase selects rule scheduling;
the values did not produce the requested distinct timing observations. No
native parity claim is made for Rust default-phase selection. Preserve the
raw output as evidence; do not infer default-action semantics from SecAction
or from the explicitly phased SecRule results.

The Rust implementation maps the three supported names through the same typed
`Phase::parse` path used for phase resolution and default-action interpretation.
Rust integration tests assert REQUEST timing at request body, RESPONSE timing
at eligible response-body processing, numeric RESPONSE equivalence, inherited
default behavior, and the preserved public `DefaultAction` struct-literal
shape. Unsupported underscore aliases and unknown names are rejected by the
parser tests. Numeric phase 0 was not broadened by this change.

Remaining limitation: native `SecDefaultAction` selection/timing parity is
unresolved by these probes. Other known gaps remain separately indexed in this
directory; this entry and its tests do not establish broad phase compatibility.
