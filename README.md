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
and yields `Continue` or `Deny { status, rule_id }`. The example exercises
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

### Borrowed HTTP fields / 借用的 HTTP 字段

`Request` accepts request method/target, protocol bytes, headers and body by
borrow. Optional response protocol, status, headers and body are attached
separately with `with_response_*`; the transaction exposes corresponding
read-only accessors. Supplied byte slices and header order are retained without
UTF-8 decoding or copying. `None` means a value was not supplied; an empty
slice is a supplied empty value. The API does not parse HTTP messages, infer
protocol/status, or validate status codes/header syntax: the host supplies
already-separated fields. Transactions are `Send` and may carry non-`'static`
borrows to a scoped worker thread, provided those borrows remain valid.

`Request` 以借用方式接收请求方法、目标、协议字节、请求头和请求体。
响应协议、状态码、响应头及响应体通过独立的 `with_response_*` 方法设置，
事务提供对应的只读访问器。字节切片和请求头顺序保持原样，不进行 UTF-8
解码或复制。`None` 表示未提供，空切片表示已提供的空值。此 API 不解析
HTTP 报文、不推断协议或状态码，也不校验状态码或请求头语法；宿主须提供
已分离的字段。`Transaction` 可安全地发送到作用域线程，并可携带非 `'static`
借用，前提是被借用数据在事务使用期间持续有效。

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
生命周期内借用方法；`process_request_headers` 返回 `Continue` 或
`Deny { status, rule_id }`。示例使用同一规则集依次处理 GET、POST、GET，验证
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
