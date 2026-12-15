# Current-rule revision in logdata

In retained `logdata`, `%{RULE:rev}` and `%{RULE.rev}` expand to empty bytes in the measured native v3.0.17 behavior, whether or not the matching rule declares a revision. This observation applies only to these selectors in retained logdata; it does not establish scalar-target or `setvar` behavior. Other casing variants are not asserted as aliases. See the permanent reproduction and limits in `verification/gaps/T908-current-rule-revision-logdata.md`.
