# Rule declaration origins

`RuleSet::rule_origin(id)` returns the canonical file path and one-based physical line of a successfully compiled, explicitly numbered ordinary `SecRule` declaration. The lookup is read-only and the compiled ruleset remains immutable and `Send + Sync`.

```rust
use modsec::Engine;

let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:7,phase:1,pass\"")?;
assert_eq!(rules.rule_origin(7), None); // In-memory input has no filesystem origin.
# Ok::<(), Box<dyn std::error::Error>>(())
```

File-loaded rules retain their actual declaration origin, including included files. Unknown IDs and rules without file-backed provenance return `None`; this API does not infer locations from rule text.
`RuleMessageContext::origin` is a distinct execution-message location and follows the native scanner-reported line. After supported target-update declarations, this reported line can differ from the physical declaration line; `RuleSet::rule_origin(id)` remains the true physical location and is not adjusted. Typed load errors and source spans also remain physical.

Call `Engine::load_with_source(text, path)` when text was supplied by the host
but should resolve local resources relative to a caller-designated source.
The path is provenance only: its rules are not read, `Include` is not
expanded, and no working-directory or wildcard behavior is changed. Errors
from this entry point use `SourceError::RuleAt` with the supplied path and
typed `LoadError` line. `Engine::load(text)` remains originless. Use
`load_with_source_and_config` to retain custom registries.

When the supplied root contains ordinary local includes, opt in explicitly with
`Engine::load_with_source_and_includes(text, path)` (or its `_and_config`
variant). `path` is an identity/base only; the root is never materialized.
Included files are read relative to the containing source using the normal
file loader. This method does not change the originless `Engine::load` path.

For several independently based in-memory roots, use `Engine::load_with_sources_and_includes(&[(text, path), ...])`; roots and expanded children are compiled as one ordered stream. Each supplied root path is metadata/base only. `_and_config` accepts the usual `EngineConfig`. Existing `load_sources` remains the no-expansion API.

The slice may be empty or contain one root. For multiple roots, each ordinary
relative Include is resolved against that root's own path, even when another
root includes the same relative name. Roots and children retain input order in
the single compiler stream: declarations/configuration therefore have ordinary
combined-stream semantics, not repeated native load semantics. Rule origins
and typed errors identify the actual root or included child. Missing children
remain `SourceError::Io`; invalid child rules remain `SourceError::RuleAt`.
