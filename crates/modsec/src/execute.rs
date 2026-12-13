//! Ordered transaction rule execution primitives.
//!
//! This module owns phase ordering, target enumeration, chain evaluation, and
//! skip semantics. Variable resolution, operator/transformation implementations,
//! action semantics, transaction state, and logging remain behind `Runtime`.

/// An ordered rule phase.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Phase {
    /// Connection setup rules.
    Connection,
    /// URI processing rules.
    Uri,
    /// Request-header rules.
    RequestHeaders,
    /// Request-body rules.
    RequestBody,
    /// Response-header rules.
    ResponseHeaders,
    /// Response-body rules.
    ResponseBody,
    /// Logging rules.
    Logging,
}

/// A value selected by a rule target; `name` preserves the variable's byte spelling.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Candidate {
    /// Full variable instance name (for example `ARGS:token`).
    pub name: Vec<u8>,
    /// Original byte value, before transformations.
    pub value: Vec<u8>,
}

/// Operator result with optional byte range for a capture.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MatchResult {
    /// Whether the operator matched before rule negation.
    pub matched: bool,
    /// Start offset into the operator input.
    pub offset: Option<usize>,
    /// Match length in bytes.
    pub length: Option<usize>,
}

/// Rules expose semantic action buckets to avoid treating lexical action order as
/// the execution order. Implementations generally adapt the compiler's `RulePlan`.
pub trait Rule {
    /// Stable identity used for diagnostics and observers.
    fn identity(&self) -> u64;
    /// Whether this rule succeeds without inspecting a target (SecAction).
    fn always(&self) -> bool {
        false
    }
    /// Whether to negate the operator result.
    fn negated(&self) -> bool;
    /// Whether every matching transformation candidate is evaluated.
    fn multi_match(&self) -> bool;
    /// Number of transformations in this rule schedule.
    fn transform_count(&self) -> usize;
    /// Rules chained after this link, in source order.
    fn children(&self) -> &[usize];
    /// Whether this rule explicitly requires at least one chained child.
    fn expects_chain(&self) -> bool {
        false
    }
    /// Apply a named transformation to a candidate value in place.
    fn transform(&self, index: usize, value: &mut Vec<u8>);
    /// Run the operator against a transformed value.
    fn evaluate(&self, value: &[u8]) -> MatchResult;
}

/// Host state and observable side effects required by the evaluator.
///
/// Methods are deliberately granular: parent-link effects survive child failure,
/// while full-chain actions are invoked only after the entire suffix matches.
pub trait Runtime<R: Rule> {
    /// Resolve all included target values in their semantic enumeration order.
    fn candidates(&mut self, rule: &R) -> crate::error::Result<Vec<Candidate>>;
    /// Transform with the current transaction context, propagating extension errors.
    fn transform(
        &mut self,
        rule: &R,
        index: usize,
        value: &mut Vec<u8>,
    ) -> crate::error::Result<()> {
        rule.transform(index, value);
        Ok(())
    }
    /// Evaluate a candidate using transaction-local data.
    fn evaluate(&mut self, rule: &R, value: &[u8]) -> crate::error::Result<MatchResult> {
        Ok(rule.evaluate(value))
    }
    /// Consume an action-requested skip before the next entry.
    fn take_skip(&mut self) -> usize {
        0
    }
    /// Execute an action scheduled before any target/operator attempt.
    fn before_attempt(&mut self, rule: &R);
    /// Record a matching candidate, including captures and per-candidate actions.
    fn candidate_matched(
        &mut self,
        rule: &R,
        candidate: &Candidate,
        value: &[u8],
        result: MatchResult,
    );
    /// Execute full-match actions for one chain link during suffix unwind.
    fn link_matched(&mut self, rule: &R) -> crate::error::Result<()>;
    /// Apply effects visible as soon as this chain link matches.
    fn parent_matched(&mut self, _rule: &R) {}
    /// Notify observers of a rule result.
    fn observed(&mut self, identity: u64, matched: bool);
    /// Return and consume a skip-after marker requested by the evaluated rule.
    fn take_skip_after(&mut self, rule: &R) -> Option<Vec<u8>>;
    /// Whether the current phase should stop (for example, pending intervention).
    fn should_stop(&self) -> bool;
}

/// A phase's ordered rule entries and named skip markers.
pub struct PhasePlan<'a, R> {
    /// Rules indexed by their stable rule slot.
    pub rules: &'a [R],
    /// Ordered top-level rule indices for this phase.
    pub entries: &'a [usize],
    /// Ordered `(marker, rule_index)` entries.
    pub markers: &'a [(Vec<u8>, usize)],
}

