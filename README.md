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
`RuleSet::transaction(Request::with_uri(method.as_bytes(), b"/example"))`
borrows request bytes for the transaction lifetime. Calling
`process_request_headers` evaluates the rules
and yields `Continue` or `Deny { status, rule_id }`. The example exercises
GET, POST, GET with one compiled ruleset and independent transactions.

## Bootstrap design and parser-generator evaluation

The initial boundary is `Engine -> RuleSet -> Transaction`; loading and
execution are synchronous. Request data is borrowed, while compiled rule data
is owned by the immutable ruleset. The parser in this bootstrap supports only
the explicitly documented directive subset. Generator evaluation selected
Logos 0.16.1 for lexing and LALRPOP 0.23.2 for parsing; both releases predate
this work by more than 336 hours (release dates 2026-01-30 and 2026-10-19).
Generator integration and complete transitive dependency age/audit checks are
not yet complete, so this bootstrap parser does not yet satisfy the generated
Lexer and Parser requirement. No project-written unsafe or FFI is used.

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
可共享的 `RuleSet`。每个 `RuleSet::transaction(Request::with_uri(method.as_bytes(),
b"/example"))` 在事务生命周期内借用请求字节；`process_request_headers` 返回 `Continue` 或
`Deny { status, rule_id }`。示例使用同一规则集依次处理 GET、POST、GET，验证
事务相互独立。

### 引导版本设计与生成器评估

初始接口边界为 `Engine -> RuleSet -> Transaction`；加载和执行均为同步操作。
请求数据采用借用，已编译规则由不可变规则集持有。本引导版本解析器仅支持上述
明确列出的指令子集。生成器评估已选择 Logos 0.16.1（词法分析）和 LALRPOP
0.23.2（语法解析）；其发布时间分别为 2026-01-30 和 2026-10-19，均早于本次
工作超过 336 小时。生成器集成以及全部传递依赖的发布时间和审计检查尚未完成，
因此当前引导解析器尚不满足生成式 Lexer/Parser 要求。未使用项目自写 unsafe 或
FFI。

### 当前限制

尚未实现 URI/请求头/请求体变量、规则链、转换、通用操作符、其他动作、持久化、
审计日志或后续阶段。解析器仅覆盖上述子集，遇到不支持语法会报告行号。除已测试
子集外，不声称兼容 ModSecurity。
