# 同步扩展组合

`EngineConfig` 可在一次编译中组合自定义字节变量集合、`CustomTransformation`、`Operator` 和 `Action`。将 `Observer` 附加到生成的不可变 `RuleSet`，即可跨线程克隆/共享规则集。事务在其生命周期内借用请求字节，因此 scoped thread 可处理栈上输入，无需复制为 `'static`。完整组合测试涵盖动作标签顺序、匹配/未匹配事件、事务隔离、规则集替换及未配置 loader 的拒绝行为，可运行 `cargo test -p modsec --test extension_regressions extension_composition::`。

测试夹具按字节工作：集合返回 `pear` 和 `plum`，转换为候选值添加 `fruit:` 前缀，操作符比较字节。匹配规则按声明顺序执行两个动作。注册表是编译输入；后续未配置注册表的加载会拒绝自定义名称，而不会静默忽略。宿主选择新规则集时，既有事务仍保留原规则集。

## 借用式花园流水线（可运行的分组示例）

完整公开 API 示例见 [`borrowed_garden_composition.rs`](../crates/modsec/tests/grouped_sources/borrowed_garden_composition.rs)。其中五类普通 Rust 扩展为：

- `Garden`：按顺序将每个 `x-garden` 请求头返回为借用的 `Cow` 值；没有匹配请求头时返回已知空集合。
- `Prefix`：仅在添加 `garden:` 前缀时复制候选值；空字段返回 `TransformationError`。
- `Equal`：比较转换后的字节与规则参数。
- `Mark`：增加共享原子计数器，并添加事务本地标签。
- `Phases`：在宿主内存中记录同步阶段边界。

`configured("rose", &count)` 通过 `EngineConfig` 注册前四类扩展，加载阶段 1 的 `GARDEN` 规则，包含 `@gardenequal garden:rose`、`t:gardenprefix`、`gardenmark` 和 `setvar:tx.flower=rose`，随后通过 `with_phase_observer` 附加 `Phases`。阶段 4 的 TX 回读规则再次调用 `gardenmark`。配置启用 `SecResponseBodyAccess On`，使阶段 4 的规则执行。以下摘录使用这些夹具定义（导入和完整断言见链接源码）：

```rust
// Excerpt from borrowed_garden_composition.rs; configured() registers
// Garden, Prefix, Equal, Mark and Phases using EngineConfig.
let count = Arc::new(AtomicUsize::new(0));
let (rules, events) = configured("rose", &count);
let mut current = Arc::new(rules);
let retained = Arc::clone(&current); // keep the old generation alive
let fern = String::from("fern");
let rose = String::from("rose");
let headers = [
    Header { name: b"x-garden", value: fern.as_bytes() },
    Header { name: b"x-garden", value: rose.as_bytes() },
];
let water = String::from("water");
let bloom = String::from("bloom");
let request = Request::new("GET").with_headers(&headers)
    .with_request_body(water.as_bytes()).with_response_body(bloom.as_bytes());
let mut old = retained.transaction(request);
old.process_request_headers().unwrap();
assert_eq!(old.tx_get("flower").unwrap(), Some(b"rose".as_slice()));
let (replacement, _) = configured("lily", &count);
current = Arc::new(replacement);
let mut fresh = current.transaction(request);
fresh.process_request_headers().unwrap();
assert!(fresh.labels().is_empty()); // rose does not match the lily generation
std::thread::scope(|scope| {
    scope.spawn(move || {
        old.process_request_body().unwrap();
        old.process_response_headers().unwrap();
        old.process_response_body().unwrap();
        old.process_logging().unwrap();
        assert_eq!(old.labels(), ["garden matched", "garden matched"]);
    }).join().unwrap();
});
```

仅运行以下具名普通测试：

```sh
cargo test --locked -p modsec --test extension_regressions borrowed_garden_composition::borrowed_multivalue_pipeline_survives_replacement_and_thread_transfer -- --exact
cargo test --locked -p modsec --test extension_regressions borrowed_garden_composition::empty_collection_and_typed_transform_error_do_not_leak_to_next_transaction -- --exact
```

第一个测试验证第二个候选值经过自定义转换与操作符后匹配、借用请求/响应头及正文、scoped thread 中的事务转移和规则集共享、新旧版本的匹配对照、TX 隔离，以及阶段 1–5 的顺序。活动事务需要独立的 `Arc` 绑定：替换宿主当前绑定时，不能销毁它们借用的规则集。第二个测试区分空集合与存在但为空的字段，核对强类型转换错误以及没有动作/TX 副作用，再确认新事务仍然成功。这些是 Rust 宿主契约，不是原生差分结果。此流程未发现引擎/API 变更需求或兼容性缺口。

## 链成员 TX 赋值观察

`Observer::on_chain_tx_assignment` 是独立的可选回调，仅报告已匹配链成员成功执行的字面量 `setvar:TX.name=value` 写入。事件关联顶层规则、阶段和从零开始的成员位置（起始成员为零），并提供规范化名称及赋值字节。事件在实际写入点同步、按动作顺序送达；即使后续成员未匹配，之前写入仍会报告。未匹配成员、失败或无效果的写入、算术、删除、非 TX 目标和动态值均不回调。为保持兼容，既有 `on_tx_assignment` 明确排除所有链写入。事件表示实际写入，并非最终 TX 状态快照或预测。字节切片仅在同步回调期间借用；需保留时请自行复制。数据可能来自应用输入，请避免不必要地记录或留存。未安装观察器或不实现此回调不会改变求值语义。

下面的代码可通过 `cargo test --doc -p modsec` 执行：

```rust
use modsec::{Engine, Observer, Request};
use std::sync::{Arc, Mutex};
#[derive(Debug, Default, Clone)]
struct Writes(Arc<Mutex<Vec<(usize, Vec<u8>)>>>);
impl Observer for Writes {
    fn on_chain_tx_assignment(&self, e: modsec::ChainTxAssignment<'_>) {
        self.0.lock().unwrap().push((e.member_position, e.value.to_vec()));
    }
    fn on_phase(&self, _event: modsec::PhaseEvent) {}
}
let observer = Writes::default();
let rules = Engine.load(concat!("SecRuleEngine On\n", "SecRule REQUEST_METHOD \"@streq POST\" \"id:991,phase:1,pass,nolog,chain\"\n", "SecRule REQUEST_METHOD \"@streq POST\" \"setvar:TX.fruit=pear\"\n"))?.with_phase_observer(observer.clone());
let mut tx = rules.transaction(Request::new("POST"));
tx.process_request_headers()?;
assert_eq!(observer.0.lock().unwrap().as_slice(), &[(1, b"pear".to_vec())]);
# Ok::<(), Box<dyn std::error::Error>>(())
```
