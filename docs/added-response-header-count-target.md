# Added total response-header count target

`SecRuleUpdateTargetById` supports adding the positive `&RESPONSE_HEADERS` total-count target to an existing supported simple target. It is evaluated when the rule runs (including the ordinary response-header phase), not when rules are loaded. The value is the number of attached response-header entries; an attached empty collection therefore has count zero. Existing target candidates remain active. Added count candidates participate in rule evaluation and actions in target order; duplicate additions are not deduplicated. This support does not imply support for `RESPONSE_HEADERS_COUNT` or `&RESPONSE_HEADERS_COUNT`, either as rule variables or update targets; those spellings remain unsupported. Direct `&RESPONSE_HEADERS` use remains supported. This bounded behavior does not change preloaded timing, repeated phases, ByMsg updates, or generic target policy.

Regression coverage: `cargo test -p modsec --locked --test count_addition_prototype`.

Paired v3.0.17 public-client results and the synthetic source fixture, including native and Rust-after ordered raw readbacks, are retained in `verification/gaps/RESPONSE-HEADERS-COUNT-UPDATE-BYID-001/`. These are participating-design measurements, not independent verification. Other native-accepted count/keyed/union combinations remain unsupported and are not claimed here.
