# 按模式选择的 TX 正则捕获

对于目标按模式选择 TX 键的普通正向 `@rx` 规则，匹配成员的成功正则捕获会成为该规则的捕获上下文。使用 `capture` 时，现有动作处理流程会在求值该规则的动作参数前，将完整匹配写入 `TX.0`、将第 1 组写入 `TX.1`；后续阶段可读取这些值。字面 TX 键是独立对照。非捕获规则、未匹配候选或不存在的选择器不会替换先前捕获；捕获状态仍限于事务，阶段行为保持不变。

永久 Rust 回归位于 `crates/modsec/tests/labels/tx_regex_numeric.rs`，可通过 `cargo test -p modsec --test label_semantics tx_regex_numeric` 选择。配对的隔离源码构建观测、物理规则夹具、有序原始输出、命令、版本及限制已提交至 `verification/gaps/TX-SELECTED-REGEX-CAPTURE-001/evidence/`（源归档 SHA-256 `37cb3fc2fb426855b60f10b080792fcbbe1647daf470ebd1594bc680fffa9d4b`）。其中 `REPORT.md` 和 `reproduce.sh` 说明对照方法。报告显示修复后 23 个夹具观测中有 22 个一致；另行标识的四次前向插入/顺序差异仍独立存在且未解决。本证据仅覆盖有限的合成水果标签一致性用例，不代表一般顺序兼容性。
