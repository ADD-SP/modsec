# Static tag-based target updates

The generated parser recognizes one `SecRuleUpdateTargetByTag` statement with a non-empty static tag literal and one ordinary additional target. It accepts single- or double-quoted operands and normal whitespace. Parsing does not imply execution: the public engine loader currently returns a typed `LoadErrorKind::Unsupported` for this directive rather than silently accepting an inert update. Compiler execution and tag matching are outside this scope. Existing `SecRuleUpdateTargetById` behavior is unchanged.

