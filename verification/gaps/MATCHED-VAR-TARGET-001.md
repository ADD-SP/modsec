# MATCHED-VAR-TARGET-001: Subsequent MATCHED_VAR target differs from v3.0.17

- Category: semantic difference
- Status: open; Rust follows the measured no-match behavior for the ordinary target case; broader lifecycle behavior and the target's intended selector semantics remain unverified against the reference
- Scope: one ordinary phase-1, unchained source rule targeting `REQUEST_HEADERS:X-Fruit`, then one ordinary phase-1 `MATCHED_VAR` target, with benign `X-Fruit: pear`. Does not establish absence, empty, multiple-candidate, update, phase-retention, or cross-transaction semantics.
- Discovery SHA: `4695215caae6fabe34993119af138ef222ff4b3d`
- Expected/reference: unmodified installed ModSecurity v3.0.17; direct source-header control matches, while the subsequent `MATCHED_VAR` target does not trigger.
- Rust before fix: the equivalent two-rule `MATCHED_VAR` case triggered the later rule. Rust now leaves `MATCHED_VAR` unresolved as a rule target, while retaining its separate action-macro context behavior. The lifecycle regressions assert observable deny-versus-continue outcomes for absence, intervening nonmatches, phase changes, empty values, and transaction isolation. These lock down the current Rust behavior; except for the retained pear/apple reference case, they are not reference compatibility claims.
- Reference evidence: PR #183 comments #7713695950 and #7714213813, plus committed files `verification/gaps/matched-var-reference/probe.cpp`, `RAW-OBSERVATIONS.txt`, and `OUTCOMES.txt`. The reported scratch commit `127d49897c1889701db5d79fb231ec0b9dad2243` is not present in this checkout's Git object database; this branch independently retains the literal harness and its output instead. The harness directly re-runs the benign pear/apple controls against installed, unmodified ModSecurity v3.0.17 via public `ModSecurity`, `RulesSet` and `Transaction` APIs. The exact compile/run command and raw output are retained beside the source. This does not establish absence, empty, multiple-candidate, update, phase-retention, or cross-transaction semantics.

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
