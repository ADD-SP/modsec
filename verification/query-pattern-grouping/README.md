# Ordinary query-pattern action groups (T-2689)

Author-side finite public-API comparison against unmodified ModSecurity 3.0.17.
Baseline: c55a45ed62fbd589c927dbda9f6dbe2d0707fcea.
Earlier authorized T-2685 checkout verified as 5063f4394f583045b6107d2ec508fe14675c446b;
no measurement is attributed to that earlier revision.

## Reproduce

```
g++ -std=c++17 verification/query-pattern-grouping/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/query-group-native
/tmp/query-group-native --version
for c in plain appended combined; do
  /tmp/query-group-native verification/query-pattern-grouping/$c.conf verification/query-pattern-grouping/inputs.txt
 done
cargo test --locked -p modsec --test ordinary_macro_setvars query_pattern_grouping -- --nocapture
```

Appendix A archive SHA-256 was verified as
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`;
`pkg-config --modversion modsecurity` returned `3.0.17`, runtime returned
`ModSecurity v3.0.17 (Linux)`. Native client calls only installed public APIs;
no instrumentation or source changes. Host header is identical on both sides.
Each accepted ruleset is reused for 12 independent local synthetic transactions;
phase-one and phase-two results are successful. Native client rejects unsuccessful
load/phase calls. Inputs include interleaved/contiguous/reversed groups, empty and
equal values, singleton, missing, fresh transactions, and an appended-member-hit
control. `error.native.txt` records rejection of an empty target update;
the Rust error regression checks the corresponding rejection.

The first observations and exact original rules/inputs are in `initial/`,
`before.log`, and `before-both.log`. Expanded `*.native.txt` and `after.log`
record all 36 final observations. `plain.conf` and `appended.conf` differ only
by an appended target update. `combined.conf` protects the existing query-only
ARGS pattern path. Every action trace contains candidate identity, value and
capture, and the phase-two witness reads trace plus plural/singular TX copies
and final capture. Native plural-name TX copies stay on the collection's first
projection, while singular-name copies follow the current action candidate.

The permanent test compares every observation except the final two singular
fields of the direct retained message. Their raw values remain recorded;
that independent projection belongs to T-2680, not action scheduling. The direct
trace and plural field, all phase-two fields, transaction/message ordering,
counts and phase outcomes are asserted. This is a new scope-specific oracle,
not a change to or weakening of any existing test. No cross-collection append,
chain, multiMatch, body-source or arbitrary dictionary-order claim is made.
Independent confirmation remains pending.

## Design / dependency and unsafe inventory

The ordinary-pattern replay flag now survives same-collection target append.
Only the original selector's context prefix is grouped; appended contexts keep
their suffix order. Capture ranges stay indexed by physical occurrence. Literal
key reversal is not applied to original pattern matches. Existing plural
projection stays available during pattern action replay rather than being
cleared and falling back to each singular candidate. No selection, operator
traversal, retained singular output or host readback change is intended.

No dependencies, FFI declarations, unsafe blocks/functions/impls, or contracts
changed. Project-owned unsafe is confined to detector::detect_sqli and
 detector::detect_xss; their pointer, buffer, call-count, ownership and lifetime
invariants are unaffected because this change operates after selection/operator
execution. External PCRE2 safe-API capture results are already owned range/subject
snapshots; only their action replay indexing is preserved for the added scope.
There are no affected project-owned §6.4 objects; this is an inventory, not safety
clearance. Driver was notified of the capture/FFI consideration and this inventory.
