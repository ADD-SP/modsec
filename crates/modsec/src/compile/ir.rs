//! Immutable compiled rule representation.

use std::sync::Arc;

/// Execution phase assigned to a rule.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Phase {
    /// Connection metadata.
    Connection,
    /// Request line and URI.
    Uri,
    /// Request headers.
    RequestHeaders,
    /// Request body.
    RequestBody,
    /// Response headers.
    ResponseHeaders,
    /// Response body.
    ResponseBody,
    /// Logging phase.
    Logging,
}

/// A case-preserving target selector with optional exclusions.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Target {
    /// Variable or collection name.
    pub variable: Arc<[u8]>,
    /// Optional selector key, such as an argument name.
    pub key: Option<Arc<[u8]>>,
    /// Whether this target is excluded.
    pub excluded: bool,
}

/// Compiled operator invocation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OperatorCall {
    /// Registered operator name.
    pub name: Arc<[u8]>,
    /// Operator argument bytes.
    pub argument: Arc<[u8]>,
    /// Negates the operator result.
    pub negated: bool,
}

/// An ordered action instruction.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Action {
    /// Set a transaction collection value.
    SetTransaction { key: Arc<[u8]>, value: Arc<[u8]> },
    /// Add or subtract the integer prefix of an expanded operand.
    AdjustTransaction {
        /// Unexpanded key.
        key: Arc<[u8]>,
        /// Operand excluding the operation marker.
        amount: Arc<[u8]>,
        /// True for subtraction.
        subtract: bool,
    },
    /// Remove a transaction collection value.
    UnsetTransaction { key: Arc<[u8]> },
    /// Emit a message.
    Message(Arc<[u8]>),
    /// Record a log event.
    Log,
    /// Suppress logging.
    NoLog,
    /// Disruptive status code, if any.
    Deny { status: Option<u16> },
    /// Set the response status without causing an intervention.
    Status(u16),
    /// Redirect to a byte-string URL.
    Redirect(Arc<[u8]>),
    /// Select execution phase.
    Phase(Phase),
    /// Mark chain continuation.
    Chain,
    /// Continue processing without disrupting the transaction.
    Pass,
    /// Capture operator groups into TX collection.
    Capture,
    /// Evaluate every matching candidate rather than stopping after the first.
    MultiMatch,
    /// Skip a number of rules.
    Skip(usize),
    /// Skip to a marker.
    SkipAfter(Arc<[u8]>),
    /// Named extension action opaque argument.
    Extension {
        name: Arc<[u8]>,
        argument: Arc<[u8]>,
    },
}

/// One rule (or chain member) in source order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Rule {
    /// Stable per-ruleset source-order identifier.
    pub ordinal: usize,
    /// Source rule identifier, when configured.
    pub id: Option<Arc<[u8]>>,
    /// Rule phase.
    pub phase: Phase,
    /// Targets evaluated by the rule.
    pub targets: Vec<Target>,
    /// Operator.
    pub operator: OperatorCall,
    /// Transformations, in declared order.
    pub transformations: Vec<Arc<[u8]>>,
    /// Actions in declared order.
    pub actions: Vec<Action>,
    /// Index of next member in this chain, if chained.
    pub next_in_chain: Option<usize>,
}

/// Immutable phase-indexed executable rules.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Ruleset {
    /// Rules in source order.
    pub rules: Vec<Rule>,
    /// Per-phase rule indexes, preserving source order.
    pub phases: [Vec<usize>; 7],
    /// Rule-engine operating mode configured by SecRuleEngine.
    pub engine_mode: RuleEngineMode,
    /// Source-ordered marker labels and their rule positions.
    pub markers: Vec<(Arc<[u8]>, usize)>,
}

/// Global SecRuleEngine execution policy.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RuleEngineMode {
    /// Rules may produce disruptive interventions.
    #[default]
    On,
    /// Rules execute but disruptive actions are suppressed.
    DetectionOnly,
    /// Rule execution is disabled.
    Off,
}

impl Ruleset {
    /// Add a rule and update its phase index.
    pub fn push(&mut self, rule: Rule) {
        let index = self.rules.len();
        if !self
            .rules
            .iter()
            .any(|existing| existing.next_in_chain == Some(index))
        {
            self.phases[phase_index(rule.phase)].push(index);
        }
        self.rules.push(rule);
    }
}

/// Convert phase to its fixed array slot.
pub const fn phase_index(phase: Phase) -> usize {
    match phase {
        Phase::Connection => 0,
        Phase::Uri => 1,
        Phase::RequestHeaders => 2,
        Phase::RequestBody => 3,
        Phase::ResponseHeaders => 4,
        Phase::ResponseBody => 5,
        Phase::Logging => 6,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase_slots_are_stable_and_distinct() {
        let phases = [
            Phase::Connection,
            Phase::Uri,
            Phase::RequestHeaders,
            Phase::RequestBody,
            Phase::ResponseHeaders,
            Phase::ResponseBody,
            Phase::Logging,
        ];
        let slots: Vec<_> = phases.into_iter().map(phase_index).collect();
        assert_eq!(slots, vec![0, 1, 2, 3, 4, 5, 6]);
    }
}
