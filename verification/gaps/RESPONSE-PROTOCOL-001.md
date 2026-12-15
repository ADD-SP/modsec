# RESPONSE-PROTOCOL-001

- Category: rule-variable phase visibility discrepancy
- Status: fixed locally; native public-API comparison and independent review pending
- Scope: ordinary `RESPONSE_PROTOCOL` target in evaluator phases 3 and 4; phase 5 remains unverified
- Prior record: T-430 / PR #267 at `0551c69f` measured phase-3 support; source diagnostic is PR comment `7719647368`. The earlier record's phase-3-only suppression was based on that narrow observation, not evidence that phase 4 should hide the already supplied protocol.
- Change: direct ordinary target resolution now remains available from phase 3 onward; before phase 3 it remains suppressed. It uses the existing borrowed protocol value and leaves macro expansion untouched.
- Regression: `crates/modsec/tests/response_protocol_lifetime.rs` uses fruit-free benign synthetic labels and verifies phase-1 non-match, phase-3 status-control continuation, phase-4 match, different protocol non-match, omitted protocol non-match, plus transaction-local borrowed value accessor. Existing phase-3 and macro regressions remain intact.
- Evidence/limits: targeted locked test passed. Native v3.0.17 public lifecycle has not yet been reprobed for phase 4 or phase 5, so this is an implementation hypothesis pending the assigned native observation. No phase-5 support claim is made. Native command/output evidence must be appended before claiming oracle compatibility.
