//! Ordered evaluation of compiled rules, independent of the source frontend.

use crate::{
    MethodOperator, Outcome, Request, Rule, RuleAction, RuleCondition, RuleEngineMode,
    TransactionError,
    collections::{Collection, CollectionStore},
    state::{StateError, TransactionState},
};

/// Evaluate phase-one rules in source order; each matching rule runs until deny.
pub(super) fn request_headers(
    mode: RuleEngineMode,
    rules: &[Rule],
    request: &Request<'_>,
    state: &mut TransactionState,
    removed_rule_tags: &mut Vec<String>,
    ip_collection_key: &mut Option<String>,
    collections: &CollectionStore,
) -> Result<(Outcome, Vec<crate::RuleMessage>), TransactionError> {
    if mode == RuleEngineMode::Off {
        return Ok((Outcome::Continue, Vec::new()));
    }
    let mut messages = Vec::new();
    let mut skip_remaining = 0usize;
    let mut skip_to_marker: Option<&str> = None;
    for rule in rules.iter().filter(|rule| rule.phase == 1) {
        if let RuleCondition::Marker { name } = &rule.condition {
            if skip_to_marker == Some(name.as_str()) {
                skip_to_marker = None;
            }
            continue;
        }
        if skip_to_marker.is_some() {
            continue;
        }
        if skip_remaining > 0 {
            skip_remaining -= 1;
            continue;
        }
        if rule
            .tags
            .iter()
            .any(|tag| removed_rule_tags.iter().any(|excluded| excluded == tag))
        {
            continue;
        }
        let mut captures = None;
        // Capture ranges belong to the exact subject matched, not mutable TX
        // state after this rule's earlier actions have run.
        let mut capture_subject: Option<Vec<u8>> = None;
        let matches = match &rule.condition {
            RuleCondition::Always => true,
            RuleCondition::Marker { .. } => false,
            RuleCondition::RequestVariables {
                selectors,
                compiled_targets,
                operator,
                parameter,
                negated,
            } => {
                let mut any = false;
                let mut has_candidate = false;
                let selected = compiled_targets
                    .as_ref()
                    .map(|compiled| compiled.select(request))
                    .transpose()
                    .map_err(|error| match error {
                        crate::target_list::SelectionError::Regex(error) => {
                            TransactionError::Regex(error)
                        }
                        _ => TransactionError::InvalidTxSelector(error.to_string()),
                    })?;
                if let Some(candidates) = selected {
                    // Merge collection members and legacy scalar selectors in
                    // target-list order: regex captures are from the first
                    // matching subject, so evaluation order is observable.
                    let descriptors = compiled_targets
                        .as_ref()
                        .map(|c| c.targets())
                        .unwrap_or(&[]);
                    let mut candidates = candidates.into_iter().peekable();
                    let scalar_selectors = selectors
                        .iter()
                        .enumerate()
                        .filter(|(_, selector)| {
                            !selector.to_ascii_uppercase().starts_with("REQUEST_HEADERS")
                                && !selector.to_ascii_uppercase().starts_with("ARGS")
                        })
                        .collect::<Vec<_>>();
                    for descriptor in descriptors {
                        if descriptor.collection {
                            while candidates
                                .peek()
                                .is_some_and(|candidate| candidate.position == descriptor.position)
                            {
                                let value = candidates
                                    .next()
                                    .unwrap_or_else(|| unreachable!("peeked candidate"));
                                has_candidate = true;
                                let matched = match operator {
                                    MethodOperator::UnconditionalMatch => true,
                                    MethodOperator::String(op) => {
                                        op.evaluate(value.value, parameter.as_bytes())
                                    }
                                    MethodOperator::Numeric(op) => {
                                        op.evaluate(value.value, parameter.as_bytes())
                                    }
                                    MethodOperator::Phrase(matcher) => {
                                        matcher.is_match(value.value)
                                    }
                                    MethodOperator::ValidateByteRange(range) => {
                                        range.matches(value.value)
                                    }
                                    MethodOperator::ValidateUrlEncoding => {
                                        crate::validation::invalid_url_encoding(value.value)
                                    }
                                    MethodOperator::ValidateUtf8Encoding => {
                                        crate::validation::invalid_utf8_encoding(value.value)
                                    }
                                    MethodOperator::IpMatch(matcher) => {
                                        matcher.evaluate(value.value)
                                    }
                                    MethodOperator::Regex {
                                        regex,
                                        negated: op_negated,
                                    } => {
                                        if !op_negated {
                                            let found = regex.captures(value.value)?;
                                            if found.is_some() && captures.is_none() {
                                                captures = found;
                                                capture_subject = Some(value.value.to_vec());
                                            }
                                            captures.is_some()
                                        } else {
                                            regex.is_match(value.value)?
                                        }
                                    }
                                };
                                any |= matched;
                            }
                        } else if let Some((_, selector)) = scalar_selectors
                            .iter()
                            .find(|(position, _)| *position == descriptor.position)
                        {
                            if let Some(values) =
                                crate::RequestVariables::resolve(request, selector.as_bytes())
                            {
                                for value in values {
                                    has_candidate = true;
                                    let candidate = value.bytes.as_ref();
                                    let matched = match operator {
                                        MethodOperator::UnconditionalMatch => true,
                                        MethodOperator::String(op) => {
                                            op.evaluate(candidate, parameter.as_bytes())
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
                                        MethodOperator::Regex {
                                            regex,
                                            negated: op_negated,
                                        } => {
                                            if !op_negated {
                                                let found = regex.captures(candidate)?;
                                                if found.is_some() && captures.is_none() {
                                                    captures = found;
                                                    capture_subject = Some(candidate.to_vec());
                                                }
                                                captures.is_some()
                                            } else {
                                                regex.is_match(candidate)?
                                            }
                                        }
                                    };
                                    any |= matched;
                                }
                            }
                        }
                    }
                } else {
                    for selector in selectors {
                        if let Some(values) =
                            crate::RequestVariables::resolve(request, selector.as_bytes())
                        {
                            for value in values {
                                has_candidate = true;
                                let candidate = &value.bytes;
                                let matched = match operator {
                                    MethodOperator::UnconditionalMatch => true,
                                    MethodOperator::String(op) => {
                                        op.evaluate(candidate, parameter.as_bytes())
                                    }
                                    MethodOperator::Numeric(op) => {
                                        op.evaluate(candidate, parameter.as_bytes())
                                    }
                                    MethodOperator::Phrase(matcher) => matcher.is_match(candidate),
                                    MethodOperator::ValidateByteRange(range) => {
                                        range.matches(candidate)
                                    }
                                    MethodOperator::ValidateUrlEncoding => {
                                        crate::validation::invalid_url_encoding(candidate)
                                    }
                                    MethodOperator::ValidateUtf8Encoding => {
                                        crate::validation::invalid_utf8_encoding(candidate)
                                    }
                                    MethodOperator::IpMatch(matcher) => matcher.evaluate(candidate),
                                    MethodOperator::Regex {
                                        regex,
                                        negated: op_negated,
                                    } => {
                                        if !op_negated {
                                            let found = regex.captures(candidate)?;
                                            if found.is_some() && captures.is_none() {
                                                captures = found;
                                                capture_subject = Some(candidate.to_vec());
                                            }
                                            captures.is_some()
                                        } else {
                                            regex.is_match(candidate)?
                                        }
                                    }
                                };
                                any |= matched;
                            }
                        }
                    }
                }
                if let MethodOperator::Regex {
                    negated: op_negated,
                    ..
                } = operator
                {
                    if *op_negated {
                        crate::operators::negate(any, *op_negated)
                    } else {
                        any
                    }
                } else {
                    if matches!(operator, MethodOperator::UnconditionalMatch) && !has_candidate {
                        false
                    } else {
                        crate::operators::negate(any, *negated)
                    }
                }
            }
            RuleCondition::TxValue {
                name,
                operator,
                parameter,
                negated,
            } => {
                let value = state.get_bytes(name)?;
                let rhs = state.expand_bytes(parameter.as_bytes())?;
                let (present, matched) = match value {
                    None => (false, false),
                    Some(value) => {
                        let matched = match operator {
                            MethodOperator::UnconditionalMatch => true,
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
                            MethodOperator::Regex {
                                regex,
                                negated: op_negated,
                            } => {
                                if !op_negated {
                                    captures = regex.captures(value)?;
                                    if captures.is_some() {
                                        capture_subject = Some(value.to_vec());
                                    }
                                    captures.is_some()
                                } else {
                                    crate::operators::negate(regex.is_match(value)?, *op_negated)
                                }
                            }
                        };
                        (true, matched)
                    }
                };
                if !present {
                    false
                } else if matches!(operator, MethodOperator::Regex { .. }) {
                    matched
                } else {
                    crate::operators::negate(matched, *negated)
                }
            }
            RuleCondition::TxRegex {
                regex,
                operator,
                parameter,
                negated,
            } => {
                let rhs = state.expand_bytes(parameter.as_bytes())?;
                let mut matched = false;
                let mut has_candidate = false;
                for (name, value) in state.entries() {
                    let selector = regex
                        .as_ref()
                        .map_err(|pattern| TransactionError::InvalidTxSelector(pattern.clone()))?;
                    if selector.is_match(name.as_bytes())? {
                        has_candidate = true;
                        let current = match operator {
                            MethodOperator::UnconditionalMatch => true,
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
                            MethodOperator::Regex { regex, .. } => regex.is_match(value)?,
                        };
                        matched |= current;
                    }
                }
                if matches!(operator, MethodOperator::UnconditionalMatch) && !has_candidate {
                    false
                } else {
                    crate::operators::negate(matched, *negated)
                }
            }
            RuleCondition::TxCount {
                name,
                operator,
                parameter,
            } => {
                let reference_text = format!("&TX:{name}");
                let reference = crate::state::TxReference::parse(&reference_text)?;
                let count = state.lookup(reference)?.count.to_string();
                operator.evaluate(count.as_bytes(), parameter.as_bytes())
            }
            RuleCondition::IpValue {
                name,
                operator,
                parameter,
                negated,
            } => {
                let value = if let Some(key) = ip_collection_key.as_deref() {
                    collections
                        .get(
                            Collection::Ip,
                            &format!("{key}:{}", name.to_ascii_lowercase()),
                        )
                        .map_err(StateError::from)?
                } else {
                    None
                };
                let matched = match value.as_deref() {
                    None => false,
                    Some(value) => match operator {
                        MethodOperator::UnconditionalMatch => true,
                        MethodOperator::String(op) => op.evaluate(value, parameter.as_bytes()),
                        MethodOperator::Numeric(op) => op.evaluate(value, parameter.as_bytes()),
                        MethodOperator::Phrase(matcher) => matcher.is_match(value),
                        MethodOperator::ValidateByteRange(range) => range.matches(value),
                        MethodOperator::ValidateUrlEncoding => {
                            crate::validation::invalid_url_encoding(value)
                        }
                        MethodOperator::ValidateUtf8Encoding => {
                            crate::validation::invalid_utf8_encoding(value)
                        }
                        MethodOperator::IpMatch(matcher) => matcher.evaluate(value),
                        MethodOperator::Regex { regex, .. } => regex.is_match(value)?,
                    },
                };
                if matches!(operator, MethodOperator::UnconditionalMatch) && value.is_none() {
                    false
                } else {
                    crate::operators::negate(matched, *negated)
                }
            }
        };
        if !matches {
            continue;
        }
        if rule.log {
            messages.push(crate::RuleMessage {
                rule_id: rule.id,
                message: rule.message.clone(),
                logdata: rule.logdata.clone(),
                tags: rule.tags.clone(),
                version: rule.version.clone(),
                severity: rule.severity.clone(),
                audit_logging: rule.audit_logging,
            });
        }
        for action in &rule.actions {
            match action {
                RuleAction::Pass => {}
                RuleAction::Skip { count } => skip_remaining = *count,
                RuleAction::SkipAfter { marker } => skip_to_marker = Some(marker),
                RuleAction::RemoveByTag { tag } => removed_rule_tags.push(tag.clone()),
                RuleAction::SetVar { expression } => {
                    if let Some(key) = ip_collection_key.as_deref() {
                        if let Some(rest) = expression
                            .get(..7)
                            .filter(|p| p.eq_ignore_ascii_case(b"setvar:"))
                            .map(|_| &expression[7..])
                        {
                            if rest
                                .get(..3)
                                .is_some_and(|p| p.eq_ignore_ascii_case(b"IP."))
                            {
                                let tail = &rest[3..];
                                let separator =
                                    tail.iter().position(|b| *b == b'=').ok_or_else(|| {
                                        StateError::InvalidSetVar(
                                            String::from_utf8_lossy(expression).into_owned(),
                                        )
                                    })?;
                                let (name, value) = (&tail[..separator], &tail[separator + 1..]);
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
                                let expanded = state.expand_bytes(value)?;
                                collections
                                    .store_or_update(
                                        Collection::Ip,
                                        format!("{key}:{}", name.to_ascii_lowercase()),
                                        expanded,
                                    )
                                    .map_err(StateError::from)?;
                            } else {
                                state.apply_setvar_bytes(expression)?;
                            }
                        } else {
                            state.apply_setvar_bytes(expression)?;
                        }
                    } else {
                        state.apply_setvar_bytes(expression)?;
                    }
                }
                RuleAction::Capture => {
                    if let Some(captures) = &captures {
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
                }
                RuleAction::InitIp { key } => *ip_collection_key = Some(key.clone()),
                RuleAction::Deny { status } => {
                    if mode == RuleEngineMode::On {
                        return Ok((
                            Outcome::Deny {
                                status: *status,
                                rule_id: rule.id,
                            },
                            messages,
                        ));
                    }
                }
            }
        }
    }
    Ok((Outcome::Continue, messages))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::StateError;

    fn empty_store() -> CollectionStore {
        CollectionStore::default()
    }

    #[test]
    fn source_order_and_decline_are_preserved() {
        let rules = [
            Rule {
                condition: RuleCondition::RequestVariables {
                    selectors: vec!["REQUEST_METHOD".into()],
                    compiled_targets: None,
                    operator: MethodOperator::String(crate::operators::StringOperator::Streq),
                    parameter: "PUT".into(),
                    negated: false,
                },
                actions: vec![RuleAction::Pass, RuleAction::Deny { status: 401 }],
                id: 1,
                phase: 1,
                log: true,
                message: None,
                logdata: None,
                tags: Vec::new(),
                version: None,
                severity: None,
                audit_logging: None,
            },
            Rule {
                condition: RuleCondition::RequestVariables {
                    selectors: vec!["REQUEST_METHOD".into()],
                    compiled_targets: None,
                    operator: MethodOperator::String(crate::operators::StringOperator::Streq),
                    parameter: "POST".into(),
                    negated: false,
                },
                actions: vec![RuleAction::Deny { status: 402 }],
                id: 2,
                phase: 1,
                log: true,
                message: None,
                logdata: None,
                tags: Vec::new(),
                version: None,
                severity: None,
                audit_logging: None,
            },
            Rule {
                condition: RuleCondition::RequestVariables {
                    selectors: vec!["REQUEST_METHOD".into()],
                    compiled_targets: None,
                    operator: MethodOperator::String(crate::operators::StringOperator::Streq),
                    parameter: "POST".into(),
                    negated: false,
                },
                actions: vec![RuleAction::Deny { status: 403 }],
                id: 3,
                phase: 1,
                log: true,
                message: None,
                logdata: None,
                tags: Vec::new(),
                version: None,
                severity: None,
                audit_logging: None,
            },
        ];
        assert_eq!(
            request_headers(
                RuleEngineMode::On,
                &rules,
                &Request::new("POST"),
                &mut TransactionState::default(),
                &mut Vec::new(),
                &mut None,
                &empty_store()
            )
            .unwrap()
            .0,
            Outcome::Deny {
                status: 402,
                rule_id: 2
            }
        );
        assert_eq!(
            request_headers(
                RuleEngineMode::On,
                &rules,
                &Request::new("GET"),
                &mut TransactionState::default(),
                &mut Vec::new(),
                &mut None,
                &empty_store()
            )
            .unwrap()
            .0,
            Outcome::Continue
        );
        assert_eq!(
            request_headers(
                RuleEngineMode::Off,
                &rules,
                &Request::new("POST"),
                &mut TransactionState::default(),
                &mut Vec::new(),
                &mut None,
                &empty_store()
            )
            .unwrap()
            .0,
            Outcome::Continue
        );
    }

    #[test]
    fn matching_rules_run_setvar_in_action_and_source_order_and_propagate_errors() {
        let make = |id, actions| Rule {
            condition: RuleCondition::RequestVariables {
                selectors: vec!["REQUEST_METHOD".into()],
                compiled_targets: None,
                operator: MethodOperator::String(crate::operators::StringOperator::Streq),
                parameter: "POST".into(),
                negated: false,
            },
            actions,
            id,
            phase: 1,
            log: true,
            message: None,
            logdata: None,
            tags: Vec::new(),
            version: None,
            severity: None,
            audit_logging: None,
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
        assert_eq!(
            request_headers(
                RuleEngineMode::On,
                &rules,
                &Request::new("POST"),
                &mut state,
                &mut Vec::new(),
                &mut None,
                &empty_store()
            )
            .unwrap(),
            (
                Outcome::Deny {
                    status: 403,
                    rule_id: 2
                },
                vec![
                    crate::RuleMessage {
                        rule_id: 1,
                        message: None,
                        logdata: None,
                        tags: Vec::new(),
                        version: None,
                        severity: None,
                        audit_logging: None,
                    },
                    crate::RuleMessage {
                        rule_id: 2,
                        message: None,
                        logdata: None,
                        tags: Vec::new(),
                        version: None,
                        severity: None,
                        audit_logging: None,
                    },
                ]
            )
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
                RuleEngineMode::On,
                &bad,
                &Request::new("POST"),
                &mut state,
                &mut Vec::new(),
                &mut None,
                &empty_store()
            ),
            Err(TransactionError::State(StateError::MissingVariable(_)))
        ));
        assert_eq!(state.get("x").unwrap(), None);
    }
}
