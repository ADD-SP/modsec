# 自定义同步动作

## 保留类型化执行错误

旧钩子仍返回 `ActionError`，现有实现保持兼容。若需在事务执行中保留任意类型的原因，可重载 `try_execute_with_view`（需要参数时也重载 `try_execute_with_argument_and_view`），并返回 `ActionFailure::new(cause)`。事务错误为 `TransactionError::ActionFailure`；标准错误 source 链可向下转型为原始错误类型。默认实现委托旧钩子。参数支持和加载时参数校验行为不变。这是仅限 Rust 的可选扩展，不代表与原生 API 对等。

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

## 每次使用的字面量参数

动作可同时实现 `supports_arguments` 和 `execute_with_argument`，显式选择支持普通字面量参数。例如只注册一次 `fruit_label`，即可在各个 `SecAction` 或 `SecRule` 使用 `fruit_label:pear` 或 `fruit_label:plum`。调用遵循规则动作顺序；`SecRule` 必须匹配后才会执行动作。不带参数的 `fruit_label` 仍调用 `execute`。参数插值/宏不受支持；无效、空参数或不支持参数的动作会导致规则加载失败，而不会被静默忽略。这是 Rust 扩展，并非 ModSecurity 原生动作语法。

`Action` trait 的 Rustdoc 提供可运行的端到端示例。不可变规则集和同一个注册 Provider 可供 scoped thread 共享，而各事务标签彼此隔离。`load_file_with_config` 使用相同的配置注册表，且相对 `Include` 指令同样有效。

## 借用的请求与阶段视图

在 `execute` 回调期间，`ActionContext::tx_value(name)` 可同步读取该动作执行时生效的普通 TX 值。它返回借用字节而不复制（`None` 表示不存在；`Some(&[])` 表示存在但为空），名称不区分大小写，无效名称返回类型化 `StateError`。该接口只读；写入仍应使用现有规则动作。它读取普通规则状态，不读取自定义扩展值；不添加原生回调语法，也不声称原生兼容。

可重写 `execute_with_view`（参数化动作可重写 `execute_with_argument_and_view`），接收 `Option<&Request>` 和当前 `defaults::Phase`。默认实现委托给原有 `execute` / `execute_with_argument`，保持既有实现及字面参数校验兼容。条件 `SecRule` 匹配后，即使在后续阶段执行动作回调，请求视图仍可用。原始请求输入仅在同步调用期间以只读借用形式提供，不能保留，也不要求 `'static`。无条件 `SecAction` 没有选中的请求匹配，因此不提供请求视图。目前不提供匹配值或链成员身份。否定结果或失败链不会执行动作。这是仅限 Rust 的扩展，不声称与原生实现兼容。

## 事务局部扩展字节

已注册动作可通过 `ActionContext::set_extension_values` 和 `extension_values` 交换自有字节集合。后续自定义动作（包括同一事务后续阶段的动作）可读取；不存在的名称返回 `None`。这是受限的 Rust 扩展上下文，不是原生 `TX`、持久化，也不开放引擎状态。每个事务从空状态开始，值为拥有所有权/复制的字节，不借用请求输入。现有动作钩子及参数行为保持不变。

如需观察这些写入，可实现 `Observer::on_extension_values`，并通过已加载规则集的 `with_phase_observer` 注册。每次同步回调都会借用确切键及完整的已提交值列表，并提供事务、阶段和匹配规则标识。每次 setter 调用均单独产生事件，包括重复写入；即使动作随后返回错误，已发生的写入仍可观察。未匹配或未执行的动作、直接修改 `ExtensionContext`、原生变量和持久化均不在观察范围内。Rust 展开期间会捕获并忽略回调 panic；panic-abort 构建无法捕获。回调借用的数据不能在调用结束后保留。现有 Observer 实现无需实现此可选钩子。

### 无 Observer 的宿主读取

普通同步宿主可在任一阶段后调用 `Transaction::extension_values(key)`，借用某个确切字节键当前已提交的值，无需 Observer 或额外动作。只读切片借用事务，查询不会复制值。后续替换会反映在最新视图中；即使动作随后报错，写入仍已提交。`None` 表示键不存在，`Some(&[])` 表示键存在但值列表为空，包含 `b""` 的切片表示一个空字节值。键按字节精确匹配。视图属于单个事务，新事务从空状态开始；它表示当前状态而非写入历史，不代表原生兼容性或持久化。读取不会产生 Observer 事件、消息或日志。
