# Native 审计部分序列化

`Transaction::serialize_audit_serial` 支持 A/B/C/D/E/F/G/H/I/J/K/Z 的规范顺序。
A 和 Z 必须存在。选中的 D/G/I/J/K 输出**带边界的空部分**，与未经修改的
v3.0.17 公开 Native 序列化器一致，并非实现这些部分文档所述的未来内容。
未附加或为空的请求体/响应体仍不输出 C/E。H 使用保留的审计消息，包括仅审计消息。

内存示例：`cargo run -p modsec --example audit_parts_garden --locked --offline`。
在已有支持范围的普通事务中，提供完整连接、请求和响应信息后，
`SecAuditLogParts ABIJDEFHZ` 现在可序列化。配置式 Native Concurrent 持久化复用
该序列化器；文件回读保留所选空部分，索引字节长度包含边界。仅加载规则不授予
文件系统访问权限，显式私有目录授权要求保持不变。

旧文本和 JSON 适配器保留原有的较窄支持范围。本增量不支持配置式 Serial/JSON
写入器、已干预/处理失败的事务、原生重复日志副作用、不完整宿主信息或完整的消息
解释一致性。缺失信息和无效序列化上下文仍返回类型化错误。显式内存序列化器不猜测
时间或身份。本增量不代表完整引擎兼容，也不关闭 Gap。

复现与原始观测：`verification/audit-parts/REPORT.md`。
