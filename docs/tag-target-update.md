# Literal tag-based target additions

`SecRuleUpdateTargetByTag` applies a positive target addition to rules carrying the exact literal tag. Matching is case-sensitive and exact (not a prefix). The update can occur before or after the rule declaration; all matching rules are affected. Repeated directives append targets in declaration order and retain duplicates. Existing targets remain active. An unmatched tag is a valid no-op.

The implemented subset accepts one non-empty literal tag and one ordinary positive selector in `ARGS`, `ARGS_GET`, or `ARGS_POST`. For bounded exclusion-only lists, see [load-time exclusions](load-target-exclusions.md). Regex selectors, mixed target lists, other variable families, and matched rules with unsupported target representations fail explicitly. Named argument additions retain the original candidate and are compiled through the same target-list path as rule-identity additions. No rule removal is performed.

The regression uses only synthetic fruit labels and local `Request` arguments. Run `cargo test -p modsec --test target_update --locked`. The v3.0.17 source reference is `src/rule_with_operator.cc` (`getVariablesExceptions` and `getFinalVars`) and `src/rules_exceptions.cc` (`loadUpdateTargetByTag`); the directive stores additions and applies them to rules whose tags match. The test covers prior/later declarations, exact case/prefix controls, repeated additions, matched/unrelated rules, and unsupported targets. It does not claim complete directive compatibility.

Parser behavior: the generated parser recognizes one statement with a non-empty static tag literal and one ordinary additional target, accepting single- or double-quoted operands and normal whitespace. Parsing does not imply execution; unsupported forms fail explicitly.


## Positive selector lists

For ordinary non-`TX` request rules, a ByTag target list may contain multiple positive named selectors from `ARGS`, `ARGS_GET`, and `ARGS_POST`. Each item is appended in source order, so existing targets remain active and candidate ordering follows the declared list. Lists containing a whole collection, exclusions mixed with additions, other variable families, or rules with unsupported target representations remain rejected. This bounded implementation does not infer support for ByMsg lists or scalar/TX targets.
