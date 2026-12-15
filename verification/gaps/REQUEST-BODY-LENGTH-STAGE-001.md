# REQUEST-BODY-LENGTH-STAGE-001

- Category: phase-dependent variable observation; status: bounded, regression-covered.
- Scope: ordinary `text/plain` body length through the native v3.0.17 public C++ API and Rust public transaction API. This concerns rule-visible publication, not the raw caller-owned body getter.
- Reproduction artifacts: `verification/gaps/evidence/request-body-length-controls/` contains the exact C++ probe, rule files, invocation script, measured output and setup notes. The probe used fresh transactions for every rule/input pair. Environment: `pkg-config --modversion modsecurity` = `3.0.17`; source checksum recorded in `output.txt`; synthetic localhost transactions only.
- Corrected native result: a phase-1 `REQUEST_BODY_LENGTH @eq 0` rule denies at the phase-1 intervention checkpoint for omitted, explicitly empty, `pear`, and `quince` inputs—including `pear` preattached after phase 1 in the driver. It is not a phase-1 `Continue`/no-match control. Phase-2-only `@eq 0` denies omitted and explicitly empty; phase-2-only `@eq 4` denies `pear` and not `quince`; phase-2 `@streq ""` matches none. Phase return codes are independently shown in the raw output.
- The distinction is phase visibility: rule evaluation in phase 1 sees length zero even when the host later attaches body bytes, while phase 2 sees the delivered bytes. Empty versus omitted is separately tested in phase 2 using fresh phase-2-only rule sets. These observations supersede the earlier interpretation that phase-1 zero did not match preattached bytes, and the earlier claim that phase-1 intervention preempted the empty/omitted phase-2 controls.
- Rust regressions: `request_body_length_is_zero_in_phase_one_and_matches_body_in_phase_two` asserts phase-1 zero denial with host-preattached `pear`, then separately asserts phase-2 length-four denial. Existing `compiled_body_selectors_match_only_in_body_phase_and_are_transaction_local` retains independent phase-2 empty and omitted zero matches.
- Bounded limitation: only the listed body values, ordinary text/plain, selected phases and public transaction methods were measured; no claims about other policies, media types or configurations.

## Superseding PR #379 description (entire prior description superseded)

This section is the authoritative, tracked replacement for the entire original PR description. The original description is retained in GitHub history, but must not be relied on for scope or results: **its statement “No engine behavior changed” is false**, as are its claims about phase-1 denial and phase-2 empty/omitted evidence.

### Scope and implementation

PR #379 records native ModSecurity v3.0.17 public-API evidence and adds a bounded Rust regression plus phase-specific rule-visible publication for `REQUEST_BODY_LENGTH`. The engine now exposes exact zero to phase-1 rules even when the host has already attached body bytes; body-phase rules observe the delivered body length. This is an engine behavior change, not merely documentation. It does not change the raw caller-owned body getter, body parsing policies, media types, or other variable lifetimes.

### Measured behavior

The committed native probe, exact standalone rule files, invocation, environment/version, and raw output are in `verification/gaps/evidence/request-body-length-controls/`. It uses fresh synthetic localhost transactions against pkg-config ModSecurity 3.0.17 and reports phase return values and intervention checkpoints separately.

- Phase 1, `REQUEST_BODY_LENGTH @eq 0`: denies omitted, explicitly empty, `pear`, and `quince`; with `pear` attached after phase 1, phase 1 still sees zero.
- Phase 1, `@eq 4`: does not deny these inputs (including preattached `pear`); it is the deliberate nonzero control.
- Separate phase-2-only controls: `@eq 0` denies omitted and explicitly empty, but not `pear` or `quince`; `@eq 4` denies `pear`, but not the other three; `@streq ""` matches none.
- Thus zero and absent are not inferred to be identical globally: the measurements establish the listed operator/rule outcomes at each tested stage. Explicit empty and omitted phase-2 cases are independently measured and are not preempted by phase 1.

### Rust regressions and verification

`request_body_length_is_zero_in_phase_one_and_matches_body_in_phase_two` asserts phase-1 `@eq 0` denial for host-preattached `pear`, plus a separate phase-2 `@eq 4` denial for `pear`. `request_body_length_phase_one_does_not_publish_preattached_body_length` separately verifies the phase-1 `@eq 4` non-match. `compiled_body_selectors_match_only_in_body_phase_and_are_transaction_local` continues to cover explicit-empty and omitted phase-2 zero cases and transaction isolation. Native evidence reproduction: `bash verification/gaps/evidence/request-body-length-controls/run.sh`. Rust checks on the published implementation: `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, and `cargo +nightly fmt --all -- --check` (see the PR thread for exact-head results).

### Limits

This evidence is bounded to listed body values, ordinary `text/plain`, selected phase controls, and the tested public transaction methods. It makes no claim for other body policies, media types, configurations, or phases. This replacement description does not broaden PR scope beyond the recorded evidence and regression.
