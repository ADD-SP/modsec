# T2838-TX-COUNT-CAPTURE-001

- Category: semantic difference; status OPEN.
- Observed baseline: `f0f4cdafcf2447e3d4be0454cd8eaad6e0a6c284`.
- Reproduced during T-2838, still present in `67448a131d21fb960dfb8f6996001227701e7f84`.
- Scope: preexisting accepted `&TX:fruit @rx ^([0-9]+)$` with `capture`.
  Missing TX member counts as zero. Native logs `0|0|0` for
  `MATCHED_VAR|TX.0|TX.1`; Rust logs `0||`.
- Root cause: separate `RuleCondition::TxCount` regex dispatch does not commit
  capture ranges. Distinct from RequestCount admission repaired in T-2838.
- Evidence: `verification/regex-count-admission/exploratory/tx-capture.*`.
  Run the two clients from that directory's parent README against the `.conf`
  with URI `/`. No instrumentation or external traffic.
- Fix and independent verification: HELD. Not included in T-2838's repair claim.

## T-2851 capture repair and retained boundary

- Fixed-main reproduction: `ebf56700fc911c6e59ed9756e267a952526f665f`.
  `verification/tx-count-capture/before/` preserves unchanged original input,
  both results and ordinary ID/key/value variants. Native original reports
  `0|0|0`; Rust reports `0||`. Original source is byte-identical to the earlier
  exploratory witness; transactions use `/`, `/garden?petal=Rose`, `/`.
- First repair: `f13165546cef25aa06f75a3b0b19e4fc0db2f35b` publishes
  successful TX-count regex captures before condition negation, metadata and
  actions, including runtime operand expansion. Unmatched optional groups keep
  prior values. No RequestCount/@rx admission or target updates are modified.
- Existing separate boundary: `multiMatch` TX counts are rejected by the compile
  guard, while native accepts and publishes distinct round metadata and actions.
  Saved `rounds*`, `numeric-rounds` and `string-rounds` inputs show this missing
  admission/scheduling capability. Those are **not fixed or passing** by the
  independent capture repair. They remain outstanding, with the original Gap
  OPEN and scoped independent capture verification pending.
- Additional permanent grouped regressions protect zero-length capture ranges,
  capture publication in a failed chain starter and transformed terminal-chain
  counts. Native and Rust match in these three ordinary fixtures.
- Author paired result: 19 scoped file pairs / 51 transactions / 2 rejection
  pairs, zero scoped differences. Full saved replay still fails the five
  multiMatch inputs; `compare.py --include-outstanding` reports them explicitly.
  Both original failure and repaired output remain under the evidence directory.
- Unsafe/FFI: changed TX-count dispatch is safe Rust; existing safe regex capture
  APIs reach the unchanged third-party PCRE2 backend. Flagged for independent
  Safety impact inventory; no self-approval or object exclusion is claimed.

## T-2865 standalone round extension (independent verification pending)

- Preserves the earlier capture-only repair and all original failure evidence.
- The five separately saved TX-count multiMatch discrepancies are addressed by
  bounded standalone positive non-disruptive admission and owned successful-round
  context/capture dispatch. Chains, negation, disruptive multiMatch and unrelated
  selectors remain outside this extension; RequestCount/appended targets unchanged.
- Author source checkpoints: `8305996b3f40d5f8d7409e8f0c564b53db78c0de`,
  `a6279c4fc9ad62fe77e56f964c578084b6c7f4c3`.
- Evidence: `verification/tx-count-multimatch/README.md`, original five inputs and
  paired outputs, plus optional-capture/unchanged-transform boundary witnesses.
  Seven round fixtures / 21 transactions agree in author checks; the full earlier
  fixture replay also agrees. Permanent tests: `request_count::tx_multimatch`.
- Status remains **OPEN** until scoped independent verification on the published
  current head. This is not closure of all count/multiMatch behavior.

### T-2865 incremental capture-isolation review witness

- Reviewed baseline `a44b8bc818cbd87096906df3705f0603c70de84c`; author witness
  checkpoint `ad9dafa2ff221a0dbc6631b209a70283f4c623eb` adds permanent
  `distinct-rounds` input and both raw public-API outputs, with regression under
  `request_count::tx_multimatch`. Original evidence is retained unchanged.
- Potential cross-round capture leakage was not reproduced: on subjects
  `0 → 30 → 0`, group 1 changes `0 → 3 → 0`, while group 2 appears only in
  the second round and correctly retains its value in the third. Native 3.0.17
  and Rust agree on retained messages, action accumulation and later readback.
- No production correction is indicated by this witness. Existing TxCount
  per-context capture pairing is already indexed at delivery. Refer to bilingual
  `verification/tx-count-multimatch/README*` and `reproduce.sh` for commands and
  limits. This is author evidence; OPEN pending independent incremental review.
