# Declared argument limit

`RuleSet::declared_arguments_limit()` reports the last explicitly configured `SecArgumentsLimit`, or `None` when the directive was omitted. This is distinct from `arguments_limit()`, which continues to return the effective cap (currently 1000 when omitted). Repeated declarations retain the existing last-directive-wins behavior. The declared value is metadata; it does not change parsing or transaction behavior.

```rust
use modsec::Engine;
let rules = Engine.load("SecArgumentsLimit 2\n")?;
assert_eq!(rules.declared_arguments_limit(), Some(2));
assert_eq!(rules.arguments_limit(), 2);
# Ok::<(), modsec::LoadError>(())
```
