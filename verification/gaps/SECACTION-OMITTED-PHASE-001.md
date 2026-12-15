# SECACTION-OMITTED-PHASE-001

- Category/status: bounded phase-omission compatibility gap; fixed in this change.
- First investigated at task base `bacab14d8b672adfb5f34be59a8f7a06b3ec180f`.
- Native reference: installed ModSecurity v3.0.17 `modsec-rules-check` accepted `SecRuleEngine On` with `SecAction "id:83020,setvar:TX.seen=pear"` (one rule, `Test ok`). Native parser source `src/parser/seclang-parser.yy` defaults an unspecified phase to `RequestHeadersPhase`; `driver.cc::addSecAction` inserts the rule at its phase.
- Fix: compile omitted SecAction phase as phase 1; continue requiring and validating explicit IDs and explicit phases. Existing action compiler handles effects/default inheritance.
- Regression: `cargo test -p modsec --locked --test default_action_setvar secaction_omitted_phase`; includes both phase default declaration orderings, pre/post phase-2 defaults, observable TX writes, and independent transactions. A no-default case now runs two fresh transactions and checks the SecAction assignment, a following rule's observation, and the retained message. It also tests missing ID rejection.
- Limits: native evidence here establishes acceptance, not execution or retained-message details. No claim is made for missing IDs, unsupported actions, omitted SecRule phase, or omitted engine mode.
