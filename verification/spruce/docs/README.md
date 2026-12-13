# Spruce SecLang Generator

Spruce is a standalone deterministic case generator, independent of the Rust rules engine. Its syntax model follows the SecRule productions in the official ModSecurity 3.0.17 `src/parser/seclang-parser.yy` (`expression: DIRECTIVE variables op actions`); scanner token spellings are in `src/parser/seclang-scanner.ll`. `core` samples a compact subset; `broad` selects from larger variable/operator/transformation/action families; `stateful` emits three ordered synthetic transactions for accepted rules; `mutation` emits syntax-rejection probes. This is not exhaustive grammar coverage: chains, macro expansion, target selectors, multiline continuation and comprehensive directives/actions remain unmodeled. Rejection labels are intended classifications, not oracle-verified outcomes.

Run `cargo run --release -- --seed 42 --count 1000 --family broad > cases.tsv 2> metadata.json`. Stdout is a streaming case-v1 ASCII TSV, one case per LF; metadata is separate stderr. Field order follows the Driver contract. Repeating seed and count reproduces bytes. Rejection probes use zero transactions; other samples have benign local synthetic requests. Stateful mode repeats a request tuple three times but does not model persistent-collection operations or assert state transitions.

# Spruce SecLang 生成器

Spruce 是独立于 Rust 规则引擎的确定性用例生成器。语法模型依据 ModSecurity 3.0.17 官方源码 `src/parser/seclang-parser.yy` 中的 SecRule 产生式（`expression: DIRECTIVE variables op actions`）；扫描器词元拼写见 `src/parser/seclang-scanner.ll`。`core` 使用紧凑子集，`broad` 从更大的变量、操作符、转换和动作族中选择，`stateful` 为接受类规则输出三个有序合成事务，`mutation` 输出语法拒绝探针。本工具不覆盖完整官方语法：链式规则、宏展开、目标选择器、多行续接及完整指令/动作尚未建模。拒绝标签是预期分类，未经参考实现核验。

运行 `cargo run --release -- --seed 42 --count 1000 > cases.tsv 2> metadata.json`。标准输出为流式 case-v1 ASCII TSV，每个 LF 一条；元数据单独写入标准错误。重复种子和数量可复现字节。拒绝探针使用零事务，其他样本配有本地良性合成请求。有状态模式重复请求三次，但尚未建模持久集合操作或断言状态变化。