/// Mutable phase-local control. Remaining skip count intentionally survives phases.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Cursor {
    remaining_skip: usize,
}

impl Cursor {
    /// Set the number of subsequent non-marker rules to skip.
    pub fn skip(&mut self, count: usize) {
        self.remaining_skip = count;
    }

    /// Return the unconsumed skip count.
    pub fn remaining(&self) -> usize {
        self.remaining_skip
    }
}

/// Evaluate a phase plan in order, respecting skip counts and skip-after markers.
///
/// Marker entries are recognized before skip counts and never consume one. A
/// normally reached top-level rule clears its own transient matches through the
/// runtime adapter after its evaluation; chain calls are evaluated as one unit.
pub fn execute_phase<R: Rule, C: Runtime<R>>(
    plan: PhasePlan<'_, R>,
    runtime: &mut C,
    cursor: &mut Cursor,
) -> crate::error::Result<()> {
    // A marker points *between* rules. Ordinals in other phases may
    // intervene between it and the next executable rule in this phase.
    let mut resume_at = 0;
    for &index in plan.entries {
        if index < resume_at {
            continue;
        }
        let Some(rule) = plan.rules.get(index) else {
            continue;
        };
        if cursor.remaining_skip > 0 {
            cursor.remaining_skip -= 1;
            continue;
        }
        let matched = evaluate_chain(index, plan.rules, runtime)?;
        runtime.observed(rule.identity(), matched);
        if matched {
            cursor.skip(runtime.take_skip());
            if let Some(marker) = runtime.take_skip_after(rule) {
                resume_at = plan
                    .markers
                    .iter()
                    .find(|(name, position)| *position > index && *name == marker)
                    .map_or(usize::MAX, |(_, position)| *position);
            }
        }
        if runtime.should_stop() {
            break;
        }
    }
    Ok(())
}

fn evaluate_chain<R: Rule, C: Runtime<R>>(
    index: usize,
    rules: &[R],
    runtime: &mut C,
) -> crate::error::Result<bool> {
    // Only forward edges are valid. Keep the unwind stack on the heap so
    // the length of an externally supplied rule chain is not a stack bound.
    let mut stack = vec![(index, false)];
    while let Some((i, unwind)) = stack.pop() {
        let Some(rule) = rules.get(i) else {
            return Ok(false);
        };
        if unwind {
            runtime.link_matched(rule)?;
            continue;
        }
        if !evaluate_link(rule, runtime)? {
            return Ok(false);
        }
        runtime.parent_matched(rule);
        if rule.expects_chain() && rule.children().is_empty() {
            return Ok(false);
        }
        stack.push((i, true));
        for child in rule.children().iter().rev() {
            if *child <= i {
                return Ok(false);
            }
            stack.push((*child, false));
        }
    }
    Ok(true)
}

