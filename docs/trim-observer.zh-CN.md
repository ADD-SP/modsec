# 显式启用 trim 诊断

`Observer::trim_observation_level` 默认返回 `TrimObservationLevel::Disabled`。
覆盖该方法并返回 `Values`，即明确同意通过 `Observer::on_trim` 接收敏感应用数据。
`SecDebugLogLevel 9` 和普通宿主调试流均不会启用此信号。可运行示例见
`Observer::on_trim` 的 Rustdoc。

有界实现覆盖普通非规则链、非 multiMatch 的请求变量条件中成功执行的内建
`t:trim` 步骤。每次回调借用实际的即时输出、是否改变、规则和事务 ID、阶段、
配置选择器、解析出的键、候选索引和转换索引。回调先于操作符及规则结果；后续
失败不会抹去已完成的步骤。无变化的 trim 也会报告。清除、未到达、移除、缺失
或失败的步骤不会伪造事件。回调和启用查询中的展开式 panic 被隔离；无法隔离
panic-abort。引擎不保留回调负载，也不将其写入调试文件。

明确不覆盖规则链、multiMatch、其他求值路径、trimLeft、trimRight 及原生调试
文本投影。值可能包含秘密：宿主应尽量限制保留、访问和日志记录。枚举表示同意，
不承诺完整原生 level-9 跟踪。不改变转换语义，不新增依赖。共享序列执行器在
步骤完成时报告，不重复执行转换，包括自定义提供者。

测试：`cargo test -p modsec --test extension_regressions trim_observer --locked --offline`。
证据及剩余差距：`verification/gaps/trim-observer-001/`。
