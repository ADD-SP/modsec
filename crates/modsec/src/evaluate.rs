//! Ordered evaluation of compiled rules, independent of the source frontend.

use crate::{
    MethodOperator, Outcome, Request, Rule, RuleAction, RuleCondition, RuleEngineMode,
    TransactionError,
    collections::{Collection, CollectionStore},
    state::{StateError, TransactionState},
};

/// Replace one recognized macro spelling without depending on its case.
fn replace_macro_ascii_case_insensitive(input: &str, macro_name: &str, value: &str) -> String {
    let needle = macro_name.as_bytes();
    let bytes = input.as_bytes();
    let mut output = String::with_capacity(input.len());
    let mut cursor = 0;
    while cursor < bytes.len() {
        let found = (cursor..=bytes.len().saturating_sub(needle.len())).find(|&start| {
            bytes[start..]
                .get(..needle.len())
                .is_some_and(|candidate| candidate.eq_ignore_ascii_case(needle))
        });
        let Some(start) = found else {
            output.push_str(&input[cursor..]);
            break;
        };
        output.push_str(&input[cursor..start]);
        output.push_str(value);
        cursor = start + needle.len();
    }
    output
}

/// Group successful bare-name contexts by first-seen ASCII-insensitive member.
/// Indices retain physical occurrence identity and spelling; no context is moved
/// or deduplicated. Each group and its members retain their encounter order.
/// BTreeMap lookup avoids a quadratic scan of distinct names: O(n log n) key
/// comparisons, O(B + n) storage, where B is the total member-name byte length.
fn bare_name_context_indices(contexts: &[(Vec<u8>, Vec<u8>)]) -> Vec<usize> {
    let mut by_name = std::collections::BTreeMap::new();
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for (index, (_, name)) in contexts.iter().enumerate() {
        let member = name
            .iter()
            .position(|byte| *byte == b':')
            .map_or(name.as_slice(), |colon| &name[colon + 1..]);
        let next_group = groups.len();
        let group = *by_name
            .entry(member.to_ascii_lowercase())
            .or_insert(next_group);
        if group == next_group {
            groups.push(Vec::new());
        }
        // Every stored group index was created above before its first use.
        groups[group].push(index);
    }
    groups.into_iter().flatten().collect()
}

// Bare combined values and name collections rank successful contexts by the complete
// source dictionary.
// An earlier spelling that fails the operator still anchors its caseless group.
// Keep physical indices intact so captures and plural metadata retain provenance.
// Literal lookups and GET-name patterns have separate native traversal semantics.
fn argument_context_indices(
    contexts: &[(Vec<u8>, Vec<u8>)],
    request: &Request<'_>,
    selector: &str,
) -> Vec<usize> {
    let (family, key) = selector.split_once(':').unwrap_or((selector, ""));
    let pattern = key.starts_with('/') && key.ends_with('/');
    let combined = family.eq_ignore_ascii_case("ARGS_NAMES")
        || (family.eq_ignore_ascii_case("ARGS") && key.is_empty());
    let query = family.eq_ignore_ascii_case("ARGS_GET_NAMES");
    let form = family.eq_ignore_ascii_case("ARGS_POST_NAMES")
        || (family.eq_ignore_ascii_case("ARGS_POST") && key.is_empty());
    if !(combined || query || form) || (!key.is_empty() && (!pattern || query)) {
        return bare_name_context_indices(contexts);
    }
    let sources = if combined {
        request.combined_argument_slices()
    } else if query {
        vec![request.query_arguments().unwrap_or(&[])]
    } else {
        vec![request.form_arguments().unwrap_or(&[])]
    };
    let mut ranks = std::collections::BTreeMap::new();
    for argument in sources.into_iter().flatten() {
        let rank = ranks.len();
        ranks
            .entry(argument.name.to_ascii_lowercase())
            .or_insert(rank);
    }
    let mut indices: Vec<_> = (0..contexts.len()).collect();
    indices.sort_by_cached_key(|index| {
        let name = &contexts[*index].1;
        let member = name
            .iter()
            .position(|byte| *byte == b':')
            .map_or(name.as_slice(), |colon| &name[colon + 1..]);
        ranks
            .get(&member.to_ascii_lowercase())
            .copied()
            .unwrap_or(usize::MAX)
    });
    indices
}

// Bare query values traverse first-seen case-insensitive source-name groups.
// Build ranks from every source field, not just successful candidates: an early
// nonmatch still establishes its group's position. Sort indices only so capture
// and substring provenance stay associated with the original occurrence vector.
fn bare_query_context_indices(
    contexts: &[(Vec<u8>, Vec<u8>)],
    request: &Request<'_>,
) -> Vec<usize> {
    let mut ranks = std::collections::BTreeMap::new();
    for argument in request.query_arguments().unwrap_or(&[]) {
        let rank = ranks.len();
        ranks
            .entry(argument.name.to_ascii_lowercase())
            .or_insert(rank);
    }
    let mut indices: Vec<_> = (0..contexts.len()).collect();
    indices.sort_by_cached_key(|index| {
        let name = &contexts[*index].1;
        let member = name
            .iter()
            .position(|byte| *byte == b':')
            .map_or(name.as_slice(), |colon| &name[colon + 1..]);
        ranks
            .get(&member.to_ascii_lowercase())
            .copied()
            .unwrap_or(usize::MAX)
    });
    indices
}

fn ordinary_bare_query_rule(rule: &Rule, request: &Request<'_>, phase: u8) -> bool {
    phase == 1
        && request.form_arguments().is_none()
        && !rule.chain
        && !rule.multi_match
        && matches!(&rule.condition, RuleCondition::RequestVariables { selectors, negated: false, .. }
            if selectors.len() == 1 && selectors[0].eq_ignore_ascii_case("ARGS"))
}

/// Route the evaluator's compiled built-in list through the same prepared
/// sequence executor used by registered transformations. Rules still retain
/// their established built-in representation at this stage.
fn apply_rule_transformations<'a>(
    input: &'a [u8],
    transformations: &[crate::transformations::PreparedTransformation],
    unicode_map: Option<&crate::UnicodeMap>,
) -> Result<std::borrow::Cow<'a, [u8]>, TransactionError> {
    crate::transformations::apply_prepared_sequence_failure(input, transformations, unicode_map)
        .map_err(crate::extension::TransformationFailure::into_transaction_error)
}

fn observe_variable_failure(
    error: crate::VariableError,
    observer: Option<&dyn crate::Observer>,
    transaction_id: u64,
    phase: u8,
    rule_id: crate::RuleId,
    selector: &[u8],
) -> TransactionError {
    let error = TransactionError::Variable(error);
    if let Some(observer) = observer {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            observer.on_extension_failure(crate::ExtensionFailureObservation {
                transaction_id,
                phase,
                rule_id,
                kind: crate::ExtensionFailureKind::Variable,
                context: crate::ExtensionFailureContext {
                    selector: Some(selector),
                },
                selector,
                error: &error,
            });
        }));
    }
    error
}

/// Preserve the typed operator failure while reporting the exact invocation context.
/// Observer panics are contained and are never recursively reported.
#[allow(clippy::too_many_arguments)]
fn invoke_custom_operator(
    operator: &dyn crate::Operator,
    value: &[u8],
    parameter: &[u8],
    observer: Option<&dyn crate::Observer>,
    transaction_id: u64,
    phase: u8,
    rule_id: crate::RuleId,
    selector: &[u8],
) -> Result<bool, TransactionError> {
    operator.try_evaluate(value, parameter).map_err(|error| {
        let failure = crate::extension::OperatorFailure::into_transaction_error(error);
        if let Some(observer) = observer {
            let event = crate::ExtensionFailureObservation {
                transaction_id,
                phase,
                rule_id,
                kind: crate::ExtensionFailureKind::Operator,
                context: crate::ExtensionFailureContext {
                    selector: Some(selector),
                },
                selector,
                error: &failure,
            };
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                observer.on_extension_failure(event)
            }));
        }
        failure
    })
}

fn is_rule_logdata_selector(selector: &str) -> bool {
    selector
        .split_once(':')
        .or_else(|| selector.split_once('.'))
        .is_some_and(|(family, member)| family.eq_ignore_ascii_case("RULE") && member == "logdata")
}

// Resolve the complete query dictionary before filtering candidates. Distinct
// names do not in general retain encounter order in the selected GNU policy.
// Reuse the safe collection model on raw names (not ARGS_GET-prefixed labels),
// including unmatched/excluded neighbors and every repeated physical field.
// Occurrence queues preserve provenance without comparing argument values.
fn order_query_candidates<'a>(
    values: Vec<crate::variables::Value<'a>>,
    request: &Request<'_>,
) -> Vec<crate::variables::Value<'a>> {
    let arguments = request.query_arguments().unwrap_or(&[]);
    let names = arguments.iter().map(|arg| arg.name).collect::<Vec<_>>();
    let Some(order) = crate::variables::collection_indices(&names) else {
        return values;
    };
    let mut ranks: std::collections::BTreeMap<&[u8], std::collections::VecDeque<usize>> =
        std::collections::BTreeMap::new();
    for (rank, index) in order.into_iter().enumerate() {
        ranks.entry(names[index]).or_default().push_back(rank);
    }
    let mut ordered = values
        .into_iter()
        .map(|value| {
            let rank = value
                .key
                .and_then(|name| ranks.get_mut(name))
                .and_then(std::collections::VecDeque::pop_front)
                .unwrap_or(usize::MAX);
            (rank, value)
        })
        .collect::<Vec<_>>();
    ordered.sort_by_key(|(rank, _)| *rank);
    ordered.into_iter().map(|(_, value)| value).collect()
}

pub(super) struct EvaluationStage<'a> {
    pub phase: u8,
    /// Borrow the transaction-owned mode instead of copying a phase snapshot.
    pub mode: &'a mut RuleEngineMode,
}

/// Iterate grouped predicates in source order. All leaves share the ordinary
/// condition evaluator below, so captures and candidate contexts are retained.
type Condition<'a> = (
    &'a RuleCondition,
    Option<&'a [crate::transformations::PreparedTransformation]>,
    Option<bool>,
    Option<(
        &'a [crate::RuleAction],
        crate::RuleId,
        &'a crate::ChainMemberMetadata,
    )>,
);

fn ordinary_tx_tail(expression: &[u8]) -> Option<&[u8]> {
    let rest = expression
        .get(..7)
        .filter(|prefix| prefix.eq_ignore_ascii_case(b"setvar:"))
        .map(|_| &expression[7..])?;
    let rest = rest.strip_prefix(b"!").unwrap_or(rest);
    rest.get(..3)
        .filter(|prefix| prefix.eq_ignore_ascii_case(b"TX."))
        .map(|_| &rest[3..])
}

fn is_ordinary_tx_setvar(expression: &[u8]) -> bool {
    ordinary_tx_tail(expression).is_some()
}

fn literal_tx_assignment(expression: &[u8]) -> Option<(&[u8], &[u8])> {
    let tail = ordinary_tx_tail(expression)?;
    let text = std::str::from_utf8(tail).ok()?;
    let separator = crate::action_list::assignment_separator(text).ok()??;
    let (name, value) = (&tail[..separator], &tail[separator + 1..]);
    (!name.is_empty()
        && name
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
        && !value.windows(2).any(|window| window == b"%{"))
    .then_some((name, value))
}

/// Common `@rx` execution boundary for every evaluator dispatch site. Returning
/// capture ranges here keeps the operator backend and byte-offset semantics
/// centralized while callers retain their existing capture/negation policies.
fn match_regex(
    regex: &crate::regex::Regex,
    subject: &[u8],
) -> Result<Option<Vec<Option<std::ops::Range<usize>>>>, TransactionError> {
    Ok(regex.captures(subject)?)
}

/// Preserve the operator's global-capture mode while sharing regex dispatch.
fn match_regex_operator(
    operator: &MethodOperator,
    regex: &crate::regex::Regex,
    subject: &[u8],
) -> Result<Option<Vec<Option<std::ops::Range<usize>>>>, TransactionError> {
    match operator {
        MethodOperator::Regex { global: true, .. } => Ok(regex.captures_global(subject)?),
        _ => match_regex(regex, subject),
    }
}

/// Evaluate an `@rx` operand after transaction macro expansion. The compiled
/// expression on the rule remains the fast path for an unchanged literal.
fn match_regex_operand(
    operator: &MethodOperator,
    compiled: &crate::regex::Regex,
    original: &[u8],
    expanded: &[u8],
    subject: &[u8],
    state: &mut TransactionState,
    publish_capture: bool,
) -> Result<Option<Vec<Option<std::ops::Range<usize>>>>, TransactionError> {
    let found = if original == expanded {
        match match_regex_operator(operator, compiled, subject) {
            Ok(found) => found,
            Err(TransactionError::Regex(error)) => {
                if let Some(class) = error.failure_class() {
                    state.record_pcre_failure(class);
                    return Ok(None);
                }
                return Err(TransactionError::Regex(error));
            }
            Err(error) => return Err(error),
        }
    } else {
        let pattern = String::from_utf8_lossy(expanded);
        let regex = match compiled.with_pattern(&pattern) {
            Ok(regex) => regex,
            // ModSecurity treats a transaction-expanded invalid @rx operand
            // as a rule non-match; it must not abort the remaining phase.
            Err(error) if error.is_compile_error() => {
                state.record_pcre_failure(crate::state::PcreFailure::Error);
                return Ok(None);
            }
            Err(error) => return Err(error.into()),
        };
        match match_regex_operator(operator, &regex, subject) {
            Ok(found) => found,
            Err(TransactionError::Regex(error)) => {
                if let Some(class) = error.failure_class() {
                    state.record_pcre_failure(class);
                    return Ok(None);
                }
                return Err(TransactionError::Regex(error));
            }
            Err(error) => return Err(error),
        }
    };
    // Native verification operators publish TX.0 during successful checksum
    // evaluation, before SecRule negation or chain success is considered.
    // Ordinary @rx keeps its existing rule-level capture policy.
    if compiled.is_verification()
        && publish_capture
        && let Some(ranges) = &found
        && let Some(Some(range)) = ranges.first()
    {
        state.set_bytes("0", subject[range.clone()].to_vec())?;
    }
    Ok(found)
}

fn conditions(condition: &RuleCondition) -> Box<dyn Iterator<Item = Condition<'_>> + '_> {
    match condition {
        RuleCondition::All(children) => Box::new(children.iter().flat_map(conditions)),
        RuleCondition::ChainMember {
            condition,
            transformations,
            actions,
            rule_id,
            multi_match,
            metadata,
        } => Box::new(conditions(condition).map(move |(leaf, _, _, _)| {
            (
                leaf,
                Some(transformations.as_slice()),
                Some(*multi_match),
                Some((actions.as_slice(), *rule_id, metadata)),
            )
        })),
        leaf => Box::new(std::iter::once((leaf, None, None, None))),
    }
}

fn method_streq_reason(rule: &Rule, method: &[u8]) -> Option<crate::MatchReason> {
    // Explanations are intentionally limited to a single method leaf and a
    // literal operand: dynamic operands and arbitrary/custom transforms cannot
    // safely be reconstructed from the compiled declaration.
    let mut leaves = conditions(&rule.condition);
    let (leaf, transformations, _, _) = leaves.next()?;
    if leaves.next().is_some() {
        return None;
    }
    let transformations = transformations.unwrap_or(&rule.transformations);
    let transformed = transformations
        .iter()
        .try_fold(method.to_vec(), |value, item| match item {
            crate::transformations::PreparedTransformation::BuiltIn(
                crate::transformations::Transformation::Uppercase,
            ) => Some(value.iter().map(u8::to_ascii_uppercase).collect()),
            _ => None,
        });
    match leaf {
        RuleCondition::RequestVariables {
            selectors,
            operator: MethodOperator::UnconditionalMatch,
            negated: false,
            ..
        } if selectors.len() == 1
            && selectors[0].eq_ignore_ascii_case("REQUEST_METHOD")
            && transformations.is_empty() =>
        {
            Some(crate::MatchReason::RequestMethodUnconditional {
                method: method.to_vec(),
            })
        }
        RuleCondition::RequestVariables {
            selectors,
            operator: MethodOperator::String(operator),
            parameter,
            negated: false,
            ..
        } if selectors.len() == 1 && selectors[0].eq_ignore_ascii_case("REQUEST_METHOD") => {
            if parameter.contains("%{") {
                return None;
            }
            let transformed = transformed?;
            if *operator == crate::operators::StringOperator::Streq && transformations.is_empty() {
                return Some(crate::MatchReason::RequestMethodEquals {
                    method: method.to_vec(),
                    expected: parameter.as_bytes().to_vec(),
                });
            }
            let operator = match operator {
                crate::operators::StringOperator::Streq => "@streq",
                crate::operators::StringOperator::Contains => "@contains",
                _ => return None,
            };
            Some(crate::MatchReason::RequestMethodMatch {
                subject_name: "REQUEST_METHOD".into(),
                original: method.to_vec(),
                transformed,
                operator: operator.into(),
                operand: parameter.as_bytes().to_vec(),
            })
        }
        _ => None,
    }
}

fn header_streq_reason(
    rule: &Rule,
    matched_values: &[(Vec<u8>, Vec<u8>)],
) -> Option<crate::MatchReason> {
    let mut leaves = conditions(&rule.condition);
    let (leaf, transformations, _, _) = leaves.next()?;
    if leaves.next().is_some() || matched_values.is_empty() {
        return None;
    }
    let transformations = transformations.unwrap_or(&rule.transformations);
    let RuleCondition::RequestVariables {
        selectors,
        operator: MethodOperator::String(crate::operators::StringOperator::Streq),
        parameter,
        negated: false,
        ..
    } = leaf
    else {
        return None;
    };
    if !transformations.is_empty() || selectors.len() != 1 || parameter.contains("%{") {
        return None;
    }
    let selector = selectors[0].as_bytes();
    let colon = selector.iter().position(|byte| *byte == b':')?;
    let (family, rest) = selector.split_at(colon);
    let key = rest.get(1..)?;
    if !family.eq_ignore_ascii_case(b"REQUEST_HEADERS") || key.is_empty() {
        return None;
    }
    let mut candidates = Vec::with_capacity(matched_values.len());
    for (matched, matched_name) in matched_values {
        let separator = matched_name.iter().position(|byte| *byte == b':')?;
        if !matched_name[..separator].eq_ignore_ascii_case(b"REQUEST_HEADERS")
            || !matched_name[separator + 1..].eq_ignore_ascii_case(key)
            || matched.as_slice() != parameter.as_bytes()
        {
            return None;
        }
        candidates.push(crate::RequestHeaderMatchCandidate {
            matched_name: matched_name.clone(),
            matched: matched.clone(),
        });
    }
    if candidates.len() > 1 {
        return Some(crate::MatchReason::RequestHeaderEqualsMultiple {
            candidates,
            expected: parameter.as_bytes().to_vec(),
        });
    }
    let candidate = &candidates[0];
    Some(crate::MatchReason::RequestHeaderEquals {
        matched_name: candidate.matched_name.clone(),
        matched: candidate.matched.clone(),
        expected: parameter.as_bytes().to_vec(),
    })
}

fn argument_substring_eligible(rule: &Rule, request: &crate::Request<'_>, phase: u8) -> bool {
    if phase != 1
        || !request.uri().starts_with(b"/")
        || rule.chain
        || rule.continuation_member
        || request
            .uri()
            .iter()
            .any(|byte| matches!(byte, b'%' | b'+' | b'#'))
    {
        return false;
    }
    let mut leaves = conditions(&rule.condition);
    let Some((
        RuleCondition::RequestVariables {
            selectors,
            operator: MethodOperator::String(crate::operators::StringOperator::Contains),
            parameter,
            negated: false,
            ..
        },
        transformations,
        _,
        _,
    )) = leaves.next()
    else {
        return false;
    };
    leaves.next().is_none()
        && matches!(
            transformations.unwrap_or(&rule.transformations),
            [] | [crate::transformations::PreparedTransformation::BuiltIn(
                crate::transformations::Transformation::Lowercase
            )]
        )
        && !parameter.is_empty()
        && !parameter.contains("%{")
        && selectors.len() == 1
        && (selectors[0].eq_ignore_ascii_case("ARGS")
            || selectors[0].split_once(':').is_some_and(|(family, key)| {
                (family.eq_ignore_ascii_case("ARGS") || family.eq_ignore_ascii_case("ARGS_GET"))
                    && !key.is_empty()
                    && !key.starts_with('/')
                    && !key.ends_with('/')
            }))
}

/// Project authentic hit snapshots into reference order without touching evaluation.
fn argument_substring_reason(
    hits: &[(usize, crate::ArgumentSubstringMatch)],
    match_count: usize,
) -> Option<crate::MatchReason> {
    if hits.is_empty() || hits.len() != match_count {
        return None;
    }
    if hits.len() == 1 {
        return Some(crate::MatchReason::ArgumentSubstring(hits[0].1.clone()));
    }
    let mut ordered = hits.to_vec();
    ordered.sort_by_key(|(rank, _)| *rank);
    Some(crate::MatchReason::ArgumentSubstringMultiple {
        candidates: ordered.into_iter().map(|(_, facts)| facts).collect(),
    })
}

// Match provenance belongs to the successful evaluation, not to its action's
// continuation policy. Both immediate denial and ordinary delivery retain the
// same authentic candidate snapshots; neither re-evaluates the operator.
fn retained_match_reason(
    rule: &Rule,
    method: &[u8],
    matched_values: &[(Vec<u8>, Vec<u8>)],
    argument_hits: &[(usize, crate::ArgumentSubstringMatch)],
) -> Option<crate::MatchReason> {
    argument_substring_reason(argument_hits, matched_values.len())
        .or_else(|| method_streq_reason(rule, method))
        .or_else(|| header_streq_reason(rule, matched_values))
}

/// Diagnostic-only metadata; removed rules never enter the executable ruleset.
#[derive(Debug, Clone)]
pub(super) struct RemovedRuleDebug {
    pub before_index: usize,
    pub phase: u8,
    pub rule_id: u64,
    pub reason: &'static str,
}

/// Delivers diagnostics at the evaluation boundary, before a later log callback.
/// Sink failures are retained for the phase caller without repeating evaluation.
pub(super) struct RuleDebugTrace<'a> {
    ruleset: &'a crate::RuleSet,
    transaction_id: u64,
    phase: u8,
    next: usize,
    pub error: Option<TransactionError>,
}

impl<'a> RuleDebugTrace<'a> {
    pub fn new(ruleset: &'a crate::RuleSet, transaction_id: u64, phase: u8) -> Self {
        Self {
            ruleset,
            transaction_id,
            phase,
            next: 0,
            error: None,
        }
    }

    fn emit(&mut self, level: u8, event: &str) {
        if self.error.is_none() {
            self.error =
                crate::write_debug_event_at(self.ruleset, self.transaction_id, level, event).err();
        }
    }

    fn enabled(&self, level: u8) -> bool {
        let observer_threshold = match self.ruleset.debug_observation_level {
            crate::DebugObservationLevel::Off => 0,
            crate::DebugObservationLevel::Execution => 4,
            crate::DebugObservationLevel::Audit => 5,
            crate::DebugObservationLevel::RuleProcessing => 9,
        };
        (self.ruleset.phase_observer.is_some() && level <= observer_threshold)
            || (self.ruleset.debug_log.is_some()
                && i32::from(level) <= self.ruleset.debug_log_level)
    }

    fn before_rule(&mut self, index: usize, phase: u8) {
        while let Some(rule) = self.ruleset.debug_removed_rules.get(self.next) {
            if rule.before_index > index {
                break;
            }
            if rule.phase == phase {
                self.emit(
                    9,
                    &format!(
                        "rule_skipped:phase:{phase}:rule:{}:reason:{}",
                        rule.rule_id, rule.reason
                    ),
                );
            }
            self.next += 1;
        }
    }

    fn push(&mut self, (id, matched): (u64, bool)) {
        self.emit(
            4,
            &format!(
                "rule_evaluated:phase:{}:rule:{id}:matched:{matched}",
                self.phase
            ),
        );
    }

    fn rule_skipped_by_allow(&mut self, rule: &Rule, phase: u8) {
        self.emit(
            9,
            &format!("rule_skipped:phase:{phase}:rule:{}:reason:allow", rule.id),
        );
    }

    fn operator_started(&mut self, rule: &Rule) {
        // Only ordinary scalar request and elementary TX selectors are covered.
        // Emit at condition entry, including empty selection, not once per value.
        // Never copy a request value, collection key, or expanded operand here.
        if !ordinary_debug_rule(rule) {
            return;
        }
        let (operator, parameter, negated, target, selection) = match &rule.condition {
            RuleCondition::RequestVariables {
                selectors,
                operator,
                parameter,
                negated,
                ..
            } if selectors.len() == 1 && selectors[0].eq_ignore_ascii_case("REQUEST_METHOD") => {
                (operator, parameter, negated, "REQUEST_METHOD", "scalar")
            }
            RuleCondition::RequestVariables {
                selectors,
                operator,
                parameter,
                negated,
                ..
            } if selectors.len() == 1 && selectors[0].eq_ignore_ascii_case("REQUEST_URI") => {
                (operator, parameter, negated, "REQUEST_URI", "scalar")
            }
            RuleCondition::TxValue {
                operator,
                parameter,
                negated,
                updated_targets,
                ..
            } if updated_targets.is_empty() => (operator, parameter, negated, "TX", "literal"),
            RuleCondition::TxSelected {
                operator,
                parameter,
                negated,
                regex: None,
                targets,
                ..
            } if matches!(targets.as_slice(), [crate::TxProjection::Whole]) => {
                (operator, parameter, negated, "TX", "whole")
            }
            _ => return,
        };
        let kind = match operator {
            MethodOperator::String(op) => format!("string:{op:?}"),
            MethodOperator::Numeric(op) => format!("numeric:{op:?}"),
            MethodOperator::Regex { .. } => "regex".to_owned(),
            MethodOperator::Custom(_) => "custom".to_owned(),
            MethodOperator::UnconditionalMatch => "unconditional".to_owned(),
            MethodOperator::NoMatch => "no_match".to_owned(),
            MethodOperator::GeoLookup => "geo_lookup".to_owned(),
            MethodOperator::Phrase(_) => "phrase".to_owned(),
            MethodOperator::ValidateByteRange(_) => "byte_range".to_owned(),
            MethodOperator::ValidateUrlEncoding => "url_encoding".to_owned(),
            MethodOperator::ValidateUtf8Encoding => "utf8_encoding".to_owned(),
            MethodOperator::IpMatch(_) => "ip_match".to_owned(),
            MethodOperator::DetectSqli => "sqli".to_owned(),
            MethodOperator::DetectXss => "xss".to_owned(),
        };
        let operand = if parameter.contains("%{") {
            "dynamic"
        } else {
            "literal"
        };
        self.emit(4, &format!(
            "operator_execution_started:phase:{}:rule:{}:operator:{kind}:target:{target}:selection:{selection}:operand:{operand}:configured_bytes:{}:negated:{negated}",
            self.phase, rule.id, parameter.len()
        ));
    }

    /// Native level-four condition entry, not a per-candidate value trace.
    /// Only configured rule text is rendered; subject bytes and expanded labels
    /// never enter this diagnostic. Debug escaping keeps each record one line.
    fn condition_started(
        &mut self,
        condition: &RuleCondition,
        rule_id: u64,
        member: usize,
    ) -> bool {
        let RuleCondition::RequestVariables {
            selectors,
            operator,
            parameter,
            negated,
            ..
        } = condition
        else {
            return false;
        };
        let name = match operator {
            MethodOperator::String(crate::operators::StringOperator::Streq) => "StrEq",
            MethodOperator::Phrase(_) => "Pm",
            MethodOperator::Numeric(crate::operators::NumericOperator::Eq) => "Eq",
            _ => return false,
        };
        self.emit(4, &format!(
            "operator_call:phase:{}:rule:{rule_id}:member:{member}:operator:{name}:parameter:{parameter:?}:targets:{selectors:?}:negated:{negated}",
            self.phase
        ));
        true
    }

    fn condition_returned(&mut self, rule_id: u64, member: usize, matched: bool) {
        self.emit(
            4,
            &format!(
                "operator_result:phase:{}:rule:{rule_id}:member:{member}:matched:{matched}",
                self.phase
            ),
        );
    }

    // Render the public native result wording from the completed predicate,
    // before actions run. Keep attribution in the same record; do not infer
    // results from retained messages or replay an operator for diagnostics.
    fn ordinary_condition_returned(&mut self, rule_id: u64, matched: bool) {
        self.emit(
            4,
            &format!(
                "rule_result:phase:{}:rule:{rule_id}: Rule returned {}.",
                self.phase,
                u8::from(matched)
            ),
        );
    }

    fn ordinary_target_value(&mut self, rule: &Rule, target: &[u8], value: &[u8]) {
        // This is deliberately checked before rendering/copying either byte
        // slice: level 9 is the only public opt-in for sensitive target data.
        // The caller supplies the concrete expanded target (rather than the
        // configured selector), which preserves multi-target attribution.
        if self.enabled(9)
            && ordinary_debug_rule(rule)
            && matches!(&rule.condition, RuleCondition::RequestVariables { .. })
        {
            let target = target.escape_ascii().to_string();
            let value = value.escape_ascii().to_string();
            self.emit(
                9,
                &format!(
                    "rule:{}: Target value: {value:?} (Variable: {target})",
                    rule.id
                ),
            );
        }
    }

    fn unconditional_started(&mut self, id: u64) {
        self.emit(
            4,
            &format!(
                "rule_execution_started:phase:{}:rule:{id}:kind:unconditional",
                self.phase
            ),
        );
    }
}

pub(super) fn ordinary_debug_rule(rule: &Rule) -> bool {
    // Native memory debug reports rule results even when an ordinary rule
    // mutates a collection or schedules a marker jump. A deferred skipAfter
    // affects following rules, not entry/outcome of this reached predicate.
    !rule.chain
        && !rule.continuation_member
        && !rule.multi_match
        && !matches!(
            rule.condition,
            RuleCondition::All(_)
                | RuleCondition::ChainMember { .. }
                | RuleCondition::Always
                | RuleCondition::Marker { .. }
        )
        && rule.actions.iter().all(|action| {
            matches!(
                action,
                RuleAction::Pass | RuleAction::SetVar { .. } | RuleAction::SkipAfter { .. }
            )
        })
}

/// Return the name/value pair exposed by the plural collection projection
/// for retained metadata. The native projection uses the first resolved dictionary entry,
/// independently of the final scalar match.
fn plural_metadata_match(matched_values: &[(Vec<u8>, Vec<u8>)]) -> Option<(Vec<u8>, Vec<u8>)> {
    let names = matched_values
        .iter()
        .map(|(_, name)| name.as_slice())
        .collect::<Vec<_>>();
    crate::variables::collection_indices(&names)
        .and_then(|order| order.first().and_then(|index| matched_values.get(*index)))
        .cloned()
}

/// Return the complete matched-context sequence in native collection order.
/// Names and values are permuted together: this is important for collections
/// whose case-insensitive multimap iteration differs from selector order.
fn native_ordered_matches(matched_values: &[(Vec<u8>, Vec<u8>)]) -> Vec<(Vec<u8>, Vec<u8>)> {
    let names = matched_values
        .iter()
        .map(|(_, name)| name.as_slice())
        .collect::<Vec<_>>();
    let Some(order) = crate::variables::collection_indices(&names) else {
        return matched_values.to_vec();
    };
    if order.len() != matched_values.len()
        || order.iter().any(|index| *index >= matched_values.len())
    {
        return matched_values.to_vec();
    }
    order
        .into_iter()
        .map(|index| matched_values[index].clone())
        .collect()
}

fn native_order_indices(matched_values: &[(Vec<u8>, Vec<u8>)]) -> Vec<usize> {
    let names = matched_values
        .iter()
        .map(|(_, name)| name.as_slice())
        .collect::<Vec<_>>();
    crate::variables::collection_indices(&names)
        .filter(|order| {
            order.len() == matched_values.len()
                && order.iter().all(|index| *index < matched_values.len())
        })
        .unwrap_or_else(|| (0..matched_values.len()).collect())
}

// Pattern selection iterates the complete header dictionary before filtering.
// Rebuilding that dictionary from successful, family-prefixed matches changes
// bucket placement when an unselected header is present. Project full physical
// names first, then retain successful occurrences with their capture snapshots.
fn request_header_name_pattern_indices(
    matched_values: &[(Vec<u8>, Vec<u8>)],
    request: &Request<'_>,
) -> Vec<usize> {
    header_pattern_indices(matched_values, request.headers())
}

