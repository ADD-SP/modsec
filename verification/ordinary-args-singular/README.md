# Ordinary query singular match context (T-2606)

Scope: offline, inert unencoded garden query labels; ordinary phase-1 positive
`ARGS @contains rose`, pass/log, fresh in-memory transactions, no instrumentation.
Baseline: `cf71c63a3061aa7b74688713787f0e6e4ebb7da0`. Native: unmodified installed
ModSecurity 3.0.17, `pkg-config --modversion modsecurity` and `whoAmI()` agree.
Release archive SHA-256:
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
Rust/cargo 1.100.1, edition 2024, locked dependencies, inherited Cargo flags.
No dependency, unsafe, FFI, host contract or public API changes.

## Design and measured result

The native combined query collection visits case-insensitive name groups in
first-source-occurrence order, preserving physical occurrence order within a
group. An early nonmatch still establishes that group's position. Singular
MATCHED_VAR/NAME and same-rule logdata use the final successful context in this
order. Adjacent TX assignments replay in that same order. A later SecAction
reads the accumulated state. Bare ARGS previously retained the first successful
context and replayed physical rather than grouped order.

The fix projects indices from the complete query source. It does not mutate,
deduplicate or rebuild the successful occurrence vector, captures, spans or
reference metadata. This keeps provenance attached to its original source.
Chains, multiMatch, negation, target updates, keyed selectors, unions, body
collections and later-phase selection retain existing scheduling. The rule is
source-based, independent of operator parameter, names, positions and values.

45 paired cases = 15 queries × bare ARGS, keyed ARGS:a and bare ARGS_GET controls.
All transactions continue without intervention. All 15 bare ARGS cases now align
on direct logdata, candidate count/path and later readback; 7 baseline examples
differed. Keyed effects have 2 pre-existing differences; ARGS_GET identity has 13
pre-existing differences. These are **not** normalized away or claimed fixed:
separate gap records retain them. The permanent keyed test deliberately protects
existing behavior pending that separate fix. No compatibility closure claim.

Examples:

- `a=rose&b=rosemary`: native direct `ARGS:b:rosemary`; baseline `ARGS:a:rose`.
- `a=rose&a=rosemary`: native final `ARGS:a:rosemary`; baseline first `ARGS:a:rose`.
- `fern=rose&oak=rosemary&fern=rosebud`: native path visits fern twice, then oak;
  native direct oak. Baseline path interleaves oak and final fern.
- `fern=plum&oak=rose&fern=rosebud`: native path fern:rosebud then oak:rose;
  grouping only successful candidates would be wrong.

Complete rules are identical in `native.cpp` and
`crates/modsec/examples/ordinary_args_singular.rs`. Raw `native.out` and
`native.stderr` retain reference order and native ordinary log records. Rust
before/after files retain direct logdata and TX readback; `rust-before-extra.out`
is only the later-added nonmatching-first-source control, not a repeated baseline
matrix. Native unique IDs remain raw, associated per transaction. The comparator
uses labelled target/URI and compares semantic logdata, not engine prose. This
increment does not add unsupported multi-hit Rust reasons; adjacent T-2604
metadata remains independent. No detector/security checks, official corpus,
external traffic, arbitrary files or broad test suites were executed.

## Reproduction

From the repository root in the prescribed image:

```sh
bash verification/ordinary-args-singular/run.sh native > /tmp/t2606-native.out 2>/tmp/t2606-native.stderr
bash verification/ordinary-args-singular/run.sh rust > /tmp/t2606-rust.out
python3 verification/ordinary-args-singular/compare.py
cargo test -p modsec --test message_logging --locked ordinary_args_singular::
```

`compare.py` compares the retained before/after receipts; run.sh emits fresh
observations. Separate final command receipts are recorded on the published PR.
The permanent module covers single/multi-hit, reversals, repeated equal/distinct
values, interleaved repeated names, nonmatching-first groups, empty/absent and
nonmatching inputs, idempotence and independent transaction state. Existing
ordinary substring singleton and parser-error tests and §2.1 example are selected
explicitly. No broad suite or previously unscoped test execution is required.

§6.4 inventory: only safe evaluator projection changes; no direct unsafe object.
Indices select existing owned name/value contexts, expanding through safe state
and logdata APIs. The new ordering helper is pure safe Rust, not the native
collection-order/FFI bridge. No unsafe preconditions, pointers, resource lifetime,
thread marker guarantees or FFI inputs/invariants are changed. Custom callbacks
still receive ordinary owned/borrowed context values through unchanged contracts.
No indirect §6.4 object identified; this inventory is not a Safety report.
