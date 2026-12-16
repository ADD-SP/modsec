# modsec

A synchronous, safe-Rust rule-engine prototype targeting ModSecurity v3.0.17.
The initial startup description below records the narrow first runnable slice, not current overall loader capability. At the fixed load-only milestone `c9982818db73d37b48178344b883733fc2da0f5a`, a declared CRS-derived profile was accepted by Rust and the native loader; this does **not** mean the effective CRS configuration is complete, semantically equivalent, applicable at startup, or transaction-compatible. See [the milestone evidence and gaps](verification/gaps/LOAD-MILESTONE-C9982818.md). No §2.2 phase switch is claimed. For the initial slice, `SecRuleEngine On`, `@streq VALUE`, and static `@rx PATTERN` / `!@rx PATTERN` rules on `REQUEST_METHOD`, with `id:N,phase:1,deny[,status:N]`, were supported; dynamic regex macros were not supported in that slice.
Unsupported directives, variables, operators, and actions return `LoadError`;
they are not silently accepted.
`LoadError::kind()` provides a stable, typed distinction between syntax,
unsupported-feature, and configuration failures; this is an incremental
classification API, not a promise of exhaustive diagnostics or full
ModSecurity compatibility. Existing line numbers and human-readable displays
remain available.
`LoadError::diagnostic_range()` is optional: when the selected parser reports
a byte offset, the range maps through continuation joining to physical source.
Offsets/columns count UTF-8 bytes, lines/columns are one-based, ends are
exclusive, and EOF failures may be zero-width. Semantic errors without parser
offsets (including the current component-signature quote diagnostic) do not
claim a range. `Engine::load_file` reports a child-source error through its
existing `SourceError` include context; the range is relative to the expanded
child text, not a global concatenated file.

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
rules retain their ordered `tag` metadata. Explicit phase-zero `SecAction` rules run through the optional synchronous `process_connection` lifecycle call; see [English](docs/connection-phase.md) and [简体中文](docs/connection-phase.zh-CN.md). A matching rule can use
`ctl:ruleRemoveByTag=TAG` to skip later rules with that exact tag, or
`ctl:ruleRemoveById=ID` to skip later rules by ID. The latter accepts a single ID or an inclusive `START-END` range; whitespace-
separated IDs are rejected to match v3.0.17 action tokenization. Both are transaction-local, do
not mutate the shared ruleset, and are runtime controls rather than load-time
configuration directives. Other ctl controls are rejected explicitly.

## Loader architecture and parser-generator evaluation

The public text path is `Engine::load(&str) -> Result<RuleSet, LoadError>`;
`load_file(path)` first expands local includes and retains each expanded line's
source path/line for diagnostics, then enters the same compiler. In
`load_impl`, `SourceMap` joins backslash continuations into logical lines and
maps them to original source locations. Each line is lexed by generated Logos
`Token::lexer` into borrowed `Lexeme`s (text plus byte span). The main PEG
grammar in `lib.rs` consumes token slices for selected bootstrap forms such as
`SecRuleEngine`, `Include`, `SecAction`, `SecRule`, and `SecRuleRemoveById`.
This is not the whole statement route: other directive and SecRule shape
recognition uses the generated string PEG grammar in `statement.rs`; target
lists and comma-separated action payloads are separately parsed by the PEG
grammars in `target_list.rs` and `action_list.rs`. These are syntax recognizers,
not semantic acceptance: compiler dispatch validates directive names,
variables, operators, action names/arguments, registries and configuration,
then builds the owned immutable `RuleSet`. No handwritten syntax-parser
fallback silently accepts unsupported input.

