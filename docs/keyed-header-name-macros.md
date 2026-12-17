# Keyed header macros

`REQUEST_HEADERS_NAMES:<key>` and `RESPONSE_HEADERS_NAMES:<key>` return the stored name of a case-insensitive matching header; `REQUEST_HEADERS:<key>` and `RESPONSE_HEADERS:<key>` return its value. If multiple retained headers match, ordinary keyed macro interpolation selects the **last matching header in supplied order**. Name macros preserve that member's original spelling. A missing key expands to empty bytes; a present empty value also expands to empty bytes, so use the collection count when presence matters. Header members are not removed, reordered, or collapsed: counts and direct variable selectors retain their separate collection/candidate behavior.

The rule-message/logdata and `setvar` macro expansion follows this priority, and a later rule can read the assigned TX value. Request families are available after request headers; response families are read after response headers are attached in a response-capable phase. This scalar interpolation rule does not alter unkeyed macros, direct SecRule candidate selection, or `RESPONSE_CONTENT_TYPE`.

The Rust regression target is `cargo test -p modsec --test message_logging --locked`; keyed selector and collection behavior remains covered by `cargo test -p modsec --test request_fields header_name_selectors:: --locked` and its existing tests. Paired v3.0.17 public API reproduction and its explicit scope are recorded at `verification/gaps/HEADER-KEYED-MACRO-DUPLICATE-001.md`.

## 中文

`REQUEST_HEADERS_NAMES:<key>` 和 `RESPONSE_HEADERS_NAMES:<key>` 返回大小写不敏感匹配头部的已存储名称；`REQUEST_HEADERS:<key>` 和 `RESPONSE_HEADERS:<key>` 返回其值。多个保留头部匹配时，普通键控宏插值选择**输入顺序中最后一个匹配项**。名称宏保留该成员原始拼写。键不存在时展开为空字节；已存在但值为空时也展开为空字节，因此需要判断是否存在时应使用集合计数。头部成员不会被删除、重排或合并：计数和直接变量选择器保留各自的集合/候选行为。

规则消息/logdata 和 `setvar` 宏展开采用此优先级，后续规则可读取赋入的 TX 值。请求头系列在请求头处理后可用；响应头系列应在响应头已附加后的响应阶段读取。此标量插值规则不改变无键宏、直接 SecRule 候选选择或 `RESPONSE_CONTENT_TYPE`。

Rust 回归目标为 `cargo test -p modsec --test message_logging --locked`；键控选择器和集合行为仍由 `cargo test -p modsec --test request_fields header_name_selectors:: --locked` 及其既有测试覆盖。v3.0.17 公共 API 配对复现及其明确范围记录于 `verification/gaps/HEADER-KEYED-MACRO-DUPLICATE-001.md`。
