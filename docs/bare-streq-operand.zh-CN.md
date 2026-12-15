# 不带引号的 `@streq` 操作数

生成的 SecRule 语句语法接受简单形式
`SecRule REQUEST_METHOD @streq POST "id:71003,phase:1,pass,log,msg:'fruit label'"`。
操作符名称及其一个字面操作数构成一个不带引号的字段；带引号的操作符字符串保持原有行为。
这不是通用的不带引号操作符回退。缺少操作数、多余字段、格式错误的动作和不支持的操作符仍会校验失败。
已编译规则使用与带引号 `"@streq POST"` 规则相同的操作符降低和求值路径。
