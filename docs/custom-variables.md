# Custom variables

`Variable` providers are synchronous, `Send + Sync` values registered on a
`VariableRegistry` before loading rules. `Engine::load_with_variables` and
`Engine::load_with_config` resolve
registered target names at compile time and retains provider handles in that
immutable ruleset. Names are ASCII alphanumeric/underscore and case-insensitive.
An unregistered name remains a load error.

Implement `resolve` for a scalar or unnamed sequence. Its selector is the
complete byte spelling from the rule (for example `FRUIT` or `FRUIT:green`);
return `None` for an unknown selector and `Some(vec![])` for a known empty
collection. Every returned byte vector is tested independently in order.
Implement `resolve_values` for collections with observable member keys; keys
and values are arbitrary bytes. The default implementation wraps `resolve`
results as unkeyed values. Providers and their interior state are shared across
transactions: use synchronization for mutable state, and keep request-local
data out of shared provider state. The API intentionally returns owned values
so rulesets can be shared safely while transactions borrow request data.
For request-derived values, override `resolve_values_with_request(selector,
request)`. It receives the current transaction's borrowed `Request` only for the
synchronous resolution call. Do not retain it; returned values remain owned.
The default delegates to `resolve_values`, preserving existing providers.
This supports request-dependent selectors in later phases without global or
thread-local handoff. Missing input should return `None` for unknown, while a
present input with no members may return `Some(vec![])`.

```rust
use modsec::{Engine, Variable, VariableRegistry};
#[derive(Debug)]
struct Tenant;
impl Variable for Tenant {
    fn resolve(&self, selector: &[u8]) -> Option<Vec<Vec<u8>>> {
        (selector == b"TENANT").then(|| vec![b"acme".to_vec()])
    }
}
let mut variables = VariableRegistry::new();
variables.register("tenant", Tenant)?;
let rules = Engine.load_with_variables(
    "SecRuleEngine On\nSecRule TENANT \"@streq acme\" \"id:1,phase:1,pass\"",
    &variables,
)?;
# let _ = rules;
# Ok::<(), Box<dyn std::error::Error>>(())
```

Custom variables participate in rule target evaluation through the configured
loader, including request-aware resolution when a `Request` is available. The
provider returns an owned sequence of values; this API imposes no engine-level
maximum variable/member count. They are not transaction mutation APIs:
target-update forms are not supported. Count targets are supported for the
documented registered-provider form below; unsupported forms fail loading
rather than silently dropping provider semantics.

For a keyed `resolve_values` result that matches, `%{MATCHED_VAR_NAME}` retains
the selected member identity as the original rule selector, a colon, and the
key bytes (for example `FRUIT:first`). An empty key therefore projects as
`FRUIT:`. An unkeyed result, including values returned through the default
`resolve` adapter, keeps the pre-existing selector-only name. Matching remains
in provider order; duplicate values remain distinct members and the first
successful match supplies singular match context. This is the Rust extension
contract, not a claim of native custom-provider parity.

Providers may override `try_resolve_values_with_request` to report operational
failures as `Err(VariableError::new(source))`. `Ok(None)` remains an unknown
selector and `Ok(Some(vec![]))` remains known-empty; errors stop evaluation
immediately and are returned as `TransactionError::Variable`, whose error
source is the provider error. Existing `resolve_values_with_request` overrides
continue to work through the default fallible method. Adding this public
`TransactionError` variant may require updates to exhaustive `match` expressions.