fn header_pattern_indices(
    matched_values: &[(Vec<u8>, Vec<u8>)],
    headers: &[crate::Header<'_>],
) -> Vec<usize> {
    let names = headers.iter().map(|header| header.name).collect::<Vec<_>>();
    let Some(order) = crate::variables::collection_indices(&names) else {
        return native_order_indices(matched_values);
    };
    let mut used = vec![false; matched_values.len()];
    let mut selected = Vec::with_capacity(matched_values.len());
    for physical in order {
        if let Some(index) = matched_values
            .iter()
            .enumerate()
            .position(|(index, (_, name))| {
                !used[index]
                    && name
                        .iter()
                        .position(|byte| *byte == b':')
                        .is_some_and(|at| &name[at + 1..] == headers[physical].name)
            })
        {
            used[index] = true;
            selected.push(index);
        }
    }
    if selected.len() == matched_values.len() {
        selected
    } else {
        native_order_indices(matched_values)
    }
}

fn slash_query_name_plural_metadata_match(
    matched_values: &[(Vec<u8>, Vec<u8>)],
    request: &Request<'_>,
) -> Option<(Vec<u8>, Vec<u8>)> {
    // MATCHED_VARS follows the physical query-name collection's first
    // selected occurrence, independently of which candidate supplied
    // MATCHED_VAR. Candidate order can be adjusted for scalar selection.
    request
        .query_arguments()?
        .iter()
        .filter_map(|argument| {
            matched_values.iter().find(|(_, name)| {
                name.iter()
                    .position(|byte| *byte == b':')
                    .is_some_and(|separator| {
                        name[..separator].eq_ignore_ascii_case(b"ARGS_GET_NAMES")
                            && name[separator + 1..].eq_ignore_ascii_case(argument.name)
                    })
            })
        })
        .next()
        .cloned()
}

fn is_slash_query_name_selector(rule: &Rule) -> bool {
    !rule.chain
        && !rule.multi_match
        && matches!(&rule.condition,
        RuleCondition::RequestVariables { selectors, .. }
            if selectors.len() == 1 && selectors[0].split_once(':').is_some_and(|(family, key)|
                family.eq_ignore_ascii_case("ARGS_GET_NAMES") && key.starts_with('/') && key.ends_with('/')))
}

// Only ordinary positive single header targets share these projection rules.
// Chains, multiMatch, target updates and mixed selectors keep their own scheduling.
#[derive(Clone, Copy)]
struct OrdinaryHeader {
    names: bool,
    pattern: bool,
    keyed: bool,
    request_names: bool,
    response: bool,
}

fn ordinary_header(rule: &Rule) -> Option<OrdinaryHeader> {
    if rule.chain || rule.multi_match {
        return None;
    }
    let RuleCondition::RequestVariables {
        selectors,
        negated: false,
        updated_target_indices,
        operator,
        ..
    } = &rule.condition
    else {
        return None;
    };
    if selectors.len() != 1
        || !updated_target_indices.is_empty()
        || matches!(operator, MethodOperator::Regex { negated: true, .. })
    {
        return None;
    }
    let selector = &selectors[0];
    let (family, key) = selector
        .split_once(':')
        .map_or((selector.as_str(), None), |(family, key)| {
            (family, Some(key))
        });
    let names = family.eq_ignore_ascii_case("REQUEST_HEADERS_NAMES")
        || family.eq_ignore_ascii_case("RESPONSE_HEADERS_NAMES");
    if !names
        && !family.eq_ignore_ascii_case("REQUEST_HEADERS")
        && !family.eq_ignore_ascii_case("RESPONSE_HEADERS")
    {
        return None;
    }
    Some(OrdinaryHeader {
        names,
        request_names: family.eq_ignore_ascii_case("REQUEST_HEADERS_NAMES"),
        response: family.eq_ignore_ascii_case("RESPONSE_HEADERS")
            || family.eq_ignore_ascii_case("RESPONSE_HEADERS_NAMES"),
        keyed: key.is_some(),
        pattern: key.is_some_and(|key| key.starts_with('/') && key.ends_with('/')),
    })
}

fn response_header_pattern_selector(rule: &Rule) -> bool {
    conditions(&rule.condition).any(|(condition, _, _, _)| {
        let RuleCondition::RequestVariables { selectors, .. } = condition else {
            return false;
        };
        selectors.len() == 1
            && selectors.iter().any(|selector| {
                selector.split_once(':').is_some_and(|(family, key)| {
                    family.eq_ignore_ascii_case("RESPONSE_HEADERS")
                        && key.starts_with('/')
                        && key.ends_with('/')
                })
            })
    })
}

fn same_keyed_query_contexts(contexts: &[(Vec<u8>, Vec<u8>)]) -> bool {
    contexts.first().is_some_and(|(_, matched_name)| {
        let Ok(matched_name) = std::str::from_utf8(matched_name) else {
            return false;
        };
        matched_name.split_once(':').is_some_and(|(family, key)| {
            (((family.eq_ignore_ascii_case("ARGS_GET")
                || family.eq_ignore_ascii_case("ARGS_POST"))
                && !key.is_empty()
                && !key.starts_with('/')
                && !key.ends_with('/'))
                || (family.eq_ignore_ascii_case("ARGS_GET_NAMES")
                    && key.starts_with('/')
                    && key.ends_with('/')))
                && contexts
                    .iter()
                    .all(|(_, name)| name.eq_ignore_ascii_case(matched_name.as_bytes()))
        })
    })
}

fn form_value_pattern(condition: &RuleCondition) -> bool {
    matches!(condition, RuleCondition::RequestVariables { selectors, negated: false, .. }
        if selectors.len() == 1 && selectors[0].split_once(':').is_some_and(|(family, key)|
            family.eq_ignore_ascii_case("ARGS_POST") && key.starts_with('/') && key.ends_with('/')))
}

// A single unmodified form-value collection has dictionary-group traversal.
// Appended selectors, unions, chains and multiMatch use their separate paths.
fn ordinary_bare_form_values(condition: &RuleCondition) -> bool {
    matches!(condition, RuleCondition::RequestVariables { selectors, negated: false, updated_target_indices, .. }
        if selectors.len() == 1 && selectors[0].eq_ignore_ascii_case("ARGS_POST")
            && updated_target_indices.is_empty())
}

// An ordinary bare combined dictionary shares one source-name projection for
// singular context, captures and ordinary TX effects. Keep target updates,
// exclusions, custom overrides and all other selector shapes on their own paths.
fn ordinary_bare_combined_values(condition: &RuleCondition) -> bool {
    matches!(condition, RuleCondition::RequestVariables {
        selectors, negated: false, updated_target_indices, custom_variables,
        custom_exclusions, ..
    } if selectors.len() == 1 && selectors[0].eq_ignore_ascii_case("ARGS")
        && updated_target_indices.is_empty()
        && custom_variables.iter().all(Option::is_none)
        && custom_exclusions.iter().all(Vec::is_empty))
}

// Literal combined arguments traverse successful physical occurrences in reverse
// for ordinary TX effects, including query/body collisions. Keep the physical
// vector intact for occurrence metadata and capture provenance.
fn ordinary_literal_combined_values(condition: &RuleCondition) -> bool {
    matches!(condition, RuleCondition::RequestVariables {
        selectors, negated: false, updated_target_indices, custom_variables,
        custom_exclusions, operator, ..
    } if selectors.len() == 1
        && selectors[0].split_once(':').is_some_and(|(family, key)|
            family.eq_ignore_ascii_case("ARGS") && !key.is_empty()
                && !key.starts_with('/') && !key.ends_with('/'))
        && !matches!(operator, MethodOperator::Regex { negated: true, .. })
        && updated_target_indices.is_empty()
        && custom_variables.iter().all(Option::is_none)
        && custom_exclusions.iter().all(Vec::is_empty))
}

fn ordinary_query_effect_selector(selector: &str) -> bool {
    selector.split_once(':').is_some_and(|(family, key)| {
        ((family.eq_ignore_ascii_case("ARGS_GET") || family.eq_ignore_ascii_case("ARGS_POST"))
            && !key.is_empty()
            && !key.starts_with('/')
            && !key.ends_with('/'))
            || (family.eq_ignore_ascii_case("ARGS_GET_NAMES")
                && key.starts_with('/')
                && key.ends_with('/'))
    })
}

fn has_explicit_target_union(rule: &Rule) -> bool {
    conditions(&rule.condition)
        .next()
        .and_then(|(condition, _, _, _)| match condition {
            RuleCondition::RequestVariables { selectors, .. } => Some(selectors),
            _ => None,
        })
        .is_some_and(|selectors| selectors.len() > 1 || selectors.iter().any(|s| s.contains('|')))
}

/// Evaluate rules for the requested phase in source order; each matching rule runs until deny.
#[allow(clippy::too_many_arguments)]
pub(super) fn request_headers(
    stage: EvaluationStage<'_>,
    rules: &[Rule],
    request: &Request<'_>,
    state: &mut TransactionState,
    extension_context: &mut crate::ExtensionContext,
    removed_rule_tags: &mut Vec<String>,
    removed_rule_ids: &mut Vec<crate::RuleIdRemoval>,
    removed_targets: &mut Vec<crate::RuntimeTargetRemoval>,
    ip_collection_key: &mut Option<String>,
    ip_collection_display_key: &mut Option<String>,
    resource_collection_key: &mut Option<String>,
    global_collection_key: &mut Option<String>,
    request_body_processor: &mut String,
    parse_xml_into_args: crate::request_body::XmlArgsMode,
    web_app_id: &str,
    _request_body_error: bool,
    request_body_error_message: Option<&str>,
    request_body_processor_error_message: Option<&str>,
    audit_override: &mut Option<crate::AuditEngineMode>,
    audit_parts: &mut Option<Vec<crate::AuditLogPart>>,
    collections: &CollectionStore,
    resources: &crate::collections::ResourceCollection,
    global_binding: &crate::collections::GlobalBinding,
    unicode_map: Option<&crate::UnicodeMap>,
    labels: &mut Vec<String>,
    observer: Option<&dyn crate::Observer>,
    transaction_id: u64,
    messages: &mut Vec<crate::RuleMessage>,
    message_contexts: &mut Vec<crate::RuleMessageContext>,
    message_logdata_bytes: &mut Vec<Option<Vec<u8>>>,
    message_text_bytes: &mut Vec<Option<Vec<u8>>>,
    message_tag_bytes: &mut Vec<Option<Vec<Vec<u8>>>>,
    message_match_reasons: &mut Vec<Option<crate::MatchReason>>,
    process_cpu_start: Result<f64, nix::errno::Errno>,
    mut rule_outcomes: Option<&mut RuleDebugTrace<'_>>,
) -> Result<Outcome, TransactionError> {
    let EvaluationStage { phase, mode } = stage;
    if *mode == RuleEngineMode::Off {
        return Ok(Outcome::Continue);
    }
    // Allow is a transaction flow decision, not an intervention or engine-mode
    // override. Logging always resumes; request allow expires at response phases.
    if matches!(state.allow_scope, Some(crate::AllowScope::All)) && phase != 5
        || matches!(state.allow_scope, Some(crate::AllowScope::Request)) && phase <= 2
    {
        return Ok(Outcome::Continue);
    }
    state.allow_scope = None;
    let mut skip_remaining = state.skip_remaining();
    let mut skip_to_marker: Option<String> = None;
    'rules: for (index, rule) in rules.iter().enumerate().filter(|(_, rule)| {
        rule.phase == phase || matches!(rule.condition, RuleCondition::Marker { .. })
    }) {
        let environment_snapshot = state.environment_snapshot(request)?;
        let environment_refs: Vec<_> = environment_snapshot
            .iter()
            .map(|(name, value)| (name.as_slice(), value.as_slice()))
            .collect();
        let current_request = (*request).with_environment(&environment_refs);
        let request = &current_request;
        if let Some(trace) = rule_outcomes.as_deref_mut() {
            trace.before_rule(index, phase);
            if matches!(rule.condition, RuleCondition::Always) {
                trace.unconditional_started(rule.id);
            }
        }
        // Plural textual macro context is per top-level rule, unlike the
        // transaction's retained singular MATCHED_VAR state.
        state.set_plural_matched(None);
        if let RuleCondition::Marker { name } = &rule.condition {
            if skip_to_marker.as_deref() == Some(name.as_str()) {
                skip_to_marker = None;
            }
            continue;
        }
        if skip_to_marker.is_some() {
            continue;
        }
        if skip_remaining > 0 {
            skip_remaining -= 1;
            state.set_skip_remaining(skip_remaining);
            continue;
        }
        if state.allow_scope.is_some() {
            if let Some(trace) = rule_outcomes.as_deref_mut() {
                trace.rule_skipped_by_allow(rule, phase);
            }
            continue;
        }
        if rule
            .tags
            .iter()
            .any(|tag| removed_rule_tags.iter().any(|excluded| excluded == tag))
        {
            continue;
        }
        if removed_rule_ids.iter().any(|(ids, ranges)| {
            ids.iter().any(|id| u64::from(*id) == rule.id)
                || ranges
                    .iter()
                    .any(|(start, end)| (u64::from(*start)..=u64::from(*end)).contains(&rule.id))
        }) {
            continue;
        }
        if let Some(trace) = rule_outcomes.as_deref_mut() {
            trace.operator_started(rule);
        }
        let mut captures = None;
        let header_projection = ordinary_header(rule);
        let is_chain = matches!(rule.condition, RuleCondition::All(_));
        let mut capture_subject: Option<Vec<u8>> = None;
        let mut tx_regex_matches = Vec::new();
        // Only ordinary same-family positive unions opt into capture publication.
        // Keep chain, multiMatch, mixed-query and negated replay contracts intact.
        let tx_union_capture_replay = !is_chain
            && !rule.multi_match
            && matches!(&rule.condition, RuleCondition::TxSelected { targets, negated: false, .. }
                if targets.len() > 1 && targets.iter().all(|target| !matches!(target, crate::TxProjection::Query(_))));
        let mut tx_union_captures = Vec::new();
        let mut rule_matches = true;
        let mut matched: Option<(Vec<u8>, Vec<u8>)> = None;
        // Unlike MATCHED_VAR, MATCHED_VARS observes one match from each
        // successful chain member. This list is local to this top-level rule,
        // so an independent rule cannot inherit prior match state.
        let mut matched_values: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
        let mut argument_substring_matches = Vec::new();
        let argument_substring_eligible = argument_substring_eligible(rule, request, phase);
        // Successful original operands, identified by selector provenance,
        // before collection-effect reordering. Added operands cannot change
        // either this membership or its ordinary plural projection.
        let mut original_target_contexts = Vec::new();
        let mut updated_target_context = None;
        let mut has_target_updates = false;
        let mut query_round_captures = Vec::new();
        let mut tx_selector_effect_order = Vec::new();
        let mut tx_selector_plural_contexts = Vec::new();
        let literal_combined_values =
            !is_chain && !rule.multi_match && ordinary_literal_combined_values(&rule.condition);
        let mut ordinary_query_capture_replay = literal_combined_values
            && rule
                .actions
                .iter()
                .any(|action| matches!(action, RuleAction::Capture));
        let mut argument_count_update_capture_replay = false;
        let mut ordinary_combined_query_capture_replay = false;
        let mut ordinary_pattern_argument_effects = false;
        let mut updated_argument_context_indices = Vec::new();
        let mut ordinary_post_capture_replay = false;
        let mut ordinary_mixed_effects = false;
        let early_query_rounds = is_chain
            && matches!(conditions(&rule.condition).next(),
                Some((RuleCondition::RequestVariables { selectors, operator, negated: false, .. }, _, Some(true), Some(_)))
                if !matches!(operator, MethodOperator::Regex { negated: true, .. })
                    && selectors.len() == 1 && selectors[0].split_once(':').is_some_and(|(family, key)|
                    family.eq_ignore_ascii_case("ARGS_GET") && !key.is_empty()
                    && !key.starts_with('/') && !key.ends_with('/')));
        // Scalar URI successes have the same early starter commit boundary as
        // named-query rounds. Keep this separate from collection traversal order.
        let early_uri_rounds = is_chain
            && matches!(conditions(&rule.condition).next(),
                Some((RuleCondition::RequestVariables { selectors, operator, negated: false, .. }, _, Some(true), Some(_)))
                if !matches!(operator, MethodOperator::Regex { negated: true, .. })
                    && selectors.len() == 1
                    && selectors[0].eq_ignore_ascii_case("REQUEST_URI"));
        // A standalone positive scalar URI rule commits each changed successful
        // transformation round, including its own capture and retained record.
        // Do not extend this scheduling boundary to interior chain members.
        let standalone_uri_rounds = !is_chain
            && rule.multi_match
            && matches!(&rule.condition,
                RuleCondition::RequestVariables { selectors, operator, negated: false, .. }
                if !matches!(operator, MethodOperator::Regex { negated: true, .. })
                    && selectors.len() == 1
                    && selectors[0].eq_ignore_ascii_case("REQUEST_URI"));
        // Native saves standalone multiMatch records at successful-round time,
        // before the final ordered log actions run. Keep chain commits and the
        // legacy message view independent from this early host-delivery gate.
        let standalone_round_delivery = !is_chain
            && !rule.continuation_member
            && rule.multi_match
            && matches!(&rule.condition,
                RuleCondition::RequestVariables { selectors, operator, negated: false, .. }
                if selectors.len() == 1
                    && !matches!(operator, MethodOperator::Regex { negated: true, .. }))
            || (!is_chain
                && rule.multi_match
                && matches!(
                    &rule.condition,
                    RuleCondition::TxCount { negated: false, .. }
                ));
        let member_count = conditions(&rule.condition).count();
        let mut members = conditions(&rule.condition).enumerate();
        let mut starter_committed = false;
        loop {
            let mut starter_commit = None;
            let mut interior_commit = None;
            let mut round_metadata = None;
            let mut query_round_commit = false;
            let mut uri_member_commit = false;
            let mut saved_chain_matches = None;
            for (
                member_position,
                (condition, member_transformations, member_multi_match, member_actions),
            ) in members.by_ref()
            {
                let chain_member = member_actions.is_some();
                let member_id = member_actions.map_or(rule.id, |(_, id, _)| id);
                let active_target_removals = removed_targets
                    .iter()
                    .filter(|removal| match removal {
                        crate::RuntimeTargetRemoval::Id(id, _) => u64::from(*id) == member_id,
                        crate::RuntimeTargetRemoval::Tag(tag, _) => {
                            rule.tags.iter().any(|t| t == tag)
                        }
                    })
                    .collect::<Vec<_>>();

                let member_capture = member_actions.map_or_else(
                    || {
                        rule.actions
                            .iter()
                            .any(|action| matches!(action, crate::RuleAction::Capture))
                    },
                    |(actions, _, _)| {
                        actions
                            .iter()
                            .any(|action| matches!(action, crate::RuleAction::Capture))
                    },
                );
                // Evaluate and diagnose each reached chain member, never invent
                // entries for skipped members or re-run an operator for logging.
                let diagnostic_id = member_actions.map_or(rule.id, |(_, id, _)| id);
                let diagnostic_started = !member_multi_match.unwrap_or(rule.multi_match)
                    && rule.actions.iter().all(|action| {
                        matches!(action, RuleAction::Pass | RuleAction::SetVar { .. })
                    })
                    && rule_outcomes.as_deref_mut().is_some_and(|trace| {
                        trace.condition_started(condition, diagnostic_id, member_position)
                    });
                let prior_captures = captures.clone();
                let prior_capture_subject = capture_subject.clone();
                if member_capture && chain_member {
                    captures = None;
                    capture_subject = None;
                }
                let transformations = member_transformations.unwrap_or(&rule.transformations);
                let multi_match = member_multi_match.unwrap_or(rule.multi_match);
                // Every ordinary named-query member, including the terminal member,
                // commits successful multiMatch rounds before parent completion.
                // Extend terminal scheduling only for the ordinary TX/capture
                // effects handled by this dispatcher; keep other action paths intact.
                let query_member_rounds = is_chain
                    && member_position > 0
                    && multi_match
                    && (member_position + 1 < member_count
                        || member_actions.is_some_and(|(actions, _, _)| {
                            actions.iter().all(|action| {
                                matches!(action, RuleAction::Capture)
                                    || matches!(action, RuleAction::SetVar { expression } if is_ordinary_tx_setvar(expression))
                            })
                        }))
                    && matches!(condition,
                        RuleCondition::RequestVariables { selectors, operator, negated: false, .. }
                        if selectors.len() == 1
                            && matches!(operator, MethodOperator::String(_) | MethodOperator::Regex { negated: false, .. })
                            && selectors[0].split_once(':').is_some_and(|(family, key)|
                                family.eq_ignore_ascii_case("ARGS_GET") && !key.is_empty()
                                    && !key.starts_with('/') && !key.ends_with('/')));
                // Scalar URI members, including the terminal member, publish
                // successful changed rounds before any remaining chain gate.
                let interior_uri_rounds = is_chain
                    && member_position > 0
                    && multi_match
                    && matches!(condition,
                        RuleCondition::RequestVariables { selectors, operator, negated: false, .. }
                        if selectors.len() == 1
                            && matches!(operator, MethodOperator::String(_) | MethodOperator::Regex { negated: false, .. })
                            && selectors[0].eq_ignore_ascii_case("REQUEST_URI"));
                let prior_match_count = matched_values.len();
                let prior_round_count = query_round_captures.len();
                // A collection selector can yield several independently successful
                // candidates. Keep all of them as chain-link state; `matched` below
                // intentionally remains the first context for MATCHED_VAR/captures.
                let mut leaf_matched_contexts = Vec::new();
                let mut leaf_query_captures = Vec::new();
                // Only the measured ordinary positive named query chain path.
                // Snapshot capture ranges together with their owned transformed subject.
                let query_chain_effects = is_chain
                    && chain_member
                    && !multi_match
                    && matches!(condition,
                    RuleCondition::RequestVariables { selectors, operator, negated, .. }
                    if selectors.len() == 1
                        && (!*negated || matches!(operator, MethodOperator::String(_)))
                        && !matches!(operator, MethodOperator::Regex { negated: true, .. })
                        && selectors.iter().all(|selector| selector.split_once(':')
                            .is_some_and(|(family, key)| (family.eq_ignore_ascii_case("ARGS_GET") || family.eq_ignore_ascii_case("ARGS_POST"))
                                && !key.is_empty() && !key.starts_with('/') && !key.ends_with('/'))));
                // Positive argument value patterns expose physical member identity in
                // every phase where their source is available. Appending targets
                // does not turn the original pattern into a literal keyed lookup.
                let standalone_argument_value_pattern = !is_chain
                    && !multi_match
                    && matches!(condition,
                        RuleCondition::RequestVariables { selectors, negated: false, updated_target_indices, .. }
                        if updated_target_indices.is_empty() && selectors.len() == 1
                            && selectors[0].split_once(':').is_some_and(|(family, key)|
                                (family.eq_ignore_ascii_case("ARGS") || family.eq_ignore_ascii_case("ARGS_GET") || family.eq_ignore_ascii_case("ARGS_POST"))
                                    && key.len() >= 2 && key.starts_with('/') && key.ends_with('/')));
                // Appending an argument member does not change how the original
                // value-pattern selector groups its own successful values.
                // Added literal or pattern selectors keep their declaration-order suffix.
                let updated_argument_value_pattern = !is_chain
                    && !multi_match
                    && matches!(condition,
                    RuleCondition::RequestVariables { selectors, negated: false, updated_target_indices, .. }
                    if !updated_target_indices.is_empty()
                        && selectors.iter().enumerate().filter(|(index, _)| !updated_target_indices.contains(index)).count() == 1
                        && selectors.iter().enumerate().all(|(index, selector)| selector.split_once(':').is_some_and(|(family, key)|
                            (family.eq_ignore_ascii_case("ARGS_GET") || family.eq_ignore_ascii_case("ARGS") || family.eq_ignore_ascii_case("ARGS_POST")) && !key.is_empty()
                                && (updated_target_indices.contains(&index)
                                    || (key.len() >= 2 && key.starts_with('/') && key.ends_with('/'))))));
                let argument_value_pattern_effects =
                    standalone_argument_value_pattern || updated_argument_value_pattern;
                // Preserve each updated argument selector's own identity and traversal.
                // A literal lookup runs in reverse occurrence order; bare/pattern
                // lookups follow dictionary groups, independently for each target.
                let updated_argument_values = !is_chain
                    && !multi_match
                    && matches!(condition,
                    RuleCondition::RequestVariables { selectors, negated: false, updated_target_indices, .. }
                    if !updated_target_indices.is_empty() && selectors.iter().all(|selector| {
                        let plain = selector.trim_start_matches('&');
                        let (family, _) = plain.split_once(':').unwrap_or((plain, ""));
                        ["ARGS", "ARGS_GET", "ARGS_POST"].iter().any(|name| family.eq_ignore_ascii_case(name))
                    }));
                let updated_argument_count = updated_argument_values
                    && matches!(condition, RuleCondition::RequestVariables { selectors, .. }
                        if selectors.first().is_some_and(|selector| selector.starts_with('&')));
                argument_count_update_capture_replay |= updated_argument_count && member_capture;
                // Ordinary keyed query rules, optionally unioned with the scalar
                // request method, execute TX writes once per successful candidate
                // in native candidate order. Chains and multiMatch have separate
                // success-round semantics and are deliberately excluded.
                let ordinary_query_effects = !is_chain
                    && !multi_match
                    && matches!(condition,
                        RuleCondition::RequestVariables { selectors, operator, negated, .. }
                        if (selectors.len() == 1
                            && selectors.iter().all(|selector| {
                                ordinary_query_effect_selector(selector)
                                    || selector.eq_ignore_ascii_case("ARGS_NAMES")
                                    || selector.eq_ignore_ascii_case("ARGS_GET_NAMES")
                                    || selector.eq_ignore_ascii_case("ARGS_POST_NAMES")
                            })
                            || (selectors.len() >= 2
                                && selectors.iter().any(|selector| selector.eq_ignore_ascii_case("REQUEST_METHOD"))
                                && selectors.iter().filter(|selector| !selector.eq_ignore_ascii_case("REQUEST_METHOD"))
                                    .all(|selector| selector.split_once(':')
                                        .is_some_and(|(family, key)| (family.eq_ignore_ascii_case("ARGS_GET") || family.eq_ignore_ascii_case("ARGS_POST"))
                                            && !key.is_empty() && !key.starts_with('/') && !key.ends_with('/')))
                                && selectors.iter().any(|selector| !selector.eq_ignore_ascii_case("REQUEST_METHOD")))
                            && (!*negated || matches!(operator, MethodOperator::String(_))))
                    );
                ordinary_pattern_argument_effects |= argument_value_pattern_effects;
                // Bare query traversal already groups physical occurrences by
                // source name. Keep each successful regex snapshot paired with
                // that occurrence, both for TX RHS replay and the final capture.
                // This does not change keyed/pattern selection or match labels.
                let ordinary_bare_query_capture = phase == 1
                    && !is_chain
                    && !multi_match
                    && member_capture
                    && matches!(condition,
                        RuleCondition::RequestVariables { selectors, operator: MethodOperator::Regex { negated: false, .. }, negated: false, updated_target_indices, .. }
                        if selectors.len() == 1
                            && (selectors[0].eq_ignore_ascii_case("ARGS_GET")
                                || ordinary_bare_query_rule(rule, request, phase))
                            && updated_target_indices.is_empty());
                ordinary_combined_query_capture_replay |=
                    ordinary_bare_query_capture && ordinary_bare_query_rule(rule, request, phase);
                ordinary_query_capture_replay |= (ordinary_query_effects
                    || ordinary_bare_query_capture
                    || argument_value_pattern_effects)
                    && member_capture;
                ordinary_mixed_effects |= ordinary_query_effects
                    && matches!(condition,
                        RuleCondition::RequestVariables { selectors, .. }
                            if selectors.iter().any(|selector| selector.eq_ignore_ascii_case("REQUEST_METHOD")));
                ordinary_post_capture_replay |= ordinary_query_effects
                    && member_capture
                    && matches!(condition,
                    RuleCondition::RequestVariables { selectors, .. }
                    if selectors.iter().any(|selector| selector.split_once(':')
                        .is_some_and(|(family, key)| family.eq_ignore_ascii_case("ARGS_POST") && !key.is_empty())));
                let header_name_chain_effects = is_chain
                    && chain_member
                    && !multi_match
                    && matches!(condition,
                        RuleCondition::RequestVariables { selectors, negated: false, operator, .. }
                        if !matches!(operator, MethodOperator::Regex { negated: true, .. })
                            && selectors.len() == 1
                            && selectors[0].eq_ignore_ascii_case("REQUEST_HEADERS_NAMES"));
                let query_candidate_effects =
                    query_chain_effects || ordinary_query_effects || header_name_chain_effects;
                // Combined/form name patterns keep their capture paired with
                // the same dictionary-group candidate as singular match context.
                let standalone_argument_name_pattern = !chain_member
                    && !multi_match
                    && matches!(condition,
                        RuleCondition::RequestVariables { selectors, .. }
                        if selectors.len() == 1 && selectors[0].split_once(':').is_some_and(
                            |(family, key)| (family.eq_ignore_ascii_case("ARGS_NAMES")
                                || family.eq_ignore_ascii_case("ARGS_POST_NAMES"))
                                && key.starts_with('/') && key.ends_with('/')));
                // Bare and pattern form values retain captures per physical hit.
                // Source-name projection later keeps each snapshot with its field.
                let standalone_combined_values =
                    !is_chain && !multi_match && ordinary_bare_combined_values(condition);
                ordinary_query_capture_replay |= standalone_combined_values && member_capture;
                ordinary_combined_query_capture_replay |=
                    standalone_combined_values && member_capture;
                let standalone_form_values = !is_chain
                    && !multi_match
                    && (form_value_pattern(condition) || ordinary_bare_form_values(condition));
                ordinary_post_capture_replay |= standalone_form_values && member_capture;
                let mut query_effects = Vec::new();
                let (leaf_matches, leaf_matched) = match condition {
                    // `conditions` recursively flattens groups, so reaching this arm
                    // would indicate a malformed recursive traversal.
                    RuleCondition::All(_) | RuleCondition::ChainMember { .. } => (false, None),
                    RuleCondition::Always => (true, None),
                    RuleCondition::Marker { .. } => (false, None),
                    RuleCondition::RequestVariables {
                        selectors,
                        updated_target_indices,
                        msg_physical_identity_indices,
                        custom_variables,
                        custom_exclusions,
                        geo_selectors,
                        compiled_targets,
                        operator,
                        parameter,
                        negated,
                    } => {
                        has_target_updates = !updated_target_indices.is_empty();
                        let has_tx_target_updates = updated_target_indices.iter().any(|index| {
                            selectors
                                .get(*index)
                                .is_some_and(|selector| selector.starts_with("TX:"))
                        });
                        ordinary_query_capture_replay |= has_tx_target_updates && member_capture;
                        // SecRule operator operands for request variables may contain
                        // transaction macros just like TX-target operands. Expand at
                        // evaluation time so preceding rules' setvar actions are visible.
                        let expanded_parameter = if matches!(
                            operator,
                            MethodOperator::Regex { .. }
                                | MethodOperator::String(_)
                                | MethodOperator::Numeric(_)
                                | MethodOperator::Custom(_)
                        ) {
                            Some(state.expand_operator_operand_with_request(
                                parameter.as_bytes(),
                                Some(request.method()),
                                request,
                                if matches!(operator, MethodOperator::String(_)) {
                                    matched
                                        .as_ref()
                                        .map(|(value, name)| (value.as_slice(), name.as_slice()))
                                } else {
                                    None
                                },
                                matches!(operator, MethodOperator::String(_)),
                            )?)
                        } else {
                            None
                        };
                        let operator_parameter = expanded_parameter
                            .as_deref()
                            .unwrap_or(parameter.as_bytes());
                        let mut matched_context = None;
                        let mut keyed_request_context_selector = None;
                        let prior_match_context = matched.clone();
                        let mut any = false;
                        let mut has_candidate = false;
                        // Combined-value patterns require compiled selection for both
                        // query and form sources. Chain and multiMatch resolution
                        // stays on its prior path.
                        let selected = compiled_targets
                            .as_ref()
                            .filter(|_| standalone_argument_value_pattern || !matches!(selectors.as_slice(), [selector]
                                if selector.split_once(':').is_some_and(|(family, key)|
                                    family.eq_ignore_ascii_case("ARGS") && key.starts_with('/') && key.ends_with('/'))))
                            .map(|targets| targets.select_with_appended(request, if updated_argument_values { updated_target_indices } else { &[] }))
                            .transpose()
                            .map_err(|error| match error {
                                crate::target_list::SelectionError::Regex(error) => {
                                    TransactionError::Regex(error)
                                }
                                _ => TransactionError::InvalidTxSelector(error.to_string()),
                            })?;
                        // Native resolves each selector after the preceding selector's
                        // ordinary TX effects. Plan those effects in an isolated state:
                        // the real action scheduler still publishes every assignment once.
                        let mut selector_state = has_tx_target_updates.then(|| state.clone());
                        let mut selector_original_contexts = Vec::new();
                        for (selector_index, selector) in selectors.iter().enumerate() {
                            if target_removed(&active_target_removals, selector, None) {
                                continue;
                            }
                            let selector_context_start = leaf_matched_contexts.len();
                            let selector_parameter = selector_state
                                .as_ref()
                                .map(|state| {
                                    state.expand_operator_operand_with_request(
                                        parameter.as_bytes(),
                                        Some(request.method()),
                                        request,
                                        None,
                                        matches!(operator, MethodOperator::String(_)),
                                    )
                                })
                                .transpose()?;
                            let operator_parameter =
                                selector_parameter.as_deref().unwrap_or(operator_parameter);
                            if selector.eq_ignore_ascii_case("MATCHED_VAR")
                                || selector.eq_ignore_ascii_case("MATCHED_VAR_NAME")
                            {
                                // MATCHED_VAR is scoped to the current rule evaluation.
                                // In a chain, `matched` carries the preceding member's
                                // successful context; an independent rule starts with
                                // no context even though macros retain transaction state.
                                if let Some((value, name)) = prior_match_context.as_ref() {
                                    // Singular targets consume the preceding match's
                                    // bytes, but publish their own scalar identity.
                                    // Keep the source name as the NAME target's value.
                                    let context_name = selector.to_ascii_uppercase().into_bytes();
                                    has_candidate = true;
                                    let target_value =
                                        if selector.eq_ignore_ascii_case("MATCHED_VAR_NAME") {
                                            name.as_slice()
                                        } else {
                                            value.as_slice()
                                        };
                                    let transformed = apply_rule_transformations(
                                        target_value,
                                        transformations,
                                        unicode_map,
                                    )?;
                                    let candidate = transformed.as_ref();
                                    let matched = match operator {
                                        MethodOperator::Custom(op) => invoke_custom_operator(
                                            op.as_ref(),
                                            candidate,
                                            operator_parameter,
                                            observer,
                                            transaction_id,
                                            phase,
                                            rule.id,
                                            selector.as_bytes(),
                                        )?,
                                        MethodOperator::UnconditionalMatch => {
                                            crate::operators::unconditional_match()
                                        }
                                        MethodOperator::NoMatch => crate::operators::no_match(),
                                        MethodOperator::GeoLookup => state.lookup_geo(candidate)?,
                                        MethodOperator::String(op) => {
                                            op.evaluate(candidate, operator_parameter)
                                        }
                                        MethodOperator::Numeric(op) => {
                                            op.evaluate(candidate, operator_parameter)
                                        }
                                        MethodOperator::Phrase(matcher) => {
                                            matcher.is_match(candidate)
                                        }
                                        MethodOperator::ValidateByteRange(range) => {
                                            range.matches(candidate)
                                        }
                                        MethodOperator::ValidateUrlEncoding => {
                                            crate::validation::invalid_url_encoding(candidate)
                                        }
                                        MethodOperator::ValidateUtf8Encoding => {
                                            crate::validation::invalid_utf8_encoding(candidate)
                                        }
                                        MethodOperator::IpMatch(matcher) => {
                                            matcher.evaluate(candidate)
                                        }
                                        MethodOperator::DetectSqli => {
                                            crate::detector::detect_sqli(candidate)?
                                        }
                                        MethodOperator::DetectXss => {
                                            crate::detector::detect_xss(candidate)?
                                        }
                                        MethodOperator::Regex { regex, .. } => {
                                            let found = match_regex_operand(
                                                operator,
                                                regex,
                                                parameter.as_bytes(),
                                                operator_parameter,
                                                candidate,
                                                &mut *state,
                                                member_capture,
                                            )?;
                                            let yes = found.is_some();
                                            if member_capture
                                                && yes
                                                && (chain_member || captures.is_none())
                                            {
                                                captures = found;
                                                capture_subject = Some(candidate.to_vec());
                                            }
                                            yes
                                        }
                                    };
                                    any |= crate::operators::negate(matched, *negated);
                                    if matched {
                                        matched_context = Some((candidate.to_vec(), context_name));
                                    }
                                }
                                continue;
                            }
                            let matched_plural = selector.split_once(':').filter(|(family, _)| {
                                family.eq_ignore_ascii_case("MATCHED_VARS")
                                    || family.eq_ignore_ascii_case("MATCHED_VARS_NAMES")
                            });
                            if selector.eq_ignore_ascii_case("MATCHED_VARS")
                                || selector.eq_ignore_ascii_case("MATCHED_VARS_NAMES")
                                || matched_plural.is_some()
                            {
                                // Plural values accumulate across successful links
                                // in this chain; the singular target above continues
                                // to use only its existing preceding-link context.
                                let keyed_name = matched_plural
                                    .map(|(_, name)| {
                                        let selector = name.trim_matches(['\'', '"']);
                                        if selector.len() >= 2
                                            && selector.starts_with('/')
                                            && selector.ends_with('/')
                                        {
                                            // ModSecurity's plural matched-variable name
                                            // selectors use caseless regex matching by default;
                                            // PCRE inline modifiers can still override this.
                                            let pattern =
                                                format!("(?i){}", &selector[1..selector.len() - 1]);
                                            crate::regex::Regex::new(&pattern)
                                                .map(|regex| (None, Some(regex)))
                                        } else {
                                            Ok((Some(selector.as_bytes()), None))
                                        }
                                    })
                                    .transpose()
                                    .map_err(TransactionError::Regex)?;
                                for (value, name) in &matched_values {
                                    let name_selected = match keyed_name.as_ref() {
                                        None => true,
                                        Some((Some(key), _)) => name.eq_ignore_ascii_case(key),
                                        Some((None, Some(regex))) => {
                                            regex.is_match(name).map_err(TransactionError::Regex)?
                                        }
                                        Some((None, None)) => false,
                                    };
                                    if !name_selected {
                                        continue;
                                    }
                                    let candidate_source = if selector
                                        .eq_ignore_ascii_case("MATCHED_VARS_NAMES")
                                        || matched_plural.is_some_and(|(family, _)| {
                                            family.eq_ignore_ascii_case("MATCHED_VARS_NAMES")
                                        }) {
                                        name.as_slice()
                                    } else {
                                        value.as_slice()
                                    };
                                    has_candidate = true;
                                    let transformed = apply_rule_transformations(
                                        candidate_source,
                                        transformations,
                                        unicode_map,
                                    )?;
                                    let candidate = transformed.as_ref();
                                    let matched = match operator {
                                        MethodOperator::UnconditionalMatch => {
                                            crate::operators::unconditional_match()
                                        }
                                        MethodOperator::NoMatch => crate::operators::no_match(),
                                        MethodOperator::GeoLookup => state.lookup_geo(candidate)?,
                                        MethodOperator::String(op) => {
                                            op.evaluate(candidate, operator_parameter)
                                        }
                                        MethodOperator::Numeric(op) => {
                                            op.evaluate(candidate, operator_parameter)
                                        }
                                        MethodOperator::Phrase(matcher) => {
                                            matcher.is_match(candidate)
                                        }
                                        MethodOperator::ValidateByteRange(range) => {
                                            range.matches(candidate)
                                        }
                                        MethodOperator::ValidateUrlEncoding => {
                                            crate::validation::invalid_url_encoding(candidate)
                                        }
                                        MethodOperator::ValidateUtf8Encoding => {
                                            crate::validation::invalid_utf8_encoding(candidate)
                                        }
                                        MethodOperator::IpMatch(matcher) => {
                                            matcher.evaluate(candidate)
                                        }
                                        MethodOperator::DetectSqli => {
                                            crate::detector::detect_sqli(candidate)?
                                        }
                                        MethodOperator::DetectXss => {
                                            crate::detector::detect_xss(candidate)?
                                        }
                                        MethodOperator::Custom(operator) => invoke_custom_operator(
                                            operator.as_ref(),
                                            candidate,
                                            operator_parameter,
                                            observer,
                                            transaction_id,
                                            phase,
                                            rule.id,
                                            selector.as_bytes(),
                                        )?,
                                        MethodOperator::Regex { regex, .. } => {
                                            let found = match_regex_operand(
                                                operator,
                                                regex,
                                                parameter.as_bytes(),
                                                operator_parameter,
                                                candidate,
                                                &mut *state,
                                                member_capture,
                                            )?;
                                            let yes = found.is_some();
                                            if member_capture
                                                && yes
                                                && (chain_member || captures.is_none())
                                            {
                                                captures = found;
                                                capture_subject = Some(candidate.to_vec());
                                            }
                                            yes
                                        }
                                    };
                                    any |= crate::operators::negate(matched, *negated);
                                    if matched {
                                        // The selector addresses an entry in the plural
                                        // collection. Its key remains the original name
                                        // for selection, but the matched identity includes
                                        // this collection's family for later macro readback.
                                        let family = matched_plural.map_or_else(
                                            || selector.as_str(),
                                            |(family, _)| family,
                                        );
                                        let context_name =
                                            [family.to_ascii_uppercase().as_bytes(), b":", name]
                                                .concat();
                                        matched_context =
                                            Some((candidate.to_vec(), context_name.clone()));
                                        leaf_matched_contexts
                                            .push((candidate.to_vec(), context_name));
                                    }
                                }
                                continue;
                            }
                            if let Some(name) = selector
                                .strip_prefix("GLOBAL.")
                                .or_else(|| selector.strip_prefix("GLOBAL:"))
                                .or_else(|| selector.strip_prefix("SESSION:"))
                                .or_else(|| selector.strip_prefix("SESSION."))
                            {
                                let value = if selector.starts_with("SESSION") {
                                    global_binding.get_session(&name.to_ascii_lowercase())
                                } else {
                                    global_binding.get_for(
                                        global_collection_key.as_deref().unwrap_or(""),
                                        &name.to_ascii_lowercase(),
                                    )
                                }
                                .map_err(StateError::from)?;
                                if let Some(value) = value {
                                    has_candidate = true;
                                    let transformed = apply_rule_transformations(
                                        &value,
                                        transformations,
                                        unicode_map,
                                    )?;
                                    let candidate = transformed.as_ref();
                                    let matched = match operator {
                                        MethodOperator::Custom(op) => invoke_custom_operator(
                                            op.as_ref(),
                                            candidate,
                                            operator_parameter,
                                            observer,
                                            transaction_id,
                                            phase,
                                            rule.id,
                                            selector.as_bytes(),
                                        )?,
                                        MethodOperator::UnconditionalMatch => {
                                            crate::operators::unconditional_match()
                                        }
                                        MethodOperator::NoMatch => crate::operators::no_match(),
                                        MethodOperator::GeoLookup => state.lookup_geo(candidate)?,
                                        MethodOperator::String(op) => {
                                            op.evaluate(candidate, operator_parameter)
                                        }
                                        MethodOperator::Numeric(op) => {
                                            op.evaluate(candidate, parameter.as_bytes())
                                        }
                                        MethodOperator::Phrase(matcher) => {
                                            matcher.is_match(candidate)
                                        }
                                        MethodOperator::ValidateByteRange(range) => {
                                            range.matches(candidate)
                                        }
                                        MethodOperator::ValidateUrlEncoding => {
                                            crate::validation::invalid_url_encoding(candidate)
                                        }
                                        MethodOperator::ValidateUtf8Encoding => {
                                            crate::validation::invalid_utf8_encoding(candidate)
                                        }
                                        MethodOperator::IpMatch(matcher) => {
                                            matcher.evaluate(candidate)
                                        }
                                        MethodOperator::DetectSqli => {
                                            crate::detector::detect_sqli(candidate)?
                                        }
                                        MethodOperator::DetectXss => {
                                            crate::detector::detect_xss(candidate)?
                                        }
                                        MethodOperator::Regex { regex, .. } => {
                                            let found = match_regex_operand(
                                                operator,
                                                regex,
                                                parameter.as_bytes(),
                                                operator_parameter,
                                                candidate,
                                                &mut *state,
                                                member_capture,
                                            )?;
                                            let matched = found.is_some();
                                            if member_capture
                                                && matched
                                                && (chain_member || captures.is_none())
                                            {
                                                captures = found;
                                                capture_subject = Some(candidate.to_vec());
                                            }
                                            matched
                                        }
                                    };
                                    any |= crate::operators::negate(matched, *negated);
                                    if matched && matched_context.is_none() {
                                        matched_context = Some((
                                            candidate.to_vec(),
                                            selector.as_bytes().to_vec(),
                                        ));
                                    }
                                }
                                continue;
                            }
                            if selector.is_empty() {
                                continue;
                            }
                            let custom_resolved = custom_variables
                                .get(selector_index)
                                .and_then(|variable| variable.as_ref())
                                .map(|variable| {
                                    variable
                                        .try_resolve_borrowed_values_with_context(
                                            selector.as_bytes(),
                                            request,
                                            extension_context,
                                        )
                                        .map_err(|error| {
                                            observe_variable_failure(
                                                error,
                                                observer,
                                                transaction_id,
                                                phase,
                                                member_actions.map_or(rule.id, |(_, id, _)| id),
                                                selector.as_bytes(),
                                            )
                                        })
                                })
                                .transpose()?
                                .flatten()
                                .map(|values| {
                                    let excluded = custom_exclusions
                                        .get(selector_index)
                                        .map(Vec::as_slice)
                                        .unwrap_or_default();
                                    values
                                        .into_iter()
                                        .filter(|value| {
                                            value.key.as_ref().is_none_or(|key| {
                                                !excluded
                                                    .iter()
                                                    .any(|name| name.eq_ignore_ascii_case(key))
                                            })
                                        })
                                        .collect::<Vec<_>>()
                                });
                            // Appended TX values see preceding selectors' effects, but each
                            // selector keeps an owned value while its candidates execute.
                            // Freeze candidate keys as well as values: @geoLookup may update
                            // the transaction while evaluating this same collection.
                            let geo_selector =
                                geo_selectors.get(selector_index).and_then(Option::as_ref);
                            let geo_snapshot = geo_selector.map(|_| state.geo_values.clone());
                            let candidate_values = if let Some(count_selector) =
                                selector.strip_prefix('&').filter(|target| {
                                    let family = target.split(':').next().unwrap_or("");
                                    ["ARGS", "ARGS_GET", "ARGS_POST"]
                                        .iter()
                                        .any(|name| family.eq_ignore_ascii_case(name))
                                }) {
                                let count =
                                    if count_selector.split_once(':').is_some_and(|(_, name)| {
                                        name.starts_with('/') && name.ends_with('/')
                                    }) {
                                        crate::target_list::Compiled::new(count_selector)
                                            .and_then(|targets| {
                                                targets.select(request).map(|values| values.len())
                                            })
                                            .map_err(|error| match error {
                                                crate::target_list::SelectionError::Regex(
                                                    error,
                                                ) => TransactionError::Regex(error),
                                                _ => TransactionError::InvalidTxSelector(
                                                    error.to_string(),
                                                ),
                                            })?
                                    } else {
                                        crate::RequestVariables::resolve(
                                            request,
                                            count_selector.as_bytes(),
                                        )
                                        .map_or(0, |values| values.len())
                                    };
                                Some(vec![crate::variables::Value {
                                    key: None,
                                    bytes: std::borrow::Cow::Owned(count.to_string().into_bytes()),
                                }])
                            } else if let Some((family, name)) = selector.split_once(':')
                                && family.eq_ignore_ascii_case("TX")
                                && updated_target_indices.contains(&selector_index)
                            {
                                selector_state
                                    .as_ref()
                                    .unwrap_or(state)
                                    .get(name)?
                                    .map(|bytes| {
                                        vec![crate::variables::Value {
                                            key: None,
                                            bytes: std::borrow::Cow::Owned(bytes.to_vec()),
                                        }]
                                    })
                            } else if let (Some(geo), Some(fields)) =
                                (geo_selector, geo_snapshot.as_ref())
                            {
                                Some(geo.select(fields).map_err(|e| match e {
                                    crate::target_list::SelectionError::Regex(e) => {
                                        TransactionError::Regex(e)
                                    }
                                    _ => TransactionError::InvalidTxSelector(e.to_string()),
                                })?)
                            } else if selector.eq_ignore_ascii_case("&RESPONSE_HEADERS") {
                                Some(vec![crate::variables::Value {
                                    key: None,
                                    bytes: std::borrow::Cow::Owned(
                                        request
                                            .response_headers()
                                            .map_or(0, |headers| headers.len())
                                            .to_string()
                                            .into_bytes(),
                                    ),
                                }])
                            } else if selector.eq_ignore_ascii_case("RULE:rev")
                                || selector.eq_ignore_ascii_case("RULE.rev")
                            {
                                rule.revision.as_ref().map(|revision| {
                                    vec![crate::variables::Value {
                                        key: None,
                                        bytes: std::borrow::Cow::Borrowed(revision.as_bytes()),
                                    }]
                                })
                            } else if selector.eq_ignore_ascii_case("RULE:severity") {
                                rule.severity.as_ref().map(|severity| {
                                    let value = match severity {
                                        crate::Severity::Emergency => 0,
                                        crate::Severity::Alert => 1,
                                        crate::Severity::Critical => 2,
                                        crate::Severity::Error => 3,
                                        crate::Severity::Warning => 4,
                                        crate::Severity::Notice => 5,
                                        crate::Severity::Info => 6,
                                        crate::Severity::Debug => 7,
                                        crate::Severity::Numeric(value) => *value,
                                    };
                                    vec![crate::variables::Value {
                                        key: Some(b"RULE:severity"),
                                        bytes: std::borrow::Cow::Owned(
                                            value.to_string().into_bytes(),
                                        ),
                                    }]
                                })
                            } else if is_rule_logdata_selector(selector) {
                                rule.logdata
                                    .as_deref()
                                    .map(|value| {
                                        state
                                            .expand_message_with_request(
                                                value.as_bytes(),
                                                None,
                                                Some(request.method()),
                                                request,
                                            )
                                            .map(|expanded| crate::variables::Value {
                                                key: Some(b"RULE:logdata"),
                                                bytes: std::borrow::Cow::Owned(expanded),
                                            })
                                            .map_err(TransactionError::State)
                                    })
                                    .transpose()?
                                    .map(|value| vec![value])
                            } else if selector.eq_ignore_ascii_case("RULE:msg") {
                                rule.message
                                    .as_deref()
                                    .map(|value| {
                                        state
                                            .expand_message_with_request(
                                                value.as_bytes(),
                                                None,
                                                Some(request.method()),
                                                request,
                                            )
                                            .map(|expanded| crate::variables::Value {
                                                key: Some(b"RULE:msg"),
                                                bytes: std::borrow::Cow::Owned(expanded),
                                            })
                                            .map_err(TransactionError::State)
                                    })
                                    .transpose()?
                                    .map(|value| vec![value])
                            } else if selector.eq_ignore_ascii_case("HIGHEST_SEVERITY") {
                                Some(vec![crate::variables::Value {
                                    key: None,
                                    bytes: std::borrow::Cow::Owned(
                                        state.highest_severity().to_string().into_bytes(),
                                    ),
                                }])
                            } else if selector.eq_ignore_ascii_case("REQUEST_BODY_LENGTH")
                                && phase == 1
                            {
                                // Native v3.0.17 publishes an empty phase-1 scalar, not
                                // the decimal representation of the pre-body zero length.
                                Some(vec![crate::variables::Value {
                                    key: None,
                                    bytes: std::borrow::Cow::Borrowed(b""),
                                }])
                            } else if selector.eq_ignore_ascii_case("DURATION") {
                                let start =
                                    process_cpu_start.map_err(TransactionError::ProcessClock)?;
                                let now = crate::process_clock::process_cpu_seconds()
                                    .map_err(TransactionError::ProcessClock)?;
                                Some(vec![crate::variables::Value {
                                    key: None,
                                    bytes: std::borrow::Cow::Owned(
                                        format!("{:.6}", now - start).into_bytes(),
                                    ),
                                }])
                            } else if selector.eq_ignore_ascii_case("TIME_EPOCH")
                                || selector.eq_ignore_ascii_case("TIME")
                                || selector.eq_ignore_ascii_case("TIME_HOUR")
                                || selector.eq_ignore_ascii_case("TIME_MIN")
                                || selector.eq_ignore_ascii_case("TIME_SEC")
                                || selector.eq_ignore_ascii_case("TIME_YEAR")
                                || selector.eq_ignore_ascii_case("TIME_MON")
                                || selector.eq_ignore_ascii_case("TIME_DAY")
                                || selector.eq_ignore_ascii_case("TIME_WDAY")
                            {
                                Some(
                                    crate::RequestVariables::try_resolve(
                                        request,
                                        selector.as_bytes(),
                                    )
                                    .map_err(TransactionError::VariableResolution)?
                                    .unwrap_or_default(),
                                )
                            } else if selector.eq_ignore_ascii_case("RESPONSE_PROTOCOL")
                                && phase != 3
                                && phase != 4
                                && phase != 5
                            {
                                // Scalar response variables are present as an
                                // empty value before response phases; attached
                                // future metadata must not leak into the request.
                                Some(vec![crate::variables::Value {
                                    key: None,
                                    bytes: std::borrow::Cow::Borrowed(b""),
                                }])
                            } else if custom_variables
                                .get(selector_index)
                                .is_some_and(Option::is_some)
                            {
                                custom_resolved.as_ref().map(|values| {
                                    values
                                        .iter()
                                        .map(|value| crate::variables::Value {
                                            key: value.key.as_deref(),
                                            bytes: value.value.clone(),
                                        })
                                        .collect()
                                })
                            } else if selector
                                .get(..9)
                                .is_some_and(|family| family.eq_ignore_ascii_case("RESOURCE:"))
                            {
                                let member = &selector[9..];
                                if member.is_empty()
                                    || !member
                                        .bytes()
                                        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
                                {
                                    return Err(TransactionError::InvalidTxSelector(format!(
                                        "invalid RESOURCE selector: {selector}"
                                    )));
                                }
                                let value = match resource_collection_key.as_deref() {
                                    Some("") => resources
                                        .get_resource("", member)
                                        .map_err(StateError::from)?
                                        .or(collections
                                            .get_unbound_resource(member)
                                            .map_err(StateError::from)?),
                                    Some(key) => resources
                                        .get_resource(key, member)
                                        .map_err(StateError::from)?,
                                    None => collections
                                        .get_unbound_resource(member)
                                        .map_err(StateError::from)?,
                                };
                                Some(
                                    value
                                        .into_iter()
                                        .map(|bytes| crate::variables::Value {
                                            key: Some(selector.as_bytes()),
                                            bytes: std::borrow::Cow::Owned(bytes),
                                        })
                                        .collect(),
                                )
                            } else if selector
                                .split(':')
                                .next()
                                .is_some_and(|family| family.eq_ignore_ascii_case("XML"))
                            {
                                // XML is request-body data. The request-header
                                // evaluator intentionally receives an empty body
                                // view; do not parse that sentinel as malformed XML.
                                if phase != 2
                                    || request_body_processor != "XML"
                                    || parse_xml_into_args
                                        == crate::request_body::XmlArgsMode::OnlyArgs
                                {
                                    None
                                } else {
                                    let query = selector
                                        .split_once(':')
                                        .map(|(_, query)| query)
                                        .unwrap_or("");
                                    let body = request.request_body().unwrap_or_default();
                                    let source = std::str::from_utf8(body).map_err(|_| {
                                        TransactionError::State(StateError::PreviousExecutionFailed)
                                    })?;
                                    let values = crate::xml::select_with_namespaces(
                                        source,
                                        query,
                                        &rule.xml_namespaces,
                                    )
                                    .map_err(|_| {
                                        TransactionError::State(StateError::PreviousExecutionFailed)
                                    })?;
                                    Some(
                                        values
                                            .into_iter()
                                            .map(|value| crate::variables::Value {
                                                key: None,
                                                bytes: std::borrow::Cow::Owned(
                                                    value.value.into_bytes(),
                                                ),
                                            })
                                            .collect(),
                                    )
                                }
                            } else if let Some(selected) = &selected {
                                let family = selector
                                    .split(':')
                                    .next()
                                    .unwrap_or("")
                                    .to_ascii_uppercase();
                                if family == "ARGS"
                                    || family == "ARGS_GET"
                                    || family == "ARGS_POST"
                                    || family == "ARGS_NAMES"
                                    || family == "ARGS_GET_NAMES"
                                    || family == "ARGS_POST_NAMES"
                                    || family == "REQUEST_HEADERS"
                                    || family == "RESPONSE_HEADERS"
                                    || family == "REQUEST_HEADERS_NAMES"
                                    || family == "RESPONSE_HEADERS_NAMES"
                                    || family == "REQUEST_COOKIES"
                                {
                                    let mut values = Vec::new();
                                    let candidates = selected
                                        .iter()
                                        .filter(|candidate| candidate.position == selector_index)
                                        .collect::<Vec<_>>();
                                    for candidate in candidates {
                                        values.push(crate::variables::Value {
                                            key: Some(candidate.name),
                                            bytes: std::borrow::Cow::Borrowed(candidate.value),
                                        });
                                    }
                                    Some(values)
                                } else {
                                    crate::RequestVariables::resolve_with_web_app_id(
                                        request,
                                        selector.as_bytes(),
                                        crate::variables::RequestVariableContext {
                                            processor: request_body_processor,
                                            pcre_error: state.pcre_error(),
                                            pcre_limits_exceeded: state.pcre_limits_exceeded(),
                                            inbound_data_error: state.inbound_data_error(),
                                            outbound_data_error: state.outbound_data_error(),
                                            request_body_error: state.request_body_error(),
                                            urlencoded_error: state.urlencoded_error(),
                                            request_body_processor_error: state
                                                .request_body_processor_error(),
                                            request_body_error_message,
                                            request_body_processor_error_message,
                                            web_app_id,
                                        },
                                    )
                                }
                            } else if selector.eq_ignore_ascii_case("RULE:id") {
                                // RULE:id is evaluated against the identity of the
                                // rule whose condition is currently being evaluated.
                                // Keep it local to this rule; it is not transaction state.
                                Some(vec![crate::variables::Value {
                                    key: Some(b"RULE:id"),
                                    bytes: std::borrow::Cow::Owned(
                                        rule.id.to_string().into_bytes(),
                                    ),
                                }])
                            } else if selector.eq_ignore_ascii_case("RULE:msg") {
                                // Resolve current-rule metadata from its declared template
                                // against the TX state at the point this predicate runs.
                                rule.message
                                    .as_deref()
                                    .map(|message| {
                                        state
                                            .expand_message_with_request(
                                                message.as_bytes(),
                                                None,
                                                Some(request.method()),
                                                request,
                                            )
                                            .map(|expanded| crate::variables::Value {
                                                key: Some(b"RULE:msg"),
                                                bytes: std::borrow::Cow::Owned(expanded),
                                            })
                                            .map_err(TransactionError::State)
                                    })
                                    .transpose()?
                                    .map(|value| vec![value])
                            } else if selector.split_once(':').is_some_and(|(family, name)| {
                                (family.eq_ignore_ascii_case("ARGS_GET_NAMES")
                                    || family.eq_ignore_ascii_case("ARGS_NAMES")
                                    || family.eq_ignore_ascii_case("ARGS_POST_NAMES"))
                                    && name.starts_with('/')
                                    && name.ends_with('/')
                            }) {
                                selected.as_ref().map(|items| {
                                    items
                                        .iter()
                                        .filter(|item| item.position == selector_index)
                                        .map(|item| crate::variables::Value {
                                            key: Some(item.name),
                                            bytes: std::borrow::Cow::Borrowed(item.value),
                                        })
                                        .collect()
                                })
                            } else {
                                crate::RequestVariables::resolve_with_web_app_id(
                                    request,
                                    selector.as_bytes(),
                                    crate::variables::RequestVariableContext {
                                        processor: request_body_processor,
                                        pcre_error: state.pcre_error(),
                                        pcre_limits_exceeded: state.pcre_limits_exceeded(),
                                        inbound_data_error: state.inbound_data_error(),
                                        outbound_data_error: state.outbound_data_error(),
                                        request_body_error: state.request_body_error(),
                                        urlencoded_error: state.urlencoded_error(),
                                        request_body_processor_error: state
                                            .request_body_processor_error(),
                                        request_body_error_message,
                                        request_body_processor_error_message,
                                        web_app_id,
                                    },
                                )
                            };
                            if let Some(mut values) = candidate_values {
                                // Native named combined-ARGS multiMatch replays the
                                // physical form candidate before the query candidate.
                                // Reverse only candidate order before expanding each
                                // candidate's transformation rounds, keeping round and
                                // capture order within a value intact.
                                if rule.multi_match
                                    && selector.split_once(':').is_some_and(|(family, key)| {
                                        family.eq_ignore_ascii_case("ARGS")
                                            && !key.is_empty()
                                            && !key.starts_with('/')
                                            && !key.ends_with('/')
                                    })
                                {
                                    values.reverse();
                                }
                                if selector.split_once(':').is_some_and(|(family, key)| {
                                    family.eq_ignore_ascii_case("ARGS_GET_NAMES")
                                        && key.starts_with('/')
                                        && key.ends_with('/')
                                }) {
                                    let raw_names = request
                                        .query_arguments()
                                        .unwrap_or(&[])
                                        .iter()
                                        .map(|argument| argument.name)
                                        .collect::<Vec<_>>();
                                    if let Some(order) =
                                        crate::variables::collection_indices(&raw_names)
                                    {
                                        let candidate_count = values.len();
                                        let mut by_name: Vec<(
                                            Vec<u8>,
                                            Vec<crate::variables::Value<'_>>,
                                        )> = Vec::new();
                                        for value in values.drain(..) {
                                            let name = value.bytes.as_ref().to_vec();
                                            if let Some((_, entries)) =
                                                by_name.iter_mut().find(|(key, _)| *key == name)
                                            {
                                                entries.push(value);
                                            } else {
                                                by_name.push((name, vec![value]));
                                            }
                                        }
                                        let mut ordered = Vec::with_capacity(candidate_count);
                                        for index in order {
                                            if let Some(name) = raw_names.get(index)
                                                && let Some((_, entries)) = by_name
                                                    .iter_mut()
                                                    .find(|(key, _)| key.as_slice() == *name)
                                                && !entries.is_empty()
                                            {
                                                ordered.push(entries.remove(0));
                                            }
                                        }
                                        if ordered.len() == candidate_count {
                                            values = ordered;
                                        }
                                    }
                                }
                                if selectors
                                    .iter()
                                    .any(|target| target.eq_ignore_ascii_case("&RESPONSE_HEADERS"))
                                    && selector.split_once(':').is_some_and(|(family, key)| {
                                        family.eq_ignore_ascii_case("RESPONSE_HEADERS")
                                            && !key.is_empty()
                                    })
                                {
                                    values.reverse();
                                }
                                // v3.0.17 resolves the whole query dictionary before
                                // filtering member-name patterns or operator matches,
                                // not merely first-seen distinct-name groups.
                                // Keep this projection local to rule evaluation: the
                                // request's stored arguments and host readback remain
                                // in their original order.
                                let query_pattern = request.form_arguments().is_none()
                                    && !is_chain
                                    && !multi_match
                                    && !*negated
                                    && selector.split_once(':').is_some_and(|(family, key)| {
                                        (family.eq_ignore_ascii_case("ARGS_GET")
                                            || family.eq_ignore_ascii_case("ARGS"))
                                            && key.len() >= 2
                                            && key.starts_with('/')
                                            && key.ends_with('/')
                                    });
                                // Ordinary positive named query selectors use the same
                                // native dictionary projection as bare/pattern query
                                // traversal. This is deliberately limited to the
                                // non-chain, non-multiMatch query-only path: those
                                // constructs have separate candidate-round semantics.
                                let ordinary_named_query = request.form_arguments().is_none()
                                    && !is_chain
                                    && !multi_match
                                    && !*negated
                                    && selectors.len() == 1
                                    && selector.split_once(':').is_some_and(|(family, key)| {
                                        (family.eq_ignore_ascii_case("ARGS_GET")
                                            || family.eq_ignore_ascii_case("ARGS"))
                                            && !key.is_empty()
                                            && !(key.starts_with('/') && key.ends_with('/'))
                                    });
                                let values = if selector.eq_ignore_ascii_case("ARGS_GET")
                                    || query_pattern
                                    || ordinary_named_query
                                {
                                    order_query_candidates(values, request)
                                } else {
                                    values
                                };
                                // Native named-query and request-header lookups traverse the selected
                                // physical occurrences in reverse order. Keep this local
                                // to one ordinary named selector in non-chain
                                // multiMatch rules and the starter of an ordinary
                                // named-query chain; transformation rounds still run
                                // forward within each occurrence. In particular, don't
                                // collapse equal-valued physical occurrences.
                                let values = if multi_match
                                    && (!chain_member
                                        || (early_query_rounds && member_position == 0)
                                        || query_member_rounds)
                                    && selectors.len() == 1
                                    && selector.split_once(':').is_some_and(|(family, key)| {
                                        (family.eq_ignore_ascii_case("ARGS_GET")
                                            || family.eq_ignore_ascii_case("REQUEST_HEADERS"))
                                            && !key.is_empty()
                                            && !key.starts_with('/')
                                            && !key.ends_with('/')
                                    }) {
                                    let mut values = values;
                                    values.reverse();
                                    values
                                } else {
                                    values
                                };
                                // Reference order is independent of evaluation and action
                                // order. Compute ranks from *all* physical candidates before
                                // filtering, so nonmatching neighbors still affect collection
                                // layout. Never recover origins by value equality.
                                let reference_order = if argument_substring_eligible {
                                    if selector.eq_ignore_ascii_case("ARGS") {
                                        crate::variables::collection_indices(
                                            &values
                                                .iter()
                                                .map(|value| value.key.unwrap_or(&[]))
                                                .collect::<Vec<_>>(),
                                        )
                                    } else {
                                        Some((0..values.len()).rev().collect())
                                    }
                                } else {
                                    None
                                };
                                let reference_ranks = reference_order.map(|order| {
                                    let mut ranks = vec![0; values.len()];
                                    for (rank, index) in order.into_iter().enumerate() {
                                        ranks[index] = rank;
                                    }
                                    ranks
                                });
                                for (value_index, value) in values.into_iter().enumerate() {
                                    if target_removed(&active_target_removals, selector, value.key)
                                    {
                                        continue;
                                    }
                                    has_candidate = true;
                                    let candidates: Vec<Vec<u8>> = if multi_match {
                                        crate::transformations::prepared_multimatch_rounds_with_map(
                                        &value.bytes,
                                        transformations,
                                        unicode_map,
                                    )
                                    .map_err(crate::extension::TransformationFailure::into_transaction_error)?
                                    } else {
                                        vec![
                                            crate::transformations::apply_prepared_sequence_observed(
                                                &combined_size_match_bytes(selector, &value.bytes),
                                                transformations,
                                                unicode_map,
                                                        |transformation_index, transformation, _before, after, changed| {
                                                    if is_chain || !matches!(transformation,
                                                        crate::transformations::PreparedTransformation::BuiltIn(crate::Transformation::Trim)) {
                                                        return;
                                                    }
                                                    if let Some(observer) = observer {
                                                        let enabled = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| observer.trim_observation_level()))
                                                            .unwrap_or_default() == crate::TrimObservationLevel::Values;
                                                        if enabled {
                                                            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| observer.on_trim(crate::TrimObservation {
                                                                transaction_id, phase, rule_id: diagnostic_id,
                                                                selector, key: value.key, candidate_index: value_index,
                                                                transformation_index, changed, value: after,
                                                            })));
                                                        }
                                                    }
                                                },
                                            ).map_err(crate::extension::TransformationFailure::into_transaction_error)?
                                            .into_owned(),
                                        ]
                                    };
                                    for candidate in &candidates {
                                        if selector.eq_ignore_ascii_case("REQUEST_METHOD")
                                            && let Some(trace) = rule_outcomes.as_deref_mut()
                                        {
                                            trace.ordinary_target_value(
                                                rule,
                                                b"REQUEST_METHOD",
                                                candidate,
                                            );
                                        }
                                        let mut substring_offset = None;
                                        // Keep the physical hit snapshot separate from the retained
                                        // rule capture (literal headers can retain the first hit).
                                        let mut header_candidate_captures = None;
                                        let matched = match operator {
                                            MethodOperator::String(
                                                crate::operators::StringOperator::Contains,
                                            ) if argument_substring_eligible
                                                && !multi_match
                                                && !has_target_updates
                                                && !operator_parameter.is_empty() =>
                                            {
                                                substring_offset = candidate
                                                    .windows(operator_parameter.len())
                                                    .position(|window| {
                                                        window == operator_parameter
                                                    });
                                                substring_offset.is_some()
                                            }
                                            MethodOperator::Custom(op) => invoke_custom_operator(
                                                op.as_ref(),
                                                candidate,
                                                operator_parameter,
                                                observer,
                                                transaction_id,
                                                phase,
                                                rule.id,
                                                selector.as_bytes(),
                                            )?,
                                            MethodOperator::UnconditionalMatch => {
                                                crate::operators::unconditional_match()
                                            }
                                            MethodOperator::NoMatch => crate::operators::no_match(),
                                            MethodOperator::GeoLookup => {
                                                state.lookup_geo(candidate)?
                                            }
                                            MethodOperator::String(op) => {
                                                op.evaluate(candidate, operator_parameter)
                                            }
                                            MethodOperator::Numeric(op) => {
                                                op.evaluate(candidate, operator_parameter)
                                            }
                                            MethodOperator::Phrase(matcher) => {
                                                matcher.is_match(candidate)
                                            }
                                            MethodOperator::ValidateByteRange(range) => {
                                                range.matches(candidate)
                                            }
                                            MethodOperator::ValidateUrlEncoding => {
                                                crate::validation::invalid_url_encoding(candidate)
                                            }
                                            MethodOperator::ValidateUtf8Encoding => {
                                                crate::validation::invalid_utf8_encoding(candidate)
                                            }
                                            MethodOperator::IpMatch(matcher) => {
                                                matcher.evaluate(candidate)
                                            }
                                            MethodOperator::DetectSqli => {
                                                crate::detector::detect_sqli(candidate)?
                                            }
                                            MethodOperator::DetectXss => {
                                                crate::detector::detect_xss(candidate)?
                                            }
                                            MethodOperator::Regex { regex, .. } => {
                                                let found = match_regex_operand(
                                                    operator,
                                                    regex,
                                                    parameter.as_bytes(),
                                                    operator_parameter,
                                                    candidate,
                                                    &mut *state,
                                                    member_capture,
                                                )?;
                                                let matched = found.is_some();
                                                if member_capture && header_projection.is_some() {
                                                    header_candidate_captures = found.clone();
                                                }
                                                if member_capture
                                                    && matched
                                                    && (ordinary_query_effects
                                                        || has_tx_target_updates
                                                        || updated_argument_count
                                                        || ordinary_bare_query_capture
                                                        || standalone_argument_name_pattern
                                                        || argument_value_pattern_effects
                                                        || standalone_form_values
                                                        || standalone_combined_values
                                                        || literal_combined_values
                                                        || chain_member
                                                        || captures.is_none()
                                                        || header_projection.is_some_and(
                                                            |header| {
                                                                !header.keyed || header.pattern
                                                            },
                                                        )
                                                        || standalone_uri_rounds
                                                        || multi_match)
                                                {
                                                    captures = found;
                                                    capture_subject = Some(candidate.to_vec());
                                                }
                                                matched
                                            }
                                        };
                                        let effective_match =
                                            if matches!(operator, MethodOperator::Phrase(_)) {
                                                matched
                                            } else {
                                                crate::operators::negate(matched, *negated)
                                            };
                                        if !is_chain
                                            && !multi_match
                                            && !has_target_updates
                                            && custom_resolved.is_none()
                                            && selectors.len() == 1
                                            && selectors[0].eq_ignore_ascii_case("REQUEST_METHOD")
                                            && matches!(
                                                operator,
                                                MethodOperator::String(
                                                    crate::operators::StringOperator::Streq
                                                )
                                            )
                                            && let Some(observer) = observer
                                        {
                                            let event = crate::MethodStreqObservation {
                                                transaction_id,
                                                phase,
                                                rule_id: rule.id,
                                                input: request.method(),
                                                candidate,
                                                operand: operator_parameter,
                                                matched,
                                                effective_match,
                                            };
                                            let _ = std::panic::catch_unwind(
                                                std::panic::AssertUnwindSafe(|| {
                                                    observer.on_method_streq(event)
                                                }),
                                            );
                                        }
                                        // Preserve identity for the selected candidate. The
                                        // ordinary unkeyed REQUEST_HEADERS selector gets its
                                        // field name from the real request candidate; other
                                        // built-in families retain their existing projection.
                                        let mut matched_name = match value.key {
                                            None if updated_argument_count && selector.starts_with('&') => {
                                                let plain = &selector[1..];
                                                plain.split_once(':').and_then(|(family, name)| {
                                                    (name.starts_with('/') && name.ends_with('/')).then(|| format!("{}:regex({})", family.to_ascii_uppercase(), &name[1..name.len()-1]).into_bytes())
                                                }).unwrap_or_else(|| plain.as_bytes().to_vec())
                                            }
                                            Some(key) if updated_argument_values => {
                                                let family = selector.split_once(':').map_or(selector.as_str(), |(family, _)| family);
                                                [family.as_bytes(), b":", key].concat()
                                            }
                                            _ if geo_selector.and_then(|g| g.count_identity()).is_some() => geo_selector.and_then(|g| g.count_identity()).unwrap_or_default().to_vec(),
                                            Some(key) if selector.eq_ignore_ascii_case("GEO") || selector.get(..4).is_some_and(|family| family.eq_ignore_ascii_case("GEO:")) => {
                                                [b"GEO:", key].concat()
                                            }
                                            Some(_)
                                                if selector.get(..9).is_some_and(|family| {
                                                    family.eq_ignore_ascii_case("RESOURCE:")
                                                }) =>
                                            {
                                                format!(
                                                    "RESOURCE:{}::::{}",
                                                    resource_collection_key
                                                        .as_deref()
                                                        .unwrap_or(""),
                                                    &selector[9..]
                                                )
                                                .into_bytes()
                                            }
                                            Some(key)
                                                if phase == 1
                                                    && !chain_member
                                                    && !is_chain
                                                    && !multi_match
                                                    && !has_target_updates
                                                    && !*negated
                                                    && custom_resolved.is_none()
                                                    && request.form_arguments().is_none()
                                                    && selectors.len() == 1
                                                    && matches!(
                                                        operator,
                                                        MethodOperator::String(
                                                            crate::operators::StringOperator::Contains
                                                        )
                                                    )
                                                    && selector.split_once(':').is_some_and(
                                                        |(family, member)| {
                                                            family.eq_ignore_ascii_case("ARGS")
                                                                && !member.is_empty()
                                                                && !member.starts_with('/')
                                                                && !member.ends_with('/')
                                                        },
                                                    ) =>
                                            {
                                                // Literal lookup is case-insensitive, but identity
                                                // belongs to this physical query occurrence.
                                                // Use its borrowed key, never a value-based search:
                                                // equal-valued mixed-case fields remain distinct.
                                                [b"ARGS:".as_slice(), key].concat()
                                            }
                                            Some(key)
                                                if phase == 1
                                                    && !chain_member
                                                    && !multi_match
                                                    && !*negated
                                                    && !has_target_updates
                                                    && selectors.len() == 1
                                                    && selector.split_once(':').is_some_and(
                                                        |(family, selected_key)| {
                                                            family.eq_ignore_ascii_case("ARGS_GET")
                                                                && !selected_key.is_empty()
                                                                && !selected_key.starts_with('/')
                                                                && !selected_key.ends_with('/')
                                                        },
                                                    ) =>
                                            {
                                                let family = selector
                                                    .split_once(':')
                                                    .map_or(selector.as_str(), |(family, _)| {
                                                        family
                                                    });
                                                [family.as_bytes(), b":", key].concat()
                                            }
                                            Some(key) if standalone_combined_values || literal_combined_values => {
                                                [b"ARGS:", key].concat()
                                            }
                                            Some(key)
                                                if standalone_argument_value_pattern
                                                    || (standalone_form_values && selector.contains(':'))
                                                    // Appended selectors retain physical identity too;
                                                    // preserve the declared collection family.
                                                    || (!is_chain && !multi_match && !*negated
                                                        && !updated_target_indices.is_empty()
                                                        && !updated_target_indices.contains(&selector_index)
                                                        && selector.split_once(':').is_some_and(|(family, key)|
                                                            family.eq_ignore_ascii_case("ARGS_GET")
                                                                && key.len() >= 2 && key.starts_with('/') && key.ends_with('/')))
                                                    || (updated_argument_value_pattern
                                                        && selector.split_once(':').is_some_and(|(_, key)|
                                                            key.len() >= 2 && key.starts_with('/') && key.ends_with('/'))) =>
                                            {
                                                let family = selector
                                                    .split_once(':')
                                                    .map_or(selector.as_str(), |(family, _)| {
                                                        family
                                                    });
                                                [family.as_bytes(), b":", key].concat()
                                            }
                                            Some(key) if custom_resolved.is_some() => {
                                                let mut name = selector.as_bytes().to_vec();
                                                name.push(b':');
                                                name.extend_from_slice(key);
                                                name
                                            }
                                            Some(key)
                                                if !selector.contains(':')
                                                    && selector.eq_ignore_ascii_case(
                                                        "REQUEST_HEADERS",
                                                    ) =>
                                            {
                                                let mut name = selector.as_bytes().to_vec();
                                                name.push(b':');
                                                name.extend_from_slice(key);
                                                name
                                            }
                                            Some(key)
                                                if !selector.contains(':')
                                                    && (selector.eq_ignore_ascii_case(
                                                        "RESPONSE_HEADERS",
                                                    ) || selector.eq_ignore_ascii_case(
                                                        "REQUEST_HEADERS_NAMES",
                                                    ) || selector.eq_ignore_ascii_case(
                                                        "RESPONSE_HEADERS_NAMES",
                                                    )) =>
                                            {
                                                let mut name = selector.as_bytes().to_vec();
                                                name.push(b':');
                                                name.extend_from_slice(key);
                                                name
                                            }
                                            Some(_key)
                                                if selector.split_once(':').is_some_and(
                                                    |(family, _)| {
                                                        family
                                                            .eq_ignore_ascii_case("REQUEST_HEADERS")
                                                            || (family
                                                                .eq_ignore_ascii_case("ARGS_GET")
                                                                && msg_physical_identity_indices
                                                                    .contains(&selector_index))
                                                            || family.eq_ignore_ascii_case(
                                                                "RESPONSE_HEADERS",
                                                            )
                                                            || family.eq_ignore_ascii_case(
                                                                "ARGS_GET_NAMES",
                                                            )
                                                            || family.eq_ignore_ascii_case(
                                                                "REQUEST_HEADERS_NAMES",
                                                            )
                                                            || family.eq_ignore_ascii_case(
                                                                "RESPONSE_HEADERS_NAMES",
                                                            )
                                                    },
                                                ) =>
                                            {
                                                // A keyed header lookup is case-insensitive, but
                                                // MATCHED_VAR_NAME describes the retained physical
                                                // header, not the spelling used in the rule target.
                                                // `selected` carries the original borrowed name.
                                                let actual = selected.as_ref().and_then(|items| {
                                                    items.iter().find(|item| {
                                                        item.position == selector_index
                                                            && item.value == value.bytes.as_ref()
                                                            && item.name.eq_ignore_ascii_case(_key)
                                                    })
                                                });
                                                let mut name = selector
                                                    .split_once(':')
                                                    .map(|(family, _)| family.as_bytes().to_vec())
                                                    .unwrap_or_default();
                                                name.push(b':');
                                                name.extend_from_slice(
                                                    actual.map_or(_key, |item| item.name),
                                                );
                                                name
                                            }
                                            _ if selector.split_once(':').is_some_and(
                                                |(family, _)| {
                                                    family.eq_ignore_ascii_case("ARGS_NAMES")
                                                        || family
                                                            .eq_ignore_ascii_case("ARGS_GET_NAMES")
                                                        || family
                                                            .eq_ignore_ascii_case("ARGS_POST_NAMES")
                                                },
                                            ) =>
                                            {
                                                let family = selector
                                                    .split_once(':')
                                                    .map_or(selector.as_str(), |(family, _)| {
                                                        family
                                                    });
                                                [family.as_bytes(), b":", value.bytes.as_ref()]
                                                    .concat()
                                            }
                                            Some(key)
                                                if !selector.contains(':')
                                                    && (selector.eq_ignore_ascii_case("ARGS_GET")
                                                        || selector.eq_ignore_ascii_case("ARGS_POST")) =>
                                            {
                                                // Ordinary standalone argument collections retain the
                                                // physical key, qualified by its source family.
                                                // Do not derive identity from transformed values or
                                                // change candidate/capture traversal to obtain it.
                                                if (!is_chain || (phase == 1 && selector.eq_ignore_ascii_case("ARGS_GET")))
                                                    && !chain_member
                                                    && !multi_match
                                                    && !*negated
                                                    && !has_target_updates
                                                    && selectors.len() == 1
                                                {
                                                    [if selector.eq_ignore_ascii_case("ARGS_GET") { b"ARGS_GET:".as_slice() } else { b"ARGS_POST:".as_slice() }, key].concat()
                                                } else if selector.eq_ignore_ascii_case("ARGS_POST") {
                                                    selector.as_bytes().to_vec()
                                                } else {
                                                    key.to_vec()
                                                }
                                            }
                                            _ if !selector.contains(':')
                                                && selector.eq_ignore_ascii_case("ARGS_NAMES") =>
                                            {
                                                let mut name = selector.as_bytes().to_vec();
                                                name.push(b':');
                                                // The selected value carries the source field key.
                                                // Do not rediscover identity by comparing its value:
                                                // distinct fields can have equal names/values, and
                                                // transformation rounds need not equal source bytes.
                                                name.extend_from_slice(
                                                    value
                                                        .key
                                                        .as_ref()
                                                        .map_or(value.bytes.as_ref(), |key| *key),
                                                );
                                                name
                                            }
                                            _ if !selector.contains(':')
                                                && (selector
                                                    .eq_ignore_ascii_case("ARGS_GET_NAMES")
                                                    || selector.eq_ignore_ascii_case(
                                                        "ARGS_POST_NAMES",
                                                    )
                                                    || selector.eq_ignore_ascii_case(
                                                        "MULTIPART_NAME",
                                                    )) =>
                                            {
                                                // The value is the argument name, but its identity
                                                // is the source family plus the original field key.
                                                let mut name = selector.as_bytes().to_vec();
                                                name.push(b':');
                                                // `candidate` is the transformed value passed to the
                                                // operator; field identity remains the original
                                                // argument-name bytes (including case).
                                                name.extend_from_slice(value.bytes.as_ref());
                                                name
                                            }
                                            Some(key)
                                                if !selector.contains(':')
                                                    && selector.eq_ignore_ascii_case("ARGS") =>
                                            {
                                                let mut name = selector.as_bytes().to_vec();
                                                name.push(b':');
                                                name.extend_from_slice(key);
                                                name
                                            }
                                            _ if selector
                                                .eq_ignore_ascii_case("&RESPONSE_HEADERS") =>
                                            {
                                                b"RESPONSE_HEADERS".to_vec()
                                            }
                                            _ => selector.as_bytes().to_vec(),
                                        };
                                        if selector.eq_ignore_ascii_case("MODSEC_BUILD") {
                                            matched_name = b"MODSEC_BUILD".to_vec();
                                        }
                                        // Level-nine ordinary diagnostics describe each
                                        // concrete resolved target, not only the narrow
                                        // operator-specific paths below. Keep this before
                                        // the match filter so non-matching ARG candidates
                                        // are observable too; the trace gates before rendering.
                                        if selector
                                            .split_once(':')
                                            .map_or(selector.as_str(), |(family, _)| family)
                                            .to_ascii_uppercase()
                                            .starts_with("ARGS")
                                            && let Some(trace) = rule_outcomes.as_deref_mut()
                                        {
                                            trace.ordinary_target_value(
                                                rule,
                                                &matched_name,
                                                &value.bytes,
                                            );
                                        }
                                        if effective_match
                                            && let Some(reference_ranks) = &reference_ranks
                                            && let Some(match_offset) = substring_offset
                                            && let Some(origin) =
                                                request.query_value_origin(&value.bytes)
                                        {
                                            argument_substring_matches.push((
                                                reference_ranks[value_index],
                                                crate::ArgumentSubstringMatch {
                                                    matched_name: matched_name.clone(),
                                                    subject: candidate.clone(),
                                                    match_offset,
                                                    match_length: operator_parameter.len(),
                                                    variable_offset: origin.offset,
                                                    variable_length: origin.length,
                                                    transformations: if transformations.is_empty() {
                                                        Vec::new()
                                                    } else {
                                                        vec!["t:lowercase".to_owned()]
                                                    },
                                                },
                                            ));
                                        }
                                        // For a bare header collection, the native
                                        // evaluator retains the final matching value
                                        // in its singular match context. This is
                                        // independent of the order used when applying
                                        // collection effects below.
                                        let unkeyed_header_collection = !selector.contains(':')
                                            && (selector.eq_ignore_ascii_case("REQUEST_HEADERS")
                                                || selector
                                                    .eq_ignore_ascii_case("RESPONSE_HEADERS")
                                                || selector
                                                    .eq_ignore_ascii_case("REQUEST_HEADERS_NAMES")
                                                || selector.eq_ignore_ascii_case(
                                                    "RESPONSE_HEADERS_NAMES",
                                                ));
                                        // A single request name-pattern selector uses the
                                        // collection's final matching context, not literal lookup.
                                        let single_request_name_pattern = selectors.len() == 1
                                            && !chain_member
                                            && !rule.chain
                                            && !multi_match
                                            && !*negated
                                            && selector.split_once(':').is_some_and(
                                                |(family, key)| {
                                                    (family.eq_ignore_ascii_case("REQUEST_HEADERS")
                                                        || family.eq_ignore_ascii_case(
                                                            "REQUEST_HEADERS_NAMES",
                                                        ))
                                                        && key.len() >= 2
                                                        && key.starts_with('/')
                                                        && key.ends_with('/')
                                                },
                                            );
                                        let ordinary_keyed_request_value = selector
                                            .split_once(':')
                                            .is_some_and(|(family, key)| {
                                                family.eq_ignore_ascii_case("REQUEST_HEADERS")
                                                    && !key.is_empty()
                                            });
                                        let bare_argument_name_collection = !selector.contains(':')
                                            && (selector.eq_ignore_ascii_case("ARGS_GET_NAMES")
                                                || selector
                                                    .eq_ignore_ascii_case("ARGS_POST_NAMES"));
                                        if effective_match
                                            && (selectors.iter().any(|target| {
                                                target.eq_ignore_ascii_case("&RESPONSE_HEADERS")
                                            }) || geo_selector.is_some()
                                                || matched_context.is_none()
                                                || (ordinary_keyed_request_value
                                                    && keyed_request_context_selector.is_none_or(
                                                        |prior| selector_index > prior,
                                                    ))
                                                || selector.eq_ignore_ascii_case("ARGS_GET")
                                                || selector.split_once(':').is_some_and(
                                                    |(family, key)| {
                                                        family
                                                            .eq_ignore_ascii_case("ARGS_GET_NAMES")
                                                            && key.starts_with('/')
                                                            && key.ends_with('/')
                                                    },
                                                )
                                                || (selector.eq_ignore_ascii_case("ARGS_NAMES")
                                                    && !chain_member)
                                                || (bare_argument_name_collection && !chain_member)
                                                || (unkeyed_header_collection && !chain_member)
                                                || single_request_name_pattern
                                                || standalone_argument_value_pattern)
                                        {
                                            matched_context =
                                                Some((candidate.to_vec(), matched_name.clone()));
                                            if ordinary_keyed_request_value {
                                                keyed_request_context_selector =
                                                    Some(selector_index);
                                            }
                                        }
                                        if effective_match {
                                            // A query pattern retains its final physical hit even
                                            // when the appended TX value is absent or misses.
                                            if has_tx_target_updates
                                                && !updated_target_indices.contains(&selector_index)
                                                && selector.split_once(':').is_some_and(
                                                    |(_, key)| {
                                                        key.starts_with('/') && key.ends_with('/')
                                                    },
                                                )
                                            {
                                                matched_context = Some((
                                                    candidate.to_vec(),
                                                    matched_name.clone(),
                                                ));
                                            }
                                            if !*negated
                                                && updated_target_indices.contains(&selector_index)
                                            {
                                                updated_target_context = Some((
                                                    candidate.to_vec(),
                                                    matched_name.clone(),
                                                ));
                                            }
                                            if !updated_target_indices.is_empty()
                                                && !updated_target_indices.contains(&selector_index)
                                            {
                                                original_target_contexts.push((
                                                    candidate.to_vec(),
                                                    matched_name.clone(),
                                                ));
                                            }
                                            if query_candidate_effects {
                                                query_effects.push((
                                                    candidate.to_vec(),
                                                    matched_name.clone(),
                                                    captures.clone(),
                                                    capture_subject.clone(),
                                                ));
                                            }
                                            leaf_matched_contexts
                                                .push((candidate.to_vec(), matched_name));
                                            leaf_query_captures.push(
                                                if header_projection.is_some() {
                                                    (
                                                        header_candidate_captures,
                                                        Some(candidate.to_vec()),
                                                    )
                                                } else {
                                                    (captures.clone(), capture_subject.clone())
                                                },
                                            );
                                        }
                                        // ModSecurity applies regex negation to each candidate
                                        // before reducing a collection with OR.
                                        if !matches!(operator, MethodOperator::Phrase(_)) {
                                            any |= crate::operators::negate(matched, *negated);
                                        } else {
                                            any |= matched;
                                        }
                                    }
                                }
                            }
                            if updated_argument_values {
                                let contexts = &leaf_matched_contexts[selector_context_start..];
                                let literal = selector.split_once(':').is_some_and(|(_, key)| {
                                    !key.starts_with('/') || !key.ends_with('/')
                                });
                                let indices: Vec<_> = if literal {
                                    (0..contexts.len()).rev().collect()
                                } else {
                                    bare_name_context_indices(contexts)
                                };
                                if let Some(index) = indices.last() {
                                    let context = contexts[*index].clone();
                                    matched_context = Some(context.clone());
                                    if updated_target_indices.contains(&selector_index) {
                                        updated_target_context = Some(context);
                                    }
                                }
                                updated_argument_context_indices.extend(
                                    indices
                                        .into_iter()
                                        .map(|index| selector_context_start + index),
                                );
                            }
                            if let Some(planning_state) = selector_state.as_mut() {
                                let mut contexts: Vec<_> = leaf_matched_contexts
                                    [selector_context_start..]
                                    .iter()
                                    .enumerate()
                                    .map(|(index, context)| {
                                        (selector_context_start + index, context)
                                    })
                                    .collect();
                                let pattern = selector.split_once(':').is_some_and(|(_, key)| {
                                    key.starts_with('/') && key.ends_with('/')
                                });
                                if !updated_target_indices.contains(&selector_index) {
                                    if pattern {
                                        contexts = bare_name_context_indices(
                                            &leaf_matched_contexts[selector_context_start..],
                                        )
                                        .into_iter()
                                        .map(|index| {
                                            let index = selector_context_start + index;
                                            (index, &leaf_matched_contexts[index])
                                        })
                                        .collect();
                                        if let Some((_, context)) = contexts.last() {
                                            matched_context = Some((*context).clone());
                                        }
                                    } else {
                                        contexts.reverse();
                                    }
                                }
                                if !updated_target_indices.contains(&selector_index) {
                                    selector_original_contexts.extend(
                                        contexts.iter().map(|(_, context)| (*context).clone()),
                                    );
                                }
                                let plural = plural_metadata_match(&selector_original_contexts)
                                    .or_else(|| {
                                        contexts.first().map(|(_, context)| (*context).clone())
                                    });
                                planning_state.set_plural_matched(plural.clone());
                                for (index, (value, name)) in contexts {
                                    tx_selector_effect_order.push(index);
                                    tx_selector_plural_contexts.push((index, plural.clone()));
                                    if rule
                                        .actions
                                        .iter()
                                        .any(|action| matches!(action, RuleAction::Capture))
                                        && let Some((Some(ranges), Some(subject))) =
                                            leaf_query_captures.get(index)
                                    {
                                        for (index, range) in ranges.iter().enumerate() {
                                            if let Some(range) = range {
                                                planning_state.set_bytes(
                                                    &index.to_string(),
                                                    subject[range.clone()].to_vec(),
                                                )?;
                                            }
                                        }
                                    }
                                    planning_state.set_matched(value.clone(), name.clone());
                                    // ModSecurity 3.0.17 evaluates all setvar actions in
                                    // its independent-action pass before runtime actions
                                    // such as setenv, irrespective of their textual order.
                                    // Keep selector planning aligned with that observable
                                    // macro-expansion order.
                                    for action in rule
                                        .actions
                                        .iter()
                                        .filter(|action| {
                                            matches!(action, RuleAction::SetVar { .. })
                                        })
                                        .chain(rule.actions.iter().filter(|action| {
                                            matches!(action, RuleAction::SetEnv { .. })
                                        }))
                                    {
                                        match action {
                                            RuleAction::SetEnv { expression } => {
                                                planning_state.apply_setenv(
                                                    expression,
                                                    request,
                                                    Some((name.as_slice(), value.as_slice())),
                                                )?;
                                            }
                                            RuleAction::SetVar { expression }
                                                if is_ordinary_tx_setvar(expression) =>
                                            {
                                                planning_state
                                                    .apply_setvar_bytes_with_rule_revision(
                                                        expression,
                                                        Some((value.as_slice(), name.as_slice())),
                                                        Some(request.method()),
                                                        Some(request),
                                                        crate::state::AssignmentMacroContext {
                                                            ordinary_rule: true,
                                                            allow_rule_hyphen: true,
                                                            rule_message: rule
                                                                .message
                                                                .as_deref()
                                                                .map(str::as_bytes),
                                                            rule_logdata: rule
                                                                .logdata
                                                                .as_deref()
                                                                .map(str::as_bytes),
                                                            rule_revision: rule
                                                                .revision
                                                                .as_deref()
                                                                .map(str::as_bytes),
                                                            rule_id: Some(rule.id),
                                                            rule_severity: rule.severity.as_ref(),
                                                            duration_start: Some(process_cpu_start),
                                                        },
                                                    )?;
                                            }
                                            _ => {}
                                        }
                                    }
                                }
                            }
                        }
                        // The measured native order is a TX-candidate effect, not
                        // operator traversal, retained singular match metadata, or
                        // host readback. Reverse effective contexts at this common
                        // aggregation point so compiled and fallback resolution
                        // share one projection without double-reversing readback.
                        if has_tx_target_updates {
                            original_target_contexts = selector_original_contexts;
                        }
                        if !updated_target_indices.is_empty()
                            && !has_tx_target_updates
                            && !updated_argument_value_pattern
                            && same_keyed_query_contexts(&original_target_contexts)
                            && !chain_member
                            && !multi_match
                        {
                            original_target_contexts.reverse();
                        }
                        if let Some(header) = header_projection
                            && header.pattern
                        {
                            // Candidate effects and the final capture follow the dictionary
                            // projection. Keep range/subject and physical name/value paired.
                            if let Some(index) = (if header.request_names {
                                request_header_name_pattern_indices(&leaf_matched_contexts, request)
                            } else if header.response {
                                header_pattern_indices(
                                    &leaf_matched_contexts,
                                    request.response_headers().unwrap_or_default(),
                                )
                            } else {
                                native_order_indices(&leaf_matched_contexts)
                            })
                            .last()
                            .copied()
                            {
                                matched_context = leaf_matched_contexts.get(index).cloned();
                                if let Some((ranges, subject)) = leaf_query_captures.get(index) {
                                    captures = ranges.clone();
                                    capture_subject = subject.clone();
                                }
                            }
                        }
                        // A concrete matched name is source identity, not proof
                        // that the declared selector was keyed. Bare query hits
                        // keep their existing occurrence order even for one key.
                        let ordinary_keyed_query = !(selectors.len() == 1
                            && (selectors[0].eq_ignore_ascii_case("ARGS_GET")
                                || selectors[0].eq_ignore_ascii_case("ARGS_POST")))
                            && same_keyed_query_contexts(&leaf_matched_contexts);
                        let ordinary_name_pattern = matches!(condition,
                        RuleCondition::RequestVariables { selectors, .. }
                        if selectors.len() == 1 && selectors[0].split_once(':').is_some_and(
                            |(family, key)| family.eq_ignore_ascii_case("ARGS_GET_NAMES")
                                && key.starts_with('/') && key.ends_with('/')));
                        if ordinary_keyed_query
                            && !updated_argument_values
                            && !has_tx_target_updates
                            && !chain_member
                            && !multi_match
                            && !ordinary_name_pattern
                            && !argument_value_pattern_effects
                            && !standalone_form_values
                        {
                            leaf_matched_contexts.reverse();
                            leaf_query_captures.reverse();
                        } else if ordinary_query_effects
                            && matches!(condition, RuleCondition::RequestVariables { selectors, .. }
                                if selectors.len() >= 2
                                    && selectors.iter().any(|selector| selector.eq_ignore_ascii_case("REQUEST_METHOD")))
                        {
                            // Mixed selector effects retain selector declaration
                            // order, while each keyed query selector contributes
                            // its native reverse traversal order. Keep captures
                            // paired with the same physical query occurrence.
                            let mut reversed_names = Vec::<Vec<u8>>::new();
                            for (_, name) in leaf_matched_contexts.clone() {
                                if reversed_names.contains(&name)
                                    || !name.split(|byte| *byte == b':').next().is_some_and(
                                        |family| {
                                            family.eq_ignore_ascii_case(b"ARGS_GET")
                                                || family.eq_ignore_ascii_case(b"ARGS_POST")
                                                || family.eq_ignore_ascii_case(b"ARGS_GET_NAMES")
                                        },
                                    )
                                {
                                    continue;
                                }
                                reversed_names.push(name.clone());
                                let query_indices = leaf_matched_contexts
                                    .iter()
                                    .enumerate()
                                    .filter_map(|(index, (_, candidate_name))| {
                                        (candidate_name == &name).then_some(index)
                                    })
                                    .collect::<Vec<_>>();
                                for pair in 0..query_indices.len() / 2 {
                                    let left = query_indices[pair];
                                    let right = query_indices[query_indices.len() - 1 - pair];
                                    leaf_matched_contexts.swap(left, right);
                                    leaf_query_captures.swap(left, right);
                                }
                            }
                        }
                        let yes = if matches!(operator, MethodOperator::Phrase(_)) {
                            crate::operators::negate(any, *negated)
                        } else if matches!(
                            operator,
                            MethodOperator::UnconditionalMatch
                                | MethodOperator::NoMatch
                                | MethodOperator::GeoLookup
                        ) && !has_candidate
                        {
                            false
                        } else {
                            any
                        };
                        if !chain_member
                            && !multi_match
                            && selectors.len() == 1
                            && (standalone_form_values
                                || standalone_combined_values
                                || selectors.iter().any(|selector| {
                                    matches!(
                                        selector.to_ascii_uppercase().as_str(),
                                        "ARGS_NAMES"
                                            | "ARGS_GET_NAMES"
                                            | "ARGS_POST_NAMES"
                                            | "MULTIPART_NAME"
                                    ) || selector.split_once(':').is_some_and(|(family, key)| {
                                        (family.eq_ignore_ascii_case("ARGS_NAMES")
                                            || family.eq_ignore_ascii_case("ARGS_POST_NAMES"))
                                            && key.starts_with('/')
                                            && key.ends_with('/')
                                    })
                                }))
                        {
                            // Bare name collections and combined/form name patterns
                            // share the native dictionary-group projection.
                            // Derive that order only for singular
                            // match-context selection. Keep the physical
                            // occurrence vector in traversal order: it is also
                            // the provenance for MATCHED_VARS(_NAMES) and plural
                            // metadata projection below.
                            let indices = if is_chain {
                                bare_name_context_indices(&leaf_matched_contexts)
                            } else {
                                argument_context_indices(
                                    &leaf_matched_contexts,
                                    request,
                                    &selectors[0],
                                )
                            };
                            if let Some(index) = indices.last().copied() {
                                matched_context = Some(leaf_matched_contexts[index].clone());
                                if (standalone_argument_name_pattern
                                    || standalone_form_values
                                    || standalone_combined_values)
                                    && let Some((ranges, subject)) = leaf_query_captures.get(index)
                                {
                                    captures = ranges.clone();
                                    capture_subject = subject.clone();
                                }
                            }
                        }
                        if standalone_argument_value_pattern
                            && let Some(index) = bare_name_context_indices(&leaf_matched_contexts)
                                .last()
                                .copied()
                        {
                            matched_context = Some(leaf_matched_contexts[index].clone());
                            if let Some((ranges, subject)) = leaf_query_captures.get(index) {
                                captures = ranges.clone();
                                capture_subject = subject.clone();
                            }
                        }
                        if ordinary_bare_query_rule(rule, request, phase)
                            && !has_target_updates
                            && !chain_member
                            && let Some(index) =
                                bare_query_context_indices(&leaf_matched_contexts, request).last()
                        {
                            matched_context = Some(leaf_matched_contexts[*index].clone());
                        }
                        if ordinary_name_pattern && !chain_member && !multi_match {
                            query_effects.reverse();
                        }
                        (yes, if yes { matched_context } else { None })
                    }
                    RuleCondition::TxValue {
                        name,
                        updated_targets,
                        operator,
                        parameter,
                        negated,
                    } => {
                        let reference_text = format!("TX:{name}");
                        let reference = crate::state::TxReference::parse_rule(&reference_text)?;
                        let mut candidate_values = match state.lookup(reference)?.value {
                            crate::state::TxValue::Present(value) => {
                                vec![(value.to_vec(), format!("TX:{name}").into_bytes())]
                            }
                            crate::state::TxValue::Missing => Vec::new(),
                        };
                        if target_removed(&active_target_removals, &reference_text, None) {
                            candidate_values.clear();
                        }
                        let original_candidate_count = candidate_values.len();
                        has_target_updates = !updated_targets.is_empty();
                        for selector in updated_targets {
                            if target_removed(&active_target_removals, selector, None) {
                                continue;
                            }
                            let resolved = selector
                                .split_once(':')
                                .filter(|(family, _)| {
                                    family.eq_ignore_ascii_case("REQUEST_HEADERS")
                                })
                                .map(|(_, name)| -> Result<_, TransactionError> {
                                    Ok(Some(crate::RequestVariables::request_header_projected(
                                        request,
                                        name.as_bytes(),
                                    )))
                                })
                                .unwrap_or_else(|| {
                                    crate::RequestVariables::try_resolve(
                                        request,
                                        selector.as_bytes(),
                                    )
                                    .map_err(TransactionError::VariableResolution)
                                })?;
                            if let Some(values) = resolved {
                                candidate_values.extend(values.into_iter().map(|value| {
                                    let key = value.key.map_or_else(
                                        || selector.as_bytes().to_vec(),
                                        |key| {
                                            let family = selector
                                                .split_once(':')
                                                .map_or("", |(family, _)| family);
                                            [family.as_bytes(), b":", key].concat()
                                        },
                                    );
                                    (value.bytes.into_owned(), key)
                                }));
                            }
                        }
                        candidate_values.retain(|(_, name)| {
                            !target_removed_name(&active_target_removals, name)
                        });
                        let rhs = state.expand_operator_operand_with_request(
                            parameter.as_bytes(),
                            Some(request.method()),
                            request,
                            if matches!(operator, MethodOperator::String(_)) {
                                matched
                                    .as_ref()
                                    .map(|(value, name)| (value.as_slice(), name.as_slice()))
                            } else {
                                None
                            },
                            matches!(operator, MethodOperator::String(_)),
                        )?;
                        if candidate_values.is_empty() {
                            (false, None)
                        } else {
                            // Original scalar and appended named argument targets are
                            // independent subjects; transformations never mutate either.
                            let mut successful_context = None;
                            let mut matched = false;
                            for (candidate_index, (value, target_name)) in
                                candidate_values.iter().enumerate()
                            {
                                if let Some(trace) = rule_outcomes.as_deref_mut() {
                                    trace.ordinary_target_value(rule, target_name, value);
                                }
                                let rounds = if multi_match {
                                    crate::transformations::prepared_transformation_rounds_with_map(
                                    value,
                                    transformations,
                                    unicode_map,
                                )
                                .map_err(
                                    crate::extension::TransformationFailure::into_transaction_error,
                                )?
                                } else {
                                    vec![
                                        apply_rule_transformations(
                                            value,
                                            transformations,
                                            unicode_map,
                                        )?
                                        .into_owned(),
                                    ]
                                };
                                let mut candidate_context = None;
                                for candidate in &rounds {
                                    let subject = candidate.as_slice();
                                    let current = match operator {
                                        MethodOperator::Custom(op) => invoke_custom_operator(
                                            op.as_ref(),
                                            subject,
                                            &rhs,
                                            observer,
                                            transaction_id,
                                            phase,
                                            rule.id,
                                            target_name,
                                        )?,
                                        MethodOperator::UnconditionalMatch => {
                                            crate::operators::unconditional_match()
                                        }
                                        MethodOperator::NoMatch => crate::operators::no_match(),
                                        MethodOperator::GeoLookup => state.lookup_geo(subject)?,
                                        MethodOperator::String(op) => op.evaluate(subject, &rhs),
                                        MethodOperator::Numeric(op) => op.evaluate(subject, &rhs),
                                        MethodOperator::Phrase(matcher) => {
                                            matcher.is_match(subject)
                                        }
                                        MethodOperator::ValidateByteRange(range) => {
                                            range.matches(subject)
                                        }
                                        MethodOperator::ValidateUrlEncoding => {
                                            crate::validation::invalid_url_encoding(subject)
                                        }
                                        MethodOperator::ValidateUtf8Encoding => {
                                            crate::validation::invalid_utf8_encoding(subject)
                                        }
                                        MethodOperator::IpMatch(matcher) => {
                                            matcher.evaluate(subject)
                                        }
                                        MethodOperator::DetectSqli => {
                                            crate::detector::detect_sqli(subject)?
                                        }
                                        MethodOperator::DetectXss => {
                                            crate::detector::detect_xss(subject)?
                                        }
                                        MethodOperator::Regex {
                                            regex,
                                            negated: op_negated,
                                            global: _,
                                        } => {
                                            if !op_negated {
                                                let found = match_regex_operand(
                                                    operator,
                                                    regex,
                                                    parameter.as_bytes(),
                                                    &rhs,
                                                    subject,
                                                    &mut *state,
                                                    member_capture,
                                                )?;
                                                let found_matches = found.is_some();
                                                if member_capture
                                                    && found_matches
                                                    && (chain_member || captures.is_none())
                                                {
                                                    captures = found;
                                                    capture_subject = Some(subject.to_vec());
                                                }
                                                found_matches
                                            } else {
                                                crate::operators::negate(
                                                    match_regex_operand(
                                                        operator,
                                                        regex,
                                                        parameter.as_bytes(),
                                                        &rhs,
                                                        subject,
                                                        &mut *state,
                                                        member_capture,
                                                    )?
                                                    .is_some(),
                                                    *op_negated,
                                                )
                                            }
                                        }
                                    };
                                    if current {
                                        matched = true;
                                        candidate_context =
                                            Some((subject.to_vec(), target_name.clone()));
                                    }
                                }
                                if let Some(context) = candidate_context {
                                    successful_context = Some(context.clone());
                                    if has_target_updates {
                                        if candidate_index < original_candidate_count {
                                            original_target_contexts.push(context.clone());
                                        } else {
                                            updated_target_context = Some(context.clone());
                                        }
                                    }
                                    // Scalar TX rules with named target additions still
                                    // run ordinary TX setvar effects once per successful
                                    // target candidate. Keep each context for the action
                                    // scheduler while retaining `successful_context` as
                                    // the singular match projection.
                                    leaf_matched_contexts.push(context);
                                }
                            }
                            let yes = if matches!(operator, MethodOperator::Regex { .. }) {
                                matched
                            } else {
                                crate::operators::negate(matched, *negated)
                            };
                            (
                                yes,
                                yes.then(|| {
                                    successful_context
                                        .unwrap_or_else(|| candidate_values[0].clone())
                                }),
                            )
                        }
                    }
                    RuleCondition::TxSelected {
                        regex,
                        exclusions,
                        targets,
                        operator,
                        parameter,
                        negated,
                    } => {
                        let rhs = state.expand_operator_operand_with_request(
                            parameter.as_bytes(),
                            Some(request.method()),
                            request,
                            None,
                            matches!(operator, MethodOperator::String(_)),
                        )?;
                        let mut matched = false;
                        let mut has_candidate = false;
                        let mut has_nonmatching_candidate = false;
                        let mut nonmatching_candidates = Vec::new();
                        let mut last_nonmatching_candidate = None;
                        // Snapshot candidates so setvar mutations cannot alter which names this pass visits.
                        // Native whole and pattern-selected TX resolution both
                        // reverse the same collection traversal. Positive selections
                        // must replay actions in that order, not sorted key order.
                        // Leave negated-selector semantics to its separate path.
                        let tx_candidates: Vec<_> = if regex.is_none() || !*negated {
                            state.whole_tx_entries()
                        } else {
                            state.entries().collect()
                        }
                        .into_iter()
                        .map(|(name, value)| (name.as_bytes().to_vec(), value.to_vec(), true))
                        .collect();
                        let mut candidates = Vec::new();
                        // Every positive projection is explicit, including whole TX.
                        // An empty list after exclusions selects nothing, not all TX.
                        {
                            for target in targets {
                                if let crate::TxProjection::Query(selector) = target {
                                    if let Some(values) = crate::RequestVariables::try_resolve(
                                        request,
                                        selector.as_bytes(),
                                    )
                                    .map_err(TransactionError::VariableResolution)?
                                    {
                                        // Native literal query projection visits duplicate values
                                        // in reverse input order, then retains the last success.
                                        candidates.extend(values.into_iter().rev().map(|value| {
                                            (
                                                [b"ARGS_GET:", value.key.unwrap_or_default()]
                                                    .concat(),
                                                value.bytes.into_owned(),
                                                false,
                                            )
                                        }));
                                    }
                                } else {
                                    for (name, value, is_tx) in &tx_candidates {
                                        match target {
                                            crate::TxProjection::Whole => {
                                                candidates.push((
                                                    name.clone(),
                                                    value.clone(),
                                                    *is_tx,
                                                ));
                                            }
                                            crate::TxProjection::Pattern(pattern) => {
                                                if pattern
                                                    .as_ref()
                                                    .map_err(|error| {
                                                        TransactionError::InvalidTxSelector(
                                                            error.clone(),
                                                        )
                                                    })?
                                                    .is_match(name)?
                                                {
                                                    candidates.push((
                                                        name.clone(),
                                                        value.clone(),
                                                        *is_tx,
                                                    ));
                                                }
                                            }
                                            crate::TxProjection::Literal(key) => {
                                                if name.eq_ignore_ascii_case(key.as_bytes()) {
                                                    candidates.push((
                                                        key.as_bytes().to_vec(),
                                                        value.clone(),
                                                        *is_tx,
                                                    ));
                                                }
                                            }
                                            crate::TxProjection::Query(_) => {}
                                        }
                                    }
                                }
                            }
                        }
                        for (name, value, is_tx) in &candidates {
                            let excluded = if *is_tx {
                                exclusions.iter().try_fold(false, |excluded, selector| {
                                    if excluded {
                                        return Ok(true);
                                    }
                                    match selector {
                                        crate::TxExclusion::Literal(key) => {
                                            Ok(key.as_bytes().eq_ignore_ascii_case(name))
                                        }
                                        crate::TxExclusion::Pattern(pattern) => {
                                            let regex = pattern.as_ref().map_err(|error| {
                                                TransactionError::InvalidTxSelector(error.clone())
                                            })?;
                                            regex.is_match(name).map_err(TransactionError::Regex)
                                        }
                                    }
                                })?
                            } else {
                                false
                            };
                            if excluded {
                                continue;
                            }
                            let context_name = if *is_tx {
                                [b"TX:", name.as_slice()].concat()
                            } else {
                                name.clone()
                            };
                            if target_removed_name(&active_target_removals, &context_name) {
                                continue;
                            }
                            let selected = match regex {
                                _ if !*is_tx || !targets.is_empty() => true,
                                None => true,
                                Some(selector) => selector
                                    .as_ref()
                                    .map_err(|pattern| {
                                        TransactionError::InvalidTxSelector(pattern.clone())
                                    })?
                                    .is_match(name)?,
                            };
                            if selected {
                                has_candidate = true;
                                let transformed = apply_rule_transformations(
                                    value,
                                    transformations,
                                    unicode_map,
                                )?;
                                let subject = transformed.as_ref();
                                let mut regex_captures = None;
                                let current = match operator {
                                    MethodOperator::Custom(op) => invoke_custom_operator(
                                        op.as_ref(),
                                        subject,
                                        &rhs,
                                        observer,
                                        transaction_id,
                                        phase,
                                        rule.id,
                                        &context_name,
                                    )?,
                                    MethodOperator::UnconditionalMatch => {
                                        crate::operators::unconditional_match()
                                    }
                                    MethodOperator::NoMatch => crate::operators::no_match(),
                                    MethodOperator::GeoLookup => state.lookup_geo(subject)?,
                                    MethodOperator::String(op) => op.evaluate(subject, &rhs),
                                    MethodOperator::Numeric(op) => op.evaluate(subject, &rhs),
                                    MethodOperator::Phrase(matcher) => matcher.is_match(subject),
                                    MethodOperator::ValidateByteRange(range) => {
                                        range.matches(subject)
                                    }
                                    MethodOperator::ValidateUrlEncoding => {
                                        crate::validation::invalid_url_encoding(subject)
                                    }
                                    MethodOperator::ValidateUtf8Encoding => {
                                        crate::validation::invalid_utf8_encoding(subject)
                                    }
                                    MethodOperator::IpMatch(matcher) => matcher.evaluate(subject),
                                    MethodOperator::DetectSqli => {
                                        crate::detector::detect_sqli(subject)?
                                    }
                                    MethodOperator::DetectXss => {
                                        crate::detector::detect_xss(subject)?
                                    }
                                    MethodOperator::Regex {
                                        regex,
                                        negated: false,
                                        ..
                                    } => {
                                        regex_captures = match_regex_operand(
                                            operator,
                                            regex,
                                            parameter.as_bytes(),
                                            &rhs,
                                            subject,
                                            &mut *state,
                                            member_capture,
                                        )?;
                                        regex_captures.is_some()
                                    }
                                    MethodOperator::Regex {
                                        regex,
                                        negated: true,
                                        ..
                                    } => match_regex_operand(
                                        operator,
                                        regex,
                                        parameter.as_bytes(),
                                        &rhs,
                                        subject,
                                        &mut *state,
                                        member_capture,
                                    )?
                                    .is_some(),
                                };
                                if tx_union_capture_replay && member_capture && current {
                                    // Store owned capture bytes beside each successful projection:
                                    // later assignments can mutate TX, but not this candidate snapshot.
                                    tx_union_captures.push(regex_captures.as_ref().map(|ranges| {
                                        ranges
                                            .iter()
                                            .enumerate()
                                            .filter_map(|(index, range)| {
                                                range.as_ref().map(|range| {
                                                    (
                                                        index.to_string(),
                                                        subject[range.clone()].to_vec(),
                                                    )
                                                })
                                            })
                                            .collect::<Vec<_>>()
                                    }));
                                }
                                if member_capture
                                    && current
                                    && regex_captures.is_some()
                                    && (chain_member
                                        || captures.is_none()
                                        || (!is_chain
                                            && matches!(
                                                &rule.condition,
                                                RuleCondition::TxSelected {
                                                    regex: Some(_),
                                                    negated: false,
                                                    ..
                                                }
                                            )))
                                {
                                    captures = regex_captures;
                                    capture_subject = Some(subject.to_vec());
                                }
                                // Whole collections aggregate the per-value predicate,
                                // including negation. Keep existing regex-selector
                                // behavior separate from the newly admitted target.
                                let current = if regex.is_none() {
                                    crate::operators::negate(current, *negated)
                                } else {
                                    current
                                };
                                matched |= current;
                                has_nonmatching_candidate |= !current;
                                if current {
                                    tx_regex_matches.push((subject.to_vec(), context_name.clone()));
                                } else {
                                    let context = (subject.to_vec(), context_name.clone());
                                    nonmatching_candidates.push(context.clone());
                                    // A successful negated selector still has a concrete
                                    // selected variable to report. Preserve the last
                                    // candidate in iteration order, matching the selected
                                    // collection evaluator's final-candidate context.
                                    last_nonmatching_candidate = Some(context);
                                }
                            }
                        }
                        // Whole-TX collection selection uses its per-candidate
                        // aggregate. Pattern-selected string and regex negation also
                        // needs an actual selected operand: an empty selection is not
                        // a successful negative predicate. Preserve the established
                        // empty-selection handling for other operators.
                        let yes = if regex.is_none() {
                            matched
                        } else if *negated
                            && matches!(
                                operator,
                                MethodOperator::String(_) | MethodOperator::Regex { .. }
                            )
                        {
                            // Pattern-selected TX conditions apply negation to each
                            // selected candidate before aggregating their truth: any
                            // available candidate may satisfy the negated predicate.
                            // An empty selection is not a successful match.
                            has_candidate && has_nonmatching_candidate
                        } else if matches!(
                            operator,
                            MethodOperator::UnconditionalMatch
                                | MethodOperator::NoMatch
                                | MethodOperator::GeoLookup
                        ) && !has_candidate
                        {
                            false
                        } else {
                            crate::operators::negate(matched, *negated)
                        };
                        if regex.is_some()
                            && *negated
                            && yes
                            && matches!(
                                operator,
                                MethodOperator::String(_) | MethodOperator::Regex { .. }
                            )
                        {
                            // Actions and macro expansion consume the candidates
                            // satisfying the negated predicate, not candidates that
                            // satisfied its underlying positive operator.
                            tx_regex_matches = nonmatching_candidates;
                        }
                        (
                            yes,
                            if regex.is_some() && *negated && yes && has_nonmatching_candidate {
                                last_nonmatching_candidate
                            } else {
                                tx_regex_matches.first().cloned()
                            },
                        )
                    }
                    RuleCondition::TxCount {
                        name,
                        operator,
                        parameter,
                        negated,
                        transformations,
                    } => {
                        let reference_text = format!("&TX:{name}");
                        let reference = crate::state::TxReference::parse_rule(&reference_text)?;
                        let count = state.lookup(reference)?.count.to_string();
                        let mut rounds = if multi_match {
                            crate::transformations::prepared_transformation_rounds_with_map(
                                count.as_bytes(),
                                transformations,
                                unicode_map,
                            )
                            .map_err(
                                crate::extension::TransformationFailure::into_transaction_error,
                            )?
                        } else {
                            vec![
                                apply_rule_transformations(
                                    count.as_bytes(),
                                    transformations,
                                    None,
                                )?
                                .into_owned(),
                            ]
                        };
                        // Evaluate the original subject and changed transformation
                        // results; non-adjacent repeats remain separate rounds.
                        if multi_match {
                            rounds.dedup();
                        }
                        let rhs = state.expand_operator_operand_with_request(
                            parameter.as_bytes(),
                            Some(request.method()),
                            request,
                            None,
                            false,
                        )?;
                        let mut matched_result = false;
                        let mut tx_match = None;
                        for transformed in rounds {
                            let context = (transformed, format!("TX:{name}").into_bytes());
                            let current = match operator {
                                MethodOperator::GeoLookup => state.lookup_geo(&context.0)?,
                                MethodOperator::Numeric(op) => op.evaluate(&context.0, &rhs),
                                MethodOperator::String(op) => op.evaluate(&context.0, &rhs),
                                MethodOperator::Regex { regex, .. } => {
                                    let found = match_regex_operand(
                                        operator,
                                        regex,
                                        parameter.as_bytes(),
                                        &rhs,
                                        &context.0,
                                        &mut *state,
                                        member_capture,
                                    )?;
                                    // Native publishes captures when the underlying regex
                                    // succeeds, even if condition negation rejects the rule.
                                    if member_capture && let Some(ranges) = &found {
                                        for (index, range) in ranges.iter().enumerate() {
                                            // Standalone rounds publish at commit time, so
                                            // a later optional group cannot leak backwards.
                                            if !multi_match && let Some(range) = range {
                                                state.set_bytes(
                                                    &index.to_string(),
                                                    context.0[range.clone()].to_vec(),
                                                )?;
                                            }
                                        }
                                        captures = found.clone();
                                        capture_subject = Some(context.0.clone());
                                    }
                                    found.is_some()
                                }
                                _ => false,
                            };
                            matched_result |= current;
                            if current || !multi_match {
                                tx_match = Some(context.clone());
                            }
                            if current && multi_match {
                                leaf_matched_contexts.push(context);
                                leaf_query_captures
                                    .push((captures.clone(), capture_subject.clone()));
                            }
                        }
                        let yes = crate::operators::negate(matched_result, *negated);
                        (yes, tx_match)
                    }
                    RuleCondition::RequestCount {
                        selector,
                        custom_provider,
                        operator,
                        parameter,
                        negated,
                        transformations,
                    } => {
                        let multipart_key = selector.split_once(':').and_then(|(family, key)| {
                            family
                                .eq_ignore_ascii_case("MULTIPART_PART_HEADERS")
                                .then_some(key)
                        });
                        let count = if selector == "IP" || selector.starts_with("IP:") {
                            // Native bare IP selects the empty member in the bound
                            // namespace, not all members. Count presence, including
                            // an empty value, through the expiry-aware store API.
                            let member = selector.strip_prefix("IP:").unwrap_or("");
                            if member.starts_with('/') && member.ends_with('/') && member.len() >= 2
                            {
                                let pattern = &member[1..member.len() - 1];
                                let regex = crate::regex::Regex::new(pattern)
                                    .map_err(TransactionError::Regex)?;
                                collections
                                    .ip_members(ip_collection_key.as_deref().unwrap_or(""))
                                    .map_err(StateError::from)?
                                    .iter()
                                    .try_fold(0usize, |count, name| {
                                        Ok::<_, TransactionError>(
                                            count
                                                + usize::from(
                                                    regex
                                                        .is_match(name.as_bytes())
                                                        .map_err(TransactionError::Regex)?,
                                                ),
                                        )
                                    })?
                            } else {
                                usize::from(
                                    collections
                                        .get(
                                            Collection::Ip,
                                            &crate::collections::ip_storage_key(
                                                ip_collection_key.as_deref().unwrap_or(""),
                                                member,
                                            ),
                                        )
                                        .map_err(StateError::from)?
                                        .is_some(),
                                )
                            }
                        } else if selector.eq_ignore_ascii_case("RULE:msg") {
                            usize::from(rule.message.is_some())
                        } else if selector.eq_ignore_ascii_case("RULE:rev") {
                            usize::from(rule.revision.is_some())
                        } else if selector.eq_ignore_ascii_case("RULE:severity") {
                            usize::from(rule.severity.is_some())
                        } else if is_rule_logdata_selector(selector) {
                            usize::from(rule.logdata.is_some())
                        } else if selector
                            .get(..9)
                            .is_some_and(|family| family.eq_ignore_ascii_case("RESOURCE:"))
                        {
                            // RESOURCE count selectors address one literal member in
                            // the transaction's currently bound bucket. Count its
                            // presence, not the number or length of its value bytes.
                            let member = &selector[9..];
                            if member.is_empty()
                                || !member
                                    .bytes()
                                    .all(|b| b.is_ascii_alphanumeric() || b == b'_')
                            {
                                return Err(TransactionError::InvalidTxSelector(format!(
                                    "invalid RESOURCE selector: {selector}"
                                )));
                            }
                            let present = match resource_collection_key.as_deref() {
                                Some("") => {
                                    resources
                                        .get_resource("", member)
                                        .map_err(StateError::from)?
                                        .is_some()
                                        || collections
                                            .get_unbound_resource(member)
                                            .map_err(StateError::from)?
                                            .is_some()
                                }
                                Some(key) => resources
                                    .get_resource(key, member)
                                    .map_err(StateError::from)?
                                    .is_some(),
                                None => collections
                                    .get_unbound_resource(member)
                                    .map_err(StateError::from)?
                                    .is_some(),
                            };
                            usize::from(present)
                        } else if selector
                            .get(..6)
                            .is_some_and(|family| family.eq_ignore_ascii_case("GLOBAL"))
                            && selector
                                .as_bytes()
                                .get(6)
                                .is_some_and(|separator| *separator == b':' || *separator == b'.')
                        {
                            let name = selector
                                .split_once(':')
                                .or_else(|| selector.split_once('.'))
                                .map_or("", |(_, name)| name);
                            usize::from(
                                global_binding
                                    .get_for(
                                        global_collection_key.as_deref().unwrap_or(""),
                                        &name.to_ascii_lowercase(),
                                    )
                                    .map_err(StateError::from)?
                                    .is_some(),
                            )
                        } else if selector.split_once(':').is_some_and(|(family, name)| {
                            (family.eq_ignore_ascii_case("ARGS")
                                || family.eq_ignore_ascii_case("ARGS_GET")
                                || family.eq_ignore_ascii_case("ARGS_POST")
                                || family.eq_ignore_ascii_case("ARGS_GET_NAMES")
                                || family.eq_ignore_ascii_case("ARGS_NAMES")
                                || family.eq_ignore_ascii_case("ARGS_POST_NAMES")
                                || family.eq_ignore_ascii_case("REQUEST_HEADERS")
                                || family.eq_ignore_ascii_case("REQUEST_HEADERS_NAMES"))
                                && name.starts_with('/')
                                && name.ends_with('/')
                        }) {
                            // Keep count selectors aligned with ordinary target selection,
                            // preserving duplicates and the supported positive pattern syntax.
                            crate::target_list::Compiled::new(selector)
                                .and_then(|targets| {
                                    targets.select(request).map(|values| values.len())
                                })
                                .map_err(|error| match error {
                                    crate::target_list::SelectionError::Regex(error) => {
                                        TransactionError::Regex(error)
                                    }
                                    _ => TransactionError::InvalidTxSelector(error.to_string()),
                                })?
                        } else if let Some(provider) = custom_provider {
                            provider
                                .try_resolve_borrowed_values_with_context(
                                    selector.as_bytes(),
                                    request,
                                    extension_context,
                                )
                                .map_err(|error| {
                                    observe_variable_failure(
                                        error,
                                        observer,
                                        transaction_id,
                                        phase,
                                        member_actions.map_or(rule.id, |(_, id, _)| id),
                                        selector.as_bytes(),
                                    )
                                })?
                                .map_or(0, |values| values.len())
                        } else if selector.split_once(':').is_some_and(|(family, name)| {
                            (family.eq_ignore_ascii_case("RESPONSE_HEADERS_NAMES")
                                || family.eq_ignore_ascii_case("RESPONSE_HEADERS"))
                                && name.starts_with('/')
                                && name.ends_with('/')
                        }) {
                            // Collection-count targets are normally resolved as a
                            // variable family and counted directly. A regex-keyed
                            // response-name target instead counts the candidates
                            // selected by the same compiled target-list machinery
                            // used for ordinary rule evaluation. Keep this scoped
                            // to that supported selector form; literal keys and
                            // other collection counts retain their prior path.
                            // ModSecurity applies caseless matching to header names by
                            // default. A pattern may still override that default with
                            // an inline PCRE option such as (?-i).
                            let (family, name) = selector.split_once(':').unwrap_or(("", ""));
                            let normalized = if family
                                .eq_ignore_ascii_case("RESPONSE_HEADERS_NAMES")
                                || family.eq_ignore_ascii_case("RESPONSE_HEADERS")
                                    && name.starts_with('/')
                                    && name.ends_with('/')
                            {
                                format!("{family}:/(?i){}", &name[1..])
                            } else {
                                selector.to_owned()
                            };
                            crate::target_list::Compiled::new(&normalized)
                                .and_then(|targets| {
                                    targets.select(request).map(|values| values.len())
                                })
                                .map_err(|error| match error {
                                    crate::target_list::SelectionError::Regex(error) => {
                                        TransactionError::Regex(error)
                                    }
                                    _ => TransactionError::InvalidTxSelector(error.to_string()),
                                })?
                        } else {
                            multipart_key
                                .and_then(|key| {
                                    crate::RequestVariables::multipart_part_header_count(
                                        request,
                                        key.as_bytes(),
                                    )
                                })
                                .unwrap_or_else(|| {
                                    crate::RequestVariables::resolve_with_web_app_id(
                                        request,
                                        selector.as_bytes(),
                                        crate::variables::RequestVariableContext {
                                            processor: request_body_processor,
                                            pcre_error: state.pcre_error(),
                                            pcre_limits_exceeded: state.pcre_limits_exceeded(),
                                            inbound_data_error: state.inbound_data_error(),
                                            outbound_data_error: state.outbound_data_error(),
                                            request_body_error: state.request_body_error(),
                                            urlencoded_error: state.urlencoded_error(),
                                            request_body_processor_error: state
                                                .request_body_processor_error(),
                                            request_body_error_message,
                                            request_body_processor_error_message,
                                            web_app_id,
                                        },
                                    )
                                    .map_or(0, |values| values.len())
                                })
                        };
                        // Native count variables expose a regex-specific name in
                        // MATCHED_VAR_NAME, rather than the slash-delimited rule
                        // spelling. Keep this metadata projection distinct from
                        // the selector used above to resolve/count members.
                        let matched_name = selector
                            .split_once(':')
                            .and_then(|(family, name)| {
                                ((family.eq_ignore_ascii_case("ARGS")
                                    || family.eq_ignore_ascii_case("ARGS_GET")
                                    || family.eq_ignore_ascii_case("ARGS_POST")
                                    || family.eq_ignore_ascii_case("ARGS_GET_NAMES")
                                    || family.eq_ignore_ascii_case("REQUEST_HEADERS")
                                    || family.eq_ignore_ascii_case("REQUEST_HEADERS_NAMES")
                                    || family.eq_ignore_ascii_case("RESPONSE_HEADERS")
                                    || family.eq_ignore_ascii_case("RESPONSE_HEADERS_NAMES"))
                                    && name.starts_with('/')
                                    && name.ends_with('/'))
                                .then(|| {
                                    format!(
                                        "{}:regex({})",
                                        family.to_ascii_uppercase(),
                                        &name[1..name.len() - 1]
                                    )
                                })
                            })
                            .unwrap_or_else(|| selector.to_owned());
                        let bytes = count.to_string().into_bytes();
                        let mut rounds = if multi_match {
                            crate::transformations::prepared_transformation_rounds_with_map(
                                &bytes,
                                transformations,
                                unicode_map,
                            )
                            .map_err(
                                crate::extension::TransformationFailure::into_transaction_error,
                            )?
                        } else {
                            vec![
                                apply_rule_transformations(&bytes, transformations, None)?
                                    .into_owned(),
                            ]
                        };
                        if multi_match && !chain_member {
                            use crate::transformations::PreparedTransformation::BuiltIn;
                            // t:none discards preceding transformations. Native
                            // length reports an applied transformation even when
                            // its decimal output equals its input (e.g. "1").
                            // Byte-preserving case/trim transforms do not do so.
                            let start = transformations
                                .iter()
                                .rposition(|item| {
                                    matches!(item, BuiltIn(crate::Transformation::None))
                                })
                                .map_or(0, |index| index + 1);
                            let mut previous = bytes.as_slice();
                            let mut applied = Vec::with_capacity(rounds.len());
                            applied.push(bytes.clone());
                            for (subject, transformation) in
                                rounds.iter().skip(1).zip(&transformations[start..])
                            {
                                if subject != previous
                                    || matches!(
                                        transformation,
                                        BuiltIn(crate::Transformation::Length)
                                    )
                                {
                                    applied.push(subject.clone());
                                }
                                previous = subject;
                            }
                            rounds = applied;
                        }
                        let rhs = state.expand_operator_operand_with_request(
                            parameter.as_bytes(),
                            Some(request.method()),
                            request,
                            None,
                            false,
                        )?;
                        let mut matched = false;
                        for transformed in &rounds {
                            let current = match operator {
                                MethodOperator::Custom(operator) => invoke_custom_operator(
                                    operator.as_ref(),
                                    transformed,
                                    &rhs,
                                    observer,
                                    transaction_id,
                                    phase,
                                    rule.id,
                                    selector.as_bytes(),
                                )?,
                                MethodOperator::UnconditionalMatch => {
                                    crate::operators::unconditional_match()
                                }
                                MethodOperator::GeoLookup => state.lookup_geo(transformed)?,
                                MethodOperator::Numeric(operator) => {
                                    operator.evaluate(transformed, &rhs)
                                }
                                MethodOperator::String(operator) => {
                                    operator.evaluate(transformed, &rhs)
                                }
                                MethodOperator::Regex { regex, .. } => {
                                    let found = match_regex_operand(
                                        operator,
                                        regex,
                                        parameter.as_bytes(),
                                        &rhs,
                                        transformed,
                                        &mut *state,
                                        member_capture,
                                    )?;
                                    let current = found.is_some();
                                    if member_capture && current {
                                        captures = found;
                                        capture_subject = Some(transformed.clone());
                                    }
                                    current
                                }
                                _ => false,
                            };
                            // Standalone count rounds are individual operator
                            // applications. Negation and capture ownership belong
                            // to each round, before successful actions are replayed.
                            let successful = if multi_match && !chain_member {
                                crate::operators::negate(current, *negated)
                            } else {
                                current
                            };
                            matched |= successful;
                            if successful && multi_match && !chain_member {
                                leaf_matched_contexts
                                    .push((transformed.clone(), matched_name.as_bytes().to_vec()));
                                leaf_query_captures
                                    .push((captures.clone(), capture_subject.clone()));
                            }
                        }
                        let yes = if multi_match && !chain_member {
                            matched
                        } else {
                            crate::operators::negate(matched, *negated)
                        };
                        (
                            yes,
                            Some((
                                rounds.last().cloned().unwrap_or_default(),
                                matched_name.into_bytes(),
                            )),
                        )
                    }
                    RuleCondition::IpValue {
                        name,
                        selector,
                        operator,
                        parameter,
                        negated,
                    } => {
                        // Only textual equality operands on this target expand TX
                        // macros; other operator operands retain their prior bytes.
                        let rhs = if matches!(operator, MethodOperator::String(op) if *op == crate::operators::StringOperator::Streq)
                        {
                            state.expand_operator_operand_with_request(
                                parameter.as_bytes(),
                                Some(request.method()),
                                request,
                                None,
                                false,
                            )?
                        } else {
                            parameter.as_bytes().to_vec()
                        };
                        // An unbound IP collection uses the native empty-key namespace.
                        let key = ip_collection_key.as_deref().unwrap_or("");
                        let selected_names = if let Some(regex) = selector {
                            let mut selected = Vec::new();
                            for candidate in
                                collections.ip_members(key).map_err(StateError::from)?
                            {
                                if regex
                                    .is_match(candidate.as_bytes())
                                    .map_err(TransactionError::Regex)?
                                {
                                    selected.push(candidate);
                                }
                            }
                            selected
                        } else {
                            vec![name.clone()]
                        };
                        let mut any_matched = false;
                        let mut matched_value = None;
                        for member in selected_names {
                            let value = collections
                                .get(
                                    Collection::Ip,
                                    &crate::collections::ip_storage_key(key, &member),
                                )
                                .map_err(StateError::from)?;
                            let matched = match value.as_deref() {
                                None => false,
                                Some(value) => match operator {
                                    MethodOperator::Custom(op) => invoke_custom_operator(
                                        op.as_ref(),
                                        value,
                                        &rhs,
                                        observer,
                                        transaction_id,
                                        phase,
                                        rule.id,
                                        format!("IP:{name}").as_bytes(),
                                    )?,
                                    MethodOperator::UnconditionalMatch => {
                                        crate::operators::unconditional_match()
                                    }
                                    MethodOperator::NoMatch => crate::operators::no_match(),
                                    MethodOperator::GeoLookup => state.lookup_geo(value)?,
                                    MethodOperator::String(op) => op.evaluate(value, &rhs),
                                    MethodOperator::Numeric(op) => op.evaluate(value, &rhs),
                                    MethodOperator::Phrase(matcher) => matcher.is_match(value),
                                    MethodOperator::ValidateByteRange(range) => {
                                        range.matches(value)
                                    }
                                    MethodOperator::ValidateUrlEncoding => {
                                        crate::validation::invalid_url_encoding(value)
                                    }
                                    MethodOperator::ValidateUtf8Encoding => {
                                        crate::validation::invalid_utf8_encoding(value)
                                    }
                                    MethodOperator::IpMatch(matcher) => matcher.evaluate(value),
                                    MethodOperator::DetectSqli => {
                                        crate::detector::detect_sqli(value)?
                                    }
                                    MethodOperator::DetectXss => {
                                        crate::detector::detect_xss(value)?
                                    }
                                    MethodOperator::Regex { regex, .. } => match_regex_operand(
                                        operator,
                                        regex,
                                        parameter.as_bytes(),
                                        parameter.as_bytes(),
                                        value,
                                        &mut *state,
                                        member_capture,
                                    )?
                                    .is_some(),
                                },
                            };
                            let yes = if matches!(
                                operator,
                                MethodOperator::UnconditionalMatch
                                    | MethodOperator::NoMatch
                                    | MethodOperator::GeoLookup
                            ) && value.is_none()
                            {
                                false
                            } else {
                                crate::operators::negate(matched, *negated)
                            };
                            if yes {
                                any_matched = true;
                                matched_value = value;
                                break;
                            }
                        }
                        let yes = any_matched;
                        (
                            yes,
                            yes.then(|| {
                                (
                                    matched_value.unwrap_or_default().to_vec(),
                                    format!("IP:{name}").into_bytes(),
                                )
                            }),
                        )
                    }
                    RuleCondition::ResourceValue {
                        name,
                        operator,
                        parameter,
                        negated,
                    } => {
                        let rhs = parameter.as_bytes().to_vec();
                        // A selected empty key remains observable as Some("") and
                        // retains its typed bucket for shared-handle persistence.
                        // Read that bucket first, then fall back to unbound values
                        // when it has no member, as native v3.0.17 does.
                        let value = match resource_collection_key.as_deref() {
                            Some("") => resources
                                .get_resource("", name)
                                .map_err(StateError::from)?
                                .or(collections
                                    .get_unbound_resource(name)
                                    .map_err(StateError::from)?),
                            Some(key) => resources
                                .get_resource(key, name)
                                .map_err(StateError::from)?,
                            None => collections
                                .get_unbound_resource(name)
                                .map_err(StateError::from)?,
                        };
                        let matched = match value.as_deref() {
                            None => false,
                            Some(value) => match operator {
                                MethodOperator::Custom(op) => invoke_custom_operator(
                                    op.as_ref(),
                                    value,
                                    &rhs,
                                    observer,
                                    transaction_id,
                                    phase,
                                    rule.id,
                                    format!("RESOURCE:{name}").as_bytes(),
                                )?,
                                MethodOperator::UnconditionalMatch => {
                                    crate::operators::unconditional_match()
                                }
                                MethodOperator::NoMatch => crate::operators::no_match(),
                                MethodOperator::GeoLookup => state.lookup_geo(value)?,
                                MethodOperator::String(op) => op.evaluate(value, &rhs),
                                MethodOperator::Numeric(op) => op.evaluate(value, &rhs),
                                MethodOperator::Phrase(matcher) => matcher.is_match(value),
                                MethodOperator::ValidateByteRange(range) => range.matches(value),
                                MethodOperator::ValidateUrlEncoding => {
                                    crate::validation::invalid_url_encoding(value)
                                }
                                MethodOperator::ValidateUtf8Encoding => {
                                    crate::validation::invalid_utf8_encoding(value)
                                }
                                MethodOperator::IpMatch(matcher) => matcher.evaluate(value),
                                MethodOperator::DetectSqli => crate::detector::detect_sqli(value)?,
                                MethodOperator::DetectXss => crate::detector::detect_xss(value)?,
                                MethodOperator::Regex { regex, .. } => match_regex_operand(
                                    operator,
                                    regex,
                                    parameter.as_bytes(),
                                    &rhs,
                                    value,
                                    &mut *state,
                                    member_capture,
                                )?
                                .is_some(),
                            },
                        };
                        // A missing RESOURCE member is an empty selection, not a
                        // present empty value. Negation applies to a selected
                        // member's value; it must not manufacture a candidate.
                        let yes = value.is_some() && crate::operators::negate(matched, *negated);
                        (
                            yes,
                            yes.then(|| {
                                (
                                    value.unwrap_or_default(),
                                    // A named RESOURCE candidate is exposed using
                                    // the bound collection's physical identity,
                                    // matching keyed collection-member variables.
                                    format!(
                                        "RESOURCE:{}::::{name}",
                                        resource_collection_key.as_deref().unwrap_or("")
                                    )
                                    .into_bytes(),
                                )
                            }),
                        )
                    }
                };
                if diagnostic_started && let Some(trace) = rule_outcomes.as_deref_mut() {
                    trace.condition_returned(diagnostic_id, member_position, leaf_matches);
                }
                if ordinary_debug_rule(rule)
                    && let Some(trace) = rule_outcomes.as_deref_mut()
                {
                    trace.ordinary_condition_returned(rule.id, leaf_matches);
                }
                if !leaf_matches {
                    if member_capture && chain_member {
                        captures = prior_captures;
                        capture_subject = prior_capture_subject;
                    }
                    rule_matches = false;
                    break;
                }
                if member_capture && chain_member && captures.is_none() {
                    captures = prior_captures;
                    capture_subject = prior_capture_subject;
                }
                if leaf_matched_contexts.is_empty() {
                    if let Some(context) = &leaf_matched {
                        matched_values.push(context.clone());
                    }
                } else {
                    matched_values.extend(leaf_matched_contexts.iter().cloned());
                    query_round_captures.extend(leaf_query_captures);
                }
                // Each successful chain member advances the singular match context. A later MATCHED_VAR(_NAME) condition therefore tests the immediately preceding successful member, not the starter.
                if leaf_matched.is_some() {
                    matched = leaf_matched.clone();
                }
                if (early_query_rounds || early_uri_rounds) && member_position == 0 {
                    // Suspend only scheduling: resume the same predicate iterator after
                    // committing the already collected starter success contexts.
                    let mut starter = rule.clone();
                    starter.condition = condition.clone();
                    // This temporary member contains declaration actions only.
                    starter.phase_default_actions = 0..0;
                    starter.actions =
                        member_actions.map_or_else(Vec::new, |(actions, _, _)| actions.to_vec());
                    starter.chain = false;
                    query_round_commit = early_query_rounds;
                    round_metadata = member_actions.map(|(_, _, metadata)| metadata);
                    if let Some(metadata) = round_metadata {
                        // Early starter records must not borrow a descendant's
                        // completed-chain message or logdata.
                        starter.message.clone_from(&metadata.message);
                        starter.logdata.clone_from(&metadata.logdata);
                    }
                    starter_commit = Some(starter);
                    break;
                }
                if query_member_rounds || interior_uri_rounds {
                    uri_member_commit = interior_uri_rounds;
                    query_round_commit = query_member_rounds;
                    // Reuse round action dispatch without replaying earlier members.
                    // These native records belong to the starter but contain no
                    // completed-chain message/data. The final parent still commits
                    // once, and only after all remaining predicates succeed.
                    let mut member = rule.clone();
                    member.condition = condition.clone();
                    member.phase_default_actions = 0..0;
                    member.transformations = transformations.to_vec();
                    member.multi_match = true;
                    member.chain = false;
                    member.log = true;
                    // Query and URI interior rounds share the starter's ordered
                    // host delivery gate, even when their message/data is empty.
                    member.delivery_log = rule.delivery_log;
                    round_metadata = member_actions.map(|(_, _, metadata)| metadata);
                    member.message = None;
                    member.action_update_message = None;
                    member.logdata = None;
                    member.action_update_logdata = None;
                    member.actions = member_actions.map_or_else(Vec::new, |(actions, _, _)| {
                        actions.iter().filter(|action| matches!(action,
                            RuleAction::Capture) || matches!(action, RuleAction::SetVar { expression } if is_ordinary_tx_setvar(expression))).cloned().collect()
                    });
                    let member_matches = matched_values.split_off(prior_match_count);
                    let member_captures = query_round_captures.split_off(prior_round_count);
                    saved_chain_matches = Some((matched_values, query_round_captures));
                    matched_values = member_matches;
                    query_round_captures = member_captures;
                    interior_commit = member_actions.map(|(_, id, _)| (member_position, id));
                    starter_commit = Some(member);
                    break;
                }
                if let Some((actions, member_id, metadata)) = member_actions {
                    if actions
                        .iter()
                        .any(|action| matches!(action, crate::RuleAction::Capture))
                        && let Some(captures) = &captures
                    {
                        for (index, range) in captures.iter().enumerate() {
                            if let (Some(range), Some(subject)) =
                                (range, capture_subject.as_deref())
                            {
                                state.set_bytes(
                                    &index.to_string(),
                                    subject[range.clone()].to_vec(),
                                )?;
                            }
                        }
                    }
                    if let Some((value, name)) = &leaf_matched {
                        state.set_matched(value.clone(), name.clone());
                    }
                    if query_candidate_effects && !ordinary_post_capture_replay {
                        // Execute each candidate's TX action list before visiting the child.
                        // Candidate-major order matters when later actions consume earlier TX writes.
                        let effect_indices: Vec<_> = if header_name_chain_effects {
                            (0..query_effects.len()).collect()
                        } else {
                            (0..query_effects.len()).rev().collect()
                        };
                        for index in effect_indices {
                            let (value, name, candidate_captures, subject) = &query_effects[index];
                            if member_capture
                                && let (Some(ranges), Some(subject)) =
                                    (candidate_captures, subject.as_deref())
                            {
                                for (index, range) in ranges.iter().enumerate() {
                                    if let Some(range) = range {
                                        state.set_bytes(
                                            &index.to_string(),
                                            subject[range.clone()].to_vec(),
                                        )?;
                                    }
                                }
                            }
                            state.set_matched(value.clone(), name.clone());
                            for action in actions {
                                let crate::RuleAction::SetVar { expression } = action else {
                                    continue;
                                };
                                if !is_ordinary_tx_setvar(expression) {
                                    continue;
                                }
                                apply_assignment(
                                    state,
                                    &rule.assignment_variables,
                                    extension_context,
                                    expression,
                                    Some((value.as_slice(), name.as_slice())),
                                    Some(request.method()),
                                    Some(request),
                                    crate::state::AssignmentMacroContext {
                                        ordinary_rule: true,
                                        allow_rule_hyphen: true,
                                        rule_message: metadata
                                            .message
                                            .as_deref()
                                            .map(str::as_bytes),
                                        rule_logdata: metadata
                                            .logdata
                                            .as_deref()
                                            .map(str::as_bytes),
                                        rule_revision: rule.revision.as_deref().map(str::as_bytes),
                                        rule_id: Some(rule.id),
                                        rule_severity: rule.severity.as_ref(),
                                        duration_start: Some(process_cpu_start),
                                    },
                                )?;
                                if let Some(observer) = observer
                                    && let Some((name, _)) = literal_tx_assignment(expression)
                                    && let Ok(name) = std::str::from_utf8(name)
                                    && let Ok(name) =
                                        crate::state::normalize_name_for_observer(name)
                                    && let Some(value) = state.get(&name)?
                                {
                                    let event = crate::ChainTxAssignment {
                                        transaction_id,
                                        phase,
                                        rule_id: Some(member_id),
                                        member_position,
                                        name: &name,
                                        value,
                                    };
                                    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
                                        || {
                                            if is_chain {
                                                observer.on_chain_tx_assignment(event)
                                            } else {
                                                observer.on_tx_assignment(crate::TxAssignment {
                                                    transaction_id,
                                                    phase,
                                                    rule_id: Some(member_id),
                                                    name: &name,
                                                    value,
                                                })
                                            }
                                        },
                                    ));
                                }
                            }
                        }
                        // Keep the final candidate's capture context for later chain members
                        // and retained capture publication; the child is still evaluated once.
                        if let Some((value, name, final_captures, final_subject)) =
                            if header_name_chain_effects {
                                query_effects.last()
                            } else {
                                query_effects.first()
                            }
                        {
                            captures = final_captures.clone();
                            capture_subject = final_subject.clone();
                            matched = Some((value.clone(), name.clone()));
                        }
                    }
                    for action in actions {
                        let crate::RuleAction::SetVar { expression } = action else {
                            continue;
                        };
                        if query_candidate_effects
                            && !ordinary_post_capture_replay
                            && is_ordinary_tx_setvar(expression)
                        {
                            continue;
                        }
                        if state.apply_persistent_setvar(
                            expression,
                            matched.as_ref().map(|(v, n)| (v.as_slice(), n.as_slice())),
                            request,
                            global_binding,
                            global_collection_key.as_deref().unwrap_or(""),
                        )? {
                            continue;
                        }
                        if !is_ordinary_tx_setvar(expression) {
                            continue;
                        }
                        // Ordinary positive header-pattern chain members run TX writes
                        // per successful physical candidate, before the next member.
                        // Keep this distinct from the final chain log context and from
                        // multiMatch/keyed/union selector scheduling.
                        let ordinary_header_chain = is_chain
                            && member_position == 0
                            && !multi_match
                            && matches!(condition,
                            RuleCondition::RequestVariables { selectors, negated: false, .. }
                                if selectors.len() == 1
                                    && selectors[0].split_once(':').is_some_and(|(family, key)| {
                                        family.eq_ignore_ascii_case("REQUEST_HEADERS")
                                            && key.starts_with('/') && key.ends_with('/')
                                    }));
                        // Standalone collection selectors retain one rule match, but
                        // apply scalar TX effects in successful candidate order, retaining the rule's
                        // first-match truth and singular MATCHED_VAR context.
                        let header_effects: Vec<_> = if matches!(condition,
                            RuleCondition::RequestVariables { selectors, .. }
                                if selectors.iter().all(|selector| {
                                    ["REQUEST_HEADERS", "RESPONSE_HEADERS", "REQUEST_HEADERS_NAMES", "RESPONSE_HEADERS_NAMES", "ARGS", "ARGS_GET", "ARGS_POST"].iter().any(|family| {
                                            ( selector.eq_ignore_ascii_case(family)
                                            && *family != "ARGS_GET_NAMES" )
                                            || selector.as_bytes().get(..family.len() + 1).is_some_and(|prefix| {
                                                prefix[..family.len()].eq_ignore_ascii_case(family.as_bytes())
                                                    && prefix.get(family.len()) == Some(&b':')
                                            })
                                    })
                                })
                        ) && (!is_chain
                            || ordinary_header_chain
                            || matches!(condition,
                                RuleCondition::RequestVariables { selectors, .. }
                                    if selectors.iter().all(|selector| {
                                        selector.eq_ignore_ascii_case("REQUEST_HEADERS")
                                            || selector.as_bytes().get(..17).is_some_and(|prefix| {
                                                prefix[..16].eq_ignore_ascii_case(b"REQUEST_HEADERS")
                                                    && prefix[16] == b':'
                                            })
                                    })
                            ))
                            && !leaf_matched_contexts.is_empty()
                        {
                            {
                                let mut contexts = if !is_chain
                                    && !rule.chain
                                    && !rule.multi_match
                                    && (response_header_pattern_selector(rule)
                                        || header_projection.is_some_and(|header| header.pattern))
                                {
                                    (if header_projection
                                        .is_some_and(|header| header.response && header.pattern)
                                    {
                                        header_pattern_indices(
                                            &leaf_matched_contexts,
                                            request.response_headers().unwrap_or_default(),
                                        )
                                    } else {
                                        native_order_indices(&leaf_matched_contexts)
                                    })
                                    .into_iter()
                                    .map(|index| &leaf_matched_contexts[index])
                                    .collect()
                                } else {
                                    leaf_matched_contexts.iter().collect::<Vec<_>>()
                                };
                                if header_projection.is_some_and(|header| {
                                    header.names && header.keyed && !header.pattern
                                }) {
                                    contexts.reverse();
                                }
                                // The keyed RESPONSE_HEADERS selector's candidate projection
                                // applies scalar TX effects in the order observed in v3.0.17.
                                // Keep truth and MATCHED_VAR on the ordinary forward result.
                                let keyed_response_header = matches!(condition,
                                    RuleCondition::RequestVariables { selectors, .. }
                                        if selectors.iter().all(|selector| {
                                            selector.split_once(':').is_some_and(|(family, key)| {
                                                family.eq_ignore_ascii_case("RESPONSE_HEADERS")
                                                    && !key.is_empty()
                                                    && !(key.starts_with('/') && key.ends_with('/'))
                                            })
                                        })
                                );
                                if keyed_response_header {
                                    // Evidence covers duplicate candidates for one key,
                                    // not ordering between different keyed selectors.
                                    // Reverse only the positions belonging to the same
                                    // case-insensitive header name, preserving inter-key slots.
                                    for index in 0..contexts.len() {
                                        let name = contexts[index].1.as_slice();
                                        if contexts[..index]
                                            .iter()
                                            .any(|(_, prior)| prior.eq_ignore_ascii_case(name))
                                        {
                                            continue;
                                        }
                                        let positions: Vec<_> = contexts
                                            .iter()
                                            .enumerate()
                                            .filter_map(|(position, (_, candidate_name))| {
                                                candidate_name
                                                    .eq_ignore_ascii_case(name)
                                                    .then_some(position)
                                            })
                                            .collect();
                                        for pair in 0..positions.len() / 2 {
                                            contexts.swap(
                                                positions[pair],
                                                positions[positions.len() - 1 - pair],
                                            );
                                        }
                                    }
                                }
                                contexts
                                    .into_iter()
                                    .map(|(value, name)| (value.as_slice(), name.as_slice()))
                                    .collect()
                            }
                        } else {
                            Vec::new()
                        };
                        if header_effects.is_empty() {
                            apply_assignment(
                                state,
                                &rule.assignment_variables,
                                extension_context,
                                expression,
                                matched
                                    .as_ref()
                                    .map(|(value, name)| (value.as_slice(), name.as_slice())),
                                Some(request.method()),
                                Some(request),
                                crate::state::AssignmentMacroContext {
                                    ordinary_rule: rule.inventory_kind
                                        != Some(crate::EnrolledRuleKind::SecAction),
                                    allow_rule_hyphen: true,
                                    rule_message: (rule.inventory_kind
                                        != Some(crate::EnrolledRuleKind::SecAction))
                                    .then(|| metadata.message.as_deref().map(str::as_bytes))
                                    .flatten(),
                                    // SecAction's RULE metadata readback differs from an
                                    // ordinary SecRule: its logdata declaration is not
                                    // exposed to setvar RHS expansion.
                                    rule_logdata: (rule.inventory_kind
                                        != Some(crate::EnrolledRuleKind::SecAction))
                                    .then(|| metadata.logdata.as_deref().map(str::as_bytes))
                                    .flatten(),
                                    rule_revision: rule.revision.as_deref().map(str::as_bytes),
                                    rule_id: Some(rule.id),
                                    rule_severity: rule.severity.as_ref(),
                                    duration_start: Some(process_cpu_start),
                                },
                            )?;
                        } else {
                            if ordinary_header_chain {
                                // Plural macros retain the collection projection; only
                                // singular macros advance with each TX effect candidate.
                                state.set_plural_matched(plural_metadata_match(&matched_values));
                            }
                            for effect_context in header_effects {
                                apply_assignment(
                                    state,
                                    &rule.assignment_variables,
                                    extension_context,
                                    expression,
                                    Some(effect_context),
                                    Some(request.method()),
                                    Some(request),
                                    crate::state::AssignmentMacroContext {
                                        ordinary_rule: rule.inventory_kind
                                            != Some(crate::EnrolledRuleKind::SecAction),
                                        allow_rule_hyphen: true,
                                        rule_message: (rule.inventory_kind
                                            != Some(crate::EnrolledRuleKind::SecAction))
                                        .then(|| metadata.message.as_deref().map(str::as_bytes))
                                        .flatten(),
                                        rule_logdata: (rule.inventory_kind
                                            != Some(crate::EnrolledRuleKind::SecAction))
                                        .then(|| metadata.logdata.as_deref().map(str::as_bytes))
                                        .flatten(),
                                        rule_revision: rule.revision.as_deref().map(str::as_bytes),
                                        rule_id: Some(rule.id),
                                        rule_severity: rule.severity.as_ref(),
                                        duration_start: Some(process_cpu_start),
                                    },
                                )?;
                            }
                            if ordinary_header_chain {
                                state.set_plural_matched(None);
                            }
                        }
                        if let Some(observer) = observer
                            && let Some((name, _)) = literal_tx_assignment(expression)
                            && let Ok(name) = std::str::from_utf8(name)
                            && let Ok(name) = crate::state::normalize_name_for_observer(name)
                            && let Some(value) = state.get(&name)?
                        {
                            let event = crate::ChainTxAssignment {
                                transaction_id,
                                phase,
                                rule_id: Some(member_id),
                                member_position,
                                name: &name,
                                value,
                            };
                            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                if is_chain {
                                    observer.on_chain_tx_assignment(event)
                                } else {
                                    observer.on_tx_assignment(crate::TxAssignment {
                                        transaction_id,
                                        phase,
                                        rule_id: Some(member_id),
                                        name: &name,
                                        value,
                                    })
                                }
                            }));
                        }
                    }
                }
            }
            if !rule_matches {
                if ordinary_debug_rule(rule)
                    && let Some(outcomes) = rule_outcomes.as_deref_mut()
                {
                    outcomes.push((rule.id, false));
                }
                if let Some(observer) = observer {
                    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        observer.on_rule_context(crate::RuleObservation {
                            transaction_id,
                            phase,
                            rule: crate::RuleEvent {
                                rule_id: rule.id,
                                matched: false,
                                intervention: None,
                            },
                        })
                    }));
                }
                continue 'rules;
            }
            let mut completion;
            let rule = if let Some(starter) = starter_commit.as_ref() {
                starter
            } else if starter_committed {
                // Starter actions and messages are already committed. Retain the
                // existing deferred child-action dispatch on complete chain success.
                completion = rule.clone();
                completion.log = false;
                completion.delivery_log = false;
                completion.phase_default_actions = 0..0;
                completion.actions = conditions(&rule.condition).skip(1)
                .filter_map(|(_, _, _, actions)| actions)
                .flat_map(|(actions, _, _)| actions.iter())
                .filter(|action| !matches!(action, RuleAction::SetVar { expression }
                    if expression.get(..10).is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"setvar:TX."))))
                .cloned().collect();
                &completion
            } else {
                rule
            };
            let assignment_message = round_metadata.map_or(rule.message.as_deref(), |metadata| {
                metadata.message.as_deref()
            });
            let assignment_logdata = round_metadata.map_or(rule.logdata.as_deref(), |metadata| {
                metadata.logdata.as_deref()
            });
            // Persistent IP writes use the same effective, call-scoped rule
            // metadata as TX assignments, including chain/update messages.
            let ip_assignment_context = crate::state::AssignmentMacroContext {
                ordinary_rule: rule.inventory_kind != Some(crate::EnrolledRuleKind::SecAction),
                allow_rule_hyphen: true,
                rule_message: (rule.inventory_kind != Some(crate::EnrolledRuleKind::SecAction))
                    .then_some(assignment_message)
                    .flatten()
                    .map(str::as_bytes),
                rule_logdata: (rule.inventory_kind != Some(crate::EnrolledRuleKind::SecAction))
                    .then_some(assignment_logdata)
                    .flatten()
                    .map(str::as_bytes),
                rule_revision: rule.revision.as_deref().map(str::as_bytes),
                rule_id: Some(rule.id),
                rule_severity: rule.severity.as_ref(),
                duration_start: Some(process_cpu_start),
            };
            let is_chain = is_chain && starter_commit.is_none();
            // Keyed RESPONSE_HEADERS unions retain the first successful candidate
            // from the final declared selector as the singular rule-event context.
            // TX replay below has its own measured candidate order and must not
            // overwrite this direct MATCHED_VAR association.
            if !is_chain
                && matched_values.len() > 1
                && let RuleCondition::RequestVariables { selectors, .. } = &rule.condition
                && let Some(selector) = selectors.last()
                && let Some((_, key)) = selector.split_once(':')
                && selectors.iter().all(|selector| {
                    selector.split_once(':').is_some_and(|(family, key)| {
                        family.eq_ignore_ascii_case("RESPONSE_HEADERS") && !key.is_empty()
                    })
                })
                && let Some(context) = matched_values.iter().find(|(_, name)| {
                    name.split(|byte| *byte == b':')
                        .nth(1)
                        .is_some_and(|candidate| candidate.eq_ignore_ascii_case(key.as_bytes()))
                })
            {
                matched = Some(context.clone());
            }
            let existing_count_rounds = matches!(
                &rule.condition,
                RuleCondition::RequestCount { selector, .. }
                    if rule.multi_match
                        && ["ARGS_GET", "ARGS_POST"].iter().any(|family| {
                            selector.eq_ignore_ascii_case(family)
                                || selector.get(..family.len()).is_some_and(|prefix| prefix.eq_ignore_ascii_case(family))
                                    && selector.as_bytes().get(family.len()) == Some(&b':')
                        })
            ) || (!is_chain
                && rule.multi_match
                && matches!(&rule.condition, RuleCondition::RequestVariables { selectors, .. }
                if selectors.iter().all(|selector| {
                    selector.eq_ignore_ascii_case("REQUEST_METHOD")
                        || selector.eq_ignore_ascii_case("ARGS_GET")
                        || selector.split_once(':').is_some_and(|(family, key)| {
                            family.eq_ignore_ascii_case("ARGS_GET") && !key.is_empty()
                        })
                })));
            // Ordinary multiMatch logs are successful-round events, not one
            // aggregate rule event. Commit each context with its TX actions so
            // message expansion observes the state at that round, including
            // repeated physical candidates with equal values.
            let execute_count_rounds = rule.multi_match
                && !is_chain
                && !rule.actions.iter().any(|action| {
                    matches!(
                        action,
                        RuleAction::Deny { .. } | RuleAction::Redirect { .. }
                    )
                });
            let execute_count_rounds = (existing_count_rounds
                || execute_count_rounds
                || (early_uri_rounds && starter_commit.is_some())
                || standalone_uri_rounds
                || uri_member_commit)
                && !is_chain;
            let canceled_redirect = rule.canceled_update_redirect && *mode == RuleEngineMode::On;
            let ordinary_delivery_log = rule.delivery_log
                || ((standalone_round_delivery || query_round_commit) && execute_count_rounds);
            let count_rounds: Vec<_> = if execute_count_rounds {
                matched_values.iter().cloned().map(Some).collect()
            } else {
                vec![None]
            };
            // GLOBAL selection is a rule-level commit, not a successful-round effect.
            // Keep raw initcol bytes until all TX round effects and records finish.
            let mut pending_global_key: Option<Vec<u8>> = None;
            let count_round_len = count_rounds.len();
            // For the ordinary named-query/method selector pair, retained rule
            // metadata reflects the final successful selector candidate in native
            // selector evaluation order. Keep this separate from the singular
            // condition context used by captures, state writes, and rule effects.
            let legacy_retained_metadata_match = matches!(
            &rule.condition,
            RuleCondition::RequestVariables { selectors, .. }
                if !rule.multi_match
                    && !is_chain
                    && selectors.len() == 2
                    && selectors.iter().any(|selector| selector.eq_ignore_ascii_case("REQUEST_METHOD"))
                    && selectors.iter().any(|selector| selector.split_once(':').is_some_and(|(family, key)| family.eq_ignore_ascii_case("ARGS_GET") && !key.is_empty()))
        )
        .then(|| match &rule.condition {
            RuleCondition::RequestVariables { selectors, .. }
                if selectors
                    .iter()
                    .position(|selector| selector.eq_ignore_ascii_case("REQUEST_METHOD"))
                    .zip(selectors.iter().position(|selector| {
                        selector
                            .split_once(':')
                            .is_some_and(|(family, key)| {
                                family.eq_ignore_ascii_case("ARGS_GET") && !key.is_empty()
                            })
                    }))
                    .is_some_and(|(method, query)| query < method) => matched_values
                .iter()
                .find(|(_, name)| name.eq_ignore_ascii_case(b"REQUEST_METHOD"))
                .cloned(),
            RuleCondition::RequestVariables { selectors, .. } => {
                let query_selector = selectors.iter().find_map(|selector| {
                    selector.split_once(':').and_then(|(family, key)| {
                        (family.eq_ignore_ascii_case("ARGS_GET") && !key.is_empty())
                            .then_some((family.as_bytes(), key.as_bytes()))
                    })
                });
                query_selector.and_then(|(family, key)| {
                    matched_values
                        .iter()
                        .rev()
                        .find(|(_, name)| {
                            name.iter().position(|byte| *byte == b':').is_some_and(|at| {
                                let (candidate_family, remainder) = name.split_at(at);
                                candidate_family.eq_ignore_ascii_case(family)
                                    && remainder[1..].eq_ignore_ascii_case(key)
                            })
                        })
                        .cloned()
                })
            }
            _ => None,
        })
