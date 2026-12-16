# Combined request argument targets

The compiled ordinary target selector treats `ARGS` and `ARGS_NAMES` as the
combined argument projection: query arguments first, explicit form arguments
next, then processor-generated JSON/XML body members. `ARGS_GET` and
`ARGS_POST` remain source-specific and do not include generated JSON members.
Members and their byte slices remain borrowed; selection does not flatten or
copy names or values. This describes Rust behavior only; the change has not
been independently compared with the v3.0.17 public API.

## 组合请求参数目标

已编译的普通目标选择器将 `ARGS` 和 `ARGS_NAMES` 视为组合参数视图：先查询参数，
再显式表单参数，最后是处理器生成的 JSON/XML 请求体成员。`ARGS_GET` 和
`ARGS_POST` 仍按来源区分，不包含生成的 JSON 成员。成员及其字节切片保持借用；
选择过程不会展平或复制名称和值。此处仅描述 Rust 行为；本变更尚未通过 v3.0.17
公开 API 进行独立对照。
