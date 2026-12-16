# RULE family case in ordinary logdata assignment

For ordinary matching `SecRule` actions, `%{RULE.logdata}`, `%{RULE:logdata}`, and ASCII case variants of the `RULE` family with the exact lowercase `logdata` member project the current rule's declared logdata value into a TX assignment. The dot and colon aliases have equivalent behavior. The member remains case-sensitive: uppercase or mixed-case member spellings and unknown RULE members expand to empty; a standalone `SecAction` has no current ordinary-rule logdata and also expands to empty. Missing TX references in declared logdata retain the existing message-style empty interpolation behavior.

The rule family is limited to ASCII case-insensitivity. This does not generalize member folding to other families or change other macro families, chain behavior, or extensions. Exact fixtures, native v3.0.17 observations, tests and limitations are documented in [T1802 evidence](../verification/gaps/T1802-rule-logdata-family-case.md).
