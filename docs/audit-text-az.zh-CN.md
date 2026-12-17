# 有界 A/B/F/Z 审计文本投影

`Transaction::serialize_audit_text` 是显式、同步、仅内存的 API，不执行 I/O、不路由记录，也不改变审计策略。日志阶段完成且事务符合条件后，它按规范顺序输出所选 A/B/F/Z 段。A 段包含调用方校验过的时间戳、边界和事务关联标签，以及实际提供的事务唯一 ID（若有）和客户端/服务器地址及端口。地址/端口必须全部提供；缺失时返回 `IncompleteConnectionFacts`。B 段包含实际请求方法、URI、协议和已附加且保持顺序的请求头；F 段包含实际响应协议/状态码和已附加且保持顺序的响应头。缺失段事实会返回有类型的 `MissingSectionFacts(B|F)`；已附加的空请求头/响应头不同于缺失头。其他所选段返回 `UnsupportedSection`。文本分隔符及空白/控制字节会报错而非转义。B/F 仅是有界的普通起始行/头部投影，并非所有 Native 段，也不是完整的 ModSecurity serial 审计记录。端点由宿主提供，且不会校验其 IP/端口语法。示例和本地测试仅应使用无害合成值。
# Native F 协议兼容

`serialize_audit_text` 保留旧版响应协议投影。需要匹配 Native v3 响应起始行协议选择时，调用 `serialize_audit_text_native`：F 段使用已提供的请求协议，同时保留已提供的状态码和有序响应头。若请求协议缺失，兼容路径返回 `MissingSectionFacts(F)`，不会从响应元数据猜测。两个方法均仅在内存中运行，不修改宿主响应事实。

