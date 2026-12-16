# 自定义转换

在编译规则前，将同步、按字节处理的转换注册到 `EngineConfig`。不可变规则集会持有该 `Send + Sync` 实现；之后修改配置不会影响已编译的规则集。

```rust
use modsec::{CustomTransformation, Engine, EngineConfig, TransformationError};
#[derive(Debug)] struct Fruit;
impl CustomTransformation for Fruit {
    fn transform(&self, input: &[u8]) -> Result<Vec<u8>, TransformationError> {
        Ok([b"fruit:".as_slice(), input].concat())
    }
}
let mut config = EngineConfig::new();
config.transformations_mut().register("fruit", Fruit)?;
let rules = Engine.load_with_config(
    "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq fruit:pear\" \"id:1,phase:1,deny,t:fruit\"\n",
    &config,
)?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

名称仅可使用 ASCII 字母、数字和下划线，且不带 `t:`。注册和查找遵循 SecLang 的 ASCII 大小写不敏感规则；仅大小写不同的重复名称也会冲突。内置名称（包括重置名 `none`）均按大小写不敏感方式保留，不可覆盖。空名称或未知名称在准备/加载规则时失败。`TransformationRegistry::prepare("NoNe")` 返回内置重置计划，不改变输入字节。在动作列表中，`t:none` 会在其位置清除此前累积的转换；更新动作仍遵循既有的重置层语义。转换按源顺序执行；`t:none` 会重置此前转换。运行时错误会作为 `TransactionError::Transformation` 返回并停止求值。普通规则支持自定义转换，包括规则链的转换策略。`multiMatch` 会将已准备的序列用于候选轮次。默认动作中的转换会在可解析时受支持：加载时准备，并随继承的规则转换策略执行；这不代表完整 ModSecurity 兼容性。参见[默认动作指南](../default-actions.md)。

## 保留类型化错误

既有实现可继续从 `transform` 返回 `TransformationError`。若要保留提供方的具体错误类型，可覆盖 `try_transform` 并使用 `TransformationFailure::new` 包装错误。失败时，`TransactionError::source()` 返回包装器，其 `source()` 是原始具体错误，可通过 downcast 获取。既有实现仍获得原来的 `TransactionError::Transformation(TransformationError)` 变体及 Display 文本。

独立的已准备转换 API 还提供 `try_apply_prepared` 和 `try_apply_prepared_sequence`，调用可失败钩子并直接返回 `TransformationFailure`。既有 `apply_prepared*` 函数保持原有 `TransformationError` 行为。序列按源顺序只执行一次，并在首个失败时停止。

```rust
use modsec::{CustomTransformation, TransformationError, TransformationFailure};
#[derive(Debug)] struct BackendFault;
impl std::fmt::Display for BackendFault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("backend unavailable") }
}
impl std::error::Error for BackendFault {}
#[derive(Debug)] struct Provider;
impl CustomTransformation for Provider {
    fn transform(&self, _: &[u8]) -> Result<Vec<u8>, TransformationError> {
        Err(TransformationError("legacy failure".into()))
    }
    fn try_transform(&self, _: &[u8]) -> Result<Vec<u8>, TransformationFailure> {
        Err(TransformationFailure::new(BackendFault))
    }
}
```
