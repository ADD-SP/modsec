# 保留的响应头元数据宏

在第 3 阶段，普通日志规则可在保留的 `msg`、`logdata` 和 `tag` 文本中，通过 `%{RESPONSE_HEADERS:X-Fruit}` 插入显式选择的响应头。事务必须先附加响应头，再调用 `process_response_headers`；成员名称不区分 ASCII 大小写，值按字节复制而不先解码文本。缺少指定成员时展开为空文本。不提供通配符或不支持变量的回退。字面元数据保持不变，未匹配规则不会发布元数据。

仅使用水果标签等无害元数据。此功能不会改变规则模式或安全策略。参见第 3 阶段事务 API 和 `retained_metadata_interpolates_attached_response_header_member` 回归测试。
