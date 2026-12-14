# modsec

A synchronous, safe-Rust rule-engine prototype targeting ModSecurity v3.0.17.
This first runnable slice deliberately supports only `SecRuleEngine On` and
`SecRule REQUEST_METHOD "@streq VALUE" "id:N,phase:1,deny[,status:N]"`.
Unsupported directives, variables, operators, and actions return `LoadError`;
they are not silently accepted.

## Run

```sh
cargo test --workspace --locked
cargo run -p modsec --example three_transactions
```

`Engine::load` produces an immutable shareable `RuleSet`. Each
`RuleSet::transaction(Request::new(method))` borrows the method for the
transaction lifetime. Calling `process_request_headers` evaluates the rules
and returns `Result<Outcome, RuntimeError>`; regex execution failures are
returned with the failing rule ID and underlying PCRE2 error rather than being
treated as a non-match. The example exercises
GET, POST, GET with one compiled ruleset and independent transactions.

## Bootstrap design and parser-generator evaluation

The initial boundary is `Engine -> RuleSet -> Transaction`; loading and
execution are synchronous. Request data is borrowed, while compiled rule data
is owned by the immutable ruleset. The supported directive subset is parsed
directly without dependencies. A generator is not used in this bootstrap:
the local Cargo registry was inspected and contains no lexer/parser generator
candidates, and no generator dependency was added without locally available
release-age evidence required by the project policy. This is a temporary,
explicitly limited parser, not a claim that a handwritten parser satisfies the
long-term generated Lexer and Parser requirement. Evaluate available Rust
ecosystem lexer and parser generators separately and migrate when compliant
versions can be sourced and verified. No project-written unsafe or FFI is used.

## Current limitations

No URI/header/body variables, chains, transformations, general operators,
actions, persistence, audit logging, or later phases are implemented. The
parser handles this narrow subset and reports unsupported syntax with a line
number. No ModSecurity compatibility claim beyond the tested subset is made.

## 中文

这是一个以兼容 ModSecurity v3.0.17 为目标的同步、安全 Rust 规则引擎原型。
首个可运行版本仅支持 `SecRuleEngine On` 和
`SecRule REQUEST_METHOD "@streq VALUE" "id:N,phase:1,deny[,status:N]"`。
不支持的指令、变量、操作符和动作会返回 `LoadError`，不会被静默接受。

运行 `cargo test --workspace --locked` 和
`cargo run -p modsec --example three_transactions`。`Engine::load` 生成不可变、
可共享的 `RuleSet`。每个 `RuleSet::transaction(Request::new(method))` 在事务
生命周期内借用方法；`process_request_headers` 返回
`Result<Outcome, RuntimeError>`。正则执行错误会连同失败规则 ID 和底层 PCRE2
错误返回宿主，不会被当作不匹配。示例使用同一规则集依次处理 GET、POST、GET，验证
事务相互独立。

### 引导版本设计与生成器评估

初始接口边界为 `Engine -> RuleSet -> Transaction`；加载和执行均为同步操作。
请求数据采用借用，已编译规则由不可变规则集持有。本引导版本不使用生成器：
检查本地 Cargo registry 后未发现 Lexer/Parser 生成器候选；同时未添加无法取得
发布时长证据的依赖。此解析器只是明确受限的临时实现，并不表示满足长期使用生成
式 Lexer 和 Parser 的要求。后续应独立评估 Rust 生态生成器，在可取得且符合依赖
政策的版本后迁移。未使用项目自写 unsafe 或 FFI。

### 当前限制

尚未实现 URI/请求头/请求体变量、规则链、转换、通用操作符、其他动作、持久化、
审计日志或后续阶段。解析器仅覆盖上述子集，遇到不支持语法会报告行号。除已测试
子集外，不声称兼容 ModSecurity。
