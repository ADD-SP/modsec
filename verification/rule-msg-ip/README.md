# Effective rule message in IP assignments (T2896)

## Design and measured scope

Base: `64959e3d4ecbd8db89079f006cc0b59e92613892`. Source implementation:
`fac0bb132` (checkpoint `5e9efc17aa2e44bfd68ed81c20b19360dd901b89`).
T2884 checkout was explicitly authorized and verified as
`f8ad1b77bf09c71dbd91f3227fae2976e87d600c`. Its original #7 observation is
preserved in `prior-original-T2884.json`, not represented as a fresh baseline run.

Ordinary IP setvar operands previously used the generic macro resolver without
any rule dictionary. They now use the existing assignment metadata resolver,
with the current rule's effective message/logdata and native runtime-string
boundaries. Both scalar and TX-pattern candidate write paths are covered.
The metadata is call-scoped; no transaction-global current-message field is
introduced. SecAction does not acquire ordinary SecRule message metadata.
Closing `}%` is token syntax, not a stored percent. Inserted bytes are not
reparsed by the assignment. No test IDs, fixture names or expected values appear
in production logic. Coordinate overlap: T2897 owns TX destination validation;
this change does not edit that path.

This bounded delivery changes **IP operands only**, not GLOBAL/SESSION/RESOURCE
assignment expansion or IP destination syntax. Those families are not claimed
verified. Dynamic rule messages, missing TX interpolation in a message, member
case, absent metadata, chain inheritance, TX-pattern effects, SecAction, later
rule reads and fresh-transaction reads have direct tests. The update-action
probe confirms that changing event `msg` does not replace declaration message
readback (both sides store `old`). Unknown macro families still reject at load;
a missing direct TX RHS produces a typed runtime error without an IP write.

## Native comparison and limits

The screened original `variable-RULE.json#7` is preserved verbatim as a JSON
object in `screened-original.json`. The runner reads the installed original;
no upstream input or expectation is edited. A separately named derivative adds
an ordinary readback rule. Native and Rust both complete all phases; original
message and derivative stored-value readback agree (`message123`, without `%`).
Original debug assertions remain separate: this is not a claim of debug-stream
compatibility, upstream test-suite completion, or stage-switch acceptance.

Fourteen local pairs ran: thirteen agree on the targeted status/messages;
`single-pass` exposes a separate retained-logdata difference. The IP value
itself is literal `%{TX.fruit}` on both sides, confirmed by an ordinary regex
predicate and `literal-confirmed` message. Native retains that literal in later
IP logdata, while Rust's existing logdata projection expands it to `pear`.
This is tracked separately as `REG-IP-LOGDATA-REEXPANSION-001`; it is not silently
skipped or claimed fixed. The probe exits **1** for this genuine difference.
Raw debug, error logs, host observations and execution frames remain available,
but its narrow comparator compares only reliable completion, status and retained
messages. It is not an all-channel equivalence oracle or random generator.

## Reproduce locally

```sh
CARGO_NET_OFFLINE=true cargo test -p modsec --test collection_state --locked --offline
CARGO_NET_OFFLINE=true cargo build -p modsec-reference-regression-replay --locked --offline
c++ -std=c++17 verification/modsecurity-regression/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/t2896-native
python3 -m unittest discover -s verification/rule-msg-ip -p 'test_*.py'
CARGO_NET_OFFLINE=true python3 verification/rule-msg-ip/reproduce.py /tmp/T2896-pairs
# Expected exit 1: separate single-pass retained-IP-logdata difference.
```

The existing confined paired runner denies sockets, uses isolated local ordinary
transactions and identical UTC environment files. The probe has known-equal,
known-different, status-difference, process/phase failure and missing-observation
controls, plus unchanged-original checks (4 tests). Initial probe versions had
no verdict logic; all raw runs are retained. A first new error-path Rust test
incorrectly expected an unknown family to reach runtime; the load rejection was
preserved as a test and runtime coverage now uses a missing supported TX member.

Environment: pristine installed ModSecurity v3.0.17 (`pkg-config` and runtime
frames); source tar SHA-256
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
No native patches or oracle instrumentation. Rust 1.100.1 (2026-11-25), nightly
Cargo 1.102.0 (2026-12-11). Full compiler/linkage metadata and raw evidence are
in the artifact recorded below. Inherited Cargo flags were retained.

## Checks and safety

- Affected tests: 127 passed, including 7 new tests in the existing
  `collection_state` integration target. Initial erroneous runtime expectation
  failed, corrected and rerun; no regression assertions removed.
- Clean locked affected build: passed in clean container
  `25501268-80a9-4435-acda-3a8b00dc71ad`, no preheat/shared sccache. The assigned
  base had byte-identical changed source/tests copied in. Offline cache initially
  lacked json-event-parser; copied only local Cargo registry index/cache/src and
  reran successfully without network. No routine target deletion.
- Workspace tests (including §2.1), Clippy, nightly format and adapter regressions:
  recorded separately after their actual executions; not implied by these passes.
- No dependency additions/upgrades; Cargo.lock unchanged (§6.2 has no new versions).
- Author §6.4 assessment: no added/modified project unsafe fn, unsafe block or
  unsafe impl. Indirect scope: `state::TransactionState::expand_ip_assignment_value`
  -> existing metadata/text expansion and borrowed request variable resolution;
  byte Vec results and call-scoped references only. Existing public ownership,
  FFI, clock, PCRE2 and Send/Sync invariants are unchanged. The TX-pattern predicate
  uses existing PCRE2 paths without changing patterns/lifetimes. Independent Safety
  must assess this scope on the published head; this is not a safety conclusion.
- Coverage not measured; no final coverage/compatibility/safety acceptance claim.

Durable evidence artifact: `719ef917-a286-4cb3-8a13-b7fe931310af`, 293140 bytes,
SHA-256 `fb9b517e93df041de901e3517c465a800c645311801ad5ca8c3131d501cf1b8e`.
It includes the actual initial/intermediate/final pairs, exact inputs, isolated
runner frames/manifests, linkage/version metadata and build/test attempts.
