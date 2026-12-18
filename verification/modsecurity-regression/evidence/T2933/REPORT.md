# T-2933 full REG paired campaign

Author-run evidence only; not a §2.2 switch decision, complete semantic compatibility claim, or Gap closure.

## Reproduction

At checkout `8dc3adb58cf80f21294495814787e83016c6e4a9`, with the Appendix A v3.0.17 archive and installed fixtures:

```sh
CARGO_NET_OFFLINE=true cargo build -p modsec-reference-regression-replay --locked --offline
python3 verification/modsecurity-regression/paired.py \
  /opt/modsecurity-3.0.17/test/test-cases/regression --complete-inventory \
  --rust target/debug/modsec-reference-regression-replay --output /tmp/T2933-full
```

The campaign exited 1 because Rust original assertions failed; it did not report a process/harness fault. It retained all 780 staged originals and paired 776. Four records were explicitly held because they require forbidden external-resource traffic. Every paired record is conservatively held for the overall §5.3 result (`partial_observables_not_full_compatibility`); assertions remain independently classified and are not promoted to full compatibility.

| Inventory accounting | Count |
| --- | ---: |
| Official original records | 780 |
| Paired native + Rust executions | 776 |
| External-resource held | 4 |
| Native assertion outcomes (paired) | 776 pass |
| Rust assertion outcomes (paired) | 142 pass, 569 fail, 65 held |
| Harness/process faults | 0 |

The durable artifact `6f826f81-b552-47f3-b242-c5aa1a31c535` (SHA-256 `6446a26d771fcc04c0cc29ef851031cb1cac19f90dfe95778d62490be22654a3`) contains the full manifest, per-case joined records, unchanged original inputs, exact commands, raw side outcomes, binaries, isolation/effect records, and source snapshots. The per-case `results.jsonl` joins each stable case ID to original expectations, each engine's actuals/checks, and comparison/hold status. Campaign manifest records exact source/binary/environment hashes and assertion counts.

Observed Rust differences remain findings for traceable follow-up, not production repairs in this task. The report's bounded observable coverage retains explicit holds for partial observables, audit/error/debug equivalence, metadata/collections and native phase-return projection. A failed assertion is an observed difference, not a complete explanation of root cause. Four external-resource cases are unexecuted, not passing. No original predicates, inputs, or expected values were altered.

No §2.2 switch readiness or full compatibility is claimed. Gaps remain open; the four held cases and unobserved §5.3 channels remain outstanding.
