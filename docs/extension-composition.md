# Composing synchronous extensions

`EngineConfig` combines custom byte-valued `Variable` collections, `CustomTransformation`, `Operator`, and `Action` implementations for one compile. Attach an `Observer` to the resulting immutable `RuleSet`; clone/share that ruleset across threads. Transactions borrow request bytes for their lifetime, so scoped threads can process stack-owned input without `'static` copies. The complete composition, including ordered labels, match/miss events, isolated transactions, replacement rulesets and rejection by the unconfigured loader, is executable in `cargo test -p modsec --test extension_regressions extension_composition::`.

The example fixture is deliberately byte-oriented: a collection yields `pear` and `plum`, a transformation prefixes candidates with `fruit:`, and an operator compares bytes. A matching rule invokes two actions in declared order. Registries are compile-time inputs; a later load without them rejects the custom names rather than silently ignoring them. Existing transactions retain their original ruleset when the host selects a replacement.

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
