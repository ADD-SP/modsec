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
support. No project-written unsafe or FFI is used. The upstream `sha1` crate may
use unsafe Rust internally; this project calls only its safe Rust API.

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

The public byte-transformation component is independently callable, not yet wired into SecLang rule parsing/evaluation. It currently supports `t:none`,
`lowercase`, `trim`, `removeWhitespace`, `removeNulls`, `urlDecode`,
`urlDecodeUni` (default US-ASCII mapping), `hexEncode`, a selected set of
HTML named/numeric entities, and common JavaScript escapes. It applies
transforms in order, preserves malformed escapes, and borrows unchanged input. Inputs and outputs are bytes, not necessarily UTF-8. `hexEncode` returns exact lowercase hexadecimal ASCII bytes without a prefix. `t:sha1` produces only the raw 20-byte digest; apply `hexEncode` separately for textual hex. The `sha1` crate is a production dependency solely to reproduce this legacy ModSecurity transformation, not a recommendation for security-sensitive cryptography. The rule parser/evaluator does not yet execute transformations.
No URI/header/body variables, chains, general operators, actions, persistence, audit logging, or later phases are implemented. The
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
请求数据采用借用，已编译规则由不可变规则集持有。Logos 0.14.4 生成词法分析器，
`peg` 0.8.4 生成语法解析器：前者输出带跨度的 token，后者消费该 token 切片并识别
完整指令行，不存在手写语法解析回退。语义检查将支持子集编译到规则集。

选择 Logos 是因为它可在编译期生成 lexer 并保留借用的源码跨度。与 LALRPOP 0.23.2
相比，PEG 的 token-slice 接口及内嵌语义动作更适合当前刻意保持精简的引导解析器，
无需额外 parser 构建脚本。若歧义或诊断需求证明有必要，仍可重新评估 LALRPOP；不声称
性能优越。生成器不代表支持完整 SecLang。项目未自写 unsafe 或 FFI。上游
`sha1` crate 内部可能使用 unsafe Rust；本项目仅调用其安全 Rust API。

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

公开字节转换组件可独立调用，尚未接入 SecLang 规则解析/求值。目前支持
`t:none`、`lowercase`、`trim`、`removeWhitespace`、
`removeNulls`、`urlDecode`、默认 US-ASCII 映射的 `urlDecodeUni`、`hexEncode`、
部分 HTML 命名/数字实体及常见 JavaScript 转义。转换按顺序执行，保留格式错误的转义，
且输入未改变时借用原字节。输入输出是字节序列，不保证 UTF-8；`hexEncode`
返回不带前缀的小写十六进制 ASCII 字节。`t:sha1` 仅输出原始 20 字节摘要，需文本
十六进制时另行应用 `hexEncode`。`sha1` crate 是仅为兼容这一 ModSecurity 遗留转换而
引入的生产依赖，并非安全敏感密码学用途的建议。SecLang 规则解析器/求值器尚不执行转换。
尚未实现 URI/请求头/请求体变量、规则链、通用操作符、其他动作、持久化、
审计日志或后续阶段。解析器仅覆盖上述子集，遇到不支持语法会报告行号。除已测试
子集外，不声称兼容 ModSecurity。
