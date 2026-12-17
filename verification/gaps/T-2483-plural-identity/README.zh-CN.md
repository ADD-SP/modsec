# T2483-001：复数候选变量身份

范围为 PR #1185 评论 7815715480，在任务基线
`6fb0fd28dc78ca1c6f2b098913a84cd269dc5297` 复现。与 PR #1191 的单数链首
身份问题分开处理；未删除或弱化既有断言。

`MATCHED_VARS` / `MATCHED_VARS_NAMES` 仍按源键选取；成功后，
`MATCHED_VAR_NAME` 应为 `复数集合名:原始名称`。修复只在选择成功后添加集合前缀，
不改变值投影、条件、转换、动作、规则 ID 或日志关联。

## 复现与证据

仓库根目录执行 `bash verification/gaps/T-2483-plural-identity/run.sh`。
原版客户端仅使用未经修改的 v3.0.17 公开 API，没有插桩。
`environment.out` 记录版本、压缩包哈希、继承的编译标志和发布版 C/C++ 源码逐字节
核验。`native.out` 保留原始日志及事务 ID。未使用官方语料，关闭审计，无外部流量。

十二份配置覆盖查询参数/请求头 × 值/名称 × 精确键/锚定正则/相邻未命中。
每份规则复用四个事务：命中、不同水果、无输入、再次命中；请求头包含重复值及邻居。
两端均继续且无干预。48 个事务的 192 个 TX 字段及 96 个后续阶段 1/5 日志数据字段
通过 `compare.py` 逐字节一致。事务随机 ID 不参与比较，不规范化名称或值。
永久 Rust 回归还检查消息 ID 顺序与标签。不声称链首诊断措辞相同；捕获、请求体、
持久化、响应阶段、官方测试、随机验证及完整语法不在本证据范围。

`rust-before.out` 保存基线回归失败（缺少集合前缀），`rust-after.out` 保存修复后
两项测试通过。第二项保留现有强类型事务正则错误路径。初始测试误以为加载时拒绝，
实际当前引擎在求值时编译该选择器，因此已纠正测试；本修复不声称解决非法选择器
加载兼容性。

## 安全与依赖

无依赖、契约、FFI 声明或 unsafe 块改动。新名称可能经
`evaluate::{plural_metadata_match,native_ordered_matches,native_order_indices}`
及 `variables::collection_indices` 间接进入 CXX 排序桥。
§6.4 受影响对象为 `header_bridge::ffi::header_indices`（原生 `header_indices`）：
同步借用切片、拥有初始化索引向量、异常隔离。`header_bridge::decode_order` 校验返回
索引；输入现在包含复数前缀。已通知 Driver 安排独立 Safety 和两位独立审查者，普通
回归不能替代安全证据。后续规则可经 MATCHED_VAR_NAME 或 TX 值读取新名称，因此内部使用 unsafe 的
安全封装 `detector::detect_sqli` 与 `detector::detect_xss` 也应纳入独立 Safety
范围（libinjection 绑定未修改）。后续 PCRE2 输入也可改变，但本项目封装调用
第三方安全 pcre2 API。项目没有 `unsafe impl`。直接的复数选择条件仍使用原字节，
后续输入域改变是预期行为。

独立复验与最终 Gap 关闭仍待完成。
