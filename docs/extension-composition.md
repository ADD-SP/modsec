# Composing synchronous extensions

`EngineConfig` combines custom byte-valued `Variable` collections, `CustomTransformation`, `Operator`, and `Action` implementations for one compile. Attach an `Observer` to the resulting immutable `RuleSet`; clone/share that ruleset across threads. Transactions borrow request bytes for their lifetime, so scoped threads can process stack-owned input without `'static` copies. The complete composition, including ordered labels, match/miss events, isolated transactions, replacement rulesets and rejection by the unconfigured loader, is executable in `cargo test -p modsec --test extension_regressions extension_composition::`.

The example fixture is deliberately byte-oriented: a collection yields `pear` and `plum`, a transformation prefixes candidates with `fruit:`, and an operator compares bytes. A matching rule invokes two actions in declared order. Registries are compile-time inputs; a later load without them rejects the custom names rather than silently ignoring them. Existing transactions retain their original ruleset when the host selects a replacement.

## Borrowed garden pipeline (runnable grouped example)

The complete public-API example is [`borrowed_garden_composition.rs`](../crates/modsec/tests/grouped_sources/borrowed_garden_composition.rs). Its five ordinary Rust extensions are:

- `Garden`: returns every `x-garden` header as a borrowed `Cow` value, in order. No matching headers is a known-empty collection.
- `Prefix`: copies each candidate only to prepend `garden:`; an empty field returns `TransformationError`.
- `Equal`: compares the transformed bytes with the rule parameter.
- `Mark`: increments a shared atomic counter and adds a transaction-local label.
- `Phases`: records synchronous phase boundaries in host-owned memory.

`configured("rose", &count)` registers the first four through `EngineConfig`, loads a phase-1 `GARDEN` rule with `@gardenequal garden:rose`, `t:gardenprefix`, `gardenmark` and `setvar:tx.flower=rose`, then attaches `Phases` with `with_phase_observer`. A phase-4 TX readback rule invokes `gardenmark` again. It enables `SecResponseBodyAccess On` so phase-4 rules execute. The following excerpt uses those fixture definitions (imports and full assertions are in the linked source):

```rust
// Excerpt from borrowed_garden_composition.rs; configured() registers
// Garden, Prefix, Equal, Mark and Phases using EngineConfig.
let count = Arc::new(AtomicUsize::new(0));
let (rules, events) = configured("rose", &count);
let mut current = Arc::new(rules);
let retained = Arc::clone(&current); // keep the old generation alive
let fern = String::from("fern");
let rose = String::from("rose");
let headers = [
    Header { name: b"x-garden", value: fern.as_bytes() },
    Header { name: b"x-garden", value: rose.as_bytes() },
];
let water = String::from("water");
let bloom = String::from("bloom");
let request = Request::new("GET").with_headers(&headers)
    .with_request_body(water.as_bytes()).with_response_body(bloom.as_bytes());
let mut old = retained.transaction(request);
old.process_request_headers().unwrap();
assert_eq!(old.tx_get("flower").unwrap(), Some(b"rose".as_slice()));
let (replacement, _) = configured("lily", &count);
current = Arc::new(replacement);
let mut fresh = current.transaction(request);
fresh.process_request_headers().unwrap();
assert!(fresh.labels().is_empty()); // rose does not match the lily generation
std::thread::scope(|scope| {
    scope.spawn(move || {
        old.process_request_body().unwrap();
        old.process_response_headers().unwrap();
        old.process_response_body().unwrap();
        old.process_logging().unwrap();
        assert_eq!(old.labels(), ["garden matched", "garden matched"]);
    }).join().unwrap();
});
```

Run only the named ordinary tests:

```sh
cargo test --locked -p modsec --test extension_regressions borrowed_garden_composition::borrowed_multivalue_pipeline_survives_replacement_and_thread_transfer -- --exact
cargo test --locked -p modsec --test extension_regressions borrowed_garden_composition::empty_collection_and_typed_transform_error_do_not_leak_to_next_transaction -- --exact
```

The first checks second-candidate matching through the custom transform/operator pair, borrowed request/response headers and bodies, transaction transfer and ruleset sharing in scoped threads, old/new positive controls, TX isolation, and ordered phases 1–5. Keep a separate `Arc` binding for active transactions: replacing the host's current binding must not drop their borrowed ruleset. The second distinguishes an empty collection from a present empty field, checks the typed transformation error and absence of action/TX side effects, then confirms a fresh transaction still succeeds. These are Rust host contracts, not native differential results. No engine/API change or compatibility gap was found in this flow.

## Chain-member TX assignment observation

`Observer::on_chain_tx_assignment` is a separate opt-in callback for successful literal `setvar:TX.name=value` writes made by an individually matched chain member. The event associates the write with the top-level rule, phase, and zero-based member position (the starter is position zero), and supplies normalized name plus assigned bytes. Events arrive synchronously, in action order, at the actual write point; a write remains observable even if a later member misses. No callback is made for an unmatched member, failed/no-op write, arithmetic, deletion, non-TX target, or dynamic value. Existing `on_tx_assignment` deliberately excludes chain writes, preserving its historical scope. This reports writes, not a snapshot or prediction of final TX state. The byte slice is borrowed only until callback return; copy it if retention is needed. It may contain application data, so avoid logging or retaining it unnecessarily. With no observer/callback, evaluation is unchanged.

```rust
use modsec::{Engine, Observer, Request};
use std::sync::{Arc, Mutex};
#[derive(Debug, Default, Clone)]
struct Writes(Arc<Mutex<Vec<(usize, Vec<u8>)>>>);
impl Observer for Writes {
    fn on_chain_tx_assignment(&self, e: modsec::ChainTxAssignment<'_>) {
        self.0.lock().unwrap().push((e.member_position, e.value.to_vec()));
    }
    fn on_phase(&self, _event: modsec::PhaseEvent) {}
}
let observer = Writes::default();
let rules = Engine.load(concat!("SecRuleEngine On\n", "SecRule REQUEST_METHOD \"@streq POST\" \"id:991,phase:1,pass,nolog,chain\"\n", "SecRule REQUEST_METHOD \"@streq POST\" \"setvar:TX.fruit=pear\"\n"))?.with_phase_observer(observer.clone());
let mut tx = rules.transaction(Request::new("POST"));
tx.process_request_headers()?;
assert_eq!(observer.0.lock().unwrap().as_slice(), &[(1, b"pear".to_vec())]);
# Ok::<(), Box<dyn std::error::Error>>(())
```
