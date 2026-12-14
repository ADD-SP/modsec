# TARGET-UPDATE-FORWARD-001: positive target update before rule definition

- Category: semantic difference; status: fixed locally, independent re-verification pending.
- Discovery: `17d4745a774f0241b798beb587005b8ee8c227f5`, public issue #140 comment 7710918533.
- Scope: positive `SecRuleUpdateTargetById` additions to supported request-variable rules, with the directive before its target rule. Negative/exclusion targets remain unsupported.

## Reproduction and paired observation

Run with the official v3.0.17 local fixture checker and with Rust's public API (`Engine.load`):

```apache
SecRuleEngine On
SecRuleUpdateTargetById 19404 "ARGS:fruit"
SecRule ARGS:color "@streq blue" "id:19404,phase:1,deny,status:403"
```

Original Rust behavior at the discovery revision: load rejected at directive line 2 as `unknown rule id 19404`; therefore no transaction could execute. Official v3.0.17 command `modsec-rules-check /tmp/fw.conf` (fixture above, source `/opt/modsecurity-3.0.17`, command `modsec-rules-check /tmp/fw.conf`) reported `Loaded 1 rules`, `Test ok`, exit 0. Reversed-order positive control also loaded one rule and passed. A missing-ID control (directive id 19406, only defined rule id 19407) likewise reported `Loaded 1 rules`, `Test ok`, exit 0: that checker/load result does not imply an ID-existence check or rejection. Native source confirms parser calls `RulesExceptions::loadUpdateTargetById` without looking up a rule (`src/parser/seclang-parser.yy`, `CONFIG_SEC_RULE_UPDATE_TARGET_BY_ID`); the method stores `(id, variable)` unconditionally (`src/rules_exceptions.cc`); `RuleWithOperator::getVariablesExceptions` applies entries only when `m_ruleId == id` (`src/rule_with_operator.cc`). Thus an unmatched ID is accepted but has no effective target application.

Minimal Rust regression: same fixture with `Engine.load`, then one transaction containing `Argument { name: b"fruit", value: b"blue" }`. Before fix: load error above. After fix, `process_request_headers()` returns `Outcome::Deny { status: 403, rule_id: 19404 }`. The existing after-definition fixture remains passing and returns the same denial.

## Cause and fix

`crates/modsec/src/compile.rs::compile` originally resolved directives immediately as statements were visited, so forward references failed although the official parser stores target-update configuration independent of current rule definitions and applies it during effective target construction. Compilation now collects target-update statements and processes them after rule definitions, retaining directive order and original line numbers for validation errors. It reuses the existing target parsing, validation, and mutation path; no evaluator was added.

## Regression and limits

`crates/modsec/tests/target_update.rs::target_update_before_definition_adds_target_to_later_rule` is the synthetic positive forward-reference regression. The existing prior-definition addition, unsupported-family, scalar-selector, negative-target, malformed, and missing-ID tests remain. Full Rust API tests run after checkpoint. This is not evidence for arbitrary target families, negative updates, chains, or broader compatibility. Official comparison is isolated to local synthetic fixtures; no real defensive rules or attack/bypass examples are involved.

## TARGET-UPDATE-UNMATCHED-002: positive update for an undefined ID

- Category: semantic difference; status: fixed locally, independent re-verification pending.
- Discovery: public issues #156 (comment 7711359456, report on `f60f05e7a1398861e263d8ab341e8f49787682a3`) and #140 (comment 7711034633).
- Scope: acceptance and no-op semantics for positive `SecRuleUpdateTargetById` when its numeric ID has no corresponding rule. Negative selectors and other update features remain out of scope.

Original ordinary configuration used for paired comparison:

```apache
SecRuleEngine On
SecRuleUpdateTargetById 20001 "ARGS:fruit"
SecRule ARGS:color "@streq blue" "id:20002,phase:1,deny,status:403"
```

Before fix, Rust `Engine.load` rejected this at line 2 with `unknown rule id 20001`, so the unrelated rule could not run. The unmodified local v3.0.17 executable accepted the exact file: `modsec-rules-check /tmp/unknown-update.conf` printed `Loaded 1 rules. Test ok.` and exited 0. Native implementation stores target updates independently keyed by ID and consults them while resolving a rule's effective targets; no matching ID means no rule is changed.

After fix, Rust accepts the same config, keeps the independent ID 20002 rule effective, and the permanent public-API regression `unmatched_positive_update_is_ineffective_and_other_rules_still_run` verifies that a `blue` `ARGS:color` argument still produces `Deny { status: 403, rule_id: 20002 }`. Permanent controls preserve forward and backward positive additions (the forward fixture in this file and backward fixture in `target_update.rs`), reject malformed/unsupported target syntax even for an unmatched ID, reject negative updates, and preserve source-attributed malformed-file diagnostics. A public file-loader regression verifies unmatched updates load successfully. Thus native acceptance does not weaken syntax checks or silently discard unrelated rules.

Command/evidence: local v3.0.17 `/usr/local/bin/modsec-rules-check /tmp/unknown-update.conf` (exit 0); Rust `cargo test --workspace --locked` (all tests passed after updating the old wrong expectation). Original behavior is recorded above; no traffic or external targets were used. Independent review/reverification remains pending.
