# Response MIME selection

When response-body inspection is enabled, the engine selects phase-4 processing using the response `Content-Type` media token (the part before `;`). The reference v3.0.17 lowercases the supplied token before exact lookup in configured labels. Configuration labels are not themselves case-folded. For example, configured `text/plain` selects a supplied `TEXT/PLAIN; charset=utf-8`; configured `TEXT/PLAIN` does not select `text/plain`. A missing or different content type does not select the body. This setting does not change response-body size limits or host-visible attached bytes.

## 响应 MIME 类型选择

启用响应体检查后，引擎使用响应 `Content-Type` 的媒体类型部分（`;` 之前）选择是否执行第 4 阶段。参考版本 v3.0.17 会将提供的类型转为小写，再与配置标签精确匹配；配置标签本身不会折叠大小写。例如，配置 `text/plain` 可匹配 `TEXT/PLAIN; charset=utf-8`，配置 `TEXT/PLAIN` 则不会匹配 `text/plain`。缺失或不同的类型不会选择该响应体。此设置不改变响应体大小限制或宿主可见的已附加字节。
