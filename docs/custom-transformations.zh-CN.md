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

名称仅可使用 ASCII 字母、数字和下划线，且不带 `t:`；无效名称和重复注册会报错。内置名称始终解析为内置转换，不可覆盖。未知名称在加载规则时失败。转换按源顺序执行；`t:none` 会重置此前转换。运行时错误会作为 `TransactionError::Transformation` 返回并停止求值。普通规则支持自定义转换，包括规则链的转换策略。`multiMatch` 会将已准备的序列用于候选轮次。默认动作中的转换仍不支持，会明确拒绝而非忽略。
