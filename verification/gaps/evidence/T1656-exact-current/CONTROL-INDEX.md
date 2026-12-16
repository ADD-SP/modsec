# T-1656 control-to-observation index / 控制与观测索引

Evidence bundle is standalone: `fixtures/` contains the identical physical SecAction/SecRule configs; `raw/` contains separate native, before, and after public-client output records per fixture (and stderr where emitted); `native-client.cpp`, `rust-client.rs`, `run.py`, `transactions.tsv`, `README.md`, and `summary.txt` preserve source, sequence, commands/environment and aggregate results. This index maps each requested control to the fixture records; filenames are stable observation IDs. Exact archive received SHA-256 `bde66eb1a3bfbc5c3864376753addd62518ec89050e1d048c7b579a44b30c6d0`; extracted product and fixtures are those in this directory. No binaries or instrumentation are included.

## Matrix / 矩阵

| Dimension | Fixture IDs (each resolves to `fixtures/<ID>.conf` and corresponding `raw/<ID>.*.out`) | Result interpretation |
|---|---|---|
| SecAction / SecRule, first / last action ordering | `action-first-*`, `action-last-*`, `rule-first-*`, `rule-last-*` | Shared physical rule/action layout and reordered action controls; raw output per client. |
| Ordinary literal extra equals | `action-first-literal-extra`, `action-last-literal-extra`, `rule-first-literal-extra`, `rule-last-literal-extra`; original report `original-808` | Native rejects / BEFORE accepts on affected assignment forms; AFTER follows native. |
| RHS quoted extra equals; plain and macro | `*-rhs-extra`, `*-rhs-macro-extra`, `*-rhs-original`; plus `original-852-argument-value-quoted` | Quoted-RHS admission subset, separate from #808 ordinary literal observation; AFTER follows native on all measured cases. |
| Whole-assignment quoted simple controls | `*-whole-simple`, `original-852-whole-quoted-simple` | Supported simple form control; preserve acceptance. |
| Whole-assignment quoted extra equals | `original-852-whole-quoted-extra` | Distinct from a quoted RHS; recorded independently. |
| Macro controls | `*-macro-extra`, `*-whole-macro-extra`, `*-matched-extra`, `*-matched-colon`, `*-macro-slash` | Ordinary/matched macro and colon/slash controls; do not infer a runtime defect from load-only outcomes. |
| Colon controls | `*-literal-colon`, `*-matched-colon`, `*-macro-colon`, `original-852-quoted-action-colon` | Colon variants separately observed. |
| Simple assignment / preservation | `*-literal-simple`, `*-rhs-simple`, `*-whole-simple`, `*-rhs-original` | Simple single-equals controls, no generalized rejection intended. |
| `msg` / `logdata` ordinary `=` text | Not present in the archived 66-fixture matrix. | This dimension is explicitly unmeasured; do not infer behavior from other action values. |
| Hit / miss / fresh; readbacks | `transactions.tsv` drives `hit`, `miss`, `fresh` requests; raw transaction output files for executable accepted configs carry stage/readback observations | Same sequence to native and Rust clients; rejected-load configurations have no runtime result and are not counted as runtime comparisons. |

The request also called for explicit readbacks; the archive records transaction client output but does not provide separately labeled readback assertions for every fixture. These are evidence limits, not claimed controls. msg/logdata-equals and per-control readbacks need targeted measurements against shared physical fixtures before claiming coverage. Every measured row is directly inspectable in its raw file; `normalized.json` joins exact fixture names to client results. `summary.txt` reports load agreement 40/66 before and 66/66 after; full observed result agreement 38/66 before and 64/66 after. Remaining two are the separately observed SecAction matched-colon `MATCHED_VAR_NAME` runtime difference, not load admission. Avoid conflating that issue with either extra-equals finding. This finite targeted matrix is not exhaustive compatibility proof.

每项控制均可由表中稳定夹具名直接定位：`fixtures/` 为相同物理配置，`raw/` 保存原生、修复前及修复后客户端逐例记录，`normalized.json` 按夹具汇总双方结果。`transactions.tsv` 为 hit/miss/fresh 输入序列；对加载拒绝用例不产生运行时比较。加载一致率为 40/66（修复前）、66/66（修复后）；全部可观察结果一致率为 38/66、64/66。剩余两项是单独记录的 SecAction matched-colon `MATCHED_VAR_NAME` 运行时差异，不是加载差异。有限定向矩阵不代表完整兼容性证明。
