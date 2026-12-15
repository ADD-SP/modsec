# 跨阶段 XML 参数来源投影

范围：一个良性、非空的嵌套 XML 叶节点 `<root><fruit>apple</fruit></root>`，字面 URI 为 `/fruit`，**不含查询组件**。未修改的 v3.0.17 参考实现通过公开 C++ 事务和集合 API 测量。精确配置、请求体、类型、可执行源码、环境/来源、原始输出及复现脚本保存在 `xml-args-stage-fixtures/`；配对 Rust 原始输出也在其中。

XML `On` 和 `OnlyArgs` 下，参考实现的 phase 2、3、5 均观察到 `ARGS=xml.root.fruit=apple`、`ARGS_NAMES=xml.root.fruit`、`ARGS_POST` 为空、`ARGS_COMBINED_SIZE=19` 字节。阶段 2、3、5 的宿主读取结果一致。配对 form 控制的值进入 `ARGS_POST`，JSON 控制进入 `ARGS` 且不进入 `ARGS_POST`，体现来源区别。动作仅为合成的 pass/log。

配对 Rust 永久回归 `xml_projected_arguments_survive_later_phases_and_host_readback` 使用相同 XML 请求体、无查询的 `/fruit` URI、处理器、`On` 设置及普通阶段顺序。它验证 phase 2 求值、响应头处理时 phase 3 求值、日志处理时 phase 5 求值，并验证公开宿主读取及 `ARGS_POST` 不包含该值。此前关于 Rust phase 5 规则不匹配的描述有误：现有 Rust 跟踪在 phase 5 规则 `209981` 上拒绝请求，与参考实现相符。该差异声明已撤回；此结果不代表完整 XML 兼容性。空叶节点和 phase-5 边界情况不在范围内。

较早的原生 `?query=pear` 结果及 URI 不匹配的 Rust 运行不可比较。先前混合来源/查询读取尝试及局限另存于 `MIXED-SOURCE-QUERY-OPEN.md`，不能据此推断本范围内行为，也不阻塞本 XML-only 结论。

在提供的环境中运行原生对照：`cd verification/gaps/xml-args-stage-fixtures && ./reproduce.sh`。从仓库根目录运行 Rust 回归：`cargo test -p modsec --locked --test request_fields xml_projected_arguments_survive_later_phases_and_host_readback -- --nocapture`。参考实现和 Rust 测量由作者执行，非独立验证。