.flatten()
        .or_else(|| {
            // Ordinary positive TX metadata is retained after the final
            // successful candidate; action replay still needs every candidate.
            (!is_chain
                && !rule.multi_match
                && matches!(&rule.condition, RuleCondition::TxSelected { negated: false, .. }))
            .then(|| tx_regex_matches.last().cloned())
            .flatten()
        });
            // Appended targets do not turn an original argument pattern into a
            // scalar lookup. Retain its final successful dictionary candidate for
            // text expansion, independently of the first condition context and
            // per-candidate TX replay. A successful appended target still wins.
            let updated_argument_pattern_metadata = (!is_chain
                && !rule.multi_match
                && matches!(&rule.condition,
                    RuleCondition::RequestVariables { selectors, updated_target_indices, negated: false, .. }
                    if !updated_target_indices.is_empty()
                        && selectors.iter().enumerate()
                            .filter(|(index, _)| !updated_target_indices.contains(index))
                            .all(|(_, selector)| (phase == 1 && selector.eq_ignore_ascii_case("ARGS")
                                && request.form_arguments().is_none())
                                || selector.split_once(':').is_some_and(|(family, key)|
                                (family.eq_ignore_ascii_case("ARGS_GET")
                                    || family.eq_ignore_ascii_case("ARGS_POST")
                                    || family.eq_ignore_ascii_case("ARGS"))
                                    && key.len() >= 2 && key.starts_with('/') && key.ends_with('/')))))
                .then(|| {
                    updated_target_context.clone().or_else(|| {
                        bare_name_context_indices(&matched_values)
                            .last()
                            .and_then(|index| matched_values.get(*index))
                            .cloned()
                    })
                })
                .flatten();
            // Ordinary aggregate arguments retain the final successful source
            // dictionary context in text. This is not necessarily the last physical
            // occurrence: repeated caseless names remain in their first-seen group.
            // Keep condition/capture context, physical matches and TX replay intact.
            let aggregate_argument_selector = if !is_chain && !rule.multi_match {
                match &rule.condition {
                    RuleCondition::RequestVariables {
                        selectors,
                        updated_target_indices,
                        ..
                    } if selectors.len() == 1
                        && (selectors[0].eq_ignore_ascii_case("ARGS")
                            || ordinary_bare_form_values(&rule.condition))
                        && updated_target_indices.is_empty() =>
                    {
                        Some(selectors[0].as_str())
                    }
                    _ => None,
                }
            } else {
                None
            };
            let aggregate_argument_metadata = aggregate_argument_selector.and_then(|selector| {
                argument_context_indices(&matched_values, request, selector)
                    .last()
                    .and_then(|index| matched_values.get(*index))
                    .cloned()
            });
            let retained_metadata_match =
                if let Some(index) = updated_argument_context_indices.last() {
                    matched_values.get(*index).cloned()
                } else if ordinary_mixed_effects {
                    matched_values.last().cloned()
                } else {
                    aggregate_argument_metadata
                        .or(updated_argument_pattern_metadata)
                        .or(legacy_retained_metadata_match)
                };
            for (round_index, count_round) in count_rounds.into_iter().enumerate() {
                let mut matched = count_round.clone().or_else(|| matched.clone());
                let round_values;
                let matched_values = if let Some(context) = count_round {
                    round_values = vec![context];
                    &round_values
                } else {
                    &matched_values
                };
                if has_target_updates {
                    matched = updated_target_context.clone().or(matched);
                }
                if let Some((value, name)) = &matched {
                    state.set_matched(value.clone(), name.clone());
                }
                // Native retained metadata reads the collection projection, which
                // can differ from the scalar context selected by the final candidate.
                // MATCHED_VARS is the collection projection, not the singular
                // candidate that satisfied the rule. A successful appended
                // selector must not replace retained metadata from original targets.
                let plural_projection = if has_target_updates
                    && matches!(rule.condition, RuleCondition::TxValue { .. })
                {
                    // The original TX target is scalar, so its retained plural
                    // metadata is that exact one context; additions supply fallback
                    // metadata only when the original scalar did not match.
                    original_target_contexts
                        .first()
                        .cloned()
                        .or_else(|| updated_target_context.clone())
                } else if has_target_updates {
                    plural_metadata_match(&original_target_contexts)
                        .or_else(|| plural_metadata_match(matched_values))
                        .or_else(|| updated_target_context.clone())
                } else if is_slash_query_name_selector(rule) {
                    slash_query_name_plural_metadata_match(matched_values, request)
                        .or_else(|| plural_metadata_match(matched_values))
                } else {
                    plural_metadata_match(matched_values)
                };
                state.set_plural_matched(plural_projection.clone());
                if let Some(severity) = &rule.default_severity {
                    state.update_highest_severity(severity);
                }
                if let Some(severity) = &rule.severity {
                    state.update_highest_severity(severity);
                }
                for severity in &rule.severity_updates {
                    state.update_highest_severity(severity);
                }
                // Native v3.0.17 makes regex capture variables available while the
                // matched rule's metadata and setvar actions expand, independently
                // of source ordering.
                // Publish them before initial metadata projection as well as actions:
                // synchronous deny retains that initial projection without a later pass.
                // This preserves the capture values and action replay schedule; only
                // expansion now observes the current operator result.
                if execute_count_rounds
                    && let Some((round_captures, round_subject)) =
                        query_round_captures.get(round_index)
                {
                    captures = round_captures.clone();
                    capture_subject = round_subject.clone();
                }
                // Retain the final replay-order capture even when no TX assignment
                // needs replay. Keyed and bare selectors keep their own order.
                let final_query_capture = if argument_count_update_capture_replay {
                    updated_argument_context_indices
                        .last()
                        .and_then(|index| query_round_captures.get(*index))
                } else if literal_combined_values {
                    query_round_captures.first()
                } else if ordinary_combined_query_capture_replay {
                    // Combined values keep physical provenance in this vector.
                    // Select the grouped winner without reordering snapshots;
                    // TX replay uses the same source projection below.
                    argument_context_indices(matched_values, request, "ARGS")
                        .last()
                        .and_then(|index| query_round_captures.get(*index))
                } else {
                    query_round_captures.last()
                };
                if (ordinary_query_capture_replay || argument_count_update_capture_replay)
                    && let Some((final_captures, final_subject)) = final_query_capture
                {
                    captures = final_captures.clone();
                    capture_subject = final_subject.clone();
                }
                if rule
                    .actions
                    .iter()
                    .any(|action| matches!(action, RuleAction::Capture))
                    && let Some(captures) = &captures
                {
                    for (index, range) in captures.iter().enumerate() {
                        if let (Some(range), Some(subject)) = (range, capture_subject.as_deref()) {
                            state.set_bytes(&index.to_string(), subject[range.clone()].to_vec())?;
                        }
                    }
                }
                // A positive union's retained message uses its final successful
                // capture, including when no setvar action needs replay.
                if tx_union_capture_replay && let Some(Some(values)) = tx_union_captures.last() {
                    for (name, value) in values {
                        state.set_bytes(name, value.clone())?;
                    }
                }
                // A runtime message update supplies SecAction's otherwise absent
                // message metadata, just as it does for an ordinary rule.
                let mut pending_redirect = None;
                let mut message_record = if (rule.log
                    || (ordinary_delivery_log && !rule.chain && !rule.continuation_member))
                    && (rule.message.is_some()
                        || rule.action_update_message.is_some()
                        || !matches!(rule.condition, RuleCondition::Always))
                {
                    let expand_message =
                        |text: &Option<String>| -> Result<Option<String>, TransactionError> {
                            if !rule.logdata_variables.is_empty() {
                                return Ok(text.clone());
                            }
                            text.as_ref()
                                .map(|text| {
                                    let with_body_error = replace_macro_ascii_case_insensitive(
                                        &replace_macro_ascii_case_insensitive(
                                            text,
                                            "%{REQBODY_ERROR_MSG}",
                                            request_body_error_message.unwrap_or(""),
                                        ),
                                        "%{REQBODY_PROCESSOR_ERROR_MSG}",
                                        request_body_processor_error_message.unwrap_or(""),
                                    );
                                    let with_duration = state.project_duration_text(
                                        with_body_error.as_bytes(),
                                        process_cpu_start,
                                        true,
                                    )?;
                                    let expanded = state.expand_message_with_global(
                                        &with_duration,
                                        matched.as_ref().map(|(value, name)| {
                                            (value.as_slice(), name.as_slice())
                                        }),
                                        Some(request.method()),
                                        request,
                                        global_binding,
                                        global_collection_key.as_deref().unwrap_or(""),
                                        Some((
                                            collections,
                                            resources,
                                            ip_collection_key.as_deref(),
                                            resource_collection_key.as_deref(),
                                        )),
                                    )?;
                                    Ok(String::from_utf8_lossy(&expanded).into_owned())
                                })
                                .transpose()
                        };
                    Some(crate::RuleMessage {
                        rule_id: rule.inventory_declared_id.unwrap_or(0),
                        message: expand_message(
                            &rule
                                .action_update_message
                                .as_ref()
                                .or(rule.message.as_ref())
                                .cloned(),
                        )?,
                        // Keep the starter's metadata available when a chained
                        // terminal rule carries no replacement; ordinary rules
                        // re-project this template after their actions below.
                        logdata: rule
                            .logdata
                            .as_ref()
                            .map(|text| {
                                if rule.chain || !rule.logdata_variables.is_empty() {
                                    return Ok(text.clone());
                                }
                                let with_body_error = replace_macro_ascii_case_insensitive(
                                    &replace_macro_ascii_case_insensitive(
                                        text,
                                        "%{REQBODY_ERROR_MSG}",
                                        request_body_error_message.unwrap_or(""),
                                    ),
                                    "%{REQBODY_PROCESSOR_ERROR_MSG}",
                                    request_body_processor_error_message.unwrap_or(""),
                                );
                                let with_duration = state.project_duration_text(
                                    with_body_error.as_bytes(),
                                    process_cpu_start,
                                    false,
                                )?;
                                state
                                    .expand_logdata_for_rule(
                                        &with_duration,
                                        matched.as_ref().map(|(value, name)| {
                                            (value.as_slice(), name.as_slice())
                                        }),
                                        matched.as_ref().map(|(value, name)| {
                                            (value.as_slice(), name.as_slice())
                                        }),
                                        Some(request.method()),
                                        request,
                                        (
                                            global_binding,
                                            global_collection_key.as_deref().unwrap_or(""),
                                            rule.revision.as_deref(),
                                            collections,
                                            resources,
                                            ip_collection_key.as_deref(),
                                            resource_collection_key.as_deref(),
                                        ),
                                    )
                                    .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
                            })
                            .transpose()?,
                        tags: rule
                            .tags
                            .iter()
                            .map(|tag| {
                                if rule.chain {
                                    return Ok(tag.clone());
                                }
                                state
                                    .expand_message_with_request(
                                        tag.as_bytes(),
                                        matched.as_ref().map(|(value, name)| {
                                            (value.as_slice(), name.as_slice())
                                        }),
                                        Some(request.method()),
                                        request,
                                    )
                                    .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
                            })
                            .collect::<Result<Vec<_>, _>>()?,
                        version: rule.version.clone(),
                        revision: rule.revision.clone(),
                        severity: rule
                            .severity
                            .clone()
                            .or_else(|| rule.default_severity.clone()),
                        // The v3.0.17 public RuleMessage fields are integer-valued and
                        // default to zero when the corresponding metadata is absent.
                        accuracy: Some(rule.accuracy.unwrap_or(0)),
                        maturity: Some(rule.maturity.unwrap_or(0)),
                        audit_logging: rule.audit_logging,
                    })
                } else {
                    None
                };
                // Standalone rule metadata is projected before any rule actions.
                // Keep this frozen record: later actions (notably expirevar) may
                // mutate a collection referenced by the rule's own metadata.
                let pre_action_metadata =
                    (!rule.chain && !rule.multi_match).then(|| message_record.clone());
                // Runtime-post actions can destroy collection values before the
                // retained record is assembled. Freeze only the affected tokens at
                // that boundary; TX, match contexts and extension macros keep their
                // existing projection schedule. Stored bytes are never re-tokenized.
                let mut captured_logdata = std::collections::BTreeMap::new();
                // Keep the selected collection projection available while ordinary
                // slash-selected request-header actions copy plural macros into TX.
                // Other selector routes retain their existing replay-specific context.
                let ordinary_header_projection = matches!(
                    &rule.condition,
                    RuleCondition::RequestVariables {
                        selectors,
                        negated: false,
                        ..
                    } if !rule.multi_match && selectors.len() == 1 && selectors.iter().any(|selector| {
                        selector.split_once(':').is_some_and(|(family, key)| {
                            (family.eq_ignore_ascii_case("REQUEST_HEADERS")
                                || family.eq_ignore_ascii_case("REQUEST_HEADERS_NAMES"))
                                && key.starts_with('/') && key.ends_with('/')
                        })
                    })
                );
                // Ordinary positive TX collection actions replay singular candidates,
                // but plural macros must keep the first selected collection entry.
                // Clearing it here made the final replay candidate overwrite a
                // MATCHED_VARS_NAMES assignment with the singular name instead.
                let ordinary_tx_projection = !is_chain
                    && !rule.multi_match
                    && matches!(
                        &rule.condition,
                        RuleCondition::TxSelected { negated: false, targets, .. }
                            if targets.len() == 1
                                && matches!(targets[0], crate::TxProjection::Pattern(_) | crate::TxProjection::Whole)
                    );
                if !has_explicit_target_union(rule)
                    && !ordinary_header_projection
                    && !ordinary_tx_projection
                    && !is_slash_query_name_selector(rule)
                    && !ordinary_pattern_argument_effects
                {
                    state.set_plural_matched(None);
                }
                // Keep initcol deferred until the matched rule's action list finishes.
                let mut pending_ip_key = None;
                let mut pending_resource_key = None;
                // Native v3.0.17 applies each adjacent ordinary TX assignment for each
                // successful candidate before proceeding to the next candidate.
                // Header hits use the same bounded scheduling with their own projection.
                // Other actions retain their original dispatch slot.
                let replay_count = matches!(
                    &rule.condition,
                    RuleCondition::RequestCount { selector, .. }
                        if rule.multi_match
                            && ["ARGS_GET", "ARGS_POST"].iter().any(|family| {
                                selector.eq_ignore_ascii_case(family)
                                    || selector.get(..family.len()).is_some_and(|prefix| prefix.eq_ignore_ascii_case(family))
                                        && selector.as_bytes().get(family.len()) == Some(&b':')
                            })
                ) || (rule.multi_match
                    && matches!(&rule.condition, RuleCondition::RequestVariables { selectors, .. }
                    if selectors.iter().all(|selector| {
                        selector.eq_ignore_ascii_case("REQUEST_METHOD")
                            ||
                        selector.eq_ignore_ascii_case("ARGS_GET")
                            || selector.split_once(':').is_some_and(|(family, key)| {
                                family.eq_ignore_ascii_case("ARGS_GET") && !key.is_empty()
                            })
                    })));
                let reverse_named_argument_effects = matches!(
                    &rule.condition,
                    RuleCondition::RequestVariables { selectors, .. }
                        if selectors.len() == 1 && selectors.iter().all(|selector| {
                            selector.split_once(':').is_some_and(|(family, key)| {
                                (family.eq_ignore_ascii_case("ARGS_NAMES")
                                    || family.eq_ignore_ascii_case("ARGS_GET_NAMES")
                                    || family.eq_ignore_ascii_case("ARGS_POST_NAMES"))
                                    && !key.is_empty() && !key.starts_with('/') && !key.ends_with('/')
                            })
                        })
                );
                // Bare argument-name collections expose each physical field, but
                // native collection iteration groups case-insensitively equal
                // names while preserving occurrence order within each name.
                // Keep this distinct from the reverse traversal of keyed names.
                let bare_named_argument_effects = matches!(
                    &rule.condition,
                    RuleCondition::RequestVariables { selectors, .. }
                        if selectors.len() == 1 && selectors.iter().any(|selector| {
                            matches!(selector.to_ascii_uppercase().as_str(),
                                "ARGS_NAMES" | "ARGS_GET_NAMES" | "ARGS_POST_NAMES")
                        })
                );
                // Combined/form name patterns use the same first-seen name groups
                // as bare name collections for ordinary TX effects. Selection,
                // singular message context, and captures remain independent.
                let pattern_named_argument_effects = !rule.multi_match
                    && matches!(
                        &rule.condition,
                        RuleCondition::RequestVariables { selectors, .. }
                            if selectors.len() == 1 && selectors.iter().any(|selector| {
                                selector.split_once(':').is_some_and(|(family, key)| {
                                    (family.eq_ignore_ascii_case("ARGS_NAMES")
                                        || family.eq_ignore_ascii_case("ARGS_POST_NAMES"))
                                        && key.starts_with('/') && key.ends_with('/')
                                })
                            })
                    );
                // Capture snapshots and contexts remain in physical order; reverse
                // only the ordinary action schedule, across query and parsed body.
                let reverse_literal_combined_query_effects = literal_combined_values;
                let combined_value_effects = !is_chain
                    && !rule.multi_match
                    && ordinary_bare_combined_values(&rule.condition);
                let form_value_effects = !is_chain
                    && !rule.multi_match
                    && (form_value_pattern(&rule.condition)
                        || ordinary_bare_form_values(&rule.condition));
                let replay_query = !is_chain
                    && matched_values.len() > 1
                    && (!updated_argument_context_indices.is_empty()
                        || replay_count
                        || matches!(&rule.condition, RuleCondition::RequestVariables { geo_selectors, .. }
                            if geo_selectors.iter().any(Option::is_some))
                        || pattern_named_argument_effects
                        || ordinary_pattern_argument_effects
                        || form_value_effects
                        || combined_value_effects
                        || reverse_literal_combined_query_effects
                        || header_projection.is_some()
                        || (has_target_updates
                            && matches!(rule.condition, RuleCondition::RequestVariables { ref selectors, .. }
                            if selectors.iter().any(|selector| selector.split_once(':')
                                .is_some_and(|(family, _)| family.eq_ignore_ascii_case("RESOURCE") || family.eq_ignore_ascii_case("TX")))))
                        || ordinary_mixed_effects
                        || ordinary_post_capture_replay
                        || matches!(&rule.condition, RuleCondition::RequestVariables { selectors, .. } if selectors.iter().any(|target| target.eq_ignore_ascii_case("&RESPONSE_HEADERS")))
                        || matches!(rule.condition,
                            RuleCondition::RequestVariables { ref selectors, .. }
                                if selectors.iter().all(|selector| {
                                        (if phase == 1 && request.form_arguments().is_none() { &["ARGS", "ARGS_GET", "ARGS_GET_NAMES" ][..] } else { &["ARGS_GET", "ARGS_GET_NAMES" ][..] }).iter().any(|family| {
                                        selector.eq_ignore_ascii_case(family)
                                            || selector.as_bytes().get(..family.len() + 1).is_some_and(|prefix| {
                                                prefix[..family.len()].eq_ignore_ascii_case(family.as_bytes())
                                                    && prefix.get(family.len()) == Some(&b':')
                                                && (*family != "ARGS_GET_NAMES" || ordinary_query_effect_selector(selector)) })
                                    })
                                })
                        )
                        || (!rule.multi_match
                            && matches!(rule.condition,
                            RuleCondition::RequestVariables { ref selectors, .. }
                                if selectors.len() == 1 && selectors.iter().any(|selector|
                                    selector.eq_ignore_ascii_case("ARGS_NAMES")
                                        || selector.eq_ignore_ascii_case("ARGS_GET_NAMES")
                                        || selector.eq_ignore_ascii_case("ARGS_POST_NAMES"))))
                        || (!rule.multi_match && reverse_named_argument_effects)
                        || (!rule.multi_match
                            && matches!(rule.condition,
                                RuleCondition::RequestVariables { ref selectors, .. }
                                    if selectors.len() == 2
                                        && selectors.iter().any(|selector| selector.eq_ignore_ascii_case("REQUEST_METHOD"))
                                        && selectors.iter().any(|selector| selector.split_once(':')
                                            .is_some_and(|(family, key)| family.eq_ignore_ascii_case("ARGS_GET")
                                                && !key.is_empty() && !key.starts_with('/') && !key.ends_with('/')))
                            ))
                        || (!rule.multi_match
                            && matches!(&rule.condition, RuleCondition::TxValue { updated_targets, .. }
                            if !updated_targets.is_empty())));
                let replayable = |action: &RuleAction| matches!(action, RuleAction::SetVar { expression } if is_ordinary_tx_setvar(expression));
                let mut schedule = Vec::new();
                let mut action_index = 0;
                while action_index < rule.actions.len() {
                    let mut end = action_index;
                    if replay_query {
                        // Defaults belong to full-match commit, not the adjacent
                        // candidate-local assignment run, even if the bytes agree.
                        while end < rule.actions.len()
                            && !rule.phase_default_actions.contains(&end)
                            && replayable(&rule.actions[end])
                        {
                            end += 1;
                        }
                    }
                    if end > action_index {
                        let mut candidate_contexts: Vec<_> =
                            matched_values.iter().enumerate().collect();
                        if !tx_selector_effect_order.is_empty() {
                            candidate_contexts = tx_selector_effect_order
                                .iter()
                                .map(|index| (*index, &matched_values[*index]))
                                .collect();
                        }
                        if let Some(header) = header_projection {
                            if header.pattern {
                                candidate_contexts = (if header.request_names {
                                    request_header_name_pattern_indices(matched_values, request)
                                } else if header.response {
                                    header_pattern_indices(
                                        matched_values,
                                        request.response_headers().unwrap_or_default(),
                                    )
                                } else {
                                    native_order_indices(matched_values)
                                })
                                .into_iter()
                                .map(|index| (index, &matched_values[index]))
                                .collect();
                            } else if header.keyed {
                                candidate_contexts.reverse();
                            }
                        } else if combined_value_effects {
                            candidate_contexts =
                                argument_context_indices(matched_values, request, "ARGS")
                                    .into_iter()
                                    .map(|index| (index, &matched_values[index]))
                                    .collect();
                        } else if ordinary_bare_query_rule(rule, request, phase)
                            && !has_target_updates
                        {
                            candidate_contexts =
                                bare_query_context_indices(matched_values, request)
                                    .into_iter()
                                    .map(|index| (index, &matched_values[index]))
                                    .collect();
                        } else if ordinary_pattern_argument_effects && has_target_updates {
                            // Only original-pattern matches are grouped here. Appended
                            // selectors remain after that prefix in declaration order.
                            let original_len = original_target_contexts.len();
                            candidate_contexts =
                                bare_name_context_indices(&matched_values[..original_len])
                                    .into_iter()
                                    .chain(original_len..matched_values.len())
                                    .map(|index| (index, &matched_values[index]))
                                    .collect();
                        } else if reverse_named_argument_effects
                            || reverse_literal_combined_query_effects
                        {
                            candidate_contexts.reverse();
                        } else if bare_named_argument_effects
                            || pattern_named_argument_effects
                            || ordinary_pattern_argument_effects
                            || form_value_effects
                        {
                            let indices = if !is_chain
                                && !rule.multi_match
                                && (bare_named_argument_effects
                                    || pattern_named_argument_effects
                                    || ordinary_bare_form_values(&rule.condition))
                            {
                                // These flags require exactly one RequestVariables selector.
                                if let RuleCondition::RequestVariables { selectors, .. } =
                                    &rule.condition
                                {
                                    argument_context_indices(matched_values, request, &selectors[0])
                                } else {
                                    bare_name_context_indices(matched_values)
                                }
                            } else {
                                bare_name_context_indices(matched_values)
                            };
                            candidate_contexts = indices
                                .into_iter()
                                .map(|index| (index, &matched_values[index]))
                                .collect();
                        }
                        if !updated_argument_context_indices.is_empty() {
                            // Selector-local traversal is authoritative: regrouping the
                            // whole suffix would discard appended literal lookup order.
                            candidate_contexts = updated_argument_context_indices
                                .iter()
                                .map(|index| (*index, &matched_values[*index]))
                                .collect();
                        }
                        for (candidate_index, context) in candidate_contexts {
                            for action in &rule.actions[action_index..end] {
                                schedule.push((
                                    action,
                                    Some(context),
                                    Some(candidate_index),
                                    false,
                                ));
                            }
                        }
                        action_index = end;
                    } else {
                        schedule.push((
                            &rule.actions[action_index],
                            None,
                            None,
                            rule.phase_default_actions.contains(&action_index),
                        ));
                        action_index += 1;
                    }
                }
                // Native setvar evaluation precedes setenv expansion. Keep custom
                // actions interleaved with setvar in source order so TX reads observe
                // the value effective at that action's point; defer only setenv.
                let scheduled_actions =
                    schedule
                        .iter()
                        .copied()
                        .filter(|(action, _, _, _)| !matches!(action, RuleAction::SetEnv { .. }))
                        .chain(schedule.iter().copied().filter(|(action, _, _, _)| {
                            matches!(action, RuleAction::SetEnv { .. })
                        }));
                for (action, replay_context, candidate_index, phase_default) in scheduled_actions {
                    if phase_default && execute_count_rounds && round_index + 1 != count_round_len {
                        continue;
                    }
                    if !tx_selector_plural_contexts.is_empty() {
                        let plural = candidate_index
                            .and_then(|index| {
                                tx_selector_plural_contexts
                                    .iter()
                                    .find(|(candidate, _)| *candidate == index)
                                    .map(|(_, context)| context.clone())
                            })
                            .unwrap_or_else(|| plural_projection.clone());
                        state.set_plural_matched(plural);
                    }
                    // Match snapshots and contexts are reversed together, so duplicate
                    // values keep their own physical occurrence and capture subject.
                    // Publish immediately before RHS expansion, not before scheduling.
                    if (ordinary_query_capture_replay
                        || argument_count_update_capture_replay
                        || ordinary_post_capture_replay
                        || header_projection.is_some()
                        || (pattern_named_argument_effects
                            && rule
                                .actions
                                .iter()
                                .any(|action| matches!(action, RuleAction::Capture))))
                        && let Some(index) = candidate_index
                        && let Some((Some(ranges), Some(subject))) = query_round_captures.get(index)
                    {
                        for (index, range) in ranges.iter().enumerate() {
                            if let Some(range) = range {
                                state.set_bytes(
                                    &index.to_string(),
                                    subject[range.clone()].to_vec(),
                                )?;
                            }
                        }
                    }
                    if execute_count_rounds
                        && round_index + 1 != count_round_len
                        && !matches!(
                            action,
                            RuleAction::SetVar { .. } | RuleAction::SetEnv { .. }
                        )
                    {
                        continue;
                    }
                    match action {
                        RuleAction::SetEnv { expression } => {
                            state.apply_setenv(
                                expression,
                                request,
                                matched
                                    .as_ref()
                                    .map(|(name, value)| (name.as_slice(), value.as_slice())),
                            )?;
                        }
                        RuleAction::Pass => {}
                        RuleAction::Allow(scope) => {
                            if *mode == RuleEngineMode::On {
                                state.allow_scope = Some(*scope);
                            }
                        }
                        RuleAction::Custom { action, argument } => {
                            let phase = match phase {
                                1 => crate::defaults::Phase::RequestHeaders,
                                2 => crate::defaults::Phase::RequestBody,
                                3 => crate::defaults::Phase::ResponseHeaders,
                                4 => crate::defaults::Phase::ResponseBody,
                                _ => crate::defaults::Phase::Logging,
                            };
                            let context = &mut crate::ActionContext::with_extension(
                                rule.id,
                                labels,
                                extension_context,
                                observer,
                                transaction_id,
                                phase as u8,
                                state,
                            );
                            let action_request = if matches!(rule.condition, RuleCondition::Always)
                            {
                                None
                            } else {
                                Some(request)
                            };
                            if let Some(argument) = argument {
                                action.try_execute_with_argument_and_view(
                                    context,
                                    argument,
                                    action_request,
                                    phase,
                                )
                            } else {
                                action.try_execute_with_view(context, action_request, phase)
                            }
                            .map_err(|error| {
                                let failure = crate::ActionFailure::into_transaction_error(error);
                                if let Some(observer) = observer {
                                    let diagnostic = crate::ExtensionFailureObservation {
                                        transaction_id,
                                        phase: phase as u8,
                                        rule_id: rule.id,
                                        kind: crate::ExtensionFailureKind::Action,
                                        context: crate::ExtensionFailureContext { selector: None },
                                        selector: &[],
                                        error: &failure,
                                    };
                                    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
                                        || observer.on_extension_failure(diagnostic),
                                    ));
                                    let event = crate::ActionFailureObservation {
                                        transaction_id,
                                        phase: phase as u8,
                                        rule_id: rule.id,
                                    };
                                    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
                                        || observer.on_action_failure(event),
                                    ));
                                }
                                failure
                            })?;
                        }
                        // Native 3.0.17 accepts this control as a generic Action; it
                        // has no observable effect on its transaction.
                        RuleAction::ForceRequestBodyVariable => {}
                        RuleAction::SetRequestBodyAccess(access) => {
                            state.request_body_access = Some(*access);
                        }
                        RuleAction::RequestBodyProcessorUrlEncoded => {
                            *request_body_processor = "URLENCODED".to_owned();
                        }
                        RuleAction::RequestBodyProcessorXml => {
                            *request_body_processor = "XML".to_owned();
                        }
                        RuleAction::RequestBodyProcessorJson => {
                            *request_body_processor = "JSON".to_owned();
                        }
                        RuleAction::Skip { count } => {
                            skip_remaining = *count;
                            state.set_skip_remaining(skip_remaining);
                        }
                        RuleAction::SkipAfter { marker } => skip_to_marker = Some(marker.clone()),
                        RuleAction::RemoveByTag { tag } => removed_rule_tags.push(tag.clone()),
                        RuleAction::RemoveTargetByTag { tag, target } => removed_targets.push(
                            crate::RuntimeTargetRemoval::Tag(tag.clone(), target.clone()),
                        ),
                        RuleAction::RemoveTargetById { id, target } => removed_targets
                            .push(crate::RuntimeTargetRemoval::Id(*id, target.clone())),
                        RuleAction::SetAuditEngine(mode) => *audit_override = Some(*mode),
                        RuleAction::SetRuleEngine(new_mode) => *mode = *new_mode,
                        RuleAction::ModifyAuditPart { part, add } => {
                            let parts = audit_parts.get_or_insert_with(Vec::new);
                            if *add {
                                if !parts.contains(part) {
                                    parts.push(*part);
                                }
                            } else {
                                parts.retain(|candidate| candidate != part);
                            }
                        }
                        RuleAction::RemoveById { ids, ranges } => {
                            removed_rule_ids.push((ids.clone(), ranges.clone()))
                        }
                        RuleAction::SetVar { expression } => {
                            // Chain actions were already applied at their matching member.
                            if is_chain
                                && [
                                    b"setvar:GLOBAL.".as_slice(),
                                    b"setvar:GLOBAL:",
                                    b"setvar:!GLOBAL.",
                                    b"setvar:!GLOBAL:",
                                    b"setvar:SESSION.",
                                    b"setvar:SESSION:",
                                    b"setvar:!SESSION.",
                                    b"setvar:!SESSION:",
                                ]
                                .iter()
                                .any(|p| {
                                    expression
                                        .get(..p.len())
                                        .is_some_and(|v| v.eq_ignore_ascii_case(p))
                                })
                            {
                                continue;
                            }
                            if !is_chain
                                && state.apply_persistent_setvar(
                                    expression,
                                    matched.as_ref().map(|(v, n)| (v.as_slice(), n.as_slice())),
                                    request,
                                    global_binding,
                                    global_collection_key.as_deref().unwrap_or(""),
                                )?
                            {
                                continue;
                            }
                            // TX scalar assignments may consume the currently selected
                            // GLOBAL member, as used by ordinary message/readback rules.
                            if let Some(rest) = expression
                                .get(..10)
                                .filter(|p| p.eq_ignore_ascii_case(b"setvar:TX."))
                                .map(|_| &expression[10..])
                                && let Ok(text) = std::str::from_utf8(rest)
                                && let Ok(Some(separator)) =
                                    crate::action_list::assignment_separator(text)
                            {
                                let (name, rhs) = (&rest[..separator], &rest[separator + 1..]);
                                if rhs.windows(9).any(|w| w.eq_ignore_ascii_case(b"%{GLOBAL."))
                                    || rhs.windows(10).any(|w| {
                                        w.eq_ignore_ascii_case(b"%{SESSION.")
                                            || w.eq_ignore_ascii_case(b"%{SESSION:")
                                    })
                                {
                                    let name = std::str::from_utf8(name).map_err(|_| {
                                        StateError::InvalidSetVar(
                                            String::from_utf8_lossy(expression).into_owned(),
                                        )
                                    })?;
                                    let value = state.expand_global_setvar_value(
                                        rhs,
                                        matched.as_ref().map(|(v, n)| (v.as_slice(), n.as_slice())),
                                        Some(request.method()),
                                        Some(request),
                                        global_binding,
                                        global_collection_key.as_deref().unwrap_or(""),
                                    )?;
                                    state.set_resolved_rule_bytes(name, value)?;
                                    continue;
                                }
                            }
                            let observed_tx_deletion = if tx_regex_matches.is_empty() && !is_chain {
                                expression
                                    .get(..11)
                                    .filter(|p| p.eq_ignore_ascii_case(b"setvar:!TX."))
                                    .map(|_| &expression[11..])
                                    .filter(|name| {
                                        !name.is_empty()
                                            && name
                                                .iter()
                                                .all(|b| b.is_ascii_alphanumeric() || *b == b'_')
                                    })
                                    .and_then(|name| std::str::from_utf8(name).ok())
                                    .and_then(|name| {
                                        crate::state::normalize_name_for_observer(name).ok()
                                    })
                                    .map(|name| (name, false))
                            } else {
                                None
                            };
                            let observed_tx_deletion = if let Some((name, _)) = observed_tx_deletion
                            {
                                Some((name.clone(), state.get(&name)?.is_some()))
                            } else {
                                None
                            };
                            // Observe only literal ordinary TX assignments (no macros,
                            // arithmetic, regex candidates, chains, or other collections).
                            let observed_tx = if tx_regex_matches.is_empty() && !is_chain {
                                literal_tx_assignment(expression)
                            } else {
                                None
                            };
                            // A negative literal RESOURCE member removes that member
                            // from the retained binding; it is distinct from assigning
                            // an empty value and from the TX/GLOBAL deletion paths.
                            if let Some(name) = expression
                                .get(..17)
                                .filter(|p| p.eq_ignore_ascii_case(b"setvar:!RESOURCE."))
                                .map(|_| &expression[17..])
                            {
                                let name = std::str::from_utf8(name).map_err(|_| {
                                    StateError::InvalidSetVar(
                                        String::from_utf8_lossy(expression).into_owned(),
                                    )
                                })?;
                                if name.is_empty()
                                    || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                                {
                                    return Err(StateError::InvalidSetVar(
                                        String::from_utf8_lossy(expression).into_owned(),
                                    )
                                    .into());
                                }
                                // The RESOURCE binding raised by initcol is committed after
                                // this action list. A clear with no prior binding is a native
                                // no-op, including when the only binding is pending here.
                                if resource_collection_key.is_none() {
                                    continue;
                                }
                                let Some(key) = resource_collection_key.as_deref() else {
                                    continue;
                                };
                                let member = name.to_ascii_lowercase();
                                resources
                                    .bind_rule_key(key)
                                    .unset(&member)
                                    .map_err(StateError::from)?;
                                if key.is_empty() {
                                    collections
                                        .unset_unbound_resource(&member)
                                        .map_err(StateError::from)?;
                                }
                                continue;
                            }
                            // RESOURCE is keyed by the transaction's retained initcol
                            // binding. Restrict assignment to literal members and the
                            // existing byte-value expansion path.
                            let resource_setvar = expression
                                .get(..7)
                                .filter(|p| p.eq_ignore_ascii_case(b"setvar:"))
                                .map(|_| &expression[7..])
                                .filter(|rest| {
                                    rest.get(..9).is_some_and(|p| {
                                        p.eq_ignore_ascii_case(b"RESOURCE.")
                                            || p.eq_ignore_ascii_case(b"RESOURCE:")
                                    })
                                });
                            if let Some(rest) = resource_setvar {
                                let tail = &rest[9..];
                                let separator =
                                    tail.iter().position(|b| *b == b'=').ok_or_else(|| {
                                        StateError::InvalidSetVar(
                                            String::from_utf8_lossy(expression).into_owned(),
                                        )
                                    })?;
                                let (name, operand) = (&tail[..separator], &tail[separator + 1..]);
                                let name = std::str::from_utf8(name).map_err(|_| {
                                    StateError::InvalidSetVar(
                                        String::from_utf8_lossy(expression).into_owned(),
                                    )
                                })?;
                                if name.is_empty()
                                    || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                                {
                                    return Err(StateError::InvalidSetVar(
                                        String::from_utf8_lossy(expression).into_owned(),
                                    )
                                    .into());
                                }
                                let value = match state.expand_logdata_for_rule(
                                    operand,
                                    matched
                                        .as_ref()
                                        .map(|(value, name)| (value.as_slice(), name.as_slice())),
                                    matched
                                        .as_ref()
                                        .map(|(value, name)| (value.as_slice(), name.as_slice())),
                                    Some(request.method()),
                                    request,
                                    (
                                        global_binding,
                                        global_collection_key.as_deref().unwrap_or(""),
                                        rule.revision.as_deref(),
                                        collections,
                                        resources,
                                        ip_collection_key.as_deref(),
                                        resource_collection_key.as_deref(),
                                    ),
                                ) {
                                    Ok(value) => value,
                                    // ModSecurity expands an absent TX macro to empty text in an
                                    // ordinary RESOURCE setvar operand. Keep missing-variable
                                    // failures for conditions and all other variable accesses.
                                    Err(StateError::MissingVariable(_)) => Vec::new(),
                                    Err(error) => return Err(error.into()),
                                };
                                let relative =
                                    operand.first().is_some_and(|b| *b == b'+' || *b == b'-');
                                let member = name.to_ascii_lowercase();
                                if let Some(key) = resource_collection_key.as_deref() {
                                    let binding = resources.bind_rule_key(key);
                                    if relative {
                                        binding
                                            .add_numeric_operand(&member, &value)
                                            .map_err(StateError::from)?;
                                        if key.is_empty() {
                                            collections
                                                .add_unbound_resource_numeric(&member, &value)
                                                .map_err(StateError::from)?;
                                        }
                                    } else {
                                        binding
                                            .set(member.clone(), value.clone())
                                            .map_err(StateError::from)?;
                                        if key.is_empty() {
                                            collections
                                                .set_unbound_resource(&member, value)
                                                .map_err(StateError::from)?;
                                        }
                                    }
                                } else {
                                    if relative {
                                        collections
                                            .add_unbound_resource_numeric(&member, &value)
                                            .map_err(StateError::from)?;
                                    } else {
                                        collections
                                            .set_unbound_resource(&member, value)
                                            .map_err(StateError::from)?;
                                    }
                                }
                                continue;
                            }
                            if !tx_regex_matches.is_empty() {
                                for (candidate_index, (matched_value, matched_name)) in
                                    tx_regex_matches.iter().enumerate()
                                {
                                    if tx_union_capture_replay
                                        && let Some(Some(values)) =
                                            tx_union_captures.get(candidate_index)
                                    {
                                        for (name, value) in values {
                                            state.set_bytes(name, value.clone())?;
                                        }
                                    }
                                    let key = ip_collection_key.as_deref().unwrap_or("");
                                    if let Some(rest) = expression
                                        .get(..7)
                                        .filter(|p| p.eq_ignore_ascii_case(b"setvar:"))
                                        .map(|_| &expression[7..])
                                        && rest
                                            .get(..3)
                                            .is_some_and(|p| p.eq_ignore_ascii_case(b"IP."))
                                    {
                                        let tail = &rest[3..];
                                        let separator = tail
                                            .iter()
                                            .position(|b| *b == b'=')
                                            .ok_or_else(|| {
                                                StateError::InvalidSetVar(
                                                    String::from_utf8_lossy(expression)
                                                        .into_owned(),
                                                )
                                            })?;
                                        let (name, operand) =
                                            (&tail[..separator], &tail[separator + 1..]);
                                        let context =
                                            (matched_value.as_slice(), matched_name.as_slice());
                                        let name = if name.eq_ignore_ascii_case(b"%{MATCHED_VAR}") {
                                            context.0.to_vec()
                                        } else {
                                            name.to_vec()
                                        };
                                        let name = std::str::from_utf8(&name).map_err(|_| {
                                            StateError::InvalidSetVar(
                                                String::from_utf8_lossy(expression).into_owned(),
                                            )
                                        })?;
                                        if name.is_empty()
                                            || !name
                                                .bytes()
                                                .all(|b| b.is_ascii_alphanumeric() || b == b'_')
                                        {
                                            return Err(StateError::InvalidSetVar(
                                                String::from_utf8_lossy(expression).into_owned(),
                                            )
                                            .into());
                                        }
                                        let expanded = state.expand_ip_assignment_value(
                                            operand,
                                            Some(context),
                                            request,
                                            ip_assignment_context,
                                        )?;
                                        collections
                                            .store_or_update(
                                                Collection::Ip,
                                                crate::collections::ip_storage_key(key, name),
                                                expanded,
                                            )
                                            .map_err(StateError::from)?;
                                        continue;
                                    }
                                    apply_assignment(
                                        state,
                                        &rule.assignment_variables,
                                        extension_context,
                                        expression,
                                        Some((matched_value.as_slice(), matched_name.as_slice())),
                                        Some(request.method()),
                                        Some(request),
                                        crate::state::AssignmentMacroContext {
                                            ordinary_rule: rule.inventory_kind
                                                != Some(crate::EnrolledRuleKind::SecAction),
                                            allow_rule_hyphen: true,
                                            rule_message: (rule.inventory_kind
                                                != Some(crate::EnrolledRuleKind::SecAction))
                                            .then(|| assignment_message.map(str::as_bytes))
                                            .flatten(),
                                            rule_logdata: (rule.inventory_kind
                                                != Some(crate::EnrolledRuleKind::SecAction))
                                            .then(|| assignment_logdata.map(str::as_bytes))
                                            .flatten(),
                                            rule_revision: rule
                                                .revision
                                                .as_deref()
                                                .map(str::as_bytes),
                                            rule_id: Some(rule.id),
                                            rule_severity: rule.severity.as_ref(),
                                            duration_start: Some(process_cpu_start),
                                        },
                                    )?;
                                }
                                continue;
                            } else {
                                let key = ip_collection_key.as_deref().unwrap_or("");
                                let ip_setvar = expression
                                    .get(..7)
                                    .filter(|p| p.eq_ignore_ascii_case(b"setvar:"))
                                    .map(|_| &expression[7..])
                                    .filter(|rest| {
                                        rest.get(..3)
                                            .is_some_and(|p| p.eq_ignore_ascii_case(b"IP."))
                                    });
                                if let Some(rest) = ip_setvar {
                                    let tail = &rest[3..];
                                    let separator =
                                        tail.iter().position(|b| *b == b'=').ok_or_else(|| {
                                            StateError::InvalidSetVar(
                                                String::from_utf8_lossy(expression).into_owned(),
                                            )
                                        })?;
                                    let (name, operand) =
                                        (&tail[..separator], &tail[separator + 1..]);
                                    let matched_context = matched
                                        .as_ref()
                                        .map(|(value, name)| (value.as_slice(), name.as_slice()));
                                    let name = if name.eq_ignore_ascii_case(b"%{MATCHED_VAR}") {
                                        matched_context
                                            .map(|(value, _)| value.to_vec())
                                            .ok_or_else(|| {
                                                StateError::MissingVariable(
                                                    "MATCHED_VAR".to_owned(),
                                                )
                                            })?
                                    } else {
                                        name.to_vec()
                                    };
                                    let name = std::str::from_utf8(&name).map_err(|_| {
                                        StateError::InvalidSetVar(
                                            String::from_utf8_lossy(expression).into_owned(),
                                        )
                                    })?;
                                    if name.is_empty()
                                        || !name
                                            .bytes()
                                            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
                                    {
                                        return Err(StateError::InvalidSetVar(
                                            String::from_utf8_lossy(expression).into_owned(),
                                        )
                                        .into());
                                    }
                                    let expanded = state.expand_ip_assignment_value(
                                        operand,
                                        matched_context,
                                        request,
                                        ip_assignment_context,
                                    )?;
                                    collections
                                        .store_or_update(
                                            Collection::Ip,
                                            crate::collections::ip_storage_key(key, name),
                                            expanded,
                                        )
                                        .map_err(StateError::from)?;
                                } else {
                                    // A standalone argument/header collection is reduced to one rule match,
                                    // while each successful query candidate carries its own TX effect context.
                                    // The fallback collection replay must honor the same
                                    // provenance barrier as the explicit schedule above.
                                    let header_effects: Vec<_> = if let Some((value, name)) =
                                        replay_context
                                    {
                                        vec![(value.as_slice(), name.as_slice())]
                                    } else if !phase_default
                                        && !is_chain
                                        && is_ordinary_tx_setvar(expression)
                                        && !matched_values.is_empty()
                                        && (replay_count
                                            || matches!(rule.condition,
                                                RuleCondition::RequestVariables { ref selectors, .. }
                                                    if selectors.iter().all(|selector| {
                                                        ["REQUEST_HEADERS", "RESPONSE_HEADERS", "REQUEST_HEADERS_NAMES", "RESPONSE_HEADERS_NAMES", "ARGS", "ARGS_GET", "ARGS_POST"].iter().any(|family| {
                                                            selector.eq_ignore_ascii_case(family)
                                                                || selector.as_bytes().get(..family.len() + 1).is_some_and(|prefix| {
                                                                    prefix[..family.len()].eq_ignore_ascii_case(family.as_bytes())
                                                                        && prefix.get(family.len()) == Some(&b':')
                                                                })
                                                        })
                                                    })
                                            ))
                                    {
                                        {
                                            let effect_order =
                                                if response_header_pattern_selector(rule)
                                                    || header_projection
                                                        .is_some_and(|header| header.pattern)
                                                {
                                                    if header_projection.is_some_and(|header| {
                                                        header.response && header.pattern
                                                    }) {
                                                        header_pattern_indices(
                                                            matched_values,
                                                            request
                                                                .response_headers()
                                                                .unwrap_or_default(),
                                                        )
                                                    } else {
                                                        native_order_indices(matched_values)
                                                    }
                                                } else {
                                                    (0..matched_values.len()).collect()
                                                };
                                            let mut effects: Vec<_> = effect_order
                                                .iter()
                                                .map(|index| {
                                                    let (value, name) = &matched_values[*index];
                                                    (value.as_slice(), name.as_slice())
                                                })
                                                .collect();
                                            if header_projection.is_some_and(|header| {
                                                header.names && header.keyed && !header.pattern
                                            }) {
                                                effects.reverse();
                                            }
                                            let keyed_response = matches!(rule.condition,
                                                RuleCondition::RequestVariables { ref selectors, .. }
                                                    if selectors.iter().all(|s| s.split_once(':').is_some_and(|(f,k)| f.eq_ignore_ascii_case("RESPONSE_HEADERS") && !k.is_empty() && !(k.starts_with('/') && k.ends_with('/'))))
                                            );
                                            if keyed_response {
                                                // Replay duplicate candidates in native order as complete
                                                // value/name pairs; reversing values alone corrupts the
                                                // association observed by MATCHED_VAR_NAME macros.
                                                let mut done = vec![false; effects.len()];
                                                for start in 0..effects.len() {
                                                    if done[start] {
                                                        continue;
                                                    }
                                                    let key = effects[start].1;
                                                    let indexes: Vec<_> = effects
                                                        .iter()
                                                        .enumerate()
                                                        .filter_map(|(i, (_, name))| {
                                                            name.eq_ignore_ascii_case(key)
                                                                .then_some(i)
                                                        })
                                                        .collect();
                                                    for pair in 0..indexes.len() / 2 {
                                                        effects.swap(
                                                            indexes[pair],
                                                            indexes[indexes.len() - 1 - pair],
                                                        );
                                                    }
                                                    for index in indexes {
                                                        done[index] = true;
                                                    }
                                                }
                                            }
                                            // The native keyed request-header selector
                                            // retains the normal first match, but TX
                                            // writes replay candidates in reverse order.
                                            let keyed_request_header = matches!(rule.condition,
                                                RuleCondition::RequestVariables { ref selectors, .. }
                                                    if selectors.iter().all(|selector| {
                                                        selector.split_once(':').is_some_and(|(family, key)| {
                                                            family.eq_ignore_ascii_case("REQUEST_HEADERS") && !key.is_empty()
                                                                && !(selectors.len() == 1
                                                                    && !rule.multi_match
                                                                    && matches!(rule.condition, RuleCondition::RequestVariables { negated: false, .. })
                                                                    && key.len() >= 2
                                                                    && key.starts_with('/')
                                                                    && key.ends_with('/') )
                                                        })
                                                    })
                                            );
                                            if keyed_request_header {
                                                // Preserve selector/candidate interleaving across
                                                // different header names. Native replay reverses
                                                // duplicates within a key, not the flattened union.
                                                let mut done = vec![false; effects.len()];
                                                for start in 0..effects.len() {
                                                    if done[start] {
                                                        continue;
                                                    }
                                                    let key = effects[start].1;
                                                    let indexes: Vec<_> = effects
                                                        .iter()
                                                        .enumerate()
                                                        .filter_map(|(i, (_, name))| {
                                                            name.eq_ignore_ascii_case(key)
                                                                .then_some(i)
                                                        })
                                                        .collect();
                                                    let candidates: Vec<_> = indexes
                                                        .iter()
                                                        .map(|&i| effects[i])
                                                        .rev()
                                                        .collect();
                                                    for (&i, candidate) in
                                                        indexes.iter().zip(candidates)
                                                    {
                                                        effects[i] = candidate;
                                                        done[i] = true;
                                                    }
                                                }
                                            }
                                            effects
                                        }
                                    } else {
                                        Vec::new()
                                    };
                                    if header_effects.is_empty() {
                                        apply_assignment(
                                            state,
                                            &rule.assignment_variables,
                                            extension_context,
                                            expression,
                                            matched.as_ref().map(|(value, name)| {
                                                (value.as_slice(), name.as_slice())
                                            }),
                                            Some(request.method()),
                                            Some(request),
                                            crate::state::AssignmentMacroContext {
                                                ordinary_rule: rule.inventory_kind
                                                    != Some(crate::EnrolledRuleKind::SecAction),
                                                allow_rule_hyphen: true,
                                                rule_message: (rule.inventory_kind
                                                    != Some(crate::EnrolledRuleKind::SecAction))
                                                .then(|| assignment_message.map(str::as_bytes))
                                                .flatten(),
                                                rule_logdata: (rule.inventory_kind
                                                    != Some(crate::EnrolledRuleKind::SecAction))
                                                .then(|| assignment_logdata.map(str::as_bytes))
                                                .flatten(),
                                                rule_revision: rule
                                                    .revision
                                                    .as_deref()
                                                    .map(str::as_bytes),
                                                rule_id: Some(rule.id),
                                                rule_severity: rule.severity.as_ref(),
                                                duration_start: Some(process_cpu_start),
                                            },
                                        )?;
                                    } else {
                                        for context in header_effects {
                                            apply_assignment(
                                                state,
                                                &rule.assignment_variables,
                                                extension_context,
                                                expression,
                                                Some(context),
                                                Some(request.method()),
                                                Some(request),
                                                crate::state::AssignmentMacroContext {
                                                    ordinary_rule: rule.inventory_kind
                                                        != Some(crate::EnrolledRuleKind::SecAction),
                                                    allow_rule_hyphen: true,
                                                    rule_message: (rule.inventory_kind
                                                        != Some(
                                                            crate::EnrolledRuleKind::SecAction,
                                                        ))
                                                    .then(|| assignment_message.map(str::as_bytes))
                                                    .flatten(),
                                                    rule_logdata: (rule.inventory_kind
                                                        != Some(
                                                            crate::EnrolledRuleKind::SecAction,
                                                        ))
                                                    .then(|| assignment_logdata.map(str::as_bytes))
                                                    .flatten(),
                                                    rule_revision: rule
                                                        .revision
                                                        .as_deref()
                                                        .map(str::as_bytes),
                                                    rule_id: Some(rule.id),
                                                    rule_severity: rule.severity.as_ref(),
                                                    duration_start: Some(process_cpu_start),
                                                },
                                            )?;
                                        }
                                    }
                                }
                            }
                            if let (Some((name, _)), Some(observer)) = (observed_tx, observer) {
                                let name = std::str::from_utf8(name).ok();
                                if let Some(name) = name
                                    && let Ok(normalized) =
                                        crate::state::normalize_name_for_observer(name)
                                {
                                    // Report the expanded bytes now available in TX state.
                                    if let Some(value) = state.get(&normalized)? {
                                        let event = crate::TxAssignment {
                                            transaction_id,
                                            phase,
                                            rule_id: Some(rule.id),
                                            name: &normalized,
                                            value,
                                        };
                                        let _ = std::panic::catch_unwind(
                                            std::panic::AssertUnwindSafe(|| {
                                                if let Some((member_position, member_id)) =
                                                    interior_commit
                                                {
                                                    observer.on_chain_tx_assignment(
                                                        crate::ChainTxAssignment {
                                                            transaction_id,
                                                            phase,
                                                            rule_id: Some(member_id),
                                                            member_position,
                                                            name: event.name,
                                                            value: event.value,
                                                        },
                                                    );
                                                } else {
                                                    observer.on_tx_assignment(event);
                                                }
                                            }),
                                        );
                                    }
                                }
                            }
                            if let (Some((name, true)), Some(observer)) =
                                (observed_tx_deletion, observer)
                            {
                                let event = crate::TxDeletion {
                                    transaction_id,
                                    phase,
                                    rule_id: Some(rule.id),
                                    name: &name,
                                };
                                let _ =
                                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                        observer.on_tx_deletion(event)
                                    }));
                            }
                        }
                        RuleAction::ExpireVar { expression } => {
                            // Expiry is attached to the exact key/member selected by the
                            // transaction's successful collection binding.
                            let invalid = || {
                                StateError::InvalidSetVar(format!(
                                    "expirevar:{}",
                                    String::from_utf8_lossy(expression)
                                ))
                            };
                            let (namespace, rest) = [
                                b"ip.".as_slice(),
                                b"global.".as_slice(),
                                b"resource.".as_slice(),
                            ]
                            .into_iter()
                            .find_map(|prefix| {
                                expression
                                    .get(..prefix.len())
                                    .filter(|p| p.eq_ignore_ascii_case(prefix))
                                    .map(|_| {
                                        (
                                            &expression[..prefix.len() - 1],
                                            &expression[prefix.len()..],
                                        )
                                    })
                            })
                            .ok_or_else(invalid)?;
                            let separator =
                                rest.iter().position(|b| *b == b'=').ok_or_else(invalid)?;
                            let (name, seconds) = (&rest[..separator], &rest[separator + 1..]);
                            if name.is_empty()
                                || !name.iter().all(|b| b.is_ascii_alphanumeric() || *b == b'_')
                                || seconds.is_empty()
                                || !seconds.iter().all(u8::is_ascii_digit)
                            {
                                return Err(invalid().into());
                            }
                            let seconds = std::str::from_utf8(seconds)
                                .map_err(|_| invalid())?
                                .parse::<u64>()
                                .map_err(|_| invalid())?;
                            // ModSecurity v3.0.17 recognizes the GLOBAL expiry
                            // namespace only in lowercase. Other action namespaces
                            // retain their existing case-insensitive handling.
                            if !(namespace.eq_ignore_ascii_case(b"global")
                                && namespace != b"global")
                            {
                                if message_record.is_some()
                                    && let Some(template) = rule
                                        .action_update_logdata
                                        .as_ref()
                                        .or(rule.logdata.as_ref())
                                {
                                    for part in crate::retained_text::parts(template.as_bytes()) {
                                        let part = part.map_err(|message| {
                                            StateError::InvalidMacro(message.to_owned())
                                        })?;
                                        let crate::retained_text::Part::Macro(token) = part else {
                                            continue;
                                        };
                                        let selector = &token[2..token.len() - 1];
                                        let Some(separator) = selector
                                            .iter()
                                            .position(|byte| matches!(byte, b'.' | b':'))
                                        else {
                                            continue;
                                        };
                                        if !selector[..separator].eq_ignore_ascii_case(namespace)
                                            || !selector[separator + 1..].eq_ignore_ascii_case(name)
                                            || captured_logdata.contains_key(token)
                                        {
                                            continue;
                                        }
                                        let bytes = state.expand_logdata_for_rule(
                                            token,
                                            None,
                                            None,
                                            Some(request.method()),
                                            request,
                                            (
                                                global_binding,
                                                global_collection_key.as_deref().unwrap_or(""),
                                                rule.revision.as_deref(),
                                                collections,
                                                resources,
                                                ip_collection_key.as_deref(),
                                                resource_collection_key.as_deref(),
                                            ),
                                        )?;
                                        captured_logdata.insert(token.to_vec(), bytes);
                                    }
                                }
                                let now = std::time::SystemTime::now();
                                let member = String::from_utf8_lossy(name).to_ascii_lowercase();
                                let ttl = std::time::Duration::from_secs(seconds);
                                if namespace.eq_ignore_ascii_case(b"ip") {
                                    collections
                                        .set_expiry_after(
                                            Collection::Ip,
                                            crate::collections::ip_storage_key(
                                                ip_collection_key.as_deref().unwrap_or(""),
                                                &member,
                                            ),
                                            now,
                                            ttl,
                                        )
                                        .map_err(StateError::from)?;
                                } else if namespace.eq_ignore_ascii_case(b"global") {
                                    global_binding
                                        .set_rule_expiry_after(
                                            global_collection_key.as_deref().unwrap_or(""),
                                            &member,
                                            now,
                                            ttl,
                                        )
                                        .map_err(StateError::from)?;
                                } else {
                                    let key =
                                        resource_collection_key.as_deref().ok_or_else(invalid)?;
                                    resources
                                        .bind_rule_key(key)
                                        .set_rule_expiry_after(&member, now, ttl)
                                        .map_err(StateError::from)?;
                                }
                            }
                        }
                        RuleAction::Capture => {}
                        RuleAction::InitIp { key } => {
                            let expanded = match state.expand_bytes_with_request(
                                key,
                                None,
                                Some(request.method()),
                                Some(request),
                            ) {
                                Ok(expanded) => expanded,
                                Err(StateError::MissingVariable(_)) => continue,
                                Err(error) => return Err(TransactionError::State(error)),
                            };
                            // Native v3.0.17 leaves the current binding unchanged
                            // when a macro source is absent (empty expansion).
                            if expanded.is_empty() {
                                continue;
                            }
                            let key = String::from_utf8(expanded)
                                .map_err(|_| StateError::InvalidCollectionKey)?;
                            let display_key = if web_app_id.is_empty() {
                                key.clone()
                            } else {
                                format!("{web_app_id}:{key}")
                            };
                            let storage_key = if web_app_id.is_empty() {
                                key
                            } else {
                                format!(
                                    "{}:{key}",
                                    crate::collections::scoped_ip_namespace(web_app_id)
                                )
                            };
                            pending_ip_key = Some((storage_key, display_key));
                        }
                        RuleAction::InitGlobal { key } => {
                            pending_global_key = Some(key.clone());
                        }
                        RuleAction::InitResource { key } => {
                            let expanded = state.expand_resource_key(
                                key,
                                Some(request.method()),
                                Some(request),
                            )?;
                            pending_resource_key = Some(
                                String::from_utf8(expanded)
                                    .map_err(|_| StateError::InvalidCollectionKey)?,
                            );
                        }
                        RuleAction::SetResourceKey { key } => {
                            let expanded = state.expand_resource_key(
                                key,
                                Some(request.method()),
                                Some(request),
                            )?;
                            // ModSecurity 3.0.17 treats an absent macro expansion
                            // as selection of the empty RESOURCE key. Literal
                            // empty arguments are rejected during rule loading.
                            let key = String::from_utf8(expanded)
                                .map_err(|_| StateError::InvalidCollectionKey)?;
                            pending_resource_key = Some(key);
                        }
                        RuleAction::SetUserId { id } => {
                            let expanded = state.expand_resource_key(
                                id,
                                Some(request.method()),
                                Some(request),
                            )?;
                            state.user_id = Some(expanded);
                        }
                        RuleAction::SetSessionId { id } => {
                            let expanded = state.expand_resource_key(
                                id,
                                Some(request.method()),
                                Some(request),
                            )?;
                            let label = String::from_utf8(expanded.clone())
                                .map_err(|_| StateError::InvalidCollectionKey)?;
                            global_binding
                                .set_session_for(&label, "sessionid", expanded.clone())
                                .map_err(StateError::from)?;
                            state.session_id = global_binding
                                .get_session_for(&label, "sessionid")
                                .map_err(StateError::from)?;
                        }
                        RuleAction::Deny { status } => {
                            if *mode == RuleEngineMode::On {
                                if let Some(observer) = observer {
                                    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
                                        || {
                                            observer.on_rule_context(crate::RuleObservation {
                                                transaction_id,
                                                phase,
                                                rule: crate::RuleEvent {
                                                    rule_id: rule.id,
                                                    matched: true,
                                                    intervention: Some(*status),
                                                },
                                            })
                                        },
                                    ));
                                }
                                if let Some(message) = message_record.take() {
                                    message_match_reasons.push(retained_match_reason(
                                        rule,
                                        request.method(),
                                        matched_values,
                                        &argument_substring_matches,
                                    ));
                                    messages.push(message);
                                    state
                                        .ordinary_retained
                                        .push(messages[messages.len() - 1].clone());
                                    state.audit_message_facts.push(
                                        crate::audit_message::RetainedFacts {
                                            origin: rule.message_origin.clone(),
                                            phase,
                                            disruptive: true,
                                            unconditional: matches!(
                                                rule.condition,
                                                RuleCondition::Always
                                            ),
                                            text: None,
                                            tags: None,
                                            reason: retained_match_reason(
                                                rule,
                                                request.method(),
                                                matched_values,
                                                &argument_substring_matches,
                                            ),
                                        },
                                    );
                                    state.ordinary_server_log.push(false);
                                    state.ordinary_logdata.push(None);
                                    message_logdata_bytes.push(None);
                                    message_text_bytes.push(None);
                                    message_tag_bytes.push(None);
                                    message_contexts.push(crate::RuleMessageContext {
                                        transaction_id,
                                        phase,
                                        decision: crate::RuleMessageDecision::Deny,
                                        status: Some(*status),
                                        origin: rule.message_origin.clone(),
                                    });
                                }
                                if let Some((key, display_key)) = pending_ip_key.take() {
                                    *ip_collection_key = Some(key);
                                    *ip_collection_display_key = Some(display_key);
                                }
                                if let Some(key) = pending_resource_key.take() {
                                    *resource_collection_key = Some(key);
                                }
                                return Ok(Outcome::Deny {
                                    status: *status,
                                    rule_id: rule.id,
                                });
                            }
                        }
                        RuleAction::Redirect {
                            path,
                            status,
                            expand,
                        } => {
                            if *mode == RuleEngineMode::On {
                                let path = if *expand {
                                    let expanded = state.expand_bytes_with_request(
                                        path.as_bytes(),
                                        None,
                                        Some(request.method()),
                                        Some(request),
                                    )?;
                                    String::from_utf8(expanded).map_err(|_| {
                                        StateError::InvalidMacro(
                                            "non-UTF-8 redirect destination".to_owned(),
                                        )
                                    })?
                                } else {
                                    let expanded = state.expand_logdata_for_rule(
                                        path.as_bytes(),
                                        matched.as_ref().map(|(value, name)| {
                                            (value.as_slice(), name.as_slice())
                                        }),
                                        matched.as_ref().map(|(value, name)| {
                                            (value.as_slice(), name.as_slice())
                                        }),
                                        Some(request.method()),
                                        request,
                                        (
                                            global_binding,
                                            global_collection_key.as_deref().unwrap_or(""),
                                            rule.revision.as_deref(),
                                            collections,
                                            resources,
                                            ip_collection_key.as_deref(),
                                            resource_collection_key.as_deref(),
                                        ),
                                    )?;
                                    let path = String::from_utf8_lossy(&expanded);
                                    // Native returns a C string; embedded NUL terminates host data.
                                    let path = path.split('\0').next().unwrap_or("");

                                    path.to_owned()
                                };
                                if let Some(observer) = observer {
                                    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
                                        || {
                                            observer.on_redirect(crate::RedirectObservation {
                                                transaction_id,
                                                phase,
                                                rule_id: rule.id,
                                                status: *status,
                                                path: &path,
                                            })
                                        },
                                    ));
                                    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
                                        || {
                                            observer.on_rule_context(crate::RuleObservation {
                                                transaction_id,
                                                phase,
                                                rule: crate::RuleEvent {
                                                    rule_id: rule.id,
                                                    matched: true,
                                                    intervention: Some(*status),
                                                },
                                            })
                                        },
                                    ));
                                }
                                // A redirect interrupts subsequent rules, not this rule's
                                // final message actions. Save the expanded record below
                                // before returning the host intervention.
                                pending_redirect = Some(Outcome::Redirect {
                                    status: *status,
                                    rule_id: rule.id,
                                    path,
                                });
                            }
                        }
                    }
                }
                // Native v3.0.17 projects TX values after the matched rule's actions:
                // a setvar on this rule is visible in its own message.
                state.set_plural_matched(plural_projection);
                let mut retained_logdata_bytes = None;
                let mut retained_message_bytes = None;
                let mut retained_tags_bytes = None;
                let retained_message = if let Some(message) = message_record {
                    let mut message = if let Some(Some(frozen)) = pre_action_metadata.as_ref() {
                        // Keep the ordinary standalone record's own metadata frozen at
                        // the native pre-action projection point.
                        frozen.clone()
                    } else if let Some(template) = rule
                        .message
                        .as_ref()
                        .or(rule.action_update_message.as_ref())
                    {
                        let with_body_error = replace_macro_ascii_case_insensitive(
                            &replace_macro_ascii_case_insensitive(
                                template,
                                "%{REQBODY_ERROR_MSG}",
                                request_body_error_message.unwrap_or(""),
                            ),
                            "%{REQBODY_PROCESSOR_ERROR_MSG}",
                            request_body_processor_error_message.unwrap_or(""),
                        );
                        let with_duration = state.project_duration_text(
                            with_body_error.as_bytes(),
                            process_cpu_start,
                            true,
                        )?;
                        let expanded = expand_registered_logdata(
                            &with_duration,
                            &rule.logdata_variables,
                            request,
                            extension_context,
                            |chunk| {
                                state.expand_message_with_global(
                                    chunk,
                                    retained_metadata_match
                                        .as_ref()
                                        .or(matched.as_ref())
                                        .map(|(value, name)| (value.as_slice(), name.as_slice())),
                                    Some(request.method()),
                                    request,
                                    global_binding,
                                    global_collection_key.as_deref().unwrap_or(""),
                                    Some((
                                        collections,
                                        resources,
                                        ip_collection_key.as_deref(),
                                        resource_collection_key.as_deref(),
                                    )),
                                )
                            },
                        )?;
                        retained_message_bytes = Some(expanded.clone());
                        crate::RuleMessage {
                            message: Some(String::from_utf8_lossy(&expanded).into_owned()),
                            ..message
                        }
                    } else {
                        message
                    };
                    // Preserve bytes for messages created without a rule template
                    // (for example defaults installed by actions). Explicitly
                    // expanded templates above retain their original octets.
                    if retained_message_bytes.is_none() {
                        retained_message_bytes = message
                            .message
                            .as_deref()
                            .map(|text| text.as_bytes().to_vec());
                    }
                    if let Some(template) = rule
                        .action_update_logdata
                        .as_ref()
                        .or(rule.logdata.as_ref())
                    {
                        let with_body_error = replace_macro_ascii_case_insensitive(
                            &replace_macro_ascii_case_insensitive(
                                template,
                                "%{REQBODY_ERROR_MSG}",
                                request_body_error_message.unwrap_or(""),
                            ),
                            "%{REQBODY_PROCESSOR_ERROR_MSG}",
                            request_body_processor_error_message.unwrap_or(""),
                        );
                        // Ordinary retained logdata expands transaction-local body
                        // processor variables from the same state used by SecRule.
                        // In particular, an unset processor-error is empty, whereas
                        // a measured false value is the literal zero.
                        let with_processor =
                            with_body_error.replace("%{REQBODY_PROCESSOR}", request_body_processor);
                        let processor_error = match state.request_body_processor_error() {
                            Some(true) => "1",
                            Some(false) => "0",
                            None => "",
                        };
                        let with_processor_error =
                            with_processor.replace("%{REQBODY_PROCESSOR_ERROR}", processor_error);
                        let with_duration = state.project_duration_text(
                            with_processor_error.as_bytes(),
                            process_cpu_start,
                            false,
                        )?;
                        let expanded = expand_registered_logdata(
                            &with_duration,
                            &rule.logdata_variables,
                            request,
                            extension_context,
                            |chunk| {
                                let native_ordered_values = native_ordered_matches(matched_values);
                                let logdata_match = if !rule.chain
                                    && matched_values.len() > 1
                                    && response_header_pattern_selector(rule)
                                {
                                    // Native retained logdata for an ordinary patterned
                                    // response-value selector follows the final successful
                                    // value context. The scalar match used for TX and the
                                    // plural metadata projection have separate ordering.
                                    // Native retained logdata and TX replay follow
                                    // the same patterned response-header order.
                                    if header_projection
                                        .is_some_and(|header| header.response && header.pattern)
                                    {
                                        header_pattern_indices(
                                            matched_values,
                                            request.response_headers().unwrap_or_default(),
                                        )
                                        .last()
                                        .and_then(|index| matched_values.get(*index))
                                        .or(matched.as_ref())
                                    } else {
                                        native_ordered_values.last().or(matched.as_ref())
                                    }
                                } else if !rule.chain
                                    && matches!(
                                        &rule.condition,
                                        RuleCondition::TxSelected { regex: None, .. }
                                            | RuleCondition::TxSelected { negated: false, .. }
                                    )
                                {
                                    // Positive TX selections replay each successful candidate,
                                    // but the single retained log record observes the
                                    // final candidate. Do not change the scalar match or
                                    // the action replay list to select this metadata.
                                    tx_regex_matches.last().or(matched.as_ref())
                                } else {
                                    retained_metadata_match.as_ref().or(matched.as_ref())
                                };
                                crate::retained_text::expand(chunk, |token| {
                                    if let Some(bytes) = captured_logdata.get(token) {
                                        return Ok(bytes.clone());
                                    }
                                    state.expand_logdata_for_rule(
                                        token,
                                        logdata_match.map(|(value, name)| {
                                            (value.as_slice(), name.as_slice())
                                        }),
                                        retained_metadata_match.as_ref().or(matched.as_ref()).map(
                                            |(value, name)| (value.as_slice(), name.as_slice()),
                                        ),
                                        Some(request.method()),
                                        request,
                                        (
                                            global_binding,
                                            global_collection_key.as_deref().unwrap_or(""),
                                            rule.revision.as_deref(),
                                            collections,
                                            resources,
                                            ip_collection_key.as_deref(),
                                            resource_collection_key.as_deref(),
                                        ),
                                    )
                                })
                            },
                        )?;
                        message.logdata = Some(String::from_utf8_lossy(&expanded).into_owned());
                        // Retain ordinary logdata from every phase. A later phase may
                        // run after the host attaches response data, so its expanded
                        // bytes must remain available through the same occurrence API.
                        // Keep the occurrence bytes themselves: finalized H exposes
                        // this retained slice and must not mistake empty UTF-8 marker
                        // storage for the actual expanded value.
                        retained_logdata_bytes = Some(expanded);
                    }
                    if !rule.tags.is_empty() {
                        let mut tag_octets = Vec::with_capacity(rule.tags.len());
                        message.tags = rule
                            .tags
                            .iter()
                            .map(|template| {
                                state
                                    .expand_message_with_request(
                                        template.as_bytes(),
                                        if aggregate_argument_selector.is_some()
                                            || matches!(
                                                &rule.condition,
                                                RuleCondition::TxSelected { negated: false, .. }
                                            )
                                        {
                                            retained_metadata_match.as_ref().or(matched.as_ref())
                                        } else {
                                            matched.as_ref()
                                        }
                                        .map(|(value, name)| (value.as_slice(), name.as_slice())),
                                        Some(request.method()),
                                        request,
                                    )
                                    .map(|bytes| {
                                        tag_octets.push(bytes.clone());
                                        String::from_utf8_lossy(&bytes).into_owned()
                                    })
                            })
                            .collect::<Result<Vec<_>, _>>()?;
                        if phase != 0 {
                            retained_tags_bytes = Some(tag_octets);
                        }
                    } else if phase != 0 {
                        retained_tags_bytes = Some(Vec::new());
                    }
                    // Native omits a SecAction event when its declared message
                    // template expands to empty, whether the referenced TX member is
                    // absent or present-empty. This only affects the event: action
                    // effects have already run, and a SecRule's empty event remains.
                    if matches!(rule.condition, RuleCondition::Always)
                        && rule.message.is_some()
                        && message.message.as_deref() == Some("")
                    {
                        None
                    } else {
                        Some(message)
                    }
                } else {
                    None
                };
                let redirect_status = pending_redirect.as_ref().and_then(|outcome| {
                    if let Outcome::Redirect { status, .. } = outcome {
                        Some(*status)
                    } else {
                        None
                    }
                });
                let disruptive_redirect = canceled_redirect || redirect_status.is_some();
                if pending_redirect.is_none()
                    && let Some(observer) = observer
                {
                    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        observer.on_rule_context(crate::RuleObservation {
                            transaction_id,
                            phase,
                            rule: crate::RuleEvent {
                                rule_id: rule.id,
                                matched: true,
                                intervention: None,
                            },
                        })
                    }));
                }
                if ordinary_debug_rule(rule)
                    && let Some(outcomes) = rule_outcomes.as_deref_mut()
                {
                    outcomes.push((rule.id, true));
                }
                if let Some(message) = retained_message {
                    let repeat_count = if replay_count {
                        matched_values.len().max(1)
                    } else {
                        1
                    };
                    for _ in 0..repeat_count {
                        // Completed ordinary logged chains and early interior rounds
                        // are saved in the same order as their host deliveries. Keep
                        // the existing audit-only unchained gate independent of the
                        // legacy messages view.
                        if ordinary_delivery_log
                            && (rule.log || (!rule.chain && !rule.continuation_member))
                        {
                            state.ordinary_relevant |= message.audit_logging != Some(false);
                            state.ordinary_retained.push(message.clone());
                            state
                                .audit_message_facts
                                .push(crate::audit_message::RetainedFacts {
                                    origin: rule.message_origin.clone(),
                                    phase,
                                    disruptive: disruptive_redirect,
                                    unconditional: matches!(rule.condition, RuleCondition::Always),
                                    text: retained_message_bytes.clone(),
                                    tags: retained_tags_bytes.clone(),
                                    reason: retained_match_reason(
                                        rule,
                                        request.method(),
                                        matched_values,
                                        &argument_substring_matches,
                                    ),
                                });
                            state.ordinary_server_log.push(!disruptive_redirect);
                            state.ordinary_logdata.push(retained_logdata_bytes.clone());
                        }
                        if !rule.log {
                            // Host delivery can precede final log actions for standalone
                            // rounds, without restoring the legacy message observation.
                            // Use the retained stream's occurrence, not that legacy view.
                            if ordinary_delivery_log
                                && !disruptive_redirect
                                && !rule.chain
                                && !rule.continuation_member
                                && let Some(observer) = observer
                            {
                                let event = crate::LogDeliveryObservation {
                                    transaction_id,
                                    phase,
                                    rule_id: rule.id,
                                    occurrence: state.ordinary_retained.len() - 1,
                                    decision: crate::RuleMessageDecision::Ordinary,
                                    status: None,
                                    message: &message,
                                };
                                let metadata = crate::MessageByteMetadata {
                                    message: retained_message_bytes.as_deref(),
                                    logdata: retained_logdata_bytes.as_deref().map(|bytes| {
                                        if bytes.is_empty() {
                                            message.logdata.as_deref().unwrap_or("").as_bytes()
                                        } else {
                                            bytes
                                        }
                                    }),
                                    tags: retained_tags_bytes.as_deref(),
                                };
                                let reason = retained_match_reason(
                                    rule,
                                    request.method(),
                                    matched_values,
                                    &argument_substring_matches,
                                );
                                let _ =
                                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                        observer.on_log_delivery_with_match_reason(
                                            event,
                                            metadata,
                                            reason.as_ref(),
                                        )
                                    }));
                            }
                            continue;
                        }
                        message_match_reasons.push(retained_match_reason(
                            rule,
                            request.method(),
                            matched_values,
                            &argument_substring_matches,
                        ));
                        messages.push(message.clone());
                        message_logdata_bytes.push(retained_logdata_bytes.clone());
                        message_text_bytes.push(retained_message_bytes.clone());
                        message_tag_bytes.push(retained_tags_bytes.clone());
                        message_contexts.push(crate::RuleMessageContext {
                            transaction_id,
                            phase,
                            decision: if redirect_status.is_some() {
                                crate::RuleMessageDecision::Redirect
                            } else if canceled_redirect {
                                crate::RuleMessageDecision::CanceledRedirect
                            } else {
                                crate::RuleMessageDecision::Ordinary
                            },
                            status: redirect_status,
                            origin: rule.message_origin.clone(),
                        });
                        if let Some(observer) = observer {
                            let occurrence = messages.len() - 1;
                            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                let event = crate::MessageObservation {
                                    transaction_id,
                                    phase,
                                    occurrence,
                                    decision: message_contexts[occurrence].decision,
                                    status: message_contexts[occurrence].status,
                                    message: &messages[occurrence],
                                };
                                let metadata = crate::MessageByteMetadata {
                                    message: message_text_bytes
                                        .get(occurrence)
                                        .and_then(Option::as_deref),
                                    logdata: message_logdata_bytes
                                        .get(occurrence)
                                        .and_then(Option::as_deref)
                                        .map(|bytes| {
                                            if bytes.is_empty() {
                                                messages[occurrence]
                                                    .logdata
                                                    .as_deref()
                                                    .unwrap_or("")
                                                    .as_bytes()
                                            } else {
                                                bytes
                                            }
                                        }),
                                    tags: message_tag_bytes
                                        .get(occurrence)
                                        .and_then(Option::as_deref),
                                };
                                observer.on_message_with_metadata(event, metadata)
                            }));
                            // Ordinary callback delivery follows the same round-time or
                            // final save gate as native-compatible retention, independently
                            // of the legacy message view. Keep chain paths unchanged.
                            if rule.log
                                && !disruptive_redirect
                                && (ordinary_delivery_log || rule.chain || rule.continuation_member)
                            {
                                let event = crate::LogDeliveryObservation {
                                    transaction_id,
                                    phase,
                                    rule_id: rule.id,
                                    occurrence,
                                    decision: message_contexts[occurrence].decision,
                                    status: message_contexts[occurrence].status,
                                    message: &messages[occurrence],
                                };
                                let metadata = crate::MessageByteMetadata {
                                    message: message_text_bytes
                                        .get(occurrence)
                                        .and_then(Option::as_deref),
                                    logdata: message_logdata_bytes
                                        .get(occurrence)
                                        .and_then(Option::as_deref)
                                        .map(|bytes| {
                                            if bytes.is_empty() {
                                                messages[occurrence]
                                                    .logdata
                                                    .as_deref()
                                                    .unwrap_or("")
                                                    .as_bytes()
                                            } else {
                                                bytes
                                            }
                                        }),
                                    tags: message_tag_bytes
                                        .get(occurrence)
                                        .and_then(Option::as_deref),
                                };
                                let _ =
                                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                        observer.on_log_delivery_with_match_reason(
                                            event,
                                            metadata,
                                            message_match_reasons
                                                .get(occurrence)
                                                .and_then(Option::as_ref),
                                        )
                                    }));
                            }
                        }
                    }
                }
                if let Some((key, display_key)) = pending_ip_key {
                    *ip_collection_key = Some(key);
                    *ip_collection_display_key = Some(display_key);
                }
                if let Some(key) = pending_resource_key {
                    *resource_collection_key = Some(key);
                }
                if let Some(outcome) = pending_redirect {
                    return Ok(outcome);
                }
            }
            if let Some(key) = pending_global_key {
                let expanded = match state.expand_bytes_with_request(
                    &key,
                    None,
                    Some(request.method()),
                    Some(request),
                ) {
                    Ok(expanded) => expanded,
                    Err(StateError::MissingVariable(_)) => Vec::new(),
                    Err(error) => return Err(TransactionError::State(error)),
                };
                *global_collection_key = Some(
                    String::from_utf8(expanded)
                        .map_err(|_| StateError::InvalidCollectionKey)?
                        .to_ascii_lowercase(),
                );
            }
            if starter_commit.is_some() {
                if interior_commit.is_some() {
                    // Continue the chain from the last committed round, not the
                    // first operator success collected before action dispatch.
                    if query_round_commit {
                        matched = matched_values.last().cloned().or(matched);
                    }
                    if let Some((mut prior_matches, mut prior_captures)) = saved_chain_matches {
                        prior_matches.append(&mut matched_values);
                        prior_captures.append(&mut query_round_captures);
                        matched_values = prior_matches;
                        query_round_captures = prior_captures;
                    }
                } else {
                    starter_committed = true;
                }
                continue;
            }
            break;
        }
    }
    if let Some(trace) = rule_outcomes {
        trace.before_rule(usize::MAX, phase);
    }
    Ok(Outcome::Continue)
}

