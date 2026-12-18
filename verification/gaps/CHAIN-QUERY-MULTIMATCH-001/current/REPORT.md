# Current ordinary query-member exclusion (T-2672)

Author measurement at production baseline
`dd33f44312c7eb75878142b81898e922a3695c55` (2026-12-18).
Independent confirmation remains pending. No production repair is indicated by
these fresh cases; the older blanket interior-propagation statement is stale in
this measured scope after the integrated member-round/channel corrections.

## Inputs, channels and results

Five complete configurations isolate a positive literal-key ARGS_GET regex
multiMatch at the starter, interior and terminal chain positions. Two additional
interior configurations isolate adjacent identity transformations and a changed
round returning to an earlier spelling. All labels are inert synthetic flowers.
Eight ordered fresh transactions per configuration reuse one compiled ruleset:
mixed case/open gate; mixed case/closed gate; lowercase; repeated physical values;
nonmatch; missing query key; uppercase; original positive case again.

All 80 configuration/mode/transaction observations agree through public APIs:
40 with no callback and 40 with a structured callback. Compare every ordered
retained ID/message/data, every structured delivery ID/message/data, five phase
outcomes and absence of intervention. A later native rule reads TX count, path,
child and capture through macro expansion. Rust additionally compares its host
TX view with that native readback. Native has no corresponding direct TX getter;
no private-state inspection is used. Empty fields alone map to absent Rust fields.
There is no timestamp/ID normalization in compared stdout. Raw native stderr is
retained separately but not treated as an error-log equivalence oracle.

Interior mixed case yields two empty starter-owned records and n=2,
path=/Orchid/orchid, capture=orchid before the late gate. A closed gate preserves
those records and writes, with child=0 and no completed-parent record. Adjacent
unchanged lowercase contributes only once; lower/upper/lower contributes four
rounds from Orchid. Repeated occurrences preserve their physical candidate order
and each occurrence's changed-round order. Terminal's closed gate stops before
the query member; starter's round writes survive a closed later gate. Completed
parent metadata and later TX readback remain separate from empty round records.
The missing-key and repeated positive transactions guard transaction isolation.

`chained_rules::current_query_positions` permanently compares all ten native
transcripts and all host TX readbacks. Its sixth test preserves rejection of a
multiMatch argument. Existing interior, structured-channel, terminal, scalar and
starter coverage is unchanged, including ignored historical witnesses.

## Reproduction

From the repository root:

```sh
bash verification/gaps/CHAIN-QUERY-MULTIMATCH-001/current/reproduce.sh /tmp/t2672-fresh
cargo test -p modsec --test chained_rules current_query_positions --locked
```

`native.cpp` is a source-only public C++ API client linked with installed pristine
v3.0.17, not production FFI. `versions.txt` verifies the Appendix A archive hash,
pkg-config version/flags and runtime version. The Rust regression is the fresh
public API client. Source rules, native stdout and raw native stderr are retained
next to it. No historical archives, external traffic, instrumentation or hidden
cases were used. This is finite ordinary functional QA, not security testing or
random acceptance.

## Scope and inventory

This excludes a currently reproducible ordinary single-key TX/capture interior
propagation difference in the listed cases only. It does not close explicit
member metadata, selector unions, negative operators, non-TX effects, other
families, audit serialization or error-log equivalence. It does not claim the
unavailable original historical input was reproduced. The broader gap stays open
with these limits, pending independent assessment.

Only safe tests and evidence/documentation change. No production source, public
contract, dependency, unsafe function/block/impl, FFI wrapper or resource/thread
invariant changes, directly or indirectly. No affected section 6.4 object was
identified; this is an inventory, not safety clearance.
