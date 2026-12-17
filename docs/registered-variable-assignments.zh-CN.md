# TX 赋值中的已注册标量值

普通非链式 `setvar:TX.name=%{REGISTERED}` 赋值可消费一个已注册的、无键标量变量。赋值执行时使用当前事务借用的宿主上下文解析 provider，并将结果字节保留在 TX 中供后续规则使用。缺失值与存在但为空的值都会赋为空字节；未知名称、无效 provider 形状及 provider 错误则分别报告。解析失败不会部分覆盖目标；此前成功的赋值仍然生效。支持使用 `%{REGISTERED:key}` 选择已注册集合中的单个静态成员；此路径不支持未选择的集合或链式赋值。不声称存在对应的 ModSecurity 原生 provider。

使用 `cargo test -p modsec --test extension_regressions registered_variable_logdata:: --locked` 重现可执行用例。共享测试目标覆盖成功、缺失/空/未知区分、选定键及缺失键、歧义与未选定值、类型化错误及原子性、惰性查询、借用字节、事务隔离、重放顺序和不支持形式。测试源码位于 `crates/modsec/tests/grouped_sources/registered_variable_logdata.rs`（`assignment_prototype` 模块）。这些仅为本地合成 API 测试，不是原生实现对照。
