# Combined request argument targets

The compiled ordinary target selector and keyed `ARGS` macro use the same
combined argument projection: query arguments first, explicit form arguments
next, then processor-generated JSON/XML body members. `ARGS_GET` and
`ARGS_POST` remain source-specific and do not include generated body members.
Members and their byte slices remain borrowed; selection does not flatten or
copy names or values. The shared projection also includes XML-generated
members when the XML processor supplies them; no XML parser or processing
policy changed. XML compatibility was not independently measured by this
scoped JSON change. The required paired v3.0.17 public-API comparison and raw
evidence are being completed separately.

## 组合请求参数目标

已编译的普通目标选择器和带键 `ARGS` 宏使用相同的组合参数视图：先查询参数，
再显式表单参数，最后是处理器生成的 JSON/XML 请求体成员。`ARGS_GET` 和
`ARGS_POST` 仍按来源区分，不包含生成的请求体成员。成员及其字节切片保持借用；
选择过程不会展平或复制名称和值。XML 处理器提供成员时，共享视图也包含这些 XML
成员；本次变更未修改 XML 解析器或处理策略。此 JSON 范围变更未独立测量 XML 兼容性。
所需的配对 v3.0.17 公开 API 对照及原始证据正在另行完成。
