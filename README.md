# modsec

A synchronous, safe-Rust rule-engine prototype targeting ModSecurity v3.0.17.
This slice supports `SecRuleEngine On`, `@streq VALUE`, and static `@rx PATTERN` / `!@rx PATTERN` rules on `REQUEST_METHOD`, with `id:N,phase:1,deny[,status:N]`. Dynamic regex macros are not supported.
Unsupported directives, variables, operators, and actions return `LoadError`;
they are not silently accepted.
`LoadError::kind()` provides a stable, typed distinction between syntax,
unsupported-feature, and configuration failures; this is an incremental
classification API, not a promise of exhaustive diagnostics or full
ModSecurity compatibility. Existing line numbers and human-readable displays
remain available.

### Registered operators

`Engine::load_with_operators` opts into a per-ruleset `OperatorRegistry`. Register
an ASCII name (without `@`) and implement `Operator::evaluate`; it receives the
candidate and parameter as bytes and returns a match or typed `OperatorError`.
Registry contents are captured during loading; no global registration or runtime
mutation is used. For example, implement `Operator` and register `fruit` before
loading `SecRule REQUEST_METHOD "@fruit POST" "id:7,phase:1,deny,status:403"`.
The ordinary `Engine::load` intentionally rejects custom names. The current
extension context is request variables, including method/header selectors;
other contexts remain unsupported.

`Engine::load_file` expands local `Include` directives in place, relative to
the containing file. Filename-only `*` and `?` patterns are supported and
matches are expanded in lexicographic path order. A pattern with no matches is
an error. Character classes, brace expansion, wildcards in directory
components, recursive globbing, and shell command/substitution expansion are
not supported; shell commands are never executed.

## Run

```sh
cargo test --workspace --locked
cargo run -p modsec --example three_transactions
# Optional, static PCRE2 compilation audit of the pinned CRS rules:
MODSEC_CRS_ROOT=/opt/owasp-crs-4.31.0 cargo test -p modsec --test crs_regex_compile --locked -- --ignored --nocapture
```

The opt-in audit is a declaration-compilation self-test, not a CRS load or
transaction compatibility test. It reports static compile successes/errors and
dynamic patterns skipped separately; see `crates/modsec/DEPENDENCIES.md` for
scope and PCRE2 dependency boundaries.

`Engine::load` produces an immutable shareable `RuleSet`. Each
`RuleSet::transaction(Request::with_uri(method.as_bytes(), b"/example"))`
borrows request bytes for the transaction lifetime. Calling
`process_request_headers` evaluates the rules and returns `Result<Outcome, RuntimeError>`; successful outcomes are `Continue` or `Deny { status, rule_id }`. PCRE2 execution errors are propagated. The example exercises
GET, POST, GET with one compiled ruleset and independent transactions. Phase-one
rules retain their ordered `tag` metadata. A matching rule can use
`ctl:ruleRemoveByTag=TAG` to skip later rules with that exact tag, or
`ctl:ruleRemoveById=ID` to skip later rules by ID. The latter accepts a single ID or an inclusive `START-END` range; whitespace-
separated IDs are rejected to match v3.0.17 action tokenization. Both are transaction-local, do
not mutate the shared ruleset, and are runtime controls rather than load-time
configuration directives. Other ctl controls are rejected explicitly.

## Bootstrap design and parser-generator evaluation

The initial boundary is `Engine -> RuleSet -> Transaction`; loading and
execution are synchronous. Request data is borrowed, while compiled rule data
is owned by the immutable ruleset. Logos 0.14.4 generates the lexer and `peg`
0.8.4 generates the parser. The Logos lexer emits spanned tokens; the PEG
grammar consumes those tokens and accepts complete directive lines. There is no
handwritten syntax-parser fallback. Semantic checks compile the accepted
subset into the ruleset.

Logos is preferred for compile-time lexer generation and borrowed source
spans. PEG was selected over the credible LALRPOP 0.23.2 alternative because
its token-slice interface and inline semantic actions keep this deliberately
small bootstrap parser compact and avoid a separate parser build script.
LALRPOP remains viable if ambiguity or diagnostics justify migration; no
performance superiority is claimed. Neither generator implies broad SecLang
support. No project-written unsafe or FFI is used.

## Dependencies and verification

