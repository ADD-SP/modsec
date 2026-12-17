# 命名 URL 编码 POST 候选项效果 — T-2245

## 结果与范围

本快速迭代增量将现有普通单命名请求参数效果路径扩展到 `ARGS_POST`，并采用原生实现的同键候选项顺序。实现仅修改 evaluator，不改变 readback 投影。永久回归测试位于现有 `readback` 集成测试二进制中。

参与设计的 Designer 使用源代码构建的前后对照，复现了公开 #1068 评论 #7799549577 中的合成水果标签 pass/log 示例。任务基线 `abf35202bc2eca5561250d2e1a66e056caae4e34` 上，普通表单流和依赖 capture 的流均不一致，GET 对照一致。在 `45d173f868d6e38344b6f73e872f8376520072fa` 上，两组普通 POST 有序观测一致，但依赖 capture 的 POST 仍有差异。在精确生产检查点 `ffcc9f3b2ddd84c1b9ae3671e0ce60998495c7f3` 上，六组保留的水果夹具（每端各 66 个新事务）的完整有序 OBS 流均一致。公开的重复/空成员输入现在一致为 `seed-GUAVA-APRICOT|APRICOT|APRICOT|3|ARGS_POST:regex(^crate_)`。在这些保留输入上，普通 POST 和 GET 对照、反向及重复正例、空值、缺失、未命中和新事务控制也一致。该有限测量不代表普遍兼容性证明。

公开示例的正向模式选择器未由本实现推广。未涉及混合方法规则、规则链、multiMatch 重构、任意参数族、宿主 readback 变更，亦未混淆空值与缺失值。相同值、空值/缺失值/单项控制及 GET 对照仅限已测输入。普通模式选择、模式计数名称投影及其他候选交互仍由单独差距记录跟踪。

## 复现证据

完整筛查后的纯源码对照包保存在 `evidence/`：

- `public-7799549577.txt`：所引用公开讨论的完整内容。
- `fixtures/`、`client.rs`、`native.cpp`：两端共用的物理输入/规则及从源码构建的客户端。
- `before/`、`after/`、`after45/`、`afterff/`：原始输出、规范化有序观测和差异。
- `AFTER.md`、`AFTER45.md`、`AFTERff.md`、`comparison*.json`、`commands.jsonl`、`versions*.txt`：端点来源、复现命令、对比及允许记录的版本信息。

报告记录实际任务基线和精确生产检查点。官方参照是已安装且未修改的公开 ModSecurity v3.0.17；客户端均由源码编译。轮次切换后原临时输入文件消失；Designer 从源码包恢复文件，并核实规则/输入哈希与 BEFORE 一致，再让每组 native/Rust 测量共用同一物理文件。字节一致性已核验，但不声称跨轮次 inode 连续。参与实现团队的测量不等同于独立 Reviewer 复验。精确 AFTER 源码包 SHA-256 为 `89ee89b062bf3691c3af2996f1f8a5e6e228eddb952c757a4efef0a1053c8b14`；原始/规范化 `afterff/` 数据和比较程序均已纳入。

当前生产检查点的命令：`cargo test -p modsec --test readback --locked`、`cargo test --workspace --locked`、`cargo clippy -p modsec --all-targets --locked -- -D warnings`、`cargo +nightly fmt --all -- --check`。这些命令在生产代码检查点 `45d173f868d6e38344b6f73e872f8376520072fa` 通过；最终加强的测试断言也已重新运行完整 `readback` 测试目标及 workspace。本改动未新增 unsafe 块、unsafe impl 或 FFI；未识别 evaluator 对其他 unsafe 对象的间接影响，因此不涉及 §6.4 专项对象。未新增依赖。该证据仅限隔离的有限合成一致性测试，不包含线上流量、安全语料、插桩、干预调用或安全测试。
