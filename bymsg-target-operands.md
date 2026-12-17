# `SecRuleUpdateTargetByMsg` operands

The native parser accepts an ordinary unquoted target operand and a
double-quoted target operand. A single-quoted target is rejected. The
message selector may still be single-quoted independently (including before a
bare target). The directive keyword is ASCII case-insensitive. The
message selector remains exact and case-sensitive: spelling the selector with
different case does not match a differently cased rule message.

```apache
SecRuleUpdateTargetByMsg KiWi ARGS_GET:basket
SecRule TX:fruit "@streq pear" "id:40001,phase:1,pass,log,msg:'KiWi'"
```

This example adds the named GET argument `basket` to rules whose message is
exactly `KiWi`. A lowercase directive keyword is equivalent. The message
operand may independently be bare or quoted; target quoting is independent as
well. Target semantics and supported target families are unchanged.

This increment does not broaden `SecRuleUpdateTargetByTag`, scalar-TX original
addition behavior, or terminal-suffix grammar. See
`verification/gaps/T2249-BYMSG-ORDINARY-OPERANDS-001.md` for measured scope and
limitations.
