# T-2293 — 普通严重级别元数据投影

状态：作者侧公开接口对照报告称限定范围的 lowering 差异已修复；独立审查尚未完成。复现材料现已入库于 `verification/evidence/T-2293/`，包括 226 个夹具、SHA-256 清单、公开接口客户端、回放/断言脚本、版本和前后原始及规范化结果。

## 范围与复现

持久化 Rust 回归位于 `crates/modsec/tests/compiled_metadata_native_fixtures.rs`（测试 `ordinary_severity_labels_are_retained_and_projected_from_secaction_and_secrule` 与 `phase_default_severity_labels_numeric_values_and_rule_override_are_retained`）。运行：

```sh
cargo test -p modsec --test compiled_metadata_native_fixtures
```

测试覆盖八种规范普通严重级别标签、大小写变体、0–7 数值、规则显式覆盖、阶段默认严重级别继承、所选公开 `RuleLabel` 读取结果，以及合成的本地 pass/log 规则保留的消息严重级别。SecRule 和 SecAction 对负数、小数和非数字严重级别均报告加载错误；数值 8 仍被接受。配对探测报告指出此前 Rust 的 SecRule/SecAction lowering 接受 -1，而 v3.0.17 拒绝；共同解析器现已在三个 lowering 路径中拒绝负数值。另报告省略严重级别时公开 native 读取值为 0、Rust 为 None；此项独立投影差异未在此修改，待依据源码报告评估。本回归不断言有序消息及关联数据。

生产修复将三个 lowering 路径的普通严重级别解析统一，并拒绝负数值。未测试独立审计输出或目的地。这些值属于普通规则元数据，不代表宿主效果。


## 配对对照（作者证据，非独立）

Agent-5424 报告称：两个公开接口客户端读取相同的 226 个物理夹具文件（逐文件 SHA-256 一致），对照未经修改、已安装/运行的 ModSecurity v3.0.17。任务 fork 为 `34482c9ce239322e5d5be15df22922aa3a923cb2`；BEFORE 使用该源码，AFTER 使用 `ff10853561a55c7d198bbbd4e310576c8c10c710`。源归档 SHA-256 为 `1629daa0314543d0d01be3c20623df0c230f50b15c28b3d2d30aedd48a99f609`，现已将其内容提交。226 个夹具的清单校验通过。对保存结果回放：`assert.py` 报告 BEFORE 450/452（两项失败均为显式 -1 的 Rust 加载），`assert-after.py` 报告 AFTER 452/452；`compare.py` 确认输入未变且只有两个 Rust 结果变化。这验证保存的输出与断言，并非重新运行两个客户端。修复后加载无差异。省略严重级别仍有 54 项实际消息表示不同；将 Rust `None` 映射为 native 0 是额外投影，不能称为精确相等。

回放命令见 `verification/evidence/T-2293/README.md`；该目录包含纯源码客户端和脚本。native 客户端通过 pkg-config 链接本地未修改的 ModSecurity。记录的运行时/构建版本和原始公开输出均保留。断言分别检查有序消息、上下文、关联数据、阶段、严重级别、事务返回和 GET/POST/GET 隔离。native 返回值与 Rust `Continue` 分别观测；不声称宿主日志投递、审计序列化或内部顺序等价。该作者证据不替代独立审查。
