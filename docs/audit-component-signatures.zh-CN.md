# 已选审计记录中的组件标识

当符合条件的事务完成审计日志阶段且选择了 H 部分时，`FinalizedAuditRecord` 通过 `AuditLogSection::producer_components` 暴露有效的 `SecComponentSignature` 值。该可选借用切片保留源顺序和重复项。值属于源配置元数据；API 不会臆造 ModSecurity 或连接器的版本或标识。

未选择 H 时字段为 `None`。显式选择 H 但未声明组件时为空切片，而非推断值。与其他类型化事实一样，这仅是内存视图，可经同步宿主回调取得，不会序列化、写文件、路由或自动记录。既有审计策略和目标行为不变。

原版 v3.0.17 会在 H 部分的 producer.components 中放入已配置组件。本投影仅覆盖配置值及选择语义，不声称实现完整原生 JSON 审计记录或未支持的生产者字段。有限范围及回归见 §5.5 差距记录。
