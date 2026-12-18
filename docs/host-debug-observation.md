# Post-load host debug observation

Load the original rule text once. On the owned ruleset, attach an `Observer`
with `with_phase_observer`, then select `with_debug_observation_level`:

```rust
use modsec::{DebugObservation, DebugObservationLevel, Engine, Observer, PhaseEvent, Request};
#[derive(Debug)]
struct FruitTrace;
impl Observer for FruitTrace {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_debug(&self, e: DebugObservation<'_>) {
        // Consume synchronously; copy only if the host needs retention.
        assert_eq!(e.level, 4);
    }
}
let original = Engine.load(
    "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:732001,phase:1,pass,log,msg:'apple'\"\n"
)?;
let observed = original.clone().with_phase_observer(FruitTrace)
    .with_debug_observation_level(DebugObservationLevel::Execution);
let method = String::from("POST");
observed.transaction(Request::new(&method)).process_request_headers()?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

`Off` (default) disables debug callbacks. `Execution` selects the existing
ordinary level-4 subset: request-header phase boundaries, evaluated rule
outcomes in supported phases, request-body phase entry, and request-header
message-retention metadata. `phase_started:2` is emitted before processing on
every `process_request_body()` call, including an empty body or repeat call;
repeat calls still do not re-evaluate phase-two rules.
`Audit` additionally selects the level-5 disabled-audit-engine notice on the
first logging call when the effective audit engine is Off. Repeated logging
does not duplicate that notice. There is no arbitrary numeric level setter.

`debug_observation_level()` reads the host threshold. `debug_log_level()`
and `debug_log_path()` still describe the loaded file configuration; host
selection neither changes those settings nor opens a destination. File and host
thresholds are independent. Existing file-write errors retain their behavior.

The callback carries a process-local transaction token, numeric threshold, and
borrowed engine-generated text. It does not include request bytes or expanded
rule messages. The host decides whether to retain data. Existing observer
callbacks are independent and are not filtered by this threshold. Callback
unwinding is contained, but panic-abort cannot be contained. Recipients must
support concurrent calls; no global host lock is introduced.

Builders consume a ruleset, leaving existing clones and borrowed transactions
unchanged. Rulesets remain Send + Sync, and transaction inputs can remain
borrowed. Enable the stream before sharing the configured ruleset.

## Scope and compatibility

This closes the missing post-load host configuration/ordinary debug delivery
path, not full native debug-log equivalence. Native 3.0.17 has public debug
getters/setters; the isolated fruit probe confirms post-load levels 0, 4 and 5.
The Rust stream reuses the bounded existing diagnostics: it omits native
transaction initialization, URI-phase details, operator/action text, and many
other levels/events. Native text/order is not reproduced verbatim. Do not use
retained messages or the server-log callback as substitutes for this stream.

Evidence, source references, raw native output, commands, and the remaining
scope are in [HOST-DEBUG-OBSERVATION-001](../verification/gaps/HOST-DEBUG-OBSERVATION-001.md).

## Ordinary configured inapplicability

`DebugObservationLevel::RuleProcessing` includes Audit and adds level-9
`rule_skipped:phase:<phase>:rule:<id>:reason:<directive>` records for ordinary
single pass rules excluded by `SecRuleRemoveById`, `SecRuleRemoveByTag`, or
`SecRuleRemoveByMsg`. Records preserve rule order around the actual completed
`rule_evaluated` results, with the same transaction token. They are not matches,
log-delivery callbacks or retained messages. Neither request bytes nor label
values are rendered. Existing file levels and rule eligibility are unchanged.

This is a bounded diagnostic projection, not all native level-9 diagnostics.
Chains, multi-match, control/custom-action rules and connection-phase rules
remain omitted. Native repeated-evaluation and cross-channel callback/debug
ordering are not promised. Configured exclusions combined with runtime
skip/marker controls are outside this measured scope. Paired garden-only raw
outputs, commands and limits are in `verification/ordinary-rule-processing/`.

## Bounded ordinary operator entry

Level 4 also includes `operator_execution_started` at actual ordinary condition
entry, after runtime skips/removals and before resolution and evaluation.
An empty selection still enters the condition; this event does not mean that a
value predicate ran. One entry is emitted per condition, not per candidate.
Supported targets are a single REQUEST_METHOD or REQUEST_URI, an elementary
literal TX target without added targets, or a single whole-TX projection, on
non-chain, non-multiMatch pass/SetVar/skipAfter rules. A reached skipAfter
rule reports its actual entry and outcome; rules bypassed by the jump report
neither. Marker labels are not retained, and no operator is replayed. Other operator-entry diagnostics
remain omitted. The record carries phase/rule, operator kind, static target
family, selection kind, configured operand byte length, literal/dynamic kind,
and negation. No input, TX key/value, configured operand text, or expanded
operand is retained. Errors after entry have no fabricated completion record.
These events precede existing outcome records and actual log delivery; neither
outcomes nor host effects change. See `verification/operator-dispatch/`.

## Operator-bearing condition diagnostics

Level 4 additionally emits `operator_call` and `operator_result` for reached
non-multiMatch request-variable `@streq`, `@pm`, and `@eq` conditions on
pass/SetVar rules, including chain members. These records extend the older
category-only entry projection above; they include Debug-escaped **configured**
operand and selector text, but never subject values, expanded operands or
expanded message/tag labels. Hosts must treat configured rule text as potentially
sensitive when choosing to enable this opt-in channel.

Call precedes resolution/evaluation (also for empty selection); result follows
the actual completed condition and precedes its actions. An error has no invented
result. It is not a per-candidate predicate trace. Phase, transaction, compiled
rule association and zero-based member index preserve attribution; unnumbered
native chain children map to the starter association plus member index.
Runtime-skipped rules and unreached children emit neither record.
The file threshold is `SecDebugLogLevel >= 4`; the independent host threshold
is Execution or higher. Full native wording and all native debug events remain
outside this projection. See `verification/operator-rendering/` for fresh benign
public-API paired evidence and normalization limits.

## Ordinary rule results

At execution level (4), a completed ordinary non-chain, non-multiMatch predicate
now emits `rule_result:phase:<phase>:rule:<id>: Rule returned 0.` or `1.`.
The native result wording is backed by the actual condition result, including
negation and empty selections, and precedes action execution. It is available
through `Observer::on_debug` and configured debug files using their independent
level gates. Transaction association remains in the callback/file prefix; phase
and rule association are in the event. No input value is rendered or operator
re-evaluated. Existing `operator_result` and `rule_evaluated` events remain.

Scope is ordinary pass/SetVar/skipAfter rules in reached phases, independently of
log/nolog. A failed condition has no boolean result, and skipped/removed rules,
SecAction, chains, multiMatch and other action policies are not added to this
projection. This repairs a missing observable fact, not all native diagnostic
strings or internal assertion compatibility. Paired unchanged ordinary REG
counterexamples and reproduction are in `verification/ordinary-rule-results/`;
`REG-ORDINARY-RULE-RESULT-001` remains open pending independent confirmation.
