# 跨阶段 XML 参数来源投影

范围：一个良性、非空的嵌套 XML 叶节点 `<root><fruit>apple</fruit></root>`，字面 URI 为 `/fruit`，**不含查询组件**。未修改的 v3.0.17 参考实现通过公开 C++ 事务和集合 API 测量。精确配置、请求体、类型、可执行源码、环境/来源、原始输出及复现脚本保存在 `xml-args-stage-fixtures/`；配对 Rust 原始输出也在其中。

XML `On` 和 `OnlyArgs` 下，参考实现的 phase 2、3、5 均观察到 `ARGS=xml.root.fruit=apple`、`ARGS_NAMES=xml.root.fruit`、`ARGS_POST` 为空、`ARGS_COMBINED_SIZE=19` 字节。阶段 2、3、5 的宿主读取结果一致。配对 form 控制的值进入 `ARGS_POST`，JSON 控制进入 `ARGS` 且不进入 `ARGS_POST`，体现来源区别。动作仅为合成的 pass/log。

配对 Rust 永久回归 `xml_projected_arguments_survive_later_phases_and_host_readback` 使用相同 XML 请求体、无查询的 `/fruit` URI、处理器、`On` 设置及普通阶段顺序。它验证 phase 2 求值、响应头处理时 phase 3 求值、日志处理时 phase 5 求值，并验证公开宿主读取及 `ARGS_POST` 不包含该值。此前关于 Rust phase 5 规则不匹配的描述有误：现有 Rust 跟踪在 phase 5 规则 `209981` 上拒绝请求，与参考实现相符。该差异声明已撤回；此结果不代表完整 XML 兼容性。空叶节点和 phase-5 边界情况不在范围内。

较早的原生 `?query=pear` 结果及 URI 不匹配的 Rust 运行不可比较。先前混合来源/查询读取尝试及局限另存于 `MIXED-SOURCE-QUERY-OPEN.md`，不能据此推断本范围内行为，也不阻塞本 XML-only 结论。

在提供的环境中运行原生对照：`cd verification/gaps/xml-args-stage-fixtures && ./reproduce.sh`。从仓库根目录运行 Rust 回归：`cargo test -p modsec --locked --test request_fields xml_projected_arguments_survive_later_phases_and_host_readback -- --nocapture`。参考实现和 Rust 测量由作者执行，非独立验证。

## Phase 5 规则分派补充

原版补充证据归档 `xml-args-stage-fixtures/phase5-native-evidence.tar.gz`复用完全相同的 On/OnlyArgs 规则文件，先用 apple，再用全新 pear 事务；URI `/fruit`、POST、HTTP/1.1、XML Content-Type 及有序阶段调用均相同。观测到实际 Phase 5 消息（并非根据宿主读回推断）：apple 命中 119000、119001、119003、119010、119011、119012、119020；新 pear 命中 119001、119010、119011、119012、119020。对应计数为 1/1/0，合并大小分别为 19/18。新 pear 事务没有命中 apple 值规则。审计日志已关闭；默认服务端警告已保存在原始证据归档中。归档 SHA-256：`a947914c84b74d700f82a3a5fe7da01add7e105fdcc5d736c32d8b55bdb1872a`。在提供的原版环境中解压后运行 `cd t1284-native && ./reproduce.sh && python3 check_outcomes.py` 可复现。

Rust 回归现也覆盖 `OnlyArgs` 的 Phase 5 `ARGS:xml.root.fruit` 分派：apple 正向匹配、新 pear 独立负向控制及宿主读回。它不是与原版完全相同规则文件的配对重放：Rust 当前会因夹具中的 `&ARGS` 计数目标而拒绝加载（第 13 行：`unsupported count target`）。因此本补充确认了原版 Phase 5 行为，并分别保护 Rust 分派行为，但不能证明 On/OnlyArgs 的完整配对兼容性，也不足以支持引擎修改。该计数目标不属于本次 XML 差异范围，仍是明确的对照限制。本结果不推断解析器、FFI、外部路径/实体或参数上限行为。

**已确认的加载差异（与 Phase 5 语义不同）：** 上述完全相同的 On/OnlyArgs 组合夹具（包括第 13 行的 `&ARGS` 计数目标）被未修改的 v3.0.17 原版接受，而 Rust 因 `unsupported count target` 拒绝。原版加载及后续 Phase 5 观测保存在原生复现归档中；Rust 拒绝可由 Rust 回归夹具复现。原生归档 SHA-256 为 `a947914c84b74d700f82a3a5fe7da01add7e105fdcc5d736c32d8b55bdb1872a`；解压后运行 `cd t1284-native && ./reproduce.sh && python3 check_outcomes.py`。Rust 回归命令：`cargo test -p modsec --locked --test request_fields xml_projected_arguments_survive_later_phases_and_host_readback -- --nocapture`。这仅确认规则加载接受性差异，不能证明配对的 Phase 5 执行结果。不涉及参数上限、解析器/FFI、外部实体/路径或恶意输入。
