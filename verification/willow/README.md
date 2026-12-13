# Willow SecLang case generator / Willow SecLang 用例生成器

Willow is a standalone, deterministic, standard-library-only generator for isolated ModSecurity SecLang differential-testing fixtures. It is not a parser or an engine, and never links the reference engine. Its feature catalog is informed by the official v3.0.17 grammar at `/opt/modsecurity-3.0.17/src/parser/seclang-parser.yy` and scanner. It emits `case-v1` lines on stdout and JSON metadata on stderr.

Willow 是独立、确定性的标准库生成器，用于隔离的 ModSecurity SecLang 差异测试夹具。它不是解析器或引擎，也不链接参考引擎。功能目录参考官方 v3.0.17 文法 `/opt/modsecurity-3.0.17/src/parser/seclang-parser.yy` 及扫描器。stdout 输出 `case-v1` 行，stderr 输出 JSON 元数据。

## Usage / 用法

```sh
cargo run --release -- --seed 42 --count 10000 --family broad
cargo run --release -- --seed 42 --count 10000 --family simple
```

`--seed` and `--count` are decimal `u64` values. `simple` and `broad` select early integration and expanded feature catalogs. Each line is independently reproducible from seed and index. Metadata includes expected accept/reject classification, feature, and aggregate counts; it is never included in case input. Transactions are benign synthetic data; there is no external traffic.

`--seed` 和 `--count` 为十进制 `u64`。`simple` 和 `broad` 分别选择早期集成和扩展功能目录。每行可由种子与索引独立复现。元数据含预期接受/拒绝分类、功能及汇总计数，不进入用例输入。事务数据为合成安全数据，不产生外部流量。

## Design / 设计

The generator combines catalog entries spanning variables, operators, transformations, phases, and actions; it emits a two-transaction series per rule and deterministic mutations using an unknown action. Input fields are lowercase hex, with `-` representing empty bytes. Streaming output keeps memory bounded by one generated case. The reference grammar has extensive Bison productions and scanner token rules; this initial catalog samples those forms rather than claiming exhaustive grammar coverage. Expand catalog variants as integration identifies needs. Mutation accept/reject labels are hypotheses for differential execution. A local sanity check against the installed unmodified v3.0.17 `modsec-rules-check`, using seed 123 and 100 cases, loaded all 82 unmutated rules and rejected all 18 unknown-action mutants. This small check is not comprehensive semantic validation.

生成器组合覆盖变量、操作符、转换和动作的目录项；每条规则配两个事务的序列，并以未知动作生成确定性变异。输入字段使用小写十六进制，空字节以 `-` 表示。流式输出将内存限制为单个用例。参考文法包含大量 Bison 产生式与扫描器词法规则；当前目录仅抽样这些形式，不宣称覆盖完整文法。集成过程中可扩充目录。变异接受/拒绝标记是差异执行前的假设。使用 seed 123 和 100 条用例对已安装的未修改 v3.0.17 `modsec-rules-check` 进行本地冒烟检查：82 条未变异规则全部加载，18 条未知动作变异全部被拒绝。这不是全面语义验证。

## Checks / 检查

```sh
cargo test --locked
RUSTFLAGS='-D warnings' cargo clippy --all-targets --locked
cargo +nightly fmt --all -- --check
```
