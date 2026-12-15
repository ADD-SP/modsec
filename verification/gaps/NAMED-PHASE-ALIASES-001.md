# NAMED-PHASE-ALIASES-001

- Category: compatibility difference / bounded behavior
- Status: named aliases implemented; bounded implicit and explicit default-phase scheduling regression-tested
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

An additional public-API probe tests actual explicit rule phases paired with
same-phase defaults for REQUEST/1, RESPONSE/4, and LOGGING/5. In each case the
rule message first appears at the matching stage (request body, response body,
or logging). Because the rule's explicit phase itself explains its timing and
the defaults use indistinguishable metadata, these matching pairs do not
establish which native phase-scoped default slot was selected. The implicit-
rule matrix above independently shows the message at request headers even
with a RESPONSE default, but likewise does not establish which slot was
selected. Native SecDefaultAction slot selection is therefore not established
by these probes, for either explicit matching-phase pairs or the tested
implicit-rule timing case. These observations are limited to measured timing
and do not establish behavior for untested rule shapes.

The Rust implementation maps the three supported names through the same typed
`Phase::parse` path used for phase resolution and default-action interpretation.
Rust integration tests cover an implicit rule using the latest declared
RESPONSE default at request headers and explicit named/numeric RESPONSE rules
at eligible response-body processing. Contrasting defaults make inherited
metadata observable and assert both explicit rules get the matching phase-4
default. Another regression retains phase-2 explicit-default behavior and
shows that an omitted rule phase is not scheduled at the latest declared
phase. Unsupported underscore aliases and unknown names are rejected by
parser tests. Numeric phase 0 was not broadened.

Remaining measured difference: Rust rejects numeric phase `0`, while the native
v3.0.17 parser accepts it in the tested `SecRule`, `SecAction`, and
`SecDefaultAction` forms. The `SecRule` probe loaded but logged no message in the
sampled stages; the `SecAction` probe loaded and logged at request headers. This
change does not broaden Rust's phase-0 behavior or claim parity.

Remaining limitation: the implicit-rule probe establishes the first logged
message boundary for tested defaults, but does not identify phase-default
selection via contrasting native default metadata. Native phase-default
selection for other rule shapes and default-action side effects beyond the
tested logged message is not established here. Other known gaps remain
separately indexed in this directory; this entry and its tests do not establish
broad phase compatibility.
