# 同步扩展组合

`EngineConfig` 可在一次编译中组合自定义字节变量集合、`CustomTransformation`、`Operator` 和 `Action`。将 `Observer` 附加到生成的不可变 `RuleSet`，即可跨线程克隆/共享规则集。事务在其生命周期内借用请求字节，因此 scoped thread 可处理栈上输入，无需复制为 `'static`。完整组合测试涵盖动作标签顺序、匹配/未匹配事件、事务隔离、规则集替换及未配置 loader 的拒绝行为，可运行 `cargo test -p modsec --test extension_regressions extension_composition::`。

测试夹具按字节工作：集合返回 `pear` 和 `plum`，转换为候选值添加 `fruit:` 前缀，操作符比较字节。匹配规则按声明顺序执行两个动作。注册表是编译输入；后续未配置注册表的加载会拒绝自定义名称，而不会静默忽略。宿主选择新规则集时，既有事务仍保留原规则集。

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