fn combined_size_match_bytes<'a>(selector: &str, bytes: &'a [u8]) -> std::borrow::Cow<'a, [u8]> {
    if !selector.eq_ignore_ascii_case("ARGS_COMBINED_SIZE")
        || bytes.is_empty()
        || !bytes.iter().all(u8::is_ascii_digit)
    {
        return std::borrow::Cow::Borrowed(bytes);
    }

    if bytes == b"0" {
        // Keep the pre-existing zero behavior. The paired evidence establishes
        // nonzero spelling only; zero-valued source provenance is unresolved.
        return std::borrow::Cow::Borrowed(&[]);
    }

    {
        let mut projected = Vec::with_capacity(bytes.len() + 7);
        projected.extend_from_slice(bytes);
        projected.extend_from_slice(b".000000");
        std::borrow::Cow::Owned(projected)
    }
}

/// Dispatch each effective assignment at its existing execution slot, including
/// repeated candidate slots. Provider data is never reparsed as action syntax.
#[allow(clippy::too_many_arguments)]
fn apply_assignment(
    state: &mut crate::state::TransactionState,
    providers: &std::collections::BTreeMap<String, std::sync::Arc<dyn crate::Variable>>,
    extension_context: &crate::ExtensionContext,
    expression: &[u8],
    matched: Option<(&[u8], &[u8])>,
    request_method: Option<&[u8]>,
    request: Option<&Request<'_>>,
    macro_context: crate::state::AssignmentMacroContext<'_>,
) -> Result<(), TransactionError> {
    if expression
        .get(..10)
        .is_some_and(|p| p.eq_ignore_ascii_case(b"setvar:TX."))
        && !providers.is_empty()
        && let Ok(text) = std::str::from_utf8(expression)
        && let Ok(Some(separator)) = crate::action_list::assignment_separator(text)
    {
        let rhs = &expression[separator + 1..];
        if let Some(selector) = rhs.strip_prefix(b"%{").and_then(|s| s.strip_suffix(b"}"))
            && let Ok(selector) = std::str::from_utf8(selector)
            && let Some(provider) = providers.get(
                selector
                    .split(':')
                    .next()
                    .unwrap_or("")
                    .to_ascii_uppercase()
                    .as_str(),
            )
        {
            let request = request.ok_or_else(|| {
                StateError::InvalidSetVar(String::from_utf8_lossy(expression).into_owned())
            })?;
            let values = provider
                .try_resolve_borrowed_values_with_context(
                    selector.to_ascii_uppercase().as_bytes(),
                    request,
                    extension_context,
                )
                .map_err(TransactionError::Variable)?;
            let selected_key = selector.split_once(':').map(|(_, key)| key.as_bytes());
            let value = match values {
                Some(values) if let Some(key) = selected_key => {
                    let selected: Vec<_> = values
                        .iter()
                        .filter(|v| {
                            v.key
                                .as_deref()
                                .is_some_and(|candidate| candidate.eq_ignore_ascii_case(key))
                        })
                        .collect();
                    if selected.len() > 1 {
                        return Err(TransactionError::Variable(crate::VariableError::new(
                            crate::RegisteredLogdataShapeError,
                        )));
                    }
                    selected
                        .first()
                        .map(|v| v.value.to_vec())
                        .unwrap_or_default()
                }
                Some(values) if values.len() > 1 || values.iter().any(|v| v.key.is_some()) => {
                    return Err(TransactionError::Variable(crate::VariableError::new(
                        crate::RegisteredAssignmentShapeError,
                    )));
                }
                Some(mut values) => values
                    .pop()
                    .map(|v| v.value.into_owned())
                    .unwrap_or_default(),
                None => Vec::new(),
            };
            let name = std::str::from_utf8(&expression[7..separator]).map_err(|_| {
                StateError::InvalidName(String::from_utf8_lossy(expression).into_owned())
            })?;
            state.set_resolved_rule_bytes(name, value)?;
            return Ok(());
        }
    }
    state.apply_setvar_bytes_with_rule_revision(
        expression,
        matched,
        request_method,
        request,
        macro_context,
    )?;
    Ok(())
}

