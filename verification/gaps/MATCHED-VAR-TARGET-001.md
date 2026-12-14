# MATCHED-VAR-TARGET-001: Subsequent MATCHED_VAR target differs from v3.0.17

- Category: semantic difference
- Status: open; measured reference behavior is narrower than the implemented Rust behavior; scope and resolution require follow-up
- Scope: one ordinary phase-1, unchained source rule targeting `REQUEST_HEADERS:X-Fruit`, then one ordinary phase-1 `MATCHED_VAR` target, with benign `X-Fruit: pear`. Does not establish absence, empty, multiple-candidate, update, phase-retention, or cross-transaction semantics.
- Discovery SHA: `4695215caae6fabe34993119af138ef222ff4b3d`
- Expected/reference: unmodified installed ModSecurity v3.0.17; direct source-header control matches, while the subsequent `MATCHED_VAR` target does not trigger.
- Rust: the equivalent two-rule `MATCHED_VAR` case currently triggers the later rule (permanent regression `crates/modsec/src/lib.rs::matched_var_is_a_target_for_the_next_rule_only_in_this_transaction`).
- Reference evidence: PR #183 public discussion comment #7713695950. Environment reports `pkg-config --modversion modsecurity` = `3.0.17`; g++ 14.2.0; compile/run: `g++ -std=c++17 /tmp/probe.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/probe && /tmp/probe`. Rules and observed outcomes are reproduced below. Raw source and output are retained in artifact `59ad92e0-c7e1-4743-927f-2f63917c22cd` (earlier probe corrected by #7713695950); corrected public-API harness output is recorded in #7713695950.

```apache
# direct control
SecRuleEngine On
SecRule REQUEST_HEADERS:X-Fruit "@streq pear" "id:101,phase:1,deny,status:451"

# subsequent target
SecRuleEngine On
SecRule REQUEST_HEADERS:X-Fruit "@streq pear" "id:201,phase:1,pass,nolog"
SecRule MATCHED_VAR "@streq pear" "id:202,phase:1,deny,status:451"
```

Observed in v3.0.17: both rulesets load (one and two rules); direct control with pear => intervention/status 451, apple => no intervention; subsequent-target ruleset with pear => no intervention. This corrected probe fixes the earlier harness's reversed `processURI` arguments. It is evidence only for the concrete positive-value case, not a general claim about the lifecycle. No behavior is silently claimed compatible. Keep the Rust lifecycle tests as implementation evidence, but treat their retention expectations as unverified against the reference. Add exact-case reference regressions and resolve before claiming compatibility.
