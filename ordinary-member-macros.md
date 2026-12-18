# Ordinary named member macros

In retained `logdata` and ordinary TX `setvar` values, `ARGS:resource` and
`ARGS.resource` select the newest case-insensitive matching argument.
`REQUEST_COOKIES:orchard` and `REQUEST_COOKIES.orchard` likewise select the
newest matching cookie, including a present-empty final value. Missing members
expand empty. Rule-target collection enumeration is unchanged.

`RULE.msg` is context-sensitive: retained logdata interpolates empty, whereas
ordinary rule TX assignments copy the declared message. This existing behavior
is preserved, not replaced with a general metadata fallback. Unrelated unknown
macro families and malformed references retain typed errors.

Author-side local v3.0.17 observations, exact inputs, commands and limitations:
`verification/ordinary-member-macros/REPORT.md`. This is a scoped compatibility
repair, not complete cookie/parser/logging parity or independent Gap closure.
