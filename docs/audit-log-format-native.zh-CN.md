# Native 审计日志格式

`SecAuditLogFormat` 指令名和 `Native` 值均不区分大小写；省略时默认值相同。
编译后的 `RuleSet::audit_log_format()` 和已配置的
`AuditDestination::format` 均可观察有效选择。Native Serial A/Z 序列化仍由
调用方控制，并通过现有公开序列化 API 返回字节；选择格式不会打开路径或
创建日志接收端。其他格式尚未实现，会明确报错，不会静默回退到 Native。
本增量不宣称完整原生审计投递或超出已测 A/Z 序列化的兼容性。
