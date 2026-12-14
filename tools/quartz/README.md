# Quartz bootstrap SecLang generator / Quartz 引导期 SecLang 生成器

## English
Quartz is an offline, deterministic generator for a deliberately narrow bootstrap profile, not a SecLang parser or full-grammar generator. It was designed from the official v3.0.17 grammar `/opt/modsecurity-3.0.17/src/parser/seclang-parser.yy` and scanner `.ll`: official SecRule has variables, operator and actions; Quartz specializes §1.3's `REQUEST_METHOD` / `@streq` form. The only configuration is exact `SecRuleEngine On`; rule bytes are preserved.

Run in this directory: `cargo test --workspace --locked`; fmt: `cargo +nightly fmt --all -- --check`; lint: `cargo clippy --workspace --all-targets --locked -- -D warnings`; coverage: `cargo llvm-cov --workspace --all-targets --locked` (if available).

CLI: `cargo run --locked -- <nonzero-u64-seed> <valid-count> <rejection-count>`. stdout is M1, one ASCII record/LF: lowercase hex of complete rule bytes, TAB, comma-separated lowercase-hex method bytes. Each method is one transaction in order; consumer fixes `/example`, HTTP/1.1, no extra headers, identical initial state. Valid records include matching/nonmatching benign methods. Rejection records have empty method field and mutate status into invalid boundaries 399, 600, or 99. stderr reports profile/version/seed/counts. IDs are unique. Exact duplicate records are refused; dedup across batches/generators belongs to consumer and compares rule bytes plus methods, not diagnostics.

Valid combinations vary six conservative methods and six ordinary 4xx statuses; mutations only test status boundaries. Not full grammar or official-suite validation; no broad compatibility claim. Std-only xorshift is deterministic; seed zero is refused. No network/runtime dependencies.

## 中文
Quartz 是离线确定性生成器，仅覆盖刻意收窄的引导期配置；它不是 SecLang 解析器或完整语法生成器。设计依据官方 v3.0.17 语法 `/opt/modsecurity-3.0.17/src/parser/seclang-parser.yy` 和扫描器 `.ll`：官方 SecRule 包含变量、操作符、动作；Quartz 聚焦 §1.3 的 `REQUEST_METHOD` / `@streq`。配置仅为精确的 `SecRuleEngine On`；规则字节原样保留。

在本目录运行：`cargo test --workspace --locked`；格式：`cargo +nightly fmt --all -- --check`；Lint：`cargo clippy --workspace --all-targets --locked -- -D warnings`；覆盖率：`cargo llvm-cov --workspace --all-targets --locked`（若可用）。

命令：`cargo run --locked -- <非零u64种子> <合法数量> <拒绝数量>`。stdout 为 M1，每行 ASCII：完整规则字节的小写十六进制、TAB、逗号分隔的小写十六进制方法字节。每个方法按序对应独立事务；消费端固定 `/example`、HTTP/1.1、无附加头、相同初始状态。合法记录有匹配和不匹配的良性方法。拒绝记录方法字段为空，将状态码变异为非法边界 399、600 或 99。stderr 报告配置/版本/种子/数量。ID 唯一。拒绝完全重复记录；跨批次和生成器去重由消费端负责，按规则字节和方法比较，而非诊断元数据。

合法组合变化六种保守方法和六种普通 4xx 状态码；变异仅测试状态码边界。非完整语法或官方套件验证，不作广泛兼容声明。仅标准库 xorshift、确定性，拒绝零种子。无网络/运行时依赖。
