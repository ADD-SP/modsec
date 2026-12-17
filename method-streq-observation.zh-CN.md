# 标量方法比较观察

`Observer::on_method_streq` 是同步宿主回调，仅覆盖一种刻意限定的情况：普通标量 `SecRule REQUEST_METHOD "@streq ..."` 求值。事件包含原始方法字节、实际传给操作符的候选字节（转换后）、展开后的操作数、原始谓词结果，以及取反后的有效结果；同时标明事务、阶段和规则。若宿主需要在回调结束后保留字节，必须在回调期间复制。

```rust
use modsec::{Engine, MethodStreqObservation, Observer, PhaseEvent, Request};
use std::sync::{Arc, Mutex};
#[derive(Clone, Debug, Default)]
struct Facts(Arc<Mutex<Vec<(u64, u8, u64, Vec<u8>, Vec<u8>, Vec<u8>, bool, bool)>>>);
impl Observer for Facts {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_method_streq(&self, e: MethodStreqObservation<'_>) {
        self.0.lock().unwrap().push((e.transaction_id, e.phase, e.rule_id,
            e.input.to_vec(), e.candidate.to_vec(), e.operand.to_vec(), e.matched, e.effective_match));
    }
}
let facts = Facts::default();
let rules = Engine.load(concat!(
    "SecRuleEngine On\n",
    "SecRule REQUEST_METHOD \"@streq GET\" \"id:1,phase:1,pass,nolog\"\n",
    "SecRule REQUEST_METHOD \"@streq POST\" \"id:2,phase:1,pass,nolog\"\n",
)).unwrap().with_phase_observer(facts.clone());
let mut tx = rules.transaction(Request::new("GET"));
tx.process_request_headers().unwrap();
assert_eq!(facts.0.lock().unwrap().len(), 2);
```

该回调独立于 `SecDebugLog` 输出，不会合成或承诺复现原生日志文本，也不受调试级别控制。当前求值器仅支持单一标量 `REQUEST_METHOD` 选择器与 `@streq`。规则链、多匹配选择器、目标更新、自定义变量解析、其他选择器及其他操作符均不会产生此事件。它是求值事实 API，不是错误日志或审计序列化。普通规则观察回调仍可提供广泛的规则结果/上下文，但不暴露操作数。