fn expand_registered_logdata(
    input: &[u8],
    providers: &std::collections::BTreeMap<String, std::sync::Arc<dyn crate::Variable>>,
    request: &Request<'_>,
    context: &crate::ExtensionContext,
    mut native: impl FnMut(&[u8]) -> Result<Vec<u8>, StateError>,
) -> Result<Vec<u8>, TransactionError> {
    if providers.is_empty() {
        return Ok(native(input)?);
    }
    let mut output = Vec::with_capacity(input.len());
    let mut scan = 0;
    let mut pending = 0;
    while let Some(start) = input[scan..].windows(2).position(|w| w == b"%{") {
        let start = scan + start;
        let Some(end) = input[start + 2..].iter().position(|b| *b == b'}') else {
            break;
        };
        let end = start + 2 + end;
        let selector = &input[start + 2..end];
        if let Some(provider) = std::str::from_utf8(selector)
            .ok()
            .and_then(|name| providers.get(&name.to_ascii_uppercase()))
        {
            output.extend(native(&input[pending..start])?);
            let canonical = selector.to_ascii_uppercase();
            let keyed_member = canonical
                .iter()
                .position(|byte| *byte == b':' || *byte == b'.')
                .map(|separator| &canonical[separator + 1..]);
            if let Some(values) = provider
                .try_resolve_borrowed_values_with_context(&canonical, request, context)
                .map_err(TransactionError::Variable)?
            {
                let selected: Vec<_> = if let Some(member) = keyed_member {
                    values
                        .iter()
                        .filter(|value| {
                            value
                                .key
                                .as_deref()
                                .is_some_and(|key| key.eq_ignore_ascii_case(member))
                        })
                        .collect()
                } else {
                    if values.len() > 1 || values.iter().any(|value| value.key.is_some()) {
                        return Err(TransactionError::Variable(crate::VariableError::new(
                            crate::RegisteredLogdataShapeError,
                        )));
                    }
                    values.iter().collect()
                };
                if selected.len() > 1 {
                    return Err(TransactionError::Variable(crate::VariableError::new(
                        crate::RegisteredLogdataShapeError,
                    )));
                }
                if let Some(value) = selected.first() {
                    output.extend_from_slice(value.value.as_ref());
                }
            }
            pending = end + 1;
        }
        scan = end + 1;
    }
    output.extend(native(&input[pending..])?);
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_store() -> CollectionStore {
        CollectionStore::default()
    }

    #[test]
    fn source_order_and_decline_are_preserved() {
        let rules = [
            Rule {
                xml_namespaces: Default::default(),
                phase_default_actions: 0..0,
                condition: RuleCondition::RequestVariables {
                    custom_variables: vec![None],
                    custom_exclusions: vec![Vec::new()],
                    geo_selectors: Vec::new(),
                    selectors: vec!["REQUEST_METHOD".into()],
                    updated_target_indices: Vec::new(),
                    msg_physical_identity_indices: Vec::new(),
                    compiled_targets: None,
                    operator: MethodOperator::String(crate::operators::StringOperator::Streq),
                    parameter: "PUT".into(),
                    negated: false,
                },
                actions: vec![RuleAction::Pass, RuleAction::Deny { status: 401 }],
                chain: false,
                continuation_member: false,
                id: 1,
                phase: 1,
                transformations: vec![],
                multi_match: false,
                log: true,
                delivery_log: true,
                message: None,
                action_update_message: None,
                canceled_update_redirect: false,
                logdata: None,
                assignment_variables: Default::default(),
                logdata_variables: Default::default(),
                action_update_logdata: None,
                tags: Vec::new(),
                chain_tag_segment_lengths: None,
                version: None,
                revision: None,
                severity: None,
                severity_updates: Vec::new(),
                default_severity: None,
                accuracy: None,
                maturity: None,
                audit_logging: None,
                inventory_kind: None,
                inventory_declared_id: None,
                inventory_chained: false,
                message_origin: None,
            },
            Rule {
                xml_namespaces: Default::default(),
                phase_default_actions: 0..0,
                condition: RuleCondition::RequestVariables {
                    custom_variables: vec![None],
                    custom_exclusions: vec![Vec::new()],
                    geo_selectors: Vec::new(),
                    selectors: vec!["REQUEST_METHOD".into()],
                    updated_target_indices: Vec::new(),
                    msg_physical_identity_indices: Vec::new(),
                    compiled_targets: None,
                    operator: MethodOperator::String(crate::operators::StringOperator::Streq),
                    parameter: "POST".into(),
                    negated: false,
                },
                actions: vec![RuleAction::Deny { status: 402 }],
                chain: false,
                continuation_member: false,
                id: 2,
                phase: 1,
                transformations: vec![],
                multi_match: false,
                log: true,
                delivery_log: true,
                message: None,
                action_update_message: None,
                canceled_update_redirect: false,
                logdata: None,
                assignment_variables: Default::default(),
                logdata_variables: Default::default(),
                action_update_logdata: None,
                tags: Vec::new(),
                chain_tag_segment_lengths: None,
                version: None,
                revision: None,
                severity: None,
                severity_updates: Vec::new(),
                default_severity: None,
                accuracy: None,
                maturity: None,
                audit_logging: None,
                inventory_kind: None,
                inventory_declared_id: None,
                inventory_chained: false,
                message_origin: None,
            },
            Rule {
                xml_namespaces: Default::default(),
                phase_default_actions: 0..0,
                condition: RuleCondition::RequestVariables {
                    custom_variables: vec![None],
                    custom_exclusions: vec![Vec::new()],
                    geo_selectors: Vec::new(),
                    selectors: vec!["REQUEST_METHOD".into()],
                    updated_target_indices: Vec::new(),
                    msg_physical_identity_indices: Vec::new(),
                    compiled_targets: None,
                    operator: MethodOperator::String(crate::operators::StringOperator::Streq),
                    parameter: "POST".into(),
                    negated: false,
                },
                actions: vec![RuleAction::Deny { status: 403 }],
                chain: false,
                continuation_member: false,
                id: 3,
                phase: 1,
                transformations: vec![],
                multi_match: false,
                log: true,
                delivery_log: true,
                message: None,
                action_update_message: None,
                canceled_update_redirect: false,
                logdata: None,
                assignment_variables: Default::default(),
                logdata_variables: Default::default(),
                action_update_logdata: None,
                tags: Vec::new(),
                chain_tag_segment_lengths: None,
                version: None,
                revision: None,
                severity: None,
                severity_updates: Vec::new(),
                default_severity: None,
                accuracy: None,
                maturity: None,
                audit_logging: None,
                inventory_kind: None,
                inventory_declared_id: None,
                inventory_chained: false,
                message_origin: None,
            },
        ];
        assert_eq!(
            request_headers(
                EvaluationStage {
                    phase: 1,
                    mode: &mut RuleEngineMode::On
                },
                &rules,
                &Request::new("POST"),
                &mut TransactionState::default(),
                &mut crate::ExtensionContext::default(),
                &mut Vec::new(),
                &mut Vec::new(),
                &mut Vec::new(),
                &mut None,
                &mut None,
                &mut None,
                &mut None,
                &mut String::new(),
                crate::request_body::XmlArgsMode::Off,
                "",
                false,
                None,
                None,
                &mut None,
                &mut None,
                &empty_store(),
                &crate::collections::ResourceCollection::new(),
                &crate::collections::GlobalCollection::new().bind(),
                None,
                &mut Vec::new(),
                None,
                0,
                &mut Vec::new(),
                &mut Vec::new(),
                &mut Vec::new(),
                &mut Vec::new(),
                &mut Vec::new(),
                &mut Vec::new(),
                Ok(0.0),
                None,
            )
            .unwrap(),
            Outcome::Deny {
                status: 402,
                rule_id: 2
            }
        );
        assert_eq!(
            request_headers(
                EvaluationStage {
                    phase: 1,
                    mode: &mut RuleEngineMode::On
                },
                &rules,
                &Request::new("GET"),
                &mut TransactionState::default(),
                &mut crate::ExtensionContext::default(),
                &mut Vec::new(),
                &mut Vec::new(),
                &mut Vec::new(),
                &mut None,
                &mut None,
                &mut None,
                &mut None,
                &mut String::new(),
                crate::request_body::XmlArgsMode::Off,
                "",
                false,
                None,
                None,
                &mut None,
                &mut None,
                &empty_store(),
                &crate::collections::ResourceCollection::new(),
                &crate::collections::GlobalCollection::new().bind(),
                None,
                &mut Vec::new(),
                None,
                0,
                &mut Vec::new(),
                &mut Vec::new(),
                &mut Vec::new(),
                &mut Vec::new(),
                &mut Vec::new(),
                &mut Vec::new(),
                Ok(0.0),
                None,
            )
            .unwrap(),
            Outcome::Continue
        );
        assert_eq!(
            request_headers(
                EvaluationStage {
                    phase: 1,
                    mode: &mut RuleEngineMode::Off
                },
                &rules,
                &Request::new("POST"),
                &mut TransactionState::default(),
                &mut crate::ExtensionContext::default(),
                &mut Vec::new(),
                &mut Vec::new(),
                &mut Vec::new(),
                &mut None,
                &mut None,
                &mut None,
                &mut None,
                &mut String::new(),
                crate::request_body::XmlArgsMode::Off,
                "",
                false,
                None,
                None,
                &mut None,
                &mut None,
                &empty_store(),
                &crate::collections::ResourceCollection::new(),
                &crate::collections::GlobalCollection::new().bind(),
                None,
                &mut Vec::new(),
                None,
                0,
                &mut Vec::new(),
                &mut Vec::new(),
                &mut Vec::new(),
                &mut Vec::new(),
                &mut Vec::new(),
                &mut Vec::new(),
                Ok(0.0),
                None,
            )
            .unwrap(),
            Outcome::Continue
        );
    }

    #[test]
    fn matching_rules_run_setvar_in_action_and_source_order_and_propagate_errors() {
        let make = |id, actions| Rule {
            xml_namespaces: Default::default(),
            phase_default_actions: 0..0,
            condition: RuleCondition::RequestVariables {
                custom_variables: vec![None],
                custom_exclusions: vec![Vec::new()],
                geo_selectors: Vec::new(),
                selectors: vec!["REQUEST_METHOD".into()],
                updated_target_indices: Vec::new(),
                msg_physical_identity_indices: Vec::new(),
                compiled_targets: None,
                operator: MethodOperator::String(crate::operators::StringOperator::Streq),
                parameter: "POST".into(),
                negated: false,
            },
            actions,
            chain: false,
            continuation_member: false,
            id,
            phase: 1,
            transformations: vec![],
            multi_match: false,
            log: true,
            delivery_log: true,
            message: None,
            action_update_message: None,
            canceled_update_redirect: false,
            logdata: None,
            assignment_variables: Default::default(),
            logdata_variables: Default::default(),
            action_update_logdata: None,
            tags: Vec::new(),
            chain_tag_segment_lengths: None,
            version: None,
            revision: None,
            severity: None,
            severity_updates: Vec::new(),
            default_severity: None,
            accuracy: None,
            maturity: None,
            audit_logging: None,
            inventory_kind: None,
            inventory_declared_id: Some(id),
            inventory_chained: false,
            message_origin: None,
        };
        let rules = [
            make(
                1,
                vec![
                    RuleAction::SetVar {
                        expression: b"setvar:TX.a=first".to_vec(),
                    },
                    RuleAction::SetVar {
                        expression: b"setvar:TX.a=%{TX.a}-second".to_vec(),
                    },
                    RuleAction::Pass,
                ],
            ),
            make(
                2,
                vec![
                    RuleAction::SetVar {
                        expression: b"setvar:TX.b=%{TX.a}".to_vec(),
                    },
                    RuleAction::Deny { status: 403 },
                ],
            ),
        ];
        let mut state = TransactionState::default();
        let mut messages = Vec::new();
        assert_eq!(
            request_headers(
                EvaluationStage {
                    phase: 1,
                    mode: &mut RuleEngineMode::On
                },
                &rules,
                &Request::new("POST"),
                &mut state,
                &mut crate::ExtensionContext::default(),
                &mut Vec::new(),
                &mut Vec::new(),
                &mut Vec::new(),
                &mut None,
                &mut None,
                &mut None,
                &mut None,
                &mut String::new(),
                crate::request_body::XmlArgsMode::Off,
                "",
                false,
                None,
                None,
                &mut None,
                &mut None,
                &empty_store(),
                &crate::collections::ResourceCollection::new(),
                &crate::collections::GlobalCollection::new().bind(),
                None,
                &mut Vec::new(),
                None,
                0,
                &mut messages,
                &mut Vec::new(),
                &mut Vec::new(),
                &mut Vec::new(),
                &mut Vec::new(),
                &mut Vec::new(),
                Ok(0.0),
                None,
            )
            .unwrap(),
            Outcome::Deny {
                status: 403,
                rule_id: 2
            }
        );
        assert_eq!(
            messages,
            vec![
                crate::RuleMessage {
                    rule_id: 1,
                    message: None,
                    logdata: None,
                    tags: Vec::new(),
                    version: None,
                    revision: None,
                    severity: None,
                    accuracy: Some(0),
                    maturity: Some(0),
                    audit_logging: None,
                },
                crate::RuleMessage {
                    rule_id: 2,
                    message: None,
                    logdata: None,
                    tags: Vec::new(),
                    version: None,
                    revision: None,
                    severity: None,
                    accuracy: Some(0),
                    maturity: Some(0),
                    audit_logging: None,
                },
            ]
        );
        assert_eq!(state.get("a").unwrap(), Some(b"first-second".as_slice()));
        assert_eq!(state.get("b").unwrap(), Some(b"first-second".as_slice()));
        let bad = [make(
            3,
            vec![RuleAction::SetVar {
                expression: b"setvar:TX.x=%{TX.absent}".to_vec(),
            }],
        )];
        assert!(matches!(
            request_headers(
                EvaluationStage {
                    phase: 1,
                    mode: &mut RuleEngineMode::On
                },
                &bad,
                &Request::new("POST"),
                &mut state,
                &mut crate::ExtensionContext::default(),
                &mut Vec::new(),
                &mut Vec::new(),
                &mut Vec::new(),
                &mut None,
                &mut None,
                &mut None,
                &mut None,
                &mut String::new(),
                crate::request_body::XmlArgsMode::Off,
                "",
                false,
                None,
                None,
                &mut None,
                &mut None,
                &empty_store(),
                &crate::collections::ResourceCollection::new(),
                &crate::collections::GlobalCollection::new().bind(),
                None,
                &mut Vec::new(),
                None,
                0,
                &mut Vec::new(),
                &mut Vec::new(),
                &mut Vec::new(),
                &mut Vec::new(),
                &mut Vec::new(),
                &mut Vec::new(),
                Ok(0.0),
                None,
            ),
            Ok(Outcome::Continue)
        ));
        assert_eq!(state.get("x").unwrap(), Some(b"".as_slice()));
    }
}

