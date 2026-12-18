# URL 编码参数状态

`URLENCODED_ERROR` 是事务独立的标量，值为 ASCII `0` 或 `1`。
初始为 `0`；查询参数**值**中的不完整或无效百分号转义将其设为 `1`。
URI 片段和路径不参与检查。URLENCODED 表单正文在阶段 2 处理时（包括正文访问 Off），
无效的值转义也可设置此标记。后续合法字段不会清除标记，新事务独立初始化。

这遵循实测 v3.0.17 行为：仅参数名编码无效**不会**设置标记（原生值解码器
覆盖了名称解码器的错误计数）。合法转义仅检查一次，包括 `%25`、`%00` 和
非 UTF-8 字节。参数值和原有解码行为不变。

规则可使用裸标量，`&URLENCODED_ERROR` 返回数量（一），
`%{URLENCODED_ERROR}` 可用于保留消息和赋值。带键或模式的标量选择器会被拒绝，
不会被当作空集合。`Transaction::readback(b"URLENCODED_ERROR")` 无需执行阶段即可
读取当前值。`RequestVariables` 使用默认 `&` 分隔符解析仅查询部分的状态；
配置分隔符和阶段 2 状态应通过事务读取。

```apache
SecRequestBodyAccess On
SecRule URLENCODED_ERROR "@eq 1" "id:281401,phase:2,pass,log,msg:'form status %{URLENCODED_ERROR}'"
```

范围为普通查询和现有表单检查。正文访问 Off 时仍设置状态，但不执行阶段 2
规则。其他处理器不会检查表单编码。现有正文限制、处理器选择和宿主输入契约不变；本兼容性报告未确立拒绝或
部分正文限制组合以及强制处理器更改的行为。AUTH_TYPE、REMOTE_USER、
OUTBOUND_DATA_ERROR、动作、模式、GEO 和参数选择器差距不在本次变更内。
原始 Gap 保持开放，等待独立复验；不声称完整诊断日志兼容。
参见 `verification/urlencoded-error/REPORT.md`。
