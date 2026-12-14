# MATCHED-VAR-TARGET-001: Subsequent MATCHED_VAR target differs from v3.0.17

- Category: semantic difference
- Status: open; Rust implements a real single-value MATCHED_VAR target from retained successful match context. This intentionally differs from the bounded v3.0.17 reference result below; lifecycle behavior outside the measured positive-value examples remains unverified.
- Scope: one ordinary phase-1, unchained source rule targeting `REQUEST_HEADERS:X-Fruit`, then one ordinary phase-1 `MATCHED_VAR` target, with benign `X-Fruit: pear`. Does not establish absence, empty, multiple-candidate, update, phase-retention, or cross-transaction semantics.
- Discovery SHA: `4695215caae6fabe34993119af138ef222ff4b3d`
- Expected/reference: unmodified installed ModSecurity v3.0.17; direct source-header control matches, while the subsequent `MATCHED_VAR` target does not trigger.
- Rust implementation: the evaluator retains the actual transformed candidate from a successful prior rule in transaction state and resolves `MATCHED_VAR` as a subsequent target, including empty candidates and phase changes. Regression tests cover absence, intervening nonmatches, and fresh-transaction isolation. The ordinary pear positive case therefore differs from the retained v3.0.17 result; these implementation tests are not compatibility claims.
- Reference evidence: PR #183 comments #7713695950 and #7714213813, plus committed files `verification/gaps/matched-var-reference/probe.cpp`, `RAW-OBSERVATIONS.txt`, and `OUTCOMES.txt`. The reported scratch commit `127d49897c1889701db5d79fb231ec0b9dad2243` is not present in this checkout's Git object database; this branch independently retains the literal harness and its output instead. The harness directly re-runs the benign pear/apple controls against installed, unmodified ModSecurity v3.0.17 via public `ModSecurity`, `RulesSet` and `Transaction` APIs. The exact compile/run command and raw output are retained beside the source. This does not establish absence, empty, multiple-candidate, update, phase-retention, or cross-transaction semantics.
- Source-level lifecycle (unmodified `/opt/modsecurity-3.0.17`): the successful-match path calls `updateMatchedVars` (`src/rule_with_operator.cc`, around lines 82–89 and 305), which writes MATCHED_VAR and MATCHED_VARS transaction variables. `RulesSet::evaluate` evaluates a complete top-level rule with `rule->evaluate(t)` and immediately calls `cleanMatchedVars(t)` (`src/rules_set.cc`, around lines 223–224); that unsets all four matched-variable collections (lines 112–118). Thus a separate next rule, including a later phase, cannot inherit that value. Chain children are evaluated recursively within the top-level rule before the cleanup, explaining why a child can observe its parent's match. This is execution lifetime, not a grammar restriction: the selector resolves the variable in the current evaluation, and top-level cleanup bounds how long a prior result is available. The retained native ordinary-rule probe observes no intervention for pear, while the native chain probe observes child status 452 for pear (and negative apple controls); see `matched-var-reference/CHAIN-OBSERVATIONS.txt`. These concrete observations support, but do not extend beyond, the source-level reset point.

```apache
# direct control
SecRuleEngine On
SecRule REQUEST_HEADERS:X-Fruit "@streq pear" "id:101,phase:1,deny,status:451"

# subsequent target
SecRuleEngine On
SecRule REQUEST_HEADERS:X-Fruit "@streq pear" "id:201,phase:1,pass,nolog"
SecRule MATCHED_VAR "@streq pear" "id:202,phase:1,deny,status:451"
```

Observed in v3.0.17: both rulesets load (one and two rules); direct control with pear => intervention/status 451, apple => no intervention; subsequent-target ruleset with pear and apple => no intervention. This evidence is only for the concrete positive-value cases, not a general claim about lifecycle behavior. No behavior is silently claimed compatible. Keep Rust lifecycle tests as implementation evidence, but treat their retention expectations as unverified against the reference.
