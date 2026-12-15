# String word operators

The byte-oriented string operator set includes `@containsWord` and
`@strmatch`. Both use the ordinary ordered candidate pipeline, so collection
values are tested in order, rule negation is applied by the rule engine, and
dynamic right-hand-side operands are evaluated as for other string operators.

`@strmatch` searches for the parameter as a case-sensitive byte substring;
it does not interpret a pattern or require word boundaries. `@containsWord`
searches for an exact, case-sensitive parameter bounded on both sides by the
start/end of input or a byte outside ASCII letters. Thus digits and underscores
are boundaries in the observed ordinary-label cases (unlike letters).
An empty parameter matches; an absent nonempty parameter does not. Both
operators preserve arbitrary operand bytes (including NUL).

This documents the engine's currently supported behavior, not a claim of full
ModSecurity compatibility. The native comparison covers ordinary ASCII fruit
labels and does not establish non-ASCII or locale-dependent classification. No pattern
syntax is supported by these operators.
