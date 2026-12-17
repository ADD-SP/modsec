# 参数名称转换与字段身份

对于裸 `ARGS_GET_NAMES` 和 `ARGS_POST_NAMES` 目标，`t:lowercase` 等转换仅作用于传给操作符的候选文本，不会重命名底层请求字段。因此，请求字段名 `Kumquat` 可以通过转换后的值 `kumquat` 匹配，而 `MATCHED_VAR_NAME`、其 TX 副本及相应消息元数据仍保留 `Kumquat`。候选顺序及其与源字段的对应关系保持不变。本说明仅限裸参数名称匹配，不涵盖查询捕获、`multiMatch`、目标更新或请求读回。

永久的定向回归测试为 `crates/modsec/tests/request_fields.rs::lowercase_on_bare_query_name_keeps_original_name_identity`。兼容性证据及剩余范围见 `verification/gaps/ARGS-NAME-LOWERCASE-IDENTITY-001.md`。
