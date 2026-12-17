# Ordinary combined-label host delivery

## Scope and design

T-2534 follows public PR #1215 comment #7818917775. Only offline synthetic
`REQUEST_METHOD` equality matches, engine On, audit engine Off, ordinary unchained
`pass` rules, and phases 1/2 are measured. No audit sink, rendering, policy,
intervention, official test input, instrumentation or external traffic is used.

At baseline `0f389ba454d4e71585332ee991936ebd42269c55`, the public reduction
`pass,nolog,auditlog` retains one native-compatible Rust record but delivers no
Observer callback. Unmodified native 3.0.17 delivers both default text and
structured callbacks and retains one record. Bare and literal msg/logdata cases,
phase 2 and two successive independent OPTIONS transactions reproduce this.
GET controls stay empty. The permanent regression failed with expected callback
count 1 versus actual 0 before the repair; the malformed-label regression passed.

Root cause: the evaluator skips all callbacks when the legacy `log` flag is
false, even though the final ordered delivery gate restored retention. The repair
uses that existing gate to deliver the already-retained ordinary record before
that skip. It preserves the legacy `messages()`/`on_message` semantics, existing
log-enabled delivery, chains, audit state, and all disruptive paths. This avoids
using the legacy view as a prerequisite for native-compatible host delivery.
For this previously absent delivery, occurrence indexes `retained_messages()`;
existing callbacks keep their prior legacy index semantics. Rustdoc states this
explicitly. Metadata bytes and ordinary match reason use the existing projection.

No dependencies, FFI, unsafe blocks/functions/impls or unsafe-dependent invariants
are changed or indirectly affected: the added branch invokes the existing safe
Observer API, with transaction-local borrowed message values, using existing panic
containment. Detector/header bridge inputs, lifetimes and contracts are unchanged.
This is an author impact inventory, not independent Safety clearance.

## Reproduction and evidence

```sh
bash verification/ordinary-label-delivery/run.sh /tmp/ordinary-label-delivery
cargo test -p modsec --locked --test message_logging
```

The runner compiles two public clients. Native uses released installed 3.0.17
`ModSecurity`, `RulesSet`, `Transaction`, default text and structured server log
callbacks, and the public retained vector. Rust uses `Engine::load`, transaction
phase processing, `Observer`, `messages()` and `retained_messages()`. It runs each
of 24 checked-in configurations as GET/OPTIONS/OPTIONS/GET: 96 transactions and
192 phase snapshots per mode. Labels are `nolog,auditlog`, `auditlog,nolog`,
`nolog`, `log`, `log,noauditlog`, `noauditlog,log`; each has phase 1/2 and bare or
literal message/data variants. The latter two controls preserve #1212's ordered
suppression/restoration, without changing legacy message retention.

`compare.py` asserts acceptance, phase outcomes, ordered structured callback and
retained fields, native text callback count/literal fields, fresh-transaction
isolation, and the unchanged Rust legacy-view cardinality. Native empty strings
and absent Rust optional fields normalize to empty for these fixed bare inputs;
this does not prove absent/empty field equivalence in general. Timestamps and
host formatting are not compared; raw text is retained.

Development evidence archive `0bd645a9-054d-4ba6-8cfe-d7f609282cbf`, SHA256
`211eeec6ee894fcd5b844ee488e9b4206660db1347529cd62e5f423769473a62`, retains all
baseline and after raw outputs, failed pre-repair regression, successful 213-test
message suite, commands and revision receipts. Baseline is the SHA above; working
after is `48aafb5028b4fe02923d979dfc672a3ca9d2146f`. All 24 comparisons agree after
the repair. Exact clean final-head build/test/Clippy/fmt evidence is reported
separately in the PR, not relabeled from development results.

Environment: Linux x86_64, rustc 1.100.1, Cargo 1.100.1, nightly rustfmt 1.12.0
(cb1dc3302d); inherited Cargo flags/target directory unchanged. `pkg-config` and
native runtime report ModSecurity 3.0.17; release tar SHA256 is
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.

## Limits

This is finite ordinary compatibility evidence, not full compatibility, an
unsafe proof, official-suite execution, random acceptance, or audit equivalence.
No claims for chains, disruptive rules, other engine modes, audit-enabled sinks,
phases 3–5, general text rendering, escaped/binary fields, or unrelated matcher
behavior. Gap closure awaits independent integrated confirmation.
