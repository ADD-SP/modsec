# `RULE:msg` support

Ordinary rule evaluation supports the literal `RULE:msg` selector. It exposes the current rule's declared `msg` action value to that same rule's condition; it is not transaction state and does not expose an earlier rule's message. If the current rule has no `msg` action, the selector has no candidate value. Selector family and member matching are case-insensitive.

This support is intentionally limited to ordinary rules and literal message values. Macro expansion/projection in message metadata, chained-rule member semantics, and other `RULE` members are outside this implementation. Unknown members remain explicit load errors.

The behavior is grounded in the ModSecurity v3.0.17 `test/test-cases/regression/variable-RULE.json` (RULE (5/7), (6/7), and (7/7)), which evaluates `RULE:msg` against the rule's own literal `msg` and uses `%{RULE.msg}%` in a later action. The included regression tests exercise public loading and transaction outcomes for same-rule match, absent member, a prior-rule non-match, and case variation.
