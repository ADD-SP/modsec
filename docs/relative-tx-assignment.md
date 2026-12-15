# Relative TX scalar assignment

For ordinary `TX` scalar destinations, `setvar:TX.name=+operand` and
`setvar:TX.name=-operand` convert the expanded operand using a decimal integer
prefix. Leading ASCII whitespace and an optional sign are accepted; parsing
stops at the first non-digit. An operand without a numeric prefix converts to
zero. The stored value is converted by the same decimal-prefix rule before a
relative update; a stored value without a numeric prefix is zero. Thus
`+2pears` adds 2, `-%{TX.delta}` subtracts the numeric prefix of the expanded
`TX.delta`, and a stored value `12pear` followed by `+2` becomes `14`.
Arithmetic remains checked; an unrepresentable result is an explicit action
error. This describes ordinary TX scalar relative assignment only.
