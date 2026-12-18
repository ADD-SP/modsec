# T2857-REQUEST-COUNT-CAPTURE-001

- Category: pending investigation / historical verification evidence deficiency.
- Status: OPEN; not author-closed.
- Reported source: public #1373 comment 7834722188, reported main
  `ebf56700fc911c6e59ed9756e267a952526f665f`.
- Investigated main: `76eb179f4bd72b3ab0df65c68835918d9baace9c`.
- Claim: ordinary mango request-count regex capture TX.1 absent in Rust for
  cardinalities 1 and 2, present in native v3.0.17 callbacks/logdata.
- Original artifact is summary only; exact original source and raw observations
  are absent. Preserve it verbatim as
  `verification/request-count-capture/original-report.txt`. No exact original
  replay or identification of its adapter fault is possible from that artifact.
- Reconstruction and reduced hypothesis: inputs/reconstructed.conf and
  inputs/reduced.conf in that directory. They are explicitly not original bytes.
- Actual paired observations: baseline both emit capture logdata 1|1|1 / 2|2|2;
  direct TX.0/TX.1, setvar copy and downstream TX predicates agree. Expanded
  18-file-pair/80-transaction/two-rejection matrix has zero scoped differences.
  Raw first and expanded observations: before/ and after/. Commands/limits in
  README.md. No production fix; existing RequestCount capture code already works
  for this bounded ordinary scope. Public historical assertion needs correction,
  not a speculative engine patch.
- Separate demonstrated adapter fault: assumed WORK/target/debug executable
  location is wrong under inherited CARGO_TARGET_DIR. The new adapter selects
  Cargo's actual compiler-artifact executable and checks source dependency path;
  this does not establish causation for the original cargo-run narrative.
- Permanent regressions: request_count::capture_readback (normal/count-zero,
  state isolation, callback/retained/direct/downstream checks, no-capture/error).
- Independent reconciliation / disposition: pending. TxCount #1379 and target
  updates T-2853 excluded; do not merge their observations into this record.
