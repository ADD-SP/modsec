# Relative TX scalar assignment

For ordinary `TX` scalar destinations, `setvar:TX.name=+operand` and
`setvar:TX.name=-operand` convert the expanded operand using a decimal integer
prefix. Leading ASCII whitespace and an optional sign are accepted; parsing
stops at the first non-digit. An operand without a numeric prefix converts to
zero. Thus `+2pears` adds 2 and `-%{TX.delta}` subtracts the numeric prefix of
the expanded `TX.delta`. This operand conversion is distinct from handling a
nonnumeric old value: an old nonnumeric value is treated as zero before the
relative update. Arithmetic remains checked; an unrepresentable result is an
explicit action error.
