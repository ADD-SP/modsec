# Custom synchronous actions

Custom actions are ordinary caller-supplied Rust values. `EngineConfig::actions_mut` composes the action registry with custom operators in the same `load_with_config` and `load_file_with_config` compilation path; `load_with_actions` remains available for action-only callers. They are resolved while rules load, then shared by the immutable ruleset; an action must therefore implement `Send + Sync + Debug`. Execution is synchronous and receives only the matched rule ID and transaction-local labels. It cannot execute commands or access engine internals.

```rust
use modsec::{Action, ActionContext, ActionError, ActionRegistry, Engine, Request};
#[derive(Debug)] struct Label;
impl Action for Label {
    fn execute(&self, context: &mut ActionContext<'_>) -> Result<(), ActionError> {
        context.add_label(format!("rule-{}", context.rule_id()));
        Ok(())
    }
}
let mut actions = ActionRegistry::new();
actions.register("mark", Label)?;
let rules = Engine.load_with_actions(
    "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:9001,phase:1,pass,mark\"\n",
    &actions,
)?;
let mut tx = rules.transaction(Request::new("POST"));
tx.process_request_headers()?;
assert_eq!(tx.labels(), &["rule-9001"]);
# Ok::<(), Box<dyn std::error::Error>>(())
```

Names are ASCII alphanumeric/underscore, unique per registry, and may not shadow built-in actions. Unknown actions are load errors. The matched rule's ordered action sequence invokes the implementation only after all chain predicates match; deny short-circuit and failed chains do not execute it. Effects are isolated to each transaction. Errors are returned as `TransactionError::Action`, retaining the typed `ActionError` source.

Concurrent processing is supported when the action itself honors `Send + Sync`; mutable per-request state belongs in the supplied context, not shared mutable global state. Keep implementations deterministic where compatibility matters.

## Per-use literal arguments

An action may opt into ordinary literal arguments by implementing both `supports_arguments` and `execute_with_argument`. For example, register `fruit_label` once and use `fruit_label:pear` or `fruit_label:plum` on individual `SecAction` or `SecRule` occurrences. Calls are made in rule action order, and a matching `SecRule` must match before its action runs. Bare `fruit_label` continues through `execute`. Argument interpolation/macros are intentionally unsupported; invalid, empty, or unsupported arguments fail rule loading rather than being ignored. This Rust extension is not a native ModSecurity action.

The `Action` trait Rustdoc contains a runnable end-to-end example. The same registered provider can be shared through scoped threads with an immutable ruleset; each transaction's labels remain isolated. `load_file_with_config` uses the same configured registry and supports rules reached through relative `Include` directives.

## Typed execution causes

Legacy hooks still return `ActionError` and remain source-compatible. To preserve an arbitrary typed cause through transaction evaluation, override `try_execute_with_view` (and, where needed, `try_execute_with_argument_and_view`) and return `ActionFailure::new(cause)`. The transaction reports `TransactionError::ActionFailure`; its standard error source chain can be downcast to the original error type. The default delegates to the legacy hook. Argument support and load-time argument validation are unchanged. This opt-in Rust extension makes no native API parity claim.

## Borrowed request and phase view

Override `execute_with_view` (or `execute_with_argument_and_view` for parameterized occurrences) to receive `Option<&Request>` and the active `defaults::Phase`. Defaults delegate to the existing `execute` / `execute_with_argument` hooks, preserving existing implementations and literal-argument validation. For a matched conditional `SecRule`, the request view is available in its action callback even in later phases. Request data is immutable and borrows original inputs only during the synchronous call; it is not `'static` and cannot be retained. Unconditional `SecAction` has no selected request match and therefore receives no request view. Match value and chain-member identity are not currently exposed. A negative result or a failed chain does not run the action. This is a Rust-only extension and makes no native parity claim.

## Transaction-local extension bytes

Registered actions may exchange owned byte collections through `ActionContext::set_extension_values` and `extension_values`. Values are visible to later custom actions, including actions in later phases of the same transaction; absent names return `None`. This is bounded Rust-only extension context, not native `TX`, persistence, or access to engine state. Each transaction starts empty, and values are copied/owned rather than borrowing request input. Existing action hooks and argument behavior are unchanged.

To opt in to observing these writes, implement `Observer::on_extension_values` and attach the observer to the loaded ruleset with `with_phase_observer`. Each synchronous callback borrows the exact key and complete committed value list and identifies transaction, phase, and matching rule. Each setter call is a separate event, including repeated writes; a write is observable even if the action subsequently returns an error. Unmatched or otherwise unexecuted actions, direct `ExtensionContext` mutations, native variables and persistence are not observed. Callback panics are contained during Rust unwinding; panic-abort builds cannot contain them. The callback's borrowed data cannot be retained past the call. Existing observer implementations need not implement this optional hook.

### Host readback without an observer

An ordinary synchronous host can call `Transaction::extension_values(key)` after any phase to borrow the current committed values for exactly one byte key. No observer or extra action is needed. The returned slice is read-only and borrows the transaction; lookup does not copy values. Replacements are reflected in the latest view, and writes remain committed if an action subsequently errors. `None` denotes an absent key, `Some(&[])` a present key with zero values, and a slice containing `b""` one empty byte value. Keys are byte-exact. The view is transaction-local and fresh transactions start empty; it is current state, not write history, native compatibility, or persistence. Readback emits no observer events, messages, or logging.

### Host readback without an observer

An ordinary synchronous host can call `Transaction::extension_values(key)` after any phase to borrow current committed values for exactly one byte key. No observer or extra action is needed. The read-only slice borrows the transaction and lookup does not copy values. Replacements appear in the latest view, and writes remain committed if an action subsequently errors. `None` means absent; `Some(&[])` means present with zero values; a slice containing `b""` means one empty byte value. Keys are byte-exact. The view is transaction-local and fresh transactions start empty; it is current state, not history, native compatibility, or persistence. Readback emits no observer events, messages, or logging.
