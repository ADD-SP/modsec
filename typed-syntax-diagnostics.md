# Typed syntax diagnostics

Recognized malformed declarations now preserve the generated parser's typed
cause (`Error::source`) and report a zero-width physical source range when
its byte offset can be mapped reliably. This covers component signatures,
target updates by ID, and action updates by ID. Unrecognized statements keep
the existing fallback diagnostic; syntax acceptance and broad error kinds do
not change.

Before this increment, malformed component signatures could return an
unrelated fallback error without a range, and tests explicitly asserted that
the range was absent. Afterward the parser cause is retained and ASCII EOF is
attributed to the actual physical line; the regression now asserts source,
line and EOF byte. LF and CRLF continuation tests exercise mapped EOF; unrelated
action typo remains rejected.

Offsets are UTF-8 byte offsets. Multibyte PEG-offset correctness is not
claimed here: it depends on the separate T1446 offset correction. No new syntax
or grammar was introduced.

## 中英文说明

已识别声明的语法错误现在保留生成式解析器的强类型原因（`Error::source`），并在字节偏移可可靠映射时提供物理源码范围。覆盖组件签名、按 ID 更新目标及按 ID 更新动作。未识别语句仍使用原有后备诊断；不改变语法接受范围或错误大类。

此前，格式错误的组件签名可能落入无关的后备错误且没有范围，测试还明确断言范围缺失。现在保留解析原因，并将 ASCII EOF 归属到实际物理行；回归测试检查错误来源、行号和 EOF 字节位置。LF/CRLF 续行测试验证映射，另有动作拼写错误仍被拒绝的负向测试。

偏移按 UTF-8 字节计数。本次不声称修复多字节 PEG 偏移；该行为依赖单独进行中的 T1446 偏移修正。本次未增加语法。

## Commands

```sh
cargo test -p modsec --test load_error_ranges --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo +nightly fmt --all -- --check
```
