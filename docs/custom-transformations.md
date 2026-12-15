# Custom transformations

Register synchronous, byte-oriented transformations in `EngineConfig` before compiling rules. The immutable ruleset retains the registered `Send + Sync` implementation; later configuration changes do not affect it.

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

Names use ASCII letters, digits, and underscore, without `t:`. Registration and lookup use ASCII-case-insensitive SecLang names; duplicate names differing only in ASCII casing are collisions. Built-in names (including reset name `none`) are reserved case-insensitively and cannot be shadowed. Empty or unknown names fail preparation/rule loading. `TransformationRegistry::prepare("NoNe")` yields the built-in reset plan, which leaves its input bytes unchanged. In an action list, `t:none` clears transformations accumulated earlier at that position; updates retain their existing reset-layer semantics. Transformations run in source order; `t:none` resets prior transformations. Runtime failures become `TransactionError::Transformation` and stop evaluation. This support applies to ordinary rules, including rule-chain transform policies. `multiMatch` applies the prepared sequence to its candidate rounds. Default-action transformations are supported when resolvable; they are prepared at load time and execute with the inherited rule transformation policy. This is not a claim of full ModSecurity parity. See [default-action guidance](../default-actions.md).

## Typed provider errors

Existing implementations can continue returning `TransformationError` from `transform`. Override `try_transform` and wrap the cause in `TransformationFailure::new` to retain a concrete provider error. On failure, `TransactionError::source()` returns the wrapper; its source is the original concrete error and can be downcast. The legacy `TransactionError::Transformation(TransformationError)` variant and Display text remain unchanged for existing providers.

The standalone prepared API also offers `try_apply_prepared` and `try_apply_prepared_sequence`, which invoke that fallible hook and return `TransformationFailure` directly. The existing `apply_prepared*` functions retain their legacy `TransformationError` behavior. Sequences execute once in source order and stop at the first failure.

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
