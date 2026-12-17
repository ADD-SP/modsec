# 借用式事务生命周期集成指南

`Transaction<'s, 'r>` 分别以 `'s` 借用不可变 `RuleSet`，以 `'r` 借用请求/响应输入；二者生命周期不同。规则集所有者必须比事务活得久；每个字节切片和每个 `Header` 描述符均须在 `'r` 内有效。描述符本身包含借用的名称和值，因此仅保留底层字节而让描述符切片先失效仍不够。

不要求 `'static`。事务可移动到作用域线程，但不得超过任一借用输入或规则集的生命周期。以下示例展示阶段推进时保留原始请求字节；原始访问器返回已提供的输入，而规则可见性取决于阶段处理及引擎配置。

下面的独立可运行示例将借用栈上请求字节的事务移动到作用域线程。作用域确保线程在输入或规则集失效前结束；`Transaction` 无需 `'static` 约束。

```rust
use modsec::{Engine, Request};
let rules = Engine.load("SecRuleEngine On")?;
let body = [0xff, 0x00, b'x'];
let request = Request::new("POST").with_request_body(&body);
let tx = rules.transaction(request);
std::thread::scope(|scope| {
    scope.spawn(move || {
        assert_eq!(tx.request_body(), Some(body.as_slice()));
    }).join().unwrap();
});
# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
use modsec::{Engine, Header, Request};
let rules = Engine.load("SecRuleEngine On")?;
let body = [0xff, 0x00, b'x'];
let header_name = b"content-type";
let header_value = b"application/octet-stream";
let request_headers = [Header { name: header_name, value: header_value }];
let request = Request::new("POST").with_request_body(&body).with_headers(&request_headers);
let mut tx = rules.transaction(request);
assert_eq!(tx.request_body(), Some(body.as_slice()));
tx.process_request_headers()?;
tx.process_request_body()?;
assert_eq!(tx.request_body(), Some(body.as_slice()));
tx.process_response_headers()?;
let response = [0xfe, 0x01];
tx.attach_response_body(&response)?;
assert_eq!(tx.response_body(), Some(response.as_slice()));
tx.process_response_body()?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

迟到附加仅能在对应响应阶段前进行，不会追溯影响先前规则求值。原始访问器可独立于规则可见性暴露已附加字节；例如响应体规则执行前，访问器即可读取新附加的字节。`process_response_body` 在该阶段使字节可见，但仍受响应体访问配置约束。

已有事务存续期间，旧规则集保持所有权；新加载的规则集可独立服务新事务：

规则加载是同步的，不会替换旧规则集。调用方可在旧事务仍存续时通过作用域线程编译新版本，在线程 join 后用新版本创建后续事务。须在各自事务结束前保留对应规则集及所有借用请求缓冲区；无需全局版本切换或 `'static` 输入。借用生命周期与事务关联 API 契约用例共用 `transaction_api_contracts` 集成测试二进制。`cargo test -p modsec --test observer_regressions transaction_api_contracts:: transaction_api_contracts::borrowed_lifecycle_rule_versions::` 使用合成水果标签、字节读回及新旧规则结果验证此模式。

```rust
use modsec::{Engine, Request};
let old = Engine.load("SecRuleEngine On")?;
let mut in_flight = old.transaction(Request::new("GET"));
in_flight.process_request_headers()?;
let new = Engine.load("SecRuleEngine Off")?;
let mut next = new.transaction(Request::new("GET"));
next.process_request_headers()?;
in_flight.process_response_headers()?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

丢弃 `Copy` 数组并不能有效验证生命周期：应使用非 `Copy` 的拥有型缓冲区，并让事务持续借用它。对应的正例证明所有者仍有效时同一 API 可成功借用：

```rust
use modsec::{Engine, Request};
let rules = Engine.load("SecRuleEngine On")?;
let body = vec![0_u8, 1];
let tx = rules.transaction(Request::new("POST").with_request_body(&body));
assert_eq!(tx.request_body(), Some(body.as_slice()));
# Ok::<(), Box<dyn std::error::Error>>(())
```

以下聚焦的编译失败示例验证真实限制（非 `Copy` 所有者在仍被借用时失效）：

```compile_fail
use modsec::{Engine, Request};
let rules = Engine.load("SecRuleEngine On")?;
let tx;
{
    let body = vec![0_u8];
    tx = rules.transaction(Request::new("POST").with_request_body(&body));
}
tx.request_body(); // 请求字节不能早于事务失效
# Ok::<(), Box<dyn std::error::Error>>(())
```

```compile_fail
use modsec::{Engine, Request};
let rules = Engine.load("SecRuleEngine On")?;
let mut tx = rules.transaction(Request::new("GET"));
let response = vec![0_u8];
tx.attach_response_body(&response)?;
let tx = tx;
drop(response);
tx.response_body(); // 附加的非 Copy 所有者必须保持有效
# Ok::<(), Box<dyn std::error::Error>>(())
```

```compile_fail
use modsec::{Engine, Header, Request};
let rules = Engine.load("SecRuleEngine On")?;
let name = b"X-Fruit".to_vec();
let value = b"pear".to_vec();
let mut tx;
{
    let descriptors = vec![Header { name: &name, value: &value }];
    tx = rules.transaction(Request::new("GET").with_headers(&descriptors));
}
tx.process_request_headers(); // header descriptors, not just their byte owners, must outlive the transaction
# Ok::<(), Box<dyn std::error::Error>>(())
```

```compile_fail
use modsec::{Engine, Request};
let tx;
{
    let rules = Engine.load("SecRuleEngine On")?;
    tx = rules.transaction(Request::new("GET"));
}
tx.process_request_headers(); // 规则集所有者必须比事务活得久
# Ok::<(), Box<dyn std::error::Error>>(())
```
