# 自定义同步动作

自定义动作是调用方提供的普通 Rust 值。`EngineConfig::actions_mut` 可将动作注册表与自定义操作符组合用于同一 `load_with_config` 和 `load_file_with_config` 编译路径；仅动作调用方仍可使用 `load_with_actions`。规则加载时解析动作，随后由不可变规则集共享，因此实现须满足 `Send + Sync + Debug`。动作同步执行，只能取得匹配规则 ID 和事务本地标签，不能执行命令或访问引擎内部状态。

```rust
use modsec::{Action, ActionContext, ActionError, ActionRegistry, Engine, Request};
#[derive(Debug)] struct Label;
impl Action for Label {
    fn execute(&self, context: &mut ActionContext<'_>) -> Result<(), ActionError> {
        context.add_label(format!("rule-{}", context.rule_id()));
        Ok(())
    }
}
let mut actions = ActionRegistry::new();
actions.register("mark", Label)?;
let rules = Engine.load_with_actions(
    "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:9001,phase:1,pass,mark\"\n",
    &actions,
)?;
let mut tx = rules.transaction(Request::new("POST"));
tx.process_request_headers()?;
assert_eq!(tx.labels(), &["rule-9001"]);
# Ok::<(), Box<dyn std::error::Error>>(())
```

名称限 ASCII 字母数字和下划线；注册表内不得重复，也不得覆盖内置动作。未知动作会导致加载错误。只有整条规则链均匹配后，才按原动作顺序调用实现；deny 短路和失败的链不会执行动作。效果隔离于单个事务。错误以 `TransactionError::Action` 返回，并保留类型化的 `ActionError` 来源。

若动作本身遵守 `Send + Sync`，即可并行处理事务。每请求可变状态应放在提供的上下文中，而非共享可变全局状态。涉及兼容性时，尽量保持实现确定性。
