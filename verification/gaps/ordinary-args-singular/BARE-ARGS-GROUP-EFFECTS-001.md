---
id: BARE-ARGS-GROUP-EFFECTS-001
category: semantic-difference
status: fixed-pending-independent-reverification
found_at: cf71c63a3061aa7b74688713787f0e6e4ebb7da0
task: T-2606
regression: crates/modsec/tests/message_logging/ordinary_args_singular.rs
---

Interleaved repeated names expose source-group traversal, not physical traversal.
Minimum labelled witness `/garden?fern=plum&oak=rose&fern=rosebud` with bare ARGS
Contains rose and contiguous TX path/counter assignments: native path
`/ARGS:fern:rosebud/ARGS:oak:rose`, Rust before
`/ARGS:oak:rose/ARGS:fern:rosebud`. First nonmatch establishes fern group rank.
All-hit example `fern=rose&oak=rosemary&fern=rosebud` also changes final singular
context. Same source projection fixes candidate scheduling without reordering
occurrence provenance. Permanent evidence and commands:
`verification/ordinary-args-singular/`; native.out, rust-before-extra.out,
rust-before.out, rust-after.out. Related BARE-ARGS-SINGULAR-001. Independent
integrated confirmation pending, no broad compatibility claim.
