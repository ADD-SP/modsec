# 引导版引擎指南

运行 `cargo run --locked -p modsec --example minimal`，即可加载一次 §1.3 SecLang 示例，并处理三个相互独立、借用请求数据的事务（GET、POST、GET）。POST 事务返回配置的规则 ID 和状态码，前后 GET 事务不受影响。

当前由 LALRPOP 生成的词法分析器和语法分析器有意仅接受 `SecRuleEngine On`，以及零个或多个单行 `REQUEST_METHOD`、`@streq` 规则，动作固定为 `phase:1,deny,status:N`。大写字母方法名和数字 ID/状态码均可配置。其他指令、变量、操作符、动作、引号/续行形式和语法暂不支持并会被拒绝。这只是引导版子集，不代表完整 ModSecurity 兼容性。

运行 `cargo test --workspace --locked`；测试覆盖精确示例、可配置值、事务隔离、不支持输入及数值溢出。
