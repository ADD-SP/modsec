# 保留 logdata 中的指定 Cookie 值

在固定的本地 ModSecurity v3.0.17 公共 API 上，保留 `logdata` 中普通的
`REQUEST_COOKIES.orchard` 宏会投影合成请求 `Cookie: orchard=peach` 的值。
此范围有限的 Rust 支持复用现有请求变量解析器并保留选中值的字节。永久
Rust 回归还检查冒号写法、重复名称（取首个值）以及缺失/空值。这不代表
支持更广泛的宏语法或 Cookie 格式解析兼容性。详见
`verification/gaps/T978-cookie-logdata.md`。
