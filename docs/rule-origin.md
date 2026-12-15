# Rule declaration origins

`RuleSet::rule_origin(id)` returns the canonical file path and one-based physical line of a successfully compiled, explicitly numbered ordinary `SecRule` declaration. The lookup is read-only and the compiled ruleset remains immutable and `Send + Sync`.

```rust
use modsec::Engine;

let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:7,phase:1,pass\"")?;
assert_eq!(rules.rule_origin(7), None); // In-memory input has no filesystem origin.
# Ok::<(), Box<dyn std::error::Error>>(())
```

File-loaded rules retain their actual declaration origin, including included files. Unknown IDs and rules without file-backed provenance return `None`; this API does not infer locations from rule text.