Logos and `peg` are direct library dependencies; their helper/code-generation
crates are locked transitively in `Cargo.lock`. There are no separate project
build- or dev-dependencies. The dependency-age evidence checked every locked
registry crate against crates.io `created_at` metadata and archive checksums;
all direct and transitive versions exceed 336 hours. The report and raw
metadata are retained as this PR's dependency evidence. `deny.toml` intentionally
allows Apache-2.0, MIT, and Unicode-3.0 only, rejects duplicate versions and
wildcard requirements, and allows only crates.io sources. `cargo audit` found
no known advisories at the recorded database revision. These are point-in-time
checks, not a guarantee of future security.

Verification commands: `cargo test --workspace --locked`,
`cargo run --locked -p modsec --example three_transactions`,
`RUSTFLAGS=-Dwarnings cargo build --workspace --locked`,
`cargo clippy --workspace --all-targets --locked -- -D warnings`,
`cargo +nightly fmt --all -- --check`, `cargo audit`, and
`cargo deny --locked check`.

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

`target_list::Compiled` provides a standalone selector over borrowed request
headers and arguments. Compile a target list once, then call `select` on each
`Request`; positive targets are unioned and exclusions are applied to that
union. Exact names and `/PCRE2/` name patterns are supported. The result keeps
original order, duplicate members, names, values and arbitrary bytes. Invalid
patterns are returned as typed errors. This component is not connected to rule
evaluation; other target families and update-by-ID controls are outside scope.

`Request` 以借用方式接收请求方法、目标、协议字节、请求头和请求体。
响应协议、状态码、响应头及响应体通过独立的 `with_response_*` 方法设置，
事务提供对应的只读访问器。字节切片和请求头顺序保持原样，不进行 UTF-8
解码或复制。`None` 表示未提供，空切片表示已提供的空值。此 API 不解析
HTTP 报文、不推断协议或状态码，也不校验状态码或请求头语法；宿主须提供
已分离的字段。`Transaction` 可安全地发送到作用域线程，并可携带非 `'static`
借用，前提是被借用数据在事务使用期间持续有效。

`target_list::Compiled` 提供独立的借用请求头和参数选择器。可预编译目标列表，
并对每个 `Request` 调用 `select`；正向目标取并集，再统一应用排除项。支持精确
名称和 `/PCRE2/` 名称模式。结果保留原始顺序、重复项、名称、值及任意字节。
无效模式会作为强类型错误返回。此组件尚未接入规则求值；其他目标族和按 ID
更新配置不在本次范围内。

No chains, transformations, persistence, audit logging, or later phases are implemented.
`ctl:ruleRemoveByTag=TAG` and `ctl:ruleRemoveById=ID` (a single ID or inclusive range; whitespace-separated
ID lists are rejected to match v3.0.17) are supported among ctl controls. They are
transaction-local runtime controls, not load-time configuration directives. The
parser handles this narrow subset and reports unsupported syntax with a line
number. No ModSecurity compatibility claim beyond the tested subset is made.

### Audit policy slice

`SecAuditEngine On|Off|RelevantOnly` is loaded as runtime policy, and matched
`ctl:auditEngine=On|Off|RelevantOnly` actions override it for that transaction.
After `Transaction::process_logging`, `audit_decision()` exposes the host-side
selection (`Some(true/false)`). `RelevantOnly` currently selects transactions
with an explicitly retained `auditlog` rule message; broader relevance rules
(including response-status selection) are not implemented. This is a decision
only: there is no audit sink, file logging, or `SecAuditLog` destination support.
Ordinary rule message retention remains independent of this decision.

## 中文

### 注册自定义操作符

`Engine::load_with_operators` 可选择使用每个规则集独立的
`OperatorRegistry`。注册不带 `@` 的 ASCII 名称并实现 `Operator::evaluate`；
该方法以字节切片接收候选值和参数，返回匹配结果或强类型 `OperatorError`。
加载时会捕获注册内容，不使用全局注册表或运行时可变状态。例如实现并注册
`fruit` 后，可加载 `SecRule REQUEST_METHOD "@fruit POST" "id:7,phase:1,deny,status:403"`。
普通 `Engine::load` 会明确拒绝自定义名称。目前扩展仅支持请求变量上下文
（包括方法和请求头选择器）；其他上下文仍不支持。

这是一个以兼容 ModSecurity v3.0.17 为目标的同步、安全 Rust 规则引擎原型。
当前子集支持 `SecRuleEngine On`、`REQUEST_METHOD` 上的 `@streq VALUE`、静态 `@rx PATTERN` / `!@rx PATTERN` 规则及 `id:N,phase:1,deny[,status:N]`。暂不支持动态正则宏。
不支持的指令、变量、操作符和动作会返回 `LoadError`，不会被静默接受。