#[cfg(test)]
mod bare_name_context_tests {
    use super::bare_name_context_indices;

    #[test]
    fn source_ranks_include_nonmatches_and_keep_equal_rank_indices_stable() {
        use crate::{Argument, Request};
        let query =
            [b"Nectarine".as_slice(), b"nashi", b"nectarine", b"\xff"].map(|name| Argument {
                name,
                value: b"fruit",
            });
        let form = [Argument {
            name: b"nashi",
            value: b"fig",
        }];
        let request = Request::new("GET").with_argument_sources(Some(&query), Some(&form));
        let contexts = [
            b"ARGS_NAMES:nashi".as_slice(),
            b"ARGS_NAMES:nectarine",
            b"ARGS_NAMES:nashi",
        ]
        .map(|name| (b"fruit".to_vec(), name.to_vec()));
        assert_eq!(
            super::argument_context_indices(&contexts, &request, "ARGS_NAMES"),
            [1, 0, 2]
        );
        assert_eq!(
            super::argument_context_indices(&contexts, &request, "args"),
            [1, 0, 2]
        );
        assert!(super::argument_context_indices(&[], &request, "ARGS").is_empty());
        assert_eq!(
            super::argument_context_indices(&contexts, &request, "args_get_names"),
            [1, 0, 2]
        );
        assert_eq!(
            super::argument_context_indices(&contexts, &request, "ARGS_POST_NAMES"),
            [0, 2, 1]
        );
        assert_eq!(
            super::argument_context_indices(&contexts, &request, "ARGS_NAMES:/^n/"),
            [1, 0, 2]
        );
        // Separate selector classes retain their successful-context grouping.
        for selector in [
            "ARGS_NAMES:nectarine",
            "ARGS_GET_NAMES:/^n/",
            "ARGS_GET",
            "MULTIPART_NAME",
        ] {
            assert_eq!(
                super::argument_context_indices(&contexts, &request, selector),
                [0, 2, 1]
            );
        }
        let bytes = [(b"\xff".to_vec(), b"ARGS_NAMES:\xff".to_vec())];
        assert_eq!(
            super::argument_context_indices(&bytes, &request, "ARGS_NAMES"),
            [0]
        );
        assert!(super::argument_context_indices(&[], &request, "ARGS_NAMES").is_empty());
        assert_eq!(contexts[1].1, b"ARGS_NAMES:nectarine");
    }

