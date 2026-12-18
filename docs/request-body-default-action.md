# Omitted request body limit action

An omitted `SecRequestBodyLimitAction` is reported as
`BodyLimitAction::Unspecified`, not `Reject`. With engine On, a body over
`SecRequestBodyLimit` therefore records a size error without a 403 body-limit
intervention. The inspected prefix is empty (unlike explicit `ProcessPartial`);
body-phase rules can still run. Explicit `Reject` and `ProcessPartial` retain
their existing behavior. The action value is distinct from body limit defaults.

This correction covers the complete borrowed-body phase API. Explicit append-time
results are a separate host contract; do not infer them from phase outcomes.
Engine Off, transaction-local mode changes, processor error detail and request
scalar projection are not newly reconciled here. See the evidence and remaining
gaps in `verification/body-defaults/README.md`.
