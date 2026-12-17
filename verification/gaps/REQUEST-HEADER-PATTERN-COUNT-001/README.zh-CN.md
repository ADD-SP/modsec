# REQUEST-HEADER-PATTERN-COUNT-001

- **类别/状态：** 功能缺失；已在 T-2378 分支实现，Designer 已报告 AFTER 对照，完整原始证据归档因当前无权访问而待导入。
- **公开发现：** ModSecurity #1107 公开 PR 评论 [#7806371276](https://github.com/ADD-SP/modsec/pull/1107#issuecomment-7806371276) 的“Actionable remaining differences”段落，缩减计数控制规则 882000–882004 及五行有序公开输入。精确缩减夹具保存在 `public/`，并用于 `crates/modsec/tests/request_count/headers.rs` 永久回归。
- **修复前行为：** Designer 5632 在任务基线 `c3336fa2e36150d87d6160799399df3223d36ec8` 实测：正则计数 882001/882003 的 Rust 结果为 `[0,0,0,0,0]`，原版为 `[3,3,1,0,0]`；字面键控计数 882002/882004 两端均为 `[3,3,1,0,0]`。全量有序消息仅 5 行中 2 行一致。正则匹配元数据另有差异：Rust 为 `REQUEST_HEADERS:/pattern/`，原版为 `REQUEST_HEADERS:regex(pattern)`，即使无匹配也存在。
- **修复：** 对正斜杠分隔的普通请求头及请求头名称计数选择器，使用既有目标编译器选出的物理候选项计数；并将 `MATCHED_VAR_NAME` 投影为原版正则身份。未扩展响应或其他计数族的路径。
- **AFTER：** 参与设计的 Designer 5632 在生产检查点 `fbbce283fd3dabfe2545d58237ae4ab95a0179c9` 用相同物理夹具编译源码并运行两端。其报告称正则及键控值/名称计数在正向、反向、值不匹配、缺失、新事务五行中均为 `[3,3,1,0,0]`；全量有序消息 5/5 与原版一致。缺失模式计数为零；仅值恰好等于名称不计为名称。正则元数据亦单独匹配。Lychee 变体报告全量消息 7/7 一致。这是实现团队有限范围的 AFTER 证据，并非独立验证或普遍兼容性证明。
- **源码/归档来源：** 公开夹具来自评论 `7806371276`；Designer AFTER 仅源码证据包 `f65e0cc8-03dc-43d8-b5c1-0123e711b2c0`，SHA-256 `499f877b0a691e65b1617c441ac77f4ef2acac48b0d882812d8b27db3c76ebb9`。当前作者工作区无法下载该包；已请求 Driver 授权访问，以便不重复测量而将有序原始记录、源码、日志、规范化结果和复现说明完整提交。BEFORE 包 `bf7712f3-c27e-4fd9-a06a-d1dfcc12d07e` 和公开评论仅作为来源记录。
- **永久回归：** `cargo test -p modsec --test request_count headers::ordinary_request_header_pattern_counts_physical_occurrences_and_metadata --locked`。
