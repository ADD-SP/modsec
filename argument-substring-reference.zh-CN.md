# 普通查询参数子串引用信息

`Transaction::message_match_reason(index)` 现在对一个有限的生产路径返回
`MatchReason::ArgumentSubstring(ArgumentSubstringMatch)`。宿主也可以覆盖
`Observer::on_log_delivery_with_match_reason` 同步获取同样的信息。默认实现只向
原来的元数据回调转发一次。既有公开事件、消息和参数结构体字面量不变。
`RuleMessageContext` 继续把消息序号与事务、阶段和声明关联；`RuleMessage` 仍是动作元数据。

支持范围：自动解析的 origin-form 查询、普通第一阶段正向非空字面量 `@contains`、
裸 `ARGS` 或字面量键选择器 `ARGS`/`ARGS_GET`，且只有一个成功匹配的物理值。
暴露的信息为：

- 实际选中的变量名和传入操作符的字节；
- 首个匹配子串的字节偏移和长度（`o`）；
- 解析时保留的变量原始请求行偏移和长度（`v`）。

`facts.reference()` 只生成 `o偏移,长度v偏移,长度`，不生成完整错误日志、不转义或
添加引号，也不改变投递策略。原版 `RuleMessage::errorLog()` 在 `[ref "..."]` 中
包含这个值；本 API 不合成时间、关联标识、重复宿主后缀或说明文字。
审计序列化与调试详细度是独立工作，本次不改。

例如 `GET /basket?fruit=ripepearpear`、操作数 `pear` 得到 `o4,4v18,12`。
值内部重复子串只取第一次出现。匹配项前后的不匹配字段不会改变其物理来源。
相等的字符串不代表同一个物理项。解析器记录来源，Contains 真正执行时记录成功跨度，
通过安全切片身份沿既有集合排序传递物理项；没有事后按名称或值搜索、重跑操作符，
也没有查询预期输出。

## 限制

多个成功物理值、名称选择器、请求体或表单、宿主提供的参数、转换（包括 trim）、
带编码/加号/片段的 URL、非 origin-form 目标、动态或空操作数、否定、链、multiMatch、
目标更新以及后续阶段不承诺提供引用说明。这些规则保持原有求值行为，不提供受支持的
参数说明。缺少元数据不等于没有匹配。剩余范围记在
`ARGUMENT-SUBSTRING-REFERENCE-001`，本次不宣称日志已完全兼容。

复现命令、原版源码依据及两端原始输出在
`verification/gaps/argument-substring-reference/`。回归位于既有 `message_logging`
测试目标的模块中，可单独选择：

```sh
cargo test -p modsec --test message_logging --locked argument_substring -- --nocapture
```

未新增或修改依赖、unsafe/FFI 契约。既有正则、时钟和 FFI 路径的输入及不变量不变；
新的字面量子串路径只用安全字节切片。仍须独立审查。
