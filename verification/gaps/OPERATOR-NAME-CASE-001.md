# OPERATOR-NAME-CASE-001

- Category: compatibility difference / extension API contract
- Status: repaired in this PR; independent confirmation pending
- Scope: `OperatorRegistry` registration and explicit operator compilation for textual operator names only
- Discovered on: `9e848a3471bb9dc10a2338c38105afebabf817c1`
- Expected: the public Rust registry reserves recognized built-ins case-insensitively, and accepted custom names resolve consistently when compiled from rule text.
- Actual: registration used case-sensitive built-in recognition and stored custom keys verbatim, while the compiler canonicalized `@containsWord` and `@strmatch` without listing either in the built-in reservation table. Consequently a custom registration could be accepted under a stock name but never invoked for the canonicalized built-in; casing differences in accepted custom names also failed compilation. Plain `streq` already had reservation/precedence, and exact-case custom names worked.
- Root cause: inconsistent name normalization and an incomplete built-in-name inventory.
- Repair: normalize registry keys and lookup to ASCII lowercase; add both stock text names to the existing case-insensitive built-in table. No grammar, operator behavior, or builtin precedence changed.
- Permanent reproduction: `crates/modsec/tests/operator_name_contract.rs`; exercises blocked built-ins in regular and mixed case, ordinary and mixed-case builtin compilation, near-neighbor registration, provider invocation, misses/hits across transactions, and duplicate/lookup behavior.
- Effect on safe public use: a host could receive successful registration for `containsWord`/`strmatch` and then load rules where the engine selected its native builtin instead of the registered provider; custom spelling/call spelling mismatch also caused an unsupported-operator load error. The fix makes acceptance, duplicate checking, registry lookup and compile dispatch coherent.
- Rust test: `cargo test -p modsec --test operator_name_contract --locked` (2 tests passed after repair).
- Scope limitation: no native libmodsecurity registration claim or native behavioral comparison; this specifically concerns the Rust extension API. Independent §5.1 confirmation remains applicable.
