# T2524-SINGULAR-001: singular continuation identity

Public source: PR #1194 comment 7818423044. Author reproduced on assigned
`f23f5629d24da2a282ec54f8665e2473288406a8` with public clients and unmodified
installed v3.0.17. `rust-before.out` records the failing permanent regression
against that production implementation. `native.out` and `rust-after.out` retain
all measured readbacks, with no identity normalization. `environment.out` records
runtime/pkg-config versions, dynamic library resolution, inherited warning flags,
compiler versions, release archive digest and 1,449 byte-identical released C/C++
source/header files. No reference instrumentation or reference edits.

The singular target consumed the previous successful candidate's bytes **and
reused its name**. Native scalar variables instead publish `MATCHED_VAR` or
`MATCHED_VAR_NAME` as their identity; NAME still consumes the previous name as its
value. The correction changes only that identity at the shared singular-target
selection branch. It is not a keyed-starter special case. Operator execution,
transformation, action scheduling and plural identity logic are unchanged.

Reproduce from repository root:

```sh
bash verification/gaps/T2524-SINGULAR-001/run.sh
cargo test -p modsec --test chained_rules --locked
cargo test -p modsec --test message_logging --locked
```

Sixteen ordinary query/header configurations exercise both singular targets,
member hit/miss, a subsequent NAME condition that distinguishes the new identity,
and independent/no-chain controls. Each ruleset is reused for hit, other value,
absent, empty and fresh-hit transactions (80 total). A neighboring query/header
has a benign matching value to distinguish keyed selection from accidental
neighbor selection. The comparison checks 240 TX fields and 240 ordered later
phase-1/2/5 message-data fields byte-for-byte, plus native load acceptance,
phase returns and no intervention. Rust asserts matching outcomes, message IDs,
message labels and values. The no-chain controls do not create singular context.
The original query reduction is the query-MATCHED_VAR-basic case, with additional
value and phase witnesses; no official input was used.

Deduplication: this is the public provisional T2524-SINGULAR-001, now owned by
T-2526. Existing MATCHED-VAR-CHAIN-LATEST-001 concerns advancing to an actual
next collection candidate; MATCHED-VAR-NAME-TARGET-001 covers reading the prior
name as target value. Neither records this target's own later action identity.
T2483-001/#1194 is **plural** identity and remains protected by its permanent
regressions. PR #1191 concerns a **slash-selected starter**, not this keyed
starter followed by a singular continuation. No claim to fix #1191.

No dependencies or unsafe code/contracts changed. Indirect consumption must be
independently assessed under §6.4: `header_bridge::ffi::header_indices` (upstream
header projection), `detector::modsec_detect_sqli`/`detect_sqli` and
`detector::modsec_detect_xss`/`detect_xss` (operators on a following singular name
can receive changed bytes). Dedicated Safety evidence is not replaced by these
functional tests. No unsafe impl added/modified. No native Miri coverage claimed.

Limits: bounded offline synthetic pass/log API comparison only; no response,
persistent collection, audit, security, official-suite, random-count or full
compatibility claim. Gap remains fixed-awaiting-independent-reverification.
