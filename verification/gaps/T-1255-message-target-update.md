# T-1255 — message-selected additive target (Phase 1)

## Scope and status

The Rust loader now accepts `SecRuleUpdateTargetByMsg` with a nonempty single- or double-quoted literal message and one additive positive `REQUEST_HEADERS:<name>` target. Matching is exact and case-sensitive. Existing request-variable rules retain their original targets; the new candidate is appended. Other target forms and matching non-request-variable rules return structured load errors. No target removal or rule disabling is implemented by this increment.

## Evidence

Rust regression: `cargo test -p modsec --test target_update --locked` on the task revision. The new regression uses two rules with the same message and one different-message control. It verifies a later-added fruit header and the original target both match, while a different-message rule does not match the added field. Selection order chooses the first matching rule.

Native v3.0.17 is installed (`pkg-config --modversion modsecurity` reports `3.0.17`; shared library `/usr/local/lib/libmodsecurity.so.3.0.17`). Native behavior was not independently exercised in this author turn; paired behavioral conclusions remain open. Source inspection: `src/rules_exceptions.cc::loadUpdateTargetByMsg` stores message/variable pairs and `src/rule_with_operator.cc::getVariablesExceptions` applies exact message selection. This is source evidence, not a paired runtime result.

Reproduction: run `cargo test -p modsec --test target_update --locked`. Native runtime pairing must use the same synthetic rules/headers against installed v3.0.17 before claiming compatibility.
