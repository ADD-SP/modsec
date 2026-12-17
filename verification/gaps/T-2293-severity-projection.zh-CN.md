# T-2293 — 普通严重级别元数据投影

状态：作者侧公开接口对照报告称限定范围的 lowering 差异已修复；独立审查尚未完成。完整对照归档已记录如下，但当前检出无法访问。

## 范围与复现

持久化 Rust 回归位于 `crates/modsec/tests/compiled_metadata_native_fixtures.rs`（测试 `ordinary_severity_labels_are_retained_and_projected_from_secaction_and_secrule` 与 `phase_default_severity_labels_numeric_values_and_rule_override_are_retained`）。运行：

```sh
cargo test -p modsec --test compiled_metadata_native_fixtures
```

测试覆盖八种规范普通严重级别标签、大小写变体、0–7 数值、规则显式覆盖、阶段默认严重级别继承、所选公开 `RuleLabel` 读取结果，以及合成的本地 pass/log 规则保留的消息严重级别。SecRule 和 SecAction 对负数、小数和非数字严重级别均报告加载错误；数值 8 仍被接受。配对探测报告指出此前 Rust 的 SecRule/SecAction lowering 接受 -1，而 v3.0.17 拒绝；共同解析器现已在三个 lowering 路径中拒绝负数值。另报告省略严重级别时公开 native 读取值为 0、Rust 为 None；此项独立投影差异未在此修改，待依据源码报告评估。本回归不断言有序消息及关联数据。

未修改生产 lowering：当前 Rust 路径测试通过。未测试独立审计输出或目的地。这些值属于普通规则元数据，不代表宿主效果。


## 配对对照（作者证据，非独立）

Agent-5424 报告称：两个公开接口客户端读取相同的 226 个物理夹具文件（逐文件 SHA-256 一致），对照未经修改、已安装/运行的 ModSecurity v3.0.17。任务 fork 为 `34482c9ce239322e5d5be15df22922aa3a923cb2`；BEFORE 使用该源码，AFTER 使用 `ff10853561a55c7d198bbbd4e310576c8c10c710`。源码证据归档为 `4dd8c2e3-6c37-45fd-a3c1-df433a6f8a3d`，SHA-256 `f2ee6434477b5847eea98b260a7d61b184df51afc4847ed24f82338c0ac49e34`，80,911 字节。据报告包含 native/Rust 客户端、夹具、BEFORE/AFTER 原始及规范化输出、断言、构建日志和脚本。作者无法读取该归档（`download_artifact` 返回 unavailable），因此夹具字节和完整实际输出文件未随此 PR 入库；这是明确的证据归档限制。

归档所述复现：将 `rust.rs` 复制到 `crates/modsec/examples/t2293_observe.rs`；运行 `cargo build --locked -p modsec --example t2293_observe`；用 `c++ native.cpp $(pkg-config --cflags --libs modsecurity)` 编译；分别运行 `run.py <rust-client> before` 和对应的 `after` 命令；再运行 `assert.py`、`assert-after.py` 和 `compare.py`。报告的独立字面断言共 452 项：BEFORE 450 通过、2 失败；AFTER 452 通过。BEFORE 两个失败为 Rust 的 SecRule/SecAction 接受显式负严重级别 `-1`，native 拒绝；AFTER 双方均拒绝。双方接受数值 8。另有 54 项省略严重级别的结果须区分：native 公开读取为数值 0，Rust 为 `None`，未将其宣称为一致。报告称其他标签/大小写、0–7 数值、phase 1/2 默认继承、显式覆盖、不匹配、独立 GET/POST/GET 事务均匹配，`RULE.severity` 宏 logdata 均为空。native 返回值与 Rust `Continue` 分别观测；不声称宿主日志投递、审计序列化或内部顺序等价。该作者证据不替代独立审查。
