# 查询集合的读取顺序

处理请求头后，`Transaction::readback(b"ARGS_GET")` 会按参数名分组查询参数：同名成员保持其原有组内顺序，各组按该名称首次出现的顺序排列。这只是宿主可观察的读取投影，不会重排已存储的请求输入。`ARGS_GET:fruit` 等带名称选择器仍是独立操作。

此行为依据范围明确的 v3.0.17 对照，详见[差距记录 ARGS-BARE-GROUPING-001](verification/gaps/ARGS-BARE-GROUPING-001.md)。本文不声称所有 ModSecurity 集合或内部存储都具有通用顺序。
