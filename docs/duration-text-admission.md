# DURATION in retained rule text

`DURATION` is a scalar variable: use `%{DURATION}` without a key in `msg` or `logdata`. Keyed forms such as `%{DURATION.name}` and `%{DURATION:name}` are rejected when loading rules, matching the locally measured ModSecurity v3.0.17 behavior. Unkeyed scalar references, ordinary text, and unrelated valid actions remain supported. Runtime expansion behavior is documented separately in [duration.md](duration.md).

The scoped native comparison and reproducible source are recorded in [T-1145](../verification/gaps/T-1145-duration-keyed-retained-text.md).