```rust
use modsec::{Engine, EngineConfig, Request, Variable, VariableError};
use std::{error::Error, fmt};
#[derive(Debug)] struct Unavailable;
impl fmt::Display for Unavailable { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str("unavailable") } }
impl Error for Unavailable {}
#[derive(Debug)] struct HostVariable;
impl Variable for HostVariable {
    fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> { None }
    fn try_resolve_values_with_request(&self, _: &[u8], _: &Request<'_>) -> Result<Option<Vec<modsec::CustomVariableValue>>, VariableError> {
        Err(VariableError::new(Unavailable))
    }
}
let mut config = EngineConfig::new();
config.variables_mut().register("host", HostVariable)?;
let rules = Engine.load_with_config("SecRuleEngine On\nSecRule HOST \"@streq x\" \"id:9,phase:1,pass\"", &config)?;
let error = rules.transaction(Request::new("GET")).process_request_headers().unwrap_err();
let modsec::TransactionError::Variable(error) = error else { return Err("unexpected transaction error".into()); };
assert!(error.source().is_some_and(|source| source.downcast_ref::<Unavailable>().is_some()));
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Named exclusions in request target lists

A registered custom collection supports one positive family target and multiple named exclusions for that same family, for example `SecRule FRUIT|!FRUIT:first|!FRUIT:second "@streq pear" ...`. Target family names and member keys match ASCII-case-insensitively; exclusion selectors are byte names (the source spelling is preserved by parsing). Every keyed member whose key equals any exclusion is removed. Exclusions are a union: duplicate exclusions and exclusions for absent keys are harmless. Unkeyed members (including a key of `None`) cannot match an exclusion and remain eligible. Empty keys match only an explicitly empty exclusion (`!FRUIT:`). Provider order and duplicate retained members are preserved; repeated candidates are evaluated independently. Empty/unknown provider results produce no match, while provider errors remain errors. The supported composition is deliberately narrow: exactly one positive target for the registered family, all exclusions must name that same family and have selectors; mixed positives, exclusions of other families, unknown providers, and custom exclusions combined with other positive targets remain load errors. Ordinary target lists use `|`, not commas. This Rust extension behavior does not claim native parity or general custom collection-target syntax support.

A registered provider family also supports request collection counts: use the
`&FRUIT` count target with a numeric operator (for example `@eq 2`). The
compiled ruleset binds the registered provider, and evaluation calls its
request-aware fallible resolver with the exact selector. The count is the number
of returned values, not distinct keys or decoded text; empty and unknown
selectors both count as zero, while provider errors remain errors. Binary keys
and values and duplicate members are therefore preserved. Existing count-target
transformations apply to the decimal count after counting. Unregistered names,
unsupported custom exclusions and non-numeric count operators remain explicit
load errors. This documents the Rust provider contract, not a claim of native
custom-provider parity.

An opt-in `try_resolve_values_with_context(selector, request, context)` hook
also exposes the current transaction's read-only `ExtensionContext`. This lets
a registered variable consume byte values written by an earlier registered
action in the same phase or an earlier phase. Its default delegates to
`try_resolve_values_with_request`, preserving existing implementations and
fallible overrides. Missing labels remain distinguishable (`None`); values are
not persisted, shared between transactions, or exposed to native variables.
Selectors/counts use the same provider path as other custom variable targets.

## Retained logdata selectors

For an ordinary matching, non-chain `SecRule`, retained `logdata` can expand a
registered selector as `%{FRUIT:pear}` or `%{FRUIT.pear}`. The registration
binds by the provider family (`FRUIT`); the provider receives the complete
uppercased selector and returns keyed values, of which the named member is
selected case-insensitively. No match contributes empty bytes; exactly one
member contributes its bytes, including an empty value. Multiple selected
members are a typed shape error. Unkeyed scalar `%{FRUIT}` retains its existing
at-most-one-unkeyed-value contract. Evaluation is lazy until the rule matches;
provider errors abort evaluation and preserve their typed source. Chains and
other consumers are outside this support. This Rust extension has no
corresponding native registered-provider capability, so native parity is not
claimed. See `verification/gaps/REGISTERED-LOGDATA-KEYED-001.md`.

## Borrowed request-derived results

Providers may override `try_resolve_borrowed_values_with_context` to return `CustomVariableValueRef` values whose `Cow::Borrowed` bytes point into the call-scoped request. The lifetime is tied to that request borrow; do not retain either the request or returned values. The default delegates through the fallible context-aware legacy hook and adapts owned bytes, preserving old providers and errors. This works for ordinary targets and `&NAME` count targets; counts still count members, including duplicates.