运行 `cargo test --workspace --locked` 和
`cargo run -p modsec --example three_transactions`。`Engine::load` 生成不可变、
可共享的 `RuleSet`。每个 `RuleSet::transaction(Request::with_uri(method.as_bytes(),
b"/example"))` 在事务生命周期内借用请求字节；`process_request_headers` 返回 `Continue` 或
`Deny { status, rule_id }`；方法返回 `Result<Outcome, RuntimeError>`，PCRE2 执行错误会向调用方传播。示例使用同一规则集依次处理 GET、POST、GET，验证事务相互独立。第一阶段规则保留其有序 `tag` 元数据；匹配规则可通过 `ctl:ruleRemoveByTag=TAG` 在当前事务中跳过之后带有完全相同标签的规则，也可通过 `ctl:ruleRemoveById=ID` 跳过之后的指定 ID。ID 支持单个 ID 或含端点的 `START-END` 范围；为兼容 v3.0.17 动作词法，拒绝空白分隔列表。控制仅作用于当前事务，不会修改共享规则集，也不是加载期配置指令。其他 ctl 控制会明确报错。

### 引导版本设计与生成器评估

初始接口边界为 `Engine -> RuleSet -> Transaction`；加载和执行均为同步操作。
请求数据采用借用，已编译规则由不可变规则集持有。Logos 0.14.4 生成词法分析器，
`peg` 0.8.4 生成语法解析器：前者输出带跨度的 token，后者消费该 token 切片并识别
完整指令行，不存在手写语法解析回退。语义检查将支持子集编译到规则集。

选择 Logos 是因为它可在编译期生成 lexer 并保留借用的源码跨度。与 LALRPOP 0.23.2
相比，PEG 的 token-slice 接口及内嵌语义动作更适合当前刻意保持精简的引导解析器，
无需额外 parser 构建脚本。若歧义或诊断需求证明有必要，仍可重新评估 LALRPOP；不声称
性能优越。生成器不代表支持完整 SecLang。项目未自写 unsafe 或 FFI。

### 依赖与验证

Logos 0.14.4 与 `peg` 0.8.4 是库的直接依赖；相关辅助/代码生成 crate 由
`Cargo.lock` 固定。本切片没有额外项目构建或开发依赖。依赖年龄证据逐一检查锁文件内
所有注册表 crate 的 crates.io `created_at` 元数据和归档校验和，直接及传递版本均超过
336 小时；报告及原始元数据作为本 PR 的依赖证据保存。`deny.toml` 有意仅允许
Apache-2.0、MIT、Unicode-3.0，拒绝重复版本及通配符依赖，并仅允许 crates.io 来源。
记录的 RustSec 数据库版本未发现已知公告。这是特定时间的检查，不保证未来安全。

验证命令：`cargo test --workspace --locked`、
`cargo run --locked -p modsec --example three_transactions`、
`RUSTFLAGS=-Dwarnings cargo build --workspace --locked`、
`cargo clippy --workspace --all-targets --locked -- -D warnings`、
`cargo +nightly fmt --all -- --check`、`cargo audit`、`cargo deny --locked check`。

### 当前限制

尚未实现规则链、转换、持久化、审计日志或后续阶段。ctl 控制支持 `ctl:ruleRemoveByTag=TAG` 和 `ctl:ruleRemoveById=ID`（单个 ID 或闭区间；拒绝空白分隔的 ID 列表）。解析器仅覆盖上述子集，遇到不支持语法会报告行号。除已测试
子集外，不声称兼容 ModSecurity。

### 审计策略子集

支持加载 `SecAuditEngine On|Off|RelevantOnly`，以及由匹配规则中的
`ctl:auditEngine=On|Off|RelevantOnly` 对当前事务覆盖。调用
`Transaction::process_logging` 后，宿主可通过 `audit_decision()` 读取
`Some(true/false)` 选择结果。当前 `RelevantOnly` 仅选择存在显式保留的
`auditlog` 规则消息的事务；尚未实现更广泛的相关性判断（包括响应状态选择）。
这只是策略结果，不提供审计写入端、文件日志或 `SecAuditLog` 目标配置支持。
该策略不会改变普通规则消息的保留行为。

`Engine::load_file` 会在原位置展开本地 `Include`，路径相对于包含指令的文件。
支持仅作用于文件名的 `*` 和 `?`，匹配项按路径字典序展开；无匹配时返回错误。
不支持字符类、大括号展开、目录组件中的通配符、递归 glob 或 shell 命令/替换；
不会执行 shell 命令。

See [engine configuration and custom operators](docs/engine-configuration.md) (also available in [简体中文](docs/engine-configuration.md#引擎配置与自定义操作符)) for configured loading and extension limits.
