---
id: ARGS-KEYED-TX-ORDER-001
category: semantic-difference
status: open
found_at: cf71c63a3061aa7b74688713787f0e6e4ebb7da0
task: T-2606
---

Separate keyed control gap, intentionally unchanged by bare selection fix.
`/garden?a=rose&a=rosemary`, ARGS:a Contains rose, pass/log, contiguous TX count
and path assignments: native path `/ARGS:a:rosemary/ARGS:a:rose`, Rust
`/ARGS:a:rose/ARGS:a:rosemary`. Singular logdata is correctly first physical rose
on both sides. Reversal is a second matrix witness; equal duplicate is a control.
Full shared rules, minimized input, before/after and native raw observations,
commands: `verification/ordinary-args-singular/`. Narrow regression explicitly
preserves existing keyed TX effects; update it with a separately verified fix.
No closure or independent confirmation claimed. Reported to Driver.