    #[test]
    fn grouping_preserves_every_physical_index_and_byte_spelling() {
        assert!(bare_name_context_indices(&[]).is_empty());
        let contexts = [
            b"ARGS_NAMES:Nashi".as_slice(),
            b"ARGS_NAMES:nectarine",
            b"ARGS_NAMES:nAsHi",
            b"ARGS_NAMES:\xff",
            b"ARGS_NAMES:",
            b"ARGS_NAMES:\xff",
        ]
        .map(|name| (b"fruit".to_vec(), name.to_vec()));
        assert_eq!(bare_name_context_indices(&contexts[..1]), [0]);
        assert_eq!(bare_name_context_indices(&contexts), [0, 2, 1, 3, 5, 4]);
        assert_eq!(contexts[2].1, b"ARGS_NAMES:nAsHi");
    }
}

/// Whole selectors are compared before resolving values (ID controls are
/// caseless here); resolved member identities are compared byte-for-byte.
fn target_removed(
    removals: &[&crate::RuntimeTargetRemoval],
    selector: &str,
    key: Option<&[u8]>,
) -> bool {
    if removals.is_empty() {
        return false;
    }
    if removals.iter().any(|removal| match removal {
        crate::RuntimeTargetRemoval::Id(_, target) => selector.eq_ignore_ascii_case(target),
        crate::RuntimeTargetRemoval::Tag(_, target) => selector == target,
    }) {
        return true;
    }
    let Some(key) = key else { return false };
    let family = selector
        .split(':')
        .next()
        .unwrap_or(selector)
        .to_ascii_uppercase();
    let name = [family.as_bytes(), b":", key].concat();
    target_removed_name(removals, &name)
}

fn target_removed_name(removals: &[&crate::RuntimeTargetRemoval], name: &[u8]) -> bool {
    removals.iter().any(|removal| {
        let target = match removal {
            crate::RuntimeTargetRemoval::Id(_, target)
            | crate::RuntimeTargetRemoval::Tag(_, target) => target,
        };
        target.as_bytes() == name
    })
}
