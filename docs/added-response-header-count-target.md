# Added total response-header count target

`SecRuleUpdateTargetById` supports adding the positive `&RESPONSE_HEADERS` total-count target to an existing supported simple target. It is evaluated when the rule runs (including the ordinary response-header phase), not when rules are loaded. The value is the number of attached response-header entries; an attached empty collection therefore has count zero. Existing target candidates remain active. Added count candidates participate in rule evaluation and actions in target order; duplicate additions are not deduplicated. This support does not imply support for `RESPONSE_HEADERS_COUNT` or `&RESPONSE_HEADERS_COUNT`, either as rule variables or update targets; those spellings remain unsupported. Direct `&RESPONSE_HEADERS` use remains supported. This bounded behavior does not change preloaded timing, repeated phases, ByMsg updates, or generic target policy.

Regression coverage: `cargo test -p modsec --locked --test count_addition_prototype`.