fn evaluate_link<R: Rule, C: Runtime<R>>(rule: &R, runtime: &mut C) -> crate::error::Result<bool> {
    runtime.before_attempt(rule);
    let mut matched = rule.always();
    if rule.always() {
        runtime.candidate_matched(
            rule,
            &Candidate {
                name: Vec::new(),
                value: Vec::new(),
            },
            &[],
            MatchResult {
                matched: true,
                offset: None,
                length: None,
            },
        );
    }
    for candidate in runtime.candidates(rule)? {
        let mut value = candidate.value.clone();
        let mut results = Vec::new();
        let original = value.clone();
        for transform_index in 0..rule.transform_count() {
            let old = value.clone();
            runtime.transform(rule, transform_index, &mut value)?;
            if rule.multi_match() && old != value {
                if results.is_empty() {
                    results.push((original.clone(), runtime.evaluate(rule, &original)?));
                }
                results.push((value.clone(), runtime.evaluate(rule, &value)?));
            }
        }
        if !rule.multi_match() || results.is_empty() {
            results.push((value.clone(), runtime.evaluate(rule, &value)?));
        }
        for (tested, result) in results {
            let accepted = result.matched != rule.negated();
            if accepted {
                matched = true;
                runtime.candidate_matched(rule, &candidate, &tested, result);
            }
        }
    }
    Ok(matched)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestRule {
        id: u64,
        negated: bool,
        children: Vec<usize>,
        expects_chain: bool,
        transforms: Vec<u8>,
        needle: u8,
        multi: bool,
    }
    impl Rule for TestRule {
        fn identity(&self) -> u64 {
            self.id
        }
        fn negated(&self) -> bool {
            self.negated
        }
        fn multi_match(&self) -> bool {
            self.multi
        }
        fn transform_count(&self) -> usize {
            self.transforms.len()
        }
        fn children(&self) -> &[usize] {
            &self.children
        }
        fn expects_chain(&self) -> bool {
            self.expects_chain
        }
        fn transform(&self, index: usize, value: &mut Vec<u8>) {
            if self.transforms[index] == 1 {
                value.make_ascii_lowercase();
            }
        }
        fn evaluate(&self, value: &[u8]) -> MatchResult {
            MatchResult {
                matched: value.contains(&self.needle),
                offset: None,
                length: None,
            }
        }
    }
    #[derive(Default)]
    struct State {
        candidates: Vec<Candidate>,
        effects: Vec<u64>,
        observed: Vec<(u64, bool)>,
    }
    impl Runtime<TestRule> for State {
        fn candidates(&mut self, _: &TestRule) -> crate::error::Result<Vec<Candidate>> {
            Ok(self.candidates.clone())
        }
        fn before_attempt(&mut self, rule: &TestRule) {
            self.effects.push(rule.id * 10);
        }
        fn candidate_matched(&mut self, rule: &TestRule, _: &Candidate, _: &[u8], _: MatchResult) {
            self.effects.push(rule.id * 10 + 1);
        }
        fn link_matched(&mut self, rule: &TestRule) -> crate::error::Result<()> {
            self.effects.push(rule.id * 10 + 2);
            Ok(())
        }
        fn observed(&mut self, id: u64, matched: bool) {
            self.observed.push((id, matched));
        }
        fn take_skip_after(&mut self, _: &TestRule) -> Option<Vec<u8>> {
            None
        }
        fn should_stop(&self) -> bool {
            false
        }
    }
    fn rule(id: u64, children: Vec<usize>, needle: u8) -> TestRule {
        TestRule {
            id,
            negated: false,
            children,
            expects_chain: false,
            transforms: vec![],
            needle,
            multi: false,
        }
    }

    #[test]
    fn parent_candidate_effects_survive_failed_child_and_unwind_only_on_success() {
        let rules = [rule(1, vec![1], b'x'), rule(2, vec![], b'z')];
        let mut state = State {
            candidates: vec![
                Candidate {
                    name: b"ARGS:a".to_vec(),
                    value: b"x".to_vec(),
                },
                Candidate {
                    name: b"ARGS:b".to_vec(),
                    value: b"x".to_vec(),
                },
            ],
            ..State::default()
        };
        assert!(!evaluate_chain(0, &rules, &mut state).unwrap());
        assert_eq!(state.effects, [10, 11, 11, 20]);
    }

    #[test]
    fn successful_chain_runs_child_full_effect_before_parent() {
        let rules = [rule(1, vec![1], b'x'), rule(2, vec![], b'x')];
        let mut state = State {
            candidates: vec![Candidate {
                name: b"TX:0".to_vec(),
                value: b"x".to_vec(),
            }],
            ..State::default()
        };
        assert!(evaluate_chain(0, &rules, &mut state).unwrap());
        assert_eq!(state.effects, [10, 11, 20, 21, 22, 12]);
    }

    #[test]
    fn negation_is_applied_after_operator_result() {
        let mut negated = rule(4, vec![], b'x');
        negated.negated = true;
        let mut state = State {
            candidates: vec![Candidate {
                name: b"TX:0".to_vec(),
                value: b"y".to_vec(),
            }],
            ..State::default()
        };
        assert!(evaluate_chain(0, &[negated], &mut state).unwrap());
    }

    #[test]
    fn explicit_chain_without_a_child_does_not_complete() {
        let mut chained = rule(7, vec![], b'x');
        chained.expects_chain = true;
        let mut state = State {
            candidates: vec![Candidate {
                name: b"TX:0".to_vec(),
                value: b"x".to_vec(),
            }],
            ..State::default()
        };
        assert!(!evaluate_chain(0, &[chained], &mut state).unwrap());
        assert_eq!(state.effects, [70, 71]);
    }

    #[test]
    fn phase_cursor_skips_only_non_marker_entries() {
        let rules = [
            rule(1, vec![], b'x'),
            rule(2, vec![], b'x'),
            rule(3, vec![], b'x'),
        ];
        let entries = [0, 1, 2];
        let markers = [(b"end".to_vec(), 1)];
        let mut state = State {
            candidates: vec![Candidate {
                name: b"TX:0".to_vec(),
                value: b"x".to_vec(),
            }],
            ..State::default()
        };
        let mut cursor = Cursor::default();
        cursor.skip(1);
        execute_phase(
            PhasePlan {
                rules: &rules,
                entries: &entries,
                markers: &markers,
            },
            &mut state,
            &mut cursor,
        )
        .unwrap();
        assert_eq!(state.observed, [(2, true), (3, true)]);
        assert_eq!(cursor.remaining(), 0);
    }
}
