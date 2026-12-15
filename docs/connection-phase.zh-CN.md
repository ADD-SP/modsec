# 显式连接阶段处理

事务可通过在 `process_request_headers()` 之前调用 `Transaction::process_connection()`，执行带 `phase:0` 的普通 `SecAction`。连接阶段调用是同步且可选的；从请求头阶段开始的现有调用方行为不变。规则集保持不可变并可共享，每个事务的 TX 值彼此隔离。

```rust
use modsec::{Engine, Request};

let rules = Engine.load(
    "SecRuleEngine On\nSecAction \"id:900001,phase:0,pass,log,setvar:TX.fruit=pear\"\nSecRule TX:fruit \"@streq pear\" \"id:900002,phase:1,pass\"\n"
)?;
let mut tx = rules.transaction(Request::new("GET"));
tx.process_connection()?;
assert_eq!(tx.tx_get("fruit")?, Some(&b"pear"[..]));
tx.process_request_headers()?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

本次仅允许 `SecAction` 使用数字 `phase:0`，`SecRule` 和 `SecDefaultAction` 不接受此阶段；省略 `SecAction` 阶段仍表示阶段 1。请在请求头处理之前调用连接阶段；迟调用会返回类型化的 `TransactionError::State` 错误，不会重放之前阶段。重复连接阶段调用具有幂等性，不会重复执行动作。引擎 `Off`、处理错误及阶段观察器遵循现有事务生命周期约定。
