# Spruce SecLang Generator

Spruce is a standalone deterministic case generator, independent of the Rust rules engine. Its syntax model follows the SecRule productions in the official ModSecurity 3.0.17 `src/parser/seclang-parser.yy` (`expression: DIRECTIVE variables op actions`); scanner token spellings are in `src/parser/seclang-scanner.ll`. `core` samples a compact subset and `broad` expands feature combinations and surface forms. `stateful` emits an `initcol`/`setvar` rule and three requests with changing query strings; confirm its semantics with the reference engine. `mutation` creates malformed syntax probes. Acceptance is deliberately unknown: mutations are hypotheses, not oracle results. Coverage metadata reports feature-signature variety, not formal grammar coverage or completed differential cases. Chains, macro expansion, target selectors and complete directive/action grammar remain unmodeled.

Run `cargo run --release -- --seed 42 --count 1000 --family broad > cases.tsv 2> metadata.json`. Stdout is a streaming case-v1 ASCII TSV, one case per LF; metadata is separate stderr. Field order follows the Driver contract. Repeating seed, count and family reproduces bytes. Rejection probes use zero transactions without claiming reference acceptance; other samples use synthetic loopback-address transactions. Ports remain in range at arbitrary batch indexes.

# Spruce SecLang 生成器

Spruce 是独立于 Rust 规则引擎的确定性用例生成器。语法模型依据 ModSecurity 3.0.17 官方源码 `src/parser/seclang-parser.yy` 中的 SecRule 产生式（`expression: DIRECTIVE variables op actions`）；扫描器词元拼写见 `src/parser/seclang-scanner.ll`。`core` 使用紧凑子集，`broad` 扩大变量、操作符、转换、动作和表面形式组合。`stateful` 生成 `initcol`/`setvar` 规则及三个查询字符串不同的有序请求；其语义仍须由参考引擎确认。`mutation` 生成语法探针。接受状态有意标为未知：变异只是待验证假设，不是参考结果。覆盖元数据统计特征签名种类，不代表完整语法覆盖或已完成的差分用例。链式规则、宏展开、目标选择器及完整指令/动作语法尚未覆盖。

运行 `cargo run --release -- --seed 42 --count 1000 > cases.tsv 2> metadata.json`。标准输出为流式 case-v1 ASCII TSV，每个 LF 一条；元数据单独写入标准错误。重复种子和数量可复现字节。拒绝探针使用零事务，其他样本配有本地良性合成请求。有状态模式重复请求三次，但尚未建模持久集合操作或断言状态变化。
