# T2148 — multiMatch 下重复命名查询值的顺序

**类别：** 语义差异。**状态：** 已记录实现和参与实现者的前后对照；等待独立审查。**范围：** 单个普通命名 `ARGS_GET` 选择器、非链式 `multiMatch`、转换轮次、最终捕获及依赖 TX/日志观测。不包括规则链、模式、混合选择器/方法或其他变量族。

公开 #1029 讨论评论 [#7793501680](https://github.com/ADD-SP/modsec/pull/1029#issuecomment-7793501680) 和 [#7794713336](https://github.com/ADD-SP/modsec/pull/1029#issuecomment-7794713336) 提供了问题依据。评论未公开原始完整夹具字节；此对照是有说明的重构用例，不声称重跑了原始私有/历史夹具。

在有限重构夹具中，`/basket?harvest=Guava&harvest=Lime` 配合 multiMatch、小写转换和捕获时，修复前原生结果为 `Lime,lime,Guava,guava`、最终捕获 `guava`；Rust 为 `Guava,guava,Lime,lime`、最终捕获 `lime`。修复后 Rust 与原生一致。24 个合成配置 × 16 个事务（384 对）中，按序 `(rule_id,message,logdata)` 一致数由 240/384 增至 384/384。修复前后全部 384 对的事件数均一致；核心非 multiMatch 范围保持 128/128。该有限测量是实现者证据，不是独立验证或完整兼容性声明。

可复现的仅含源码证据见 [`evidence/T2148-pairs/`](evidence/T2148-pairs/)：共享物理夹具及哈希、清单、源码客户端/脚本、原始有序观测、规范化比较、实际断言、版本、命令、筛查和详细局限。证据归档可精确恢复夹具字节，但工作区重置后无法保持 inode 连续性；重新配对运行的快照确认两端使用同一文件。原生 phase 与 Rust stage API 不宣称字段等价；Rust 公共 `RuleMessage` 不含 phase。该证据运行未执行套件、Clippy、格式、安全测试、插桩、流量或策略/安全测试。

实现检查点：`06d1aa7caaf3c9e5475767a4080b77fe71f21c0f`。永久回归：共享 `multi_match` 集成测试目标。PR：#1050。无 `unsafe`、FFI、依赖或 §6.4 对象受影响；生产改动为安全 Rust。
