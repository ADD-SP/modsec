# Sharing RESOURCE state across rule generations

`ResourceCollection` is an explicit, host-owned typed store. Independently loaded `RuleSet`s remain isolated by default. To share state, pass the same collection to each ruleset with `RuleSet::with_resource_state`; clones of that handle address the same store. This permits old and new immutable rulesets to coexist while new requests use a new generation: transactions already created keep the store selected by their ruleset, and later transactions use the selection on their ruleset. No process-global state is involved. Other collection namespaces are unaffected.

The opt-in affects only the returned ruleset; it does not mutate the source ruleset or the collection choice of existing rulesets/transactions. Construct a distinct `ResourceCollection` for an isolated host or tenant. Host-side typed reads and writes through that same handle observe rule assignments and clears. Expiration and member-count operations likewise address the selected shared store.

See the `RuleSet::with_resource_state` Rustdoc example for runnable code. This is a Rust host integration facility, not a claim that native ModSecurity exposes the same API.
