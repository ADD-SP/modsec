---
id: BARE-ARGS-SINGULAR-001
category: semantic-difference
status: fixed-pending-independent-reverification
found_at: cf71c63a3061aa7b74688713787f0e6e4ebb7da0
task: T-2606
regression: crates/modsec/tests/message_logging/ordinary_args_singular.rs
---

Ordinary positive phase-1 bare ARGS singular macros/logdata previously retained
first successful physical context; native retains final successful source-group
context. Minimum distinct keys: `/garden?a=rose&b=rosemary`, Contains rose,
pass/log. Native direct `ARGS:b:rosemary`, Rust before `ARGS:a:rose`, fixed same as
native. Duplicate-key minimized example `a=rose&a=rosemary` similarly retains
rosemary natively but rose before fix. Reversals, equal duplicates, no/one-hit
controls are permanent. All inputs/rules, per-example raw observations and commands
are at `verification/ordinary-args-singular/`; seven matrix examples reproduced a
bare ARGS difference. Do not close before independent integrated confirmation.
Related source-group effect discrepancy: BARE-ARGS-GROUP-EFFECTS-001.
