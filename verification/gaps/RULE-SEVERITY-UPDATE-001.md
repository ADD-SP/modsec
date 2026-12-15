# RULE-SEVERITY-UPDATE-001: explicit rule severity outranks action updates

- **Category/status:** semantic difference; fixed locally, independent confirmation pending.
- **Affected scope:** `SecRuleUpdateActionById` severity metadata when the target rule explicitly declares `severity`.
- **Discovery revision:** `6cb93bc2b92d7db8ba13b0858a6b418d4b541924` (PR #320).
- **Exact discriminating fixture (native probe #7721723555):**
  ```apache
  SecRuleEngine On
  SecRule REQUEST_METHOD "@streq GET" "id:42310,phase:1,pass,tag:'orchard',severity:4,msg:'apple'"
  SecRule REQUEST_METHOD "@streq GET" "id:42311,phase:1,pass,msg:'pear',severity:4"
  SecRuleUpdateActionById 42310 "severity:WARNING"
  SecRuleUpdateActionById 42310 "msg:'plum',severity:4"
  SecRuleUpdateActionById 42310 "severity:CRITICAL"
  SecRuleUpdateActionById 42399 "severity:CRITICAL"
  ```
  On matching GET: native `load=2`, two messages (`apple`, severity 4, one tag; `pear`, severity 4, no tags); Rust on the defective revision produced `apple`, `Critical`, orchard, then unchanged pear severity 4. Fixed Rust regression retains apple/severity 4/orchard and pear/severity 4.
- **Evidence:** public native v3.0.17 probe sequence #7721723555 modifies #7721712636. The original public counterexample updates a rule whose original severity is numeric 4; native returns severity 4 while Rust returned `Critical` (severity 2). Designer's native variant run additionally found explicit 0, 4 and 7 retain their original values for updates before or after the rule, including repeated updates. For rules without explicit severity, the baseline is 0; one `CRITICAL` update yields 2, repeated `WARNING/NOTICE/CRITICAL` yields 2, and reversed `CRITICAL/NOTICE/WARNING` yields 4. Thus updates remain effective when severity is omitted, and placement alone does not explain precedence. Original apple message and orchard tag remain; updates still change omitted message metadata, while adjacent pear and missing-ID controls behave as described in the probe report.
- **Evidence limitation:** the Designer's raw command transcript and exact expanded message bodies were not supplied in this task message; probe artifact/report is retained by the Designer as artifact `5982c74f-382a-431d-87a1-a9f7a8a051c2`. The compact findings above are its directly delivered report, not an independent reproduction.
- **Root cause:** compilation applies `SecRuleUpdateActionById` directly to final rule metadata. It failed to distinguish an explicit severity action on the rule from the default/omitted severity; native action ordering makes the explicit action authoritative.
- **Repair:** track IDs whose source rule explicitly declares severity. Apply update severity only to rules without such an explicit action. Keep update processing for omitted severity and preserve message updates.
- **Permanent regression:** `crates/modsec/tests/action_update.rs`, tests `explicit_severity_wins_updates_while_message_and_other_metadata_are_preserved` and `updates_still_apply_when_the_rule_omits_severity`, alongside existing order/message/missing-ID controls.
- **Fixed revision:** `a687f8c16e2598a4c6222b0ae443faa440790277`.
- **Reproduction:** `cargo test -p modsec --test action_update --locked` (6 passed after the change).
- **Reverification:** pending independent comparison against unmodified native v3.0.17 for the fixed revision and same-class variants.
