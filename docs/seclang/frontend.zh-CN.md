# SecLang 前端基础

独立的 `modsec-seclang` crate 是首个生产实现切片，并非完整的 ModSecurity
解析器。它使用 Logos 生成字节词法分析器，并使用 LALRPOP 生成外部 Token
语法分析器。目前只识别三字段形式的 `SecRule` 行，字段内容保持不透明；尚不
解析 include、动作列表或选择器，也不编译规则，且不宣称兼容 ModSecurity。

`Directive::span` 和 `ParseError::byte_offset` 使用半开源字节偏移；字段切片借用
输入。错误以 `Lexical` 或 `Syntax` 强类型返回，不会直接打印。此窄语法有意拒绝
没有行结束符的 EOF。候选生成器和其他方案见 `design/frontend.en.md`；该评估分别
推荐 Logos 与 LALRPOP，但不证明其适用于完整语言。使用生成器实现需要引入这些
依赖；候选版本及锁文件年龄证据记载于可行性报告，并须对提交的锁文件复核。请在
锁定依赖树上运行 `cargo audit` 和 `cargo deny check`。

```sh
cargo test -p modsec-seclang --locked
cargo +nightly fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
```
