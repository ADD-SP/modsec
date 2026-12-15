# Current-rule revision in logdata

When a matching rule's retained `logdata` uses `%{RULE:rev}`, `%{RULE.rev}`, or `%{rule.rev}`, expansion reads that rule's own revision metadata. Revision text is retained literally (including leading zeroes); a rule without `rev` expands to an empty value. The expansion is scoped to the current rule and does not recursively interpret macro-looking revision text. Other casing variants are not aliases. See the permanent reproduction and limits in `verification/gaps/T908-current-rule-revision-logdata.md`.
