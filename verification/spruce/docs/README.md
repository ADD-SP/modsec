# Spruce SecLang Generator

Spruce is a standalone deterministic case generator, independent of the Rust rules engine. Its syntax model follows the SecRule productions in the official ModSecurity 3.0.17 `src/parser/seclang-parser.yy` (`expression: DIRECTIVE variables op actions`); scanner token spellings are in `src/parser/seclang-scanner.ll`. It currently composes common variable, operator, transformation and action families, then occasionally appends malformed syntax to create rejection probes. This is a broad starter, not a claim of exhaustive official grammar coverage. In particular chain, macro, target selector and multiline continuations remain future work.

Run `cargo run --release -- --seed 42 --count 1000 > cases.tsv 2> metadata.json`. Stdout is a streaming case-v1 ASCII TSV, one case per LF; metadata is separate stderr. Field order follows the Driver contract. Repeating seed and count reproduces bytes. Cases that mutate rule syntax use zero transactions; accepted-shaped rules carry a benign synthetic transaction. Stateful series are not yet modeled.

# Spruce SecLang 生成器

Spruce 是独立于 Rust 规则引擎的确定性用例生成器。语法模型依据 ModSecurity 3.0.17 官方源码 `src/parser/seclang-parser.yy` 中的 SecRule 产生式（`expression: DIRECTIVE variables op actions`）；扫描器词元拼写见 `src/parser/seclang-scanner.ll`。当前组合常见变量、操作符、转换和动作，并偶尔附加非法语法以生成拒绝用例。这是覆盖面较广的初始版本，并不声称穷尽官方语法。链式规则、宏、目标选择器和多行续接尚未实现。

运行 `cargo run --release -- --seed 42 --count 1000 > cases.tsv 2> metadata.json`。标准输出为流式 case-v1 ASCII TSV，每个 LF 一条；元数据单独写入标准错误。重复种子和数量可复现字节。语法变异用例使用零事务，其他规则配有良性合成事务。当前尚未建模有状态事务序列。
