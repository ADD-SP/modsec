# Typed rule match reasons

`RuleMessage::match_reason` exposes a typed explanation for the supported ordinary-rule case `REQUEST_METHOD @streq <literal>`. It retains the method and comparison operand as bytes; callers need not parse the human-readable rule message to identify this match. This bounded support does not add request-field capture or logging sinks.

The reason is associated with each saved record for a matching ordinary rule; the optional `message` text is independent. For example, a matching rule with `log` but no `msg` can have a record with `message: None` and a method-equality reason. A non-matching rule and a rule using `nolog` produce no record. An unconditional `SecAction` may produce its ordinary record, but does not receive an invented match explanation. Other variables and operators remain unsupported for explanations and likewise do not receive fabricated reasons. The API does not promise wording or source offsets.

The public value is `MatchReason::RequestMethodEquals { method, expected }`. Both fields preserve bytes: `method` is the request method and `expected` is the literal operand from `@streq`. This does not claim that the entire request matched any broader policy, nor does it add raw request capture. Reasons stay attached to their respective rule records and transactions, including when several rules match.

This increment is limited to simple `REQUEST_METHOD @streq <literal>` explanations. Chained or compound conditions, negated comparisons, other variables/operators, and other transformations are not explained. It does not change rule-message storage policy, audit rendering, provenance, or prefix/error behavior. See the public `RuleMessage` and `MatchReason` APIs and their Rustdoc for typed field details.
