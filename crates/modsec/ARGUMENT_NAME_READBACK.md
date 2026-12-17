# Argument-name readback / 参数名读取

`Transaction::readback` accepts `ARGS_NAMES`, `ARGS_GET_NAMES`, and `ARGS_POST_NAMES`, optionally followed by `:literal-name`. Results carry each argument name in `VariableValue::bytes` (and no separate key). Names are borrowed byte-for-byte from the effective argument source; duplicates and source ordering are retained. A keyed selector uses the same ASCII-case-insensitive literal filter as its ordinary argument family. This is the Rust host readback interface, not a claim of native ModSecurity host API parity.

Selectors project the transaction's effective existing sources: explicit query/form inputs retain their precedence, while parser-produced sources become visible only after their existing processing phase prepared them. Readback neither parses nor runs a phase. Missing/unprepared sources produce `None`; a prepared source with no entries produces `Some(vec![])`; an entry whose name is empty produces a present value containing empty bytes. Invalid/unsupported selectors return `TransactionReadError`.

```rust
use modsec::{Engine, Request};
let rules = Engine.load("SecRuleEngine On\n")?;
let mut tx = rules.transaction(Request::with_uri(b"GET", b"/?fruit=pear"));
assert_eq!(tx.readback(b"ARGS_GET_NAMES")?, None); // no implicit parse
tx.process_request_headers()?;
let values = tx.readback(b"ARGS_GET_NAMES:fruit")?.unwrap();
assert_eq!(values[0].bytes.as_ref(), b"fruit");
# Ok::<(), Box<dyn std::error::Error>>(())
```

## 中文

`Transaction::readback` 支持 `ARGS_NAMES`、`ARGS_GET_NAMES` 和 `ARGS_POST_NAMES`，可选地追加 `:literal-name`。结果将参数名放在 `VariableValue::bytes` 中（独立的 `key` 为空）。名称按有效参数源以借用字节原样返回；保留重复项和来源顺序。带名称的选择器沿用普通参数族的 ASCII 不区分大小写字面过滤规则。这是 Rust 宿主读取接口，不表示与原生 ModSecurity 宿主 API 等价。

选择器投影事务当前有效的已有来源：显式 query/form 输入保持原有优先级；解析器生成的来源仅在既有处理阶段准备后可见。读取不会解析输入，也不会运行阶段。来源缺失或尚未准备时返回 `None`；已准备但无条目时返回 `Some(vec![])`；名称为空的条目则返回一个空字节值。无效或不支持的选择器返回 `TransactionReadError`。
