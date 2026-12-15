# Typed rule match reasons

`RuleMessage::match_reason` exposes a typed explanation for the supported ordinary-rule case `REQUEST_METHOD @streq <literal>`. It retains the method and comparison operand as bytes; callers need not parse the human-readable rule message to identify this match. This bounded support does not add request-field capture or logging sinks.

The reason is associated with each matching ordinary rule message. A non-matching rule and a rule using `nolog` produce no message record. A rule without a `msg` value has no message to carry a reason, and an unconditional `SecAction` does not receive an invented match explanation. Other variables and operators remain unsupported for explanations and likewise do not receive fabricated reasons. The API does not promise wording or source offsets.

This increment is limited to method equality reasons. It does not change rule-message storage policy, audit rendering, provenance, or prefix/error behavior. See the public `RuleMessage` API and its Rustdoc for typed field details.
