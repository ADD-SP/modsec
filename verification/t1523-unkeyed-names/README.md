# T-1523: unkeyed header-name retained context / 无键头名称保留上下文

## Scope / 范围

This is a paired reproduction of the public discrepancy class described in #793 comment 7757600160, not a byte-identical replay of that unavailable original fixture. `native/` contains the physical synthetic configuration and case table used by both implementations, plus the unmodified C++ public-API source. It exercises pass/log only, with synthetic fruit labels and no external traffic, intervention, or instrumentation. The Rust counterpart is `crates/modsec/tests/header_name_selectors.rs`, especially `unkeyed_header_name_match_context_keeps_selected_spelling_and_tx_snapshot`.

这是针对 #793 评论 7757600160 所述公开差异类别的配对复现，并非逐字节重放未提供的原始夹具。`native/` 保存两端共用的物理合成规则和事务表，以及未修改的 C++ 公共 API 源码。仅用合成果品标签及 pass/log，不发外部流量、不干预、不插桩。Rust 对应测试位于 `crates/modsec/tests/header_name_selectors.rs`，尤其是 `unkeyed_header_name_match_context_keeps_selected_spelling_and_tx_snapshot`。

## Reproduction / 复现

Native: from repository root, `verification/t1523-unkeyed-names/native/reproduce.sh` (requires installed ModSecurity and `pkg-config`). It rebuilds the C++ client with `c++ -std=c++17`, runs shared `rules.conf`/`cases.tsv`, and checks captured cases. The local run reported `ModSecurity v3.0.17 (Linux)`, loaded 14 rules, exit 0, and `PASS: ten measured native cases`.

Rust: `cargo test -p modsec --test header_name_selectors unkeyed_header_name_match_context_keeps_selected_spelling_and_tx_snapshot -- --exact` (or run the complete target as recorded below). Both clients consume physically equivalent rules and paired/reversed headers; the Rust test asserts direct MATCHED_VAR_NAME, MATCHED_VAR, and later TX snapshots for request and response, plus reverse ordering.

Native：在仓库根目录运行上述脚本（需要已安装 ModSecurity 及 `pkg-config`）。脚本以 `c++ -std=c++17` 重建客户端，使用共享 `rules.conf`/`cases.tsv` 并核验结果。本机报告 `ModSecurity v3.0.17 (Linux)`、加载 14 条规则、退出码 0、十个原生用例通过。

Rust：运行上述精确测试命令（或运行下方完整测试目标）。两端使用物理等价的规则和成对/反向头输入；Rust 测试断言请求及响应的直接 MATCHED_VAR_NAME、MATCHED_VAR 与后续 TX 快照，并包含反向顺序。

## Observations / 观测

On the paired `Fruit-Pear: Apple`, `fruit-pear: Banana` case, native request and response NAMES matches retain `...:fruit-pear` / `fruit-pear`; subsequent TX reads retain the same values. Reversing the entries selects `Fruit-Pear`. `t:lowercase` changes the retained MATCHED_VAR to lowercase but leaves MATCHED_VAR_NAME with original candidate spelling. Simple unkeyed interpolation is separately observed as the first candidate and is not equated with selected match context. The native matrix also covers duplicate/reverse, upper/lower, unique, fresh, missing, and empty-value cases; keyed NAMES and direct header-value controls are present. No general cross-group ordering is claimed.

在配对用例 `Fruit-Pear: Apple`、`fruit-pear: Banana` 中，原生请求及响应 NAMES 匹配保留 `...:fruit-pear` / `fruit-pear`；后续 TX 读取相同值。反转条目后选择 `Fruit-Pear`。`t:lowercase` 将 MATCHED_VAR 转为小写，但 MATCHED_VAR_NAME 仍保留候选项原始拼写。另行观察到简单无键插值取首候选，不将其等同于所选匹配上下文。原生矩阵还覆盖重复/反向、大小写组合、唯一、新鲜、缺失及空值；包含 keyed NAMES 和直接头值对照。不声称一般性的跨组顺序。

## Recorded Rust checks / Rust 检查记录

- Revision: implementation checkpoint `64beb82f590ed3c9c4589284a5d01edb9d8b4f53` plus this test/evidence change (checkpoint recorded with PR).
- `cargo test -p modsec --test header_name_selectors`: 6 passed, 0 failed, including the new paired request/response retained-context regression.
- Native command above: exit 0; `check.py` PASS, ten cases. The fixture documents its installed native client and exact local build/runtime data in the original study evidence; the supplied public fixture does not include #793's original literal artifact.

- 修订：实现检查点 `64beb82f590ed3c9c4589284a5d01edb9d8b4f53` 加本次测试/证据变更（随 PR 保存检查点）。
- `cargo test -p modsec --test header_name_selectors`：6 通过、0 失败，含新增请求/响应配对保留上下文回归。
- 上述原生命令：退出码 0；`check.py` 十用例通过。夹具记录原生客户端及本地构建/运行信息；本次供应的公开夹具未含 #793 原始字面材料。

Unresolved: this is a regression and public-class reproduction, not independent review; no claim about unavailable original fixture byte identity, full v3.0.17 coverage, or cross-group collection order.

未决：这是回归及公开差异类别复现，非独立审查；不声称与未提供的原始夹具逐字节相同、覆盖完整 v3.0.17 或确定跨组集合顺序。