Include handling is explicit source preprocessing on `load_file` and the opt-in
`load_with_source(s)_and_includes` APIs: `sources.rs` recognizes Include lines
using Logos plus the token-slice PEG, expands local paths relative to the
containing file (or each memory root's supplied base), then sends the expanded
source to the ordinary compiler. Multiple memory roots form one ordered combined
stream; they do not claim repeated native load semantics. `Engine::load` and
`load_sources` do not read or expand includes. Thus source
mapping/continuation normalization and Include expansion are distinct from
generator parsing; Include is not a grammar-driven filesystem action during
rule compilation.

Logos was chosen for generated lexing with borrowed source slices and spans.
PEG was selected over evaluated LALRPOP 0.23.2 because these parsers need both
token-slice matching (the bootstrap route) and compact inline span-producing
recognizers over strings (statement, target and action payloads); PEG's
procedural grammar keeps these distinct jobs in library modules without a
separate parser build script. LALRPOP can also generate a parser, but its
grammar/build integration was not justified for this small, staged grammar.
No comparative performance claim is made. Generators do not imply broad
SecLang support.

Reproduce a representative public path with
`cargo run --locked -p modsec --example three_transactions`: it calls
`Engine.load(source)`, creates `RuleSet::transaction(Request::with_uri(...))`
for each method, then calls `process_request_headers`; expected output is
GET Continue, POST Deny 403/rule 1001, GET Continue. The §2.1 integration test
also asserts these results. For file preprocessing,
the `Engine::load_file` tests under `sources` cover relative nested Includes,
ordering, cycles and missing matches.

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

After `process_response_headers` completes, a host may revise a staged status
with `Transaction::update_response_status` before response-body processing or
logging. This is separate from the attach-once `attach_response_status` call:
phase 3 sees the original status, while later phases, the accessor, and
status-dependent logging use the revision. Revisions accept 100–599 and fail
without changing the current value when out of range or outside that lifecycle
window. A transaction without an initial status may also set one at this point.
This API changes host-supplied metadata only; it is not a rule intervention and
does not write response bytes or logs.

`target_list::Compiled` provides a standalone selector over borrowed request
headers and arguments. Compile a target list once, then call `select` on each
`Request`; positive targets are unioned and exclusions are applied to that
union. Exact names and `/PCRE2/` name patterns are supported. The result keeps
original order, duplicate members, names, values and arbitrary bytes. Invalid
patterns are returned as typed errors. This component is not connected to rule
evaluation; other target families and update-by-ID controls are outside scope.

`Request` 以借用方式接收请求方法、目标、协议字节、请求头和请求体。
响应协议、状态码、响应头及响应体通过独立的 `with_response_*` 方法设置，
事务提供对应的只读访问器。阶段 0 的普通 `SecAction` 可通过可选的 `process_connection` 同步执行，详见[中文说明](docs/connection-phase.zh-CN.md)和[英文说明](docs/connection-phase.md)。字节切片和请求头顺序保持原样，不进行 UTF-8
解码或复制。`None` 表示未提供，空切片表示已提供的空值。此 API 不解析
HTTP 报文、不推断协议或状态码，也不校验状态码或请求头语法；宿主须提供
已分离的字段。`Transaction` 可安全地发送到作用域线程，并可携带非 `'static`
借用，前提是被借用数据在事务使用期间持续有效。

`process_response_headers` 完成后，宿主可在响应体处理或日志处理开始前，使用
`Transaction::update_response_status` 修订已暂存的状态码。该操作不同于仅可附加一次
的 `attach_response_status`：第 3 阶段仍看到原状态，后续阶段、访问器及依赖状态码的
日志选择则使用修订值。修订范围为 100–599；超出范围或不在此生命周期窗口内时会失败，
且不会改变当前值。即使事务最初未提供状态码，也可在此时设置。该 API 只更新宿主提供的
元数据，不构成规则干预，也不会写入响应字节或日志。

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
下文的启动说明描述最初可运行的窄子集，并非当前整体加载能力。在固定的仅加载里程碑 `c9982818db73d37b48178344b883733fc2da0f5a`，Rust 与原生加载器均接受了声明的 CRS 派生配置；这**不表示**有效 CRS 配置完整、语义等价、启动时适用或事务兼容。详见[里程碑证据及差距](verification/gaps/LOAD-MILESTONE-C9982818.md)。不声称满足 §2.2 阶段切换条件。最初子集支持 `SecRuleEngine On`、`REQUEST_METHOD` 上的 `@streq VALUE`、静态 `@rx PATTERN` / `!@rx PATTERN` 规则及 `id:N,phase:1,deny[,status:N]`；该子集不支持动态正则宏。
不支持的指令、变量、操作符和动作会返回 `LoadError`，不会被静默接受。
`LoadError::diagnostic_range()` 为可选值：所选解析器提供字节偏移时，范围会
映射回续行前的物理源码。偏移和列按 UTF-8 字节计数，行列从 1 开始，结束位置
不包含在范围内，EOF 错误可能是零宽范围。没有解析器偏移的语义错误（包括当前
组件签名引号错误）不伪造范围。`Engine::load_file` 的子文件错误仍由既有
`SourceError` 包含上下文；范围相对于展开后的子文件文本，而非全局拼接文件。

运行 `cargo test --workspace --locked` 和
`cargo run -p modsec --example three_transactions`。`Engine::load` 生成不可变、
可共享的 `RuleSet`。每个 `RuleSet::transaction(Request::with_uri(method.as_bytes(),
b"/example"))` 在事务生命周期内借用请求字节；`process_request_headers` 返回 `Continue` 或
`Deny { status, rule_id }`；方法返回 `Result<Outcome, RuntimeError>`，PCRE2 执行错误会向调用方传播。示例使用同一规则集依次处理 GET、POST、GET，验证事务相互独立。第一阶段规则保留其有序 `tag` 元数据；匹配规则可通过 `ctl:ruleRemoveByTag=TAG` 在当前事务中跳过之后带有完全相同标签的规则，也可通过 `ctl:ruleRemoveById=ID` 跳过之后的指定 ID。ID 支持单个 ID 或含端点的 `START-END` 范围；为兼容 v3.0.17 动作词法，拒绝空白分隔列表。控制仅作用于当前事务，不会修改共享规则集，也不是加载期配置指令。其他 ctl 控制会明确报错。

### 加载器架构与生成器评估

公开文本加载路径为 `Engine::load(&str) -> Result<RuleSet, LoadError>`；
`load_file(path)` 先展开本地 Include 并保留展开行的源文件/行号，再进入同一编译器。
`load_impl` 中的 `SourceMap` 将反斜杠续行合并为逻辑行，并映射回原始位置。每行由
生成的 Logos `Token::lexer` 词法化为借用的 `Lexeme`（文本及字节跨度）。`lib.rs` 主 PEG
语法对 token 切片识别部分引导形式，如 `SecRuleEngine`、`Include`、`SecAction`、
`SecRule` 和 `SecRuleRemoveById`。其并非唯一语句路径：其他指令及 SecRule 形态由
`statement.rs` 的生成式字符串 PEG 语法识别；目标列表和逗号分隔动作载荷则分别由
`target_list.rs` 与 `action_list.rs` 的 PEG 语法解析。这些都只识别语法，不等于语义接受：
编译器分派会验证指令名、变量、操作符、动作名/参数、注册表及配置，再构建自有的不可变
`RuleSet`。没有手写语法解析回退来静默接受不支持输入。

Include 仅在 `load_file` 及显式选择的 `load_with_source(s)_and_includes` 源预处理中处理：`sources.rs` 用 Logos 与 token-slice PEG
识别 Include 行，按包含文件（或每个内存根指定基准）相对路径展开，再将展开文本送入普通编译器。多个内存根合并为单个有序流，不声称等同于多次原生加载。`Engine::load` 和 `load_sources`
不会读取或展开 Include。因此 SourceMap/续行规范化与 Include 展开均不同于生成器语法解析；
Include 不是规则编译期间触发文件系统操作的语义动作。

选择 Logos 是因为它能生成词法分析器并提供借用源码切片和跨度。PEG 相比评估过的
LALRPOP 0.23.2，既可匹配引导路径的 token 切片，也能紧凑地生成字符串输入上的语句、
目标及动作跨度识别器；其过程式语法无需独立 parser 构建脚本。LALRPOP 同样能生成解析器，
但对这个小型分阶段语法，尚无充分理由引入其文法/构建集成。不声称性能优越；生成器不
代表支持完整 SecLang。

使用 `cargo run --locked -p modsec --example three_transactions` 复现公开调用路径：示例
调用 `Engine.load(source)`，为每个方法创建 `RuleSet::transaction(Request::with_uri(...))`，
再调用 `process_request_headers`；预期依次为 GET Continue、POST Deny 403/规则 1001、
GET Continue。§2.1 集成测试也断言这些结果。文件预处理路径可由
`sources` 下 `Engine::load_file` 测试复现，覆盖相对嵌套 Include、排序、循环及无匹配。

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
