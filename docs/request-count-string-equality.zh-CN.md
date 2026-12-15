# 请求头计数的字符串相等

`@streq` 比较所选请求头计数的十进制字节表示，不会改变 `@eq`、`@gt` 等既有数值操作符的行为。匹配前按规则输入的既有方式执行转换；例如，计数 `2` 经 `t:length` 转换为 `1`。操作数宏展开仍然可用。

此支持仅限现有请求头计数选择器（`&REQUEST_HEADERS`、带键形式和 `&REQUEST_HEADERS_NAMES`）。不会增加目标族，也不改变 TX 计数行为。不支持的计数器/操作符组合仍会在规则加载时明确报错。

`verification/evidence/count-measure/` 下的夹具、生成器、命令、环境、原始事务输出和检查器记录了对未修改 ModSecurity v3.0.17 的本地比较。合成用例覆盖普通水果标签请求头、零/一/二个成员、选择器行为、后续规则、保留及重复事务。兼容性范围和限制见 `verification/gaps/GAP-REQUEST-COUNT-STREQ.md`。
