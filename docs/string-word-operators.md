# String word operators

The byte-oriented string operator set includes `@containsWord` and
`@strmatch`. Both use the ordinary ordered candidate pipeline, so collection
values are tested in order, rule negation is applied by the rule engine, and
dynamic right-hand-side operands are evaluated as for other string operators.

`@strmatch` searches for the parameter as a case-sensitive byte substring;
it does not interpret a pattern or require word boundaries. `@containsWord`
searches for an exact, case-sensitive parameter bounded on both sides by the
start/end of input or a byte outside ASCII letters, digits, and underscore.
An empty parameter matches; an absent nonempty parameter does not. Both
operators preserve arbitrary operand bytes (including NUL).

This documents the engine's currently supported behavior, not a claim of full
ModSecurity compatibility. Non-ASCII word-boundary classification and other
locale-dependent behavior have not been verified against v3.0.17. No pattern
syntax is supported by these operators.
