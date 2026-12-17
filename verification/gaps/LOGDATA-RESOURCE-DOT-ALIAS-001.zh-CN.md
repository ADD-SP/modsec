# LOGDATA-RESOURCE-DOT-ALIAS-001 — retained logdata 的 RESOURCE 点号别名

- **类别/状态：** 兼容性差距；实现已提供并附有参与设计的配对证据；独立验证与关闭仍待完成。
- **范围：** retained `logdata` 展开除既有 `%{RESOURCE:member}` 外，识别限定形式 `%{RESOURCE.member}`。仅增加此家族及分隔符别名；成员校验、不可用时的空展开和后续求值行为不变。成员名中的点号不会拆分，也不符合现有字面成员语法。
- **发现版本：** `a03736baf8572108138f6b3c9c77edfce0a4b2e5`。
- **公开发现：** #1007 评论 6383360210 报告未经修改的 v3.0.17 对点号形式成功，而当时 Rust 返回既存的 `InvalidMacro("RESOURCE.label")`。原报告者的客户端和输入在此不可用。
- **配对证据：** `evidence-t2074/` 保存重建的客户端、相同物理本地夹具、逐例原始输出、规范化观测与复现命令。参与者在这些材料上重跑了 `run.sh` 和 `compare.py`。固定 Rust BEFORE `9ae61fb1b3fb7a57d2228d6de3eacae555402233`、AFTER `5e10218d50dd08867095a12f79d4363d7a02d446` 与未修改的已安装原版 v3.0.17 对照：11 种支持配置、33 个事务、165 组有序消息快照在 native/AFTER 间一致。`dot.conf` 重现 BEFORE 的 `InvalidMacro("RESOURCE.label")` 及后续 `PreviousExecutionFailed`；native/AFTER 保留并读取 `label=quince`。混合大小写、冒号形式、未绑定/不可用读取、后续赋值、独立选择作用域、已存空值、后续规则读取、含点或格式错误成员、未知家族、内建/TX 控制及未存储控制均分别记录。均为重建的客户端和合成水果输入，不是原始 #1007 客户端或夹具。
- **重要溯源限制：** 配对 AFTER 测量止于 `5e10218d50dd08867095a12f79d4363d7a02d446`；当前 PR `6cfe806d2303f6e9deb516b15ae1d07b496f470f` 另含测试改动。本任务作者按证据记录的 BEFORE/AFTER 版本重跑客户端对照，未在当前 HEAD 重跑。此证据并非独立验证。
- **剩余差异（不可视为通过）：** `RESOURCE.label.part`、`RESOURCE..label` 等带点成员及空成员仍存在运行/加载差异；未知家族双方均拒绝；RESOURCE count 与非 TX 动态 `initcol` 仍是 Rust 限制；缺失 TX 宏控制的结果不同。详情见证据目录 README 和原始输出。未关闭任何无关差距。
- **Rust 回归：** `crates/modsec/tests/resource_binding_action.rs` 含混合大小写别名、冒号控制、缺失成员、后续选择器、未绑定和未知家族用例。
- **修复：** retained-logdata 展开中增加狭义限定前缀别名；不改变集合生命周期、绑定、TX 顺序或回退行为。
- **§6.4：** 未增加或修改 FFI/`unsafe`；影响分析未发现受影响的项目自有 unsafe 对象。仅使用既有安全 Rust 类型及集合 API。
