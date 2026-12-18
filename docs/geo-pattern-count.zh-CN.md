# GEO 模式与计数

使用 `SecGeoLookupDb` 配置本地 MaxMind 数据库后，成功的 `@geoLookup`
会填充事务私有 GEO 字段。不使用名称解析器。
`GEO:/city/` 对成员名称进行不区分大小写的匹配；PCRE 内联修饰符可覆盖
此行为。含竖线的模式必须用单引号包围，例如
`GEO:'/^(CITY|POSTAL_CODE)$/'`。未加引号的竖线模式以及计数排除
（`!&GEO`、`&!GEO`）会被拒绝，与实测原生配置一致。

`&GEO`、`&GEO:CITY` 和 `&GEO:/country/` 各产生一个十进制计数候选值，
即使没有字段匹配，也会产生零。计数可与普通 GEO 选择器组合。
正常的转换与操作符处理这些计数字节。普通字段匹配提供规范的
`MATCHED_VAR_NAME`（例如 `GEO:CITY`）；对应计数分别提供 `GEO`、
`GEO:CITY` 或 `GEO:regex(country)`。

排除遵循原生选择器标识规则，而非通用集合相减：完全相同且区分大小写的
选择器会被移除，整体或模式选择器还会过滤指定名称的排除项。
字面成员选择器忽略不相同的排除项。计数包装忽略成员键排除：
`&GEO|!GEO:CITY` 仍统计所有字段，而 `&GEO|!GEO` 会移除此计数选择器。
成功候选的 TX 赋值按所选字典顺序对每个候选执行一次。

查找未命中会保留同一事务先前的字段，跨阶段亦如此。新事务初始为空。
本范围不覆盖多次成功查找、旧版数据库、重新加载行为、无效名称模式以及
完整日志一致性。精确证据与限制见
[`verification/geo-pattern-count/README.md`](../verification/geo-pattern-count/README.md)；
`GEO-LOOKUP-PROFILE-001` 仍保持开放。
