# T-2244：普通查询名称模式的大小写

本第一阶段修复使斜杠分隔的 `ARGS_GET` 和 `ARGS_GET_NAMES` 名称模式与
v3.0.17 原生实现一致，默认不区分查询名称大小写。不会改变字面选择器、值或
配置的选择器元数据。PCRE 内联覆盖（例如 `(?-i)`）仍然有效。候选名称和值按原始
字节保留。数值型 `&ARGS_GET:/pattern/` 路径使用相同的编译选择器，并保留重复项。

## 证据与范围

参与设计的成员在基线
`abf35202bc2eca5561250d2e1a66e056caae4e34` 上复现了公开 #1070 反例
（讨论 #7799699638）：原始 `Crate_64` 查询中，原生实现选中了值，后续见证规则
计数为 1；Rust 未选中该值，计数为 0。随后，该成员使用相同的源码编译客户端和归档
夹具测量了准确生产检查点
`877c71b7df17bc7d7e4254c94670c0f56417d925`。AFTER 与原生实现的原始选择、值/见证及
数值计数一致。10 个配置、105 个配对事务中，有 63 个有序观测完全相同（BEFORE：
59/105）。大小写不同的前缀变体各有 12/12 个有限的非选中名称相等结果。完整流仍有
差异，包括选中名称元数据差异（原生报告实际选中键，Rust 报告配置的正则表达式）。
字面值及公开控制组未变。这些数字不代表普遍兼容性结论。

BEFORE 原始/源代码归档位于
[`verification/gaps/evidence/T-2244-before.tar.gz`](verification/gaps/evidence/T-2244-before.tar.gz)，
SHA-256 为 `82f0e0bfac049537072e84f4342c7d00c39bed21ebe9e7257cf79e145cb28183`。
其中包含源码编译客户端、精确夹具、原始有序 stdout/stderr、规范化观测、摘要及命令。
报告记录了未修改的已安装 v3.0.17、公开评论来源及范围。设计成员报告了合并的
BEFORE/AFTER 归档及报告，但作者写作时无法访问这些 artifact ID，因此此处尚未包含
原始 AFTER 归档。跨恢复轮次不声称物理 inode 连续：夹具从归档按字节还原，校验输入
哈希，并由两个 AFTER 消费端共同使用且未更改。

不声称覆盖响应干预、审计/错误日志等价、未支持模式、`@rx` 计数、顺序/合并更新行为，
或裸名称转换。实现使用现有安全的 `crate::regex::Regex` 接口；没有新增项目自写
`unsafe`、FFI 或 libmodsecurity 调用。

## 检查

在实现检查点 `877c71b7df17bc7d7e4254c94670c0f56417d925`：

* `cargo test -p modsec --lib target_list::tests::query_argument_name_regex_is_caseless_and_preserves_original_candidate` — 通过。
* `cargo test -p modsec --lib` — 283 项通过。
* `cargo test -p modsec --test request_count` — 后续测试检查点 28 项通过。
* `cargo clippy -p modsec --all-targets -- -D warnings` — 通过。
* `cargo +nightly fmt --all -- --check` — 格式化后通过。

回归用例加入既有 `request_count` 集成测试二进制；选择器及内联大小写覆盖也由既有
库测试模块覆盖。
