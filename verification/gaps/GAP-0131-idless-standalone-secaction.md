# GAP-0131: standalone SecAction without a declared ID

**类别 / Category:** semantic gap; **状态 / Status:** fixed in this branch, pending independent verification.  
**发现提交 / Found at:** `a3f251fad0f69b1009fe02ba5d1de755cd8cb15f` (public report);  
**修复工作区 / Fix workspace:** T-1831, branch head recorded in Git.

## Reproduction and evidence / 复现与证据

Public original: [comment 7773457818 on PR #905](https://github.com/ADD-SP/modsec/pull/905#issuecomment-7773457818), whose minimal input is preserved verbatim as `T-1831-idless-evidence/configs/00-published-minimal.conf`. It documents native v3.0.17 accepting this standalone action and Rust rejecting it for missing ID. The four larger public configurations' original archive was inaccessible; do not claim the new matrix is byte-identical to those cases.

Participating native-side measurements (not independent review) are retained under `T-1831-idless-evidence/`: same physical config and ordered synthetic transaction inputs, native public API client source, raw stdout/stderr, case summary, environment/version/provenance, and commands in `REPORT.md`. The archive SHA-256 before extraction was `ef86a1ed16ce5944f59d8f5ba8f82ccb3fa7df7bee091530fb149e8759b3382a`. Native is the installed public v3.0.17; verified source matches the published tarball. No traffic, security testing, intervention or engine instrumentation.

Measured native behavior: ID-absent `SecAction` loads, runs and exposes numeric rule ID 0 in retained messages and host `RuleMessage`; explicit `id:0` also projects 0, while inventory distinguishes absent (`None`) from explicit zero (`Some(0)`). `id`, `id:`, and `id:apple` remain rejected. `SecRule` without ID or with zero remains rejected. Multiple idless actions are retained independently. Late phase defaults determine logging eligibility, TX writes execute in declaration order, phase-5 actions run, and new transactions do not inherit TX state. Per-case outputs and limitations are in `summary.json` and `REPORT.md`.

Existing conflicts resolved by measurement: `default_action_setvar.rs` asserted that `SecAction "setvar:TX.fruit=apple"` without either ID or phase should fail; `phase1.rs` asserted `SecAction "phase:1"` should fail. The reference client accepted both exact inputs (`LOAD 1 ERROR ""`) and completed phase 1. Reproducers/raw outputs are `configs/35-noid-no-phase.conf` and `configs/36-noid-phase-only.conf`. The stale expectations now assert admission; no other coverage was removed.

## Rust implementation and regression / Rust 实现与回归

The engine now permits absent IDs only for standalone `SecAction`. The stable public `RuleMessage.rule_id` projection remains numeric and uses the observed native value 0; enrollment metadata preserves the distinction without inventing a different visible identity. Existing `SecRule` ID validation is unchanged.

Permanent tests: `crates/modsec/tests/enrolled_rules.rs` covers absence versus explicit zero and malformed ID/SecRule rejection. `crates/modsec/tests/idless_standalone_action.rs` loads the exact published minimal and exact physical `10-new-log-p1.conf`, verifies execution and ordered TX values, late-default logging, retained message content, and repeated fresh transactions. These do not claim full parity for every field in the native matrix.

Commands on branch revision (author run):

```sh
cargo test -p modsec --lib --locked
cargo test -p modsec --test enrolled_rules --test idless_standalone_action --locked
```

Both passed: library 269 tests; focused integration targets 5 tests. Native raw output replay check: `client configs/00-published-minimal.conf inputs.tsv`; stdout matched archived `raw/00-published-minimal.conf.stdout` byte-for-byte. `REPORT.md` contains native build/run commands and paired case links. Independent review/verification is pending; do not close this Gap until independently confirmed and regression retained.

## 中文说明

原生 v3.0.17 接受不带 ID 的独立 `SecAction`，执行该动作并在保留消息和宿主日志中观察到 ID 0；这不是 Rust 臆造的身份。规则清单仍区分未声明 ID 与显式 `id:0`。`id`、空值及非法值继续报错；`SecRule` 的 ID 要求不变。默认动作在配置后段定义时仍影响前面动作的日志选择。动作按声明顺序修改 TX；phase 5 执行；独立新事务不继承 TX 状态。上述各项依据仅限存档夹具实际测量范围。

原始公开最小复现、参与者的原生 v3.0.17 源码、物理配置、事务顺序、原始输出和来源说明均保存在 `T-1831-idless-evidence/`。新构造的合成矩阵不是对缺失的四个旧公开配置逐字复原。作者回归见上文；当前状态等待独立复验，不能据此宣称问题已关闭。
