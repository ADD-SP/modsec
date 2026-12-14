# Cedar bootstrap SecLang generator / Cedar 引导期 SecLang 生成器

## English

Cedar is an offline, dependency-free Rust 2024 generator for a deliberately narrow bootstrap profile derived from the ModSecurity v3.0.17 SecLang grammar (`/opt/modsecurity-3.0.17/src/parser/seclang-parser.yy`). It does not invoke an engine or claim full grammar/official-suite coverage.

Profile `bootstrap-1` emits either a supported positive document (`SecRuleEngine On` and exactly one REQUEST_METHOD `@streq` rule with id, phase:1, deny and 4xx status) or a single unknown-directive mutation. Positive rule methods come from a fixed uppercase ASCII pool; IDs are positive; transaction list pairs matching and non-matching methods in deterministic sequences. Each method is a separate synthetic request to `/example`, HTTP/1.1, with no extra headers and identical initial state. Rejections have an empty second field. The rule bytes are preserved via lowercase hex encoding.

M1 wire format: each LF-terminated record is lowercase hex of all rule bytes, TAB, then a nonempty comma-separated list of lowercase-hex method bytes; rejection-only records may have an empty field. Exact records are deduplicated within a batch, preserving first occurrence. Reproducibility: same seed and count yield identical stdout. Stderr reports version/profile, seed, requested count, unique count, valid/rejection count and duplicate count. Diagnostics are generation bookkeeping, not verified grammar coverage.

Run: `cargo test --locked`; `cargo run --locked -- 12345 100 > batch.m1`. CLI arguments are seed (u64) and requested records (usize). No external dependencies. Future syntax profiles must be separately named and explicitly described.

## 中文

Cedar 是离线、无依赖的 Rust 2024 生成器，依据 ModSecurity v3.0.17 SecLang 文法（`/opt/modsecurity-3.0.17/src/parser/seclang-parser.yy`）实现刻意狭窄的引导期配置；不调用规则引擎，也不声称覆盖完整文法或官方测试集。

`bootstrap-1` 生成受支持的正向规则文档（`SecRuleEngine On` 及恰好一条 REQUEST_METHOD `@streq` 规则，包含 id、phase:1、deny 和 4xx 状态码），或单一维度的畸形变体。正向方法来自固定的大写 ASCII 集合；ID 为正数；事务方法序列确定性地包含匹配和不匹配请求。每个方法代表独立的 `/example`、HTTP/1.1 合成请求，不增加请求头且初始状态相同。仅拒绝用例的第二字段为空。原始规则字节通过小写十六进制编码保留。

M1 格式：每条以 LF 结束，先是完整规则字节的小写十六进制，再是 TAB，之后是非空的逗号分隔小写十六进制方法字节列表；仅拒绝用例可使用空字段。每批按完整记录精确去重并保留首次出现。相同种子和数量产生相同标准输出。标准错误报告版本/配置、种子、请求数量、唯一数量、正向/拒绝数量和重复数量；这些仅为生成统计，不代表已验证的文法覆盖率。

运行：`cargo test --locked`；`cargo run --locked -- 12345 100 > batch.m1`。参数为 u64 种子和 usize 请求数量。无外部依赖。未来语法扩展须使用单独命名并明确描述的配置。
