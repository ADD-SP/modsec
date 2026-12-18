# Load-time target exclusions (partial support)

SecRuleUpdateTargetById accepts supported positive additions and exclusions before or after a rule declaration. Collection regex exclusions supplied by this directive compare candidate **names across compiled collection families**, case-insensitively by default; inline pattern options remain effective. For example, !ARGS:/^apple/ also filters an ARGS_NAMES candidate called apple. Ordinary exclusions written directly on a rule retain their existing family-local behavior. This increment does not implement cross-family filtering for legacy scalar targets, counters, custom providers, or chains.

SecRuleUpdateTargetByTag and SecRuleUpdateTargetByMsg additionally accept exclusion-only lists over ARGS, ARGS_GET, ARGS_POST, REQUEST_HEADERS, RESPONSE_HEADERS, and REQUEST_COOKIES. Both whole-collection and literal named exclusions are supported. Metadata selection remains exact and case-sensitive; an unmatched valid selector is a no-op. Exclusions filter the final candidate union, including positive additions made by other identity directives. Tag additions preserve already compiled exclusions. Original scalar targets and unrelated rules remain active; no rule or transaction is removed.

~~~apache
SecRuleEngine On
SecRule ARGS "@streq red" "id:281601,phase:1,pass,log,tag:orchard"
SecRuleUpdateTargetByTag "orchard" "!ARGS:apple"
~~~

These metadata directives still reject regex exclusions, mixed positive/exclusion lists, counts, unsupported families, chains and unsupported matched rule representations. Their existing positive-addition subsets and parser boundaries are unchanged. Malformed declarations return load errors; an unsupported target remains an error even when no rule matches its metadata.

Evidence, originals, limitations and permanent regression commands are in
verification/gaps/LOAD-TARGET-EXCLUSION-001.md. This is not a claim of complete directive compatibility or independent Gap closure.
