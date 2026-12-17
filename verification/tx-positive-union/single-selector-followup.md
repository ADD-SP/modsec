# Single-selector admission follow-up

Source: PR #1241 review 6400975220 disclosed a failure of the existing
`whole_tx_does_not_admit_invalid_selectors_or_actions` assertion for `TX:/`.
No positive evidence is taken from that overbroad run. The existing assertion
and test remain unchanged.

Static comparison: task fork e5e2147632c78517bb7d7f36f9da2c1a0a6cc5d9
`compile.rs` selected `TxSelected` only for whole TX or `tx_regex.is_some()`.
For `/`, stripping the opening delimiter leaves an empty string with no closing
delimiter, yielding None; scalar `TxReference::parse_rule` rejects `/`.
Head 2572b0ead5aff86287c868a16b59533701ecf3d7 instead selected this path for
`tx_pattern_targets.is_some()` and lowered `/` as a literal. This is an introduced
regression, not a reinterpretation of the earlier assertion.

A new isolated public-API test repeats only the reported ordinary load:

```text
SecRule TX:/ "@streq pear" "id:248020,phase:1,pass"
```

Command (inherited Cargo settings):

```sh
cargo test -p modsec --test label_semantics --locked tx_positive_union::lone_slash_selector_preserves_single_target_rejection -- --exact
```

Before fix: exactly 1 test ran, failed because load succeeded; 127 filtered out.
Raw receipt: artifact `2c2fe523-46da-4814-8805-ddd3c0cbaf96`.
Fix requires distinct opening and closing delimiters in pattern admission;
`//` remains eligible as before. No new native comparison or general grammar
claim is made. Only this isolated new test and the previously authorized ordinary
regressions are selected for the follow-up. No whole module or wildcard run.
Exact-head after-fix receipts are published separately on the PR.

## 中文说明

PR #1241 审查 6400975220 披露原有 `TX:/` 拒绝断言失败。静态对照任务基线
与 2572b0e 确认此回归由本 PR 引入：新的分支条件使单个斜杠进入集合投影，
随后被当作字面量。原有断言保持不变；新增独立公开 API 测试只重现这一普通
加载输入，修复前确实失败。修复要求模式具有两个独立分隔符，保留 `//` 的原有
准入路径。不采用越界整套运行的任何正面结果，不重跑整模块，也不宣称完整语法
兼容或新增原生对照结论。修复后精确提交的检查收据另记于 PR。
