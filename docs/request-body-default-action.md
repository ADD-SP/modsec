# Omitted request body limit action

An omitted `SecRequestBodyLimitAction` is reported as
`BodyLimitAction::Unspecified`, not `Reject`. With engine On, a body over
`SecRequestBodyLimit` therefore records a size error without a 403 body-limit
intervention. The inspected prefix is empty (unlike explicit `ProcessPartial`);
body-phase rules can still run. Explicit `Reject` and `ProcessPartial` retain
their existing behavior. The action value is distinct from body limit defaults.

This correction covers the complete borrowed-body phase API and the single-chunk
`submit_request_body` API. On total-limit overflow, submission with an omitted
action discards the chunk, returns append success and requests no intervention.
Explicit Reject alone requests 403 in On mode; ProcessPartial retains the prefix
and returns append failure without intervention. Submission executes no rules;
the host can elect to continue to phase two even after a Reject intervention.
Append results remain distinct from complete-body phase outcomes.
Engine Off, transaction-local mode changes, processor error detail and request
scalar projection are not newly reconciled here. See the evidence and remaining
gaps in `verification/body-defaults/README.md`.
