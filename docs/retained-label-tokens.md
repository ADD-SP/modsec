# Retained label runtime strings

`msg`, `logdata`, and `tag` use native runtime-string token boundaries. A percent
immediately after a macro's closing brace is consumed, including before ordinary
suffix text. An adjacent `%{...}` remains a separate macro. Literal standalone
percent signs and unfinished macros are load errors; empty literal labels remain
invalid, while a valid macro can expand to an empty value.

Escaping affects tokenization, not literal bytes: `fruit \%{REQUEST_METHOD}`
remains literal, including its backslash. The native free-text escape requires
preceding text; a leading `\%{REQUEST_METHOD}` retains the backslash and expands
the macro. Even backslash runs do not escape the macro. Expanded variable bytes
are data, not another label template.

`RuleSet::rule_label` continues to expose raw compiled templates, not evaluated
strings. Runtime messages, logdata, ordered tags and byte metadata use evaluated
values. Rule IDs, phase, version/revision and numeric metadata are not rewritten.
No new public API or dependencies. Ordinary direct rules, actions, defaults and
action updates share the label boundaries. Operator operands, assignment syntax,
rule-engine controls and target removal are outside this change.

Author measurements and exact reproduction inputs are retained in
`verification/retained-label-tokens/REPORT.md`. The Gap remains open pending
independent review and integrated retest; full logging compatibility is not claimed.
