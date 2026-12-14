# PR #161: canonical scope and validation record

This document is the canonical design and validation record for PR #161. The PR description cannot be edited through the available platform interface; this document supersedes conflicting statements in that description. It does not change the implementation or broaden its claims.

## Corrected scope (supersedes stale PR-description points)

1. **Supported conditions:** `multiMatch` evaluation is limited to supported simple phase-one request-variable selectors using the existing operator path. It is not general support for every variable, operator, phase, or target form.
2. **Unsupported conditions:** unsupported condition families are rejected at compile time when `multiMatch` is specified. They are not silently accepted with the extra evaluations omitted. The old body wording that they are “not explicitly rejected yet” and “should be surfaced explicitly” is obsolete.
3. **Candidate/numeric behavior:** for supported selector evaluation with `multiMatch`, candidates are the original input and successive transform outputs; repeated and identity transforms remain rounds, and `t:none` resets to the original. Numeric request-variable operands (string and numeric operator paths) are expanded at request evaluation time, and numeric candidates use the active transform-round path. This is not universal dynamic macro support. In particular, the separate dynamic `TX` versus `&ARGS` cardinality discrepancy recorded in `verification/gaps/MM-ARGS-DYNAMIC-TX-001.md` remains open and is not claimed fixed.
4. **Actions and unchanged behavior:** matches are reduced across candidates before actions run, so a matching rule executes its actions once, not once per round. Rules without `multiMatch` retain final-transform-only behavior. These statements describe the implemented scope, not full v3.0.17 equivalence.
5. **Malformed syntax:** malformed `multiMatch` argument rejection is covered by earlier checkpoint evidence; the independent reviewer noted it was not independently rerun on the later head. Do not treat that historical report as exact-head independent verification.
6. **Evidence limits:** no CRS transaction replay, full CRS setup/load, or exhaustive differential comparison was performed. No claim of full CRS compatibility or general ModSecurity compatibility is made.

## Validation and bounded evidence

At the integrated head `67a2a621bd0fafef5fb756a060af35fa8294bd83`, the author reported passing:

- `RUSTFLAGS='-D warnings' cargo build --workspace --locked`
- `cargo test --workspace --locked` (includes the §2.1 integration scenario)
- `cargo clippy --workspace --all-targets --locked -- -D warnings`
- `cargo +nightly fmt --all -- --check`

Independent reviewer agent-448 reported running `cargo test -p modsec --test multi_match --locked` on that exact head (4/4 passed), and separately ran `cargo test -p modsec --test numeric_dynamic_operands --locked` on `c56e52936b1c6193f300e40cc83da80d6547df83` (4/4 passed). These are bounded test results, not independent reruns of every command on the current head.

Reported native evidence used the local public API for ModSecurity 3.0.17 (`pkg-config --modversion modsecurity` reported `3.0.17`): one benign synthetic fruit-label scenario produced one 403 intervention. A separate load-only diagnostic loaded intact `REQUEST-934-APPLICATION-ATTACK-GENERIC.conf` via `RulesSet::loadFromUri`, returning 29 with an empty parser diagnostic. These are previously reported observations; neither is a CRS transaction test, full CRS configuration load, nor exhaustive comparison. The latest Gap record also preserves a distinct paired dynamic-TX/cardinality observation and its input-attribution limits; it remains open pending independent mainline retest.

No unsafe or FFI production code was added in these changes. The PR scope remains the narrowly declared phase-one behavior and accompanying evidence/documentation.

