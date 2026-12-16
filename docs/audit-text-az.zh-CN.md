# 有界 A/Z 审计文本投影

`Transaction::serialize_audit_text` 是显式、同步、仅内存的 API，不执行 I/O、不路由记录，也不改变审计策略。日志阶段完成且事务符合条件后，它只输出所选 A、Z 分隔符。A 段包含调用方校验过的时间戳、边界和事务关联标签，以及实际提供的事务唯一 ID（若有）和客户端/服务器地址及端口。地址/端口必须全部提供；缺失时返回 `IncompleteConnectionFacts`。遇到分隔符及空白/控制字节会报错而非转义。其他所选段返回 `UnsupportedSection`。这不是完整的 ModSecurity serial 审计记录；端点由宿主提供，且不会校验其 IP/端口语法。示例和本地测试仅应使用无害合成值。
