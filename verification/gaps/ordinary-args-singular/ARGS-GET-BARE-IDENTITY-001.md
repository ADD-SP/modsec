---
id: ARGS-GET-BARE-IDENTITY-001
category: semantic-difference
status: open
found_at: cf71c63a3061aa7b74688713787f0e6e4ebb7da0
task: T-2606
---

Separate bare ARGS_GET control identity gap, intentionally unchanged.
`/garden?a=rose`, bare ARGS_GET Contains rose, pass/log and MATCHED_VAR_NAME
macro: native `ARGS_GET:a`, Rust `a`. The retained matrix single-hit witness
`/garden?a=rose&b=plum` gives identical values/count but different prefix in direct
logdata and TX path. Thirteen matrix cases expose this identity difference;
interleaved keys can additionally expose pre-existing grouping effects.
Full rules, raw labelled observations and commands:
`verification/ordinary-args-singular/`. Not grouped with bare ARGS singular or
metadata gaps merely because the log output differs. No closure or independent
confirmation claimed. Reported to Driver.
