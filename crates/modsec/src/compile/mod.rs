//! Typed SecLang lowering and semantic compilation.
//!
//! This layer consumes the frontend AST and never tokenizes source text.

pub mod ir;

use std::sync::Arc;

use crate::ast::{Action, DirectiveKind, Rule, RuleSetAst, Target};
use crate::source::Span;
use ir::{
    Action as PlanAction, OperatorCall, Phase, Rule as PlanRule, RuleEngineMode, Ruleset,
    Target as PlanTarget,
};

/// A typed semantic compilation failure, located at the originating AST node.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CompileError {
    /// Stable error category.
    pub kind: CompileErrorKind,
    /// Source range from the frontend AST.
    pub span: Span,
}

/// Categories of compilation failures.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CompileErrorKind {
    /// A directive is unsupported or has invalid semantics.
    Directive,
    /// An action has an invalid value.
    Action,
    /// A phase name is unknown.
    Phase,
    /// A required identifier or chain member is invalid.
    Chain,
}

/// Lower a parser-produced AST into immutable, source-ordered rule plans.
///
/// Default actions apply to following rules and actions retain source order.
/// Directives that require resource resolution (for example includes and
/// external data files) are deliberately left to the source-loading layer.
pub fn lower(ast: &RuleSetAst) -> Result<Ruleset, CompileError> {
    let mut result = Ruleset::default();
    let mut defaults = Vec::<PlanAction>::new();
    let mut default_phase = Phase::RequestHeaders;
    let mut defaults_by_phase: Vec<(Phase, Vec<PlanAction>)> = Vec::new();
    let mut pending_chain: Option<usize> = None;

    for directive in &ast.directives {
        match &directive.kind {
            DirectiveKind::SecDefaultAction(list) => {
                defaults = lower_actions(&list.actions, list.span)?;
                default_phase = phase_in(&defaults).unwrap_or(default_phase);
                defaults_by_phase.retain(|(phase, _)| *phase != default_phase);
                defaults_by_phase.push((default_phase, defaults.clone()));
            }
            DirectiveKind::SecRule(rule) => {
                let explicit = lower_actions(&rule.actions.actions, rule.actions.span)?;
                let inherited_phase =
                    pending_chain.and_then(|parent| result.rules.get(parent).map(|r| r.phase));
                let phase = phase_in(&explicit)
                    .or(inherited_phase)
                    .unwrap_or(default_phase);
                let mut actions = defaults_by_phase
                    .iter()
                    .find(|(p, _)| *p == phase)
                    .map(|(_, a)| a.clone())
                    .unwrap_or_else(|| defaults.clone());
                actions.extend(explicit);
                let chained = rule.chain || actions.iter().any(|a| matches!(a, PlanAction::Chain));
                let index = result.rules.len();
                if let Some(parent) = pending_chain.take() {
                    if result.rules[parent].phase != phase {
                        return Err(CompileError {
                            kind: CompileErrorKind::Chain,
                            span: directive.span,
                        });
                    }
                    result.rules[parent].next_in_chain = Some(index);
                }
                let mut plan = lower_rule(rule, index, phase, actions)?;
                if chained {
                    pending_chain = Some(index);
                }
                plan.next_in_chain = None;
                result.push(plan);
            }
            DirectiveKind::SecAction(list) => {
                let mut actions = defaults.clone();
                actions.extend(lower_actions(&list.actions, list.span)?);
                let phase = phase_in(&actions).unwrap_or(default_phase);
                let index = result.rules.len();
                result.push(PlanRule {
                    ordinal: index,
                    id: action_value(&actions, b"id"),
                    phase,
                    targets: Vec::new(),
                    operator: OperatorCall {
                        name: Arc::from(&b"always"[..]),
                        argument: Arc::from([]),
                        negated: false,
                    },
                    transformations: Vec::new(),
                    actions,
                    next_in_chain: None,
                });
            }
            DirectiveKind::SecMarker(name) => result
                .markers
                .push((Arc::from(name.as_slice()), result.rules.len())),
            DirectiveKind::Generic { name, arguments }
                if name.eq_ignore_ascii_case(b"SecRuleEngine") =>
            {
                let value = arguments
                    .first()
                    .map(|argument| argument.cooked.as_slice())
                    .unwrap_or_default();
                result.engine_mode = if value.eq_ignore_ascii_case(b"On") {
                    RuleEngineMode::On
                } else if value.eq_ignore_ascii_case(b"Off") {
                    RuleEngineMode::Off
                } else if value.eq_ignore_ascii_case(b"DetectionOnly") {
                    RuleEngineMode::DetectionOnly
                } else {
                    return Err(CompileError {
                        kind: CompileErrorKind::Directive,
                        span: directive.span,
                    });
                };
            }
            DirectiveKind::SecRuleUpdateTargetById { .. }
            | DirectiveKind::SecRuleUpdateActionById { .. }
            | DirectiveKind::Generic { .. } => {
                // These directives need ruleset-wide resolution or an explicit resource/extension provider.
                return Err(CompileError {
                    kind: CompileErrorKind::Directive,
                    span: directive.span,
                });
            }
        }
    }
    if let Some(index) = pending_chain {
        let span = ast.directives.last().map_or(Span::new(0, 0, 0), |d| d.span);
        let _ = index;
        return Err(CompileError {
            kind: CompileErrorKind::Chain,
            span,
        });
    }
    let mut ids: Vec<&[u8]> = Vec::new();
    for rule in &result.rules {
        if let Some(id) = &rule.id {
            if id.is_empty() || ids.iter().any(|seen| seen.eq_ignore_ascii_case(id)) {
                return Err(CompileError {
                    kind: CompileErrorKind::Action,
                    span: ast
                        .directives
                        .get(rule.ordinal)
                        .map_or(Span::new(0, 0, 0), |d| d.span),
                });
            }
            ids.push(id);
        }
    }
    Ok(result)
}

fn lower_rule(
    rule: &Rule,
    ordinal: usize,
    phase: Phase,
    actions: Vec<PlanAction>,
) -> Result<PlanRule, CompileError> {
    let operator = &rule.operator;
    let operator_name = if operator.name.is_empty() {
        b"rx".as_slice()
    } else {
        operator.name.as_slice()
    };
    let argument = operator.argument.as_deref().unwrap_or_default();
    let mut op_arg: Arc<[u8]> = Arc::from(argument);
    if operator_name.eq_ignore_ascii_case(b"streq")
        || operator_name.eq_ignore_ascii_case(b"contains")
    {
        op_arg = Arc::from(argument);
    }
    Ok(PlanRule {
        ordinal,
        id: action_value(&actions, b"id"),
        phase,
        targets: rule.targets.iter().map(lower_target).collect(),
        operator: OperatorCall {
            name: Arc::from(operator_name),
            argument: op_arg,
            negated: operator.negated,
        },
        transformations: transformations(&rule.actions.actions),
        actions,
        next_in_chain: None,
    })
}

fn lower_target(target: &Target) -> PlanTarget {
    PlanTarget {
        variable: Arc::from(target.variable.as_slice()),
        key: target.selector.as_deref().map(Arc::from),
        excluded: target.negated,
    }
}

fn lower_actions(actions: &[Action], _span: Span) -> Result<Vec<PlanAction>, CompileError> {
    actions
        .iter()
        .map(|action| {
            let value = action.value.as_deref().unwrap_or_default();
            let needs_value = || {
                if action.value.is_some() {
                    Ok(())
                } else {
                    Err(CompileError {
                        kind: CompileErrorKind::Action,
                        span: action.span,
                    })
                }
            };
            let name = action.name.as_slice();
            if name.eq_ignore_ascii_case(b"t")
                || name.eq_ignore_ascii_case(b"rev")
                || name.eq_ignore_ascii_case(b"severity")
            {
                return Ok(None);
            }
            let lowered = if name.eq_ignore_ascii_case(b"phase") {
                needs_value()?;
                PlanAction::Phase(parse_phase(value).ok_or(CompileError {
                    kind: CompileErrorKind::Phase,
                    span: action.span,
                })?)
            } else if name.eq_ignore_ascii_case(b"chain") {
                PlanAction::Chain
            } else if name.eq_ignore_ascii_case(b"pass") {
                PlanAction::Pass
            } else if name.eq_ignore_ascii_case(b"capture") {
                PlanAction::Capture
            } else if name.eq_ignore_ascii_case(b"multimatch") {
                PlanAction::MultiMatch
            } else if name.eq_ignore_ascii_case(b"log") {
                PlanAction::Log
            } else if name.eq_ignore_ascii_case(b"nolog") {
                PlanAction::NoLog
            } else if name.eq_ignore_ascii_case(b"deny") || name.eq_ignore_ascii_case(b"block") {
                PlanAction::Deny { status: None }
            } else if name.eq_ignore_ascii_case(b"status") {
                needs_value()?;
                let status = std::str::from_utf8(value)
                    .ok()
                    .and_then(|s| s.parse::<u16>().ok())
                    .filter(|s| (100..=599).contains(s))
                    .ok_or(CompileError {
                        kind: CompileErrorKind::Action,
                        span: action.span,
                    })?;
                PlanAction::Status(status)
            } else if name.eq_ignore_ascii_case(b"msg") {
                needs_value()?;
                PlanAction::Message(Arc::from(value))
            } else if name.eq_ignore_ascii_case(b"redirect") {
                needs_value()?;
                PlanAction::Redirect(Arc::from(value))
            } else if name.eq_ignore_ascii_case(b"setvar") {
                lower_setvar(value, action.span)?
            } else if name.eq_ignore_ascii_case(b"skip") {
                needs_value()?;
                let count = std::str::from_utf8(value)
                    .ok()
                    .and_then(|s| s.parse::<usize>().ok())
                    .ok_or(CompileError {
                        kind: CompileErrorKind::Action,
                        span: action.span,
                    })?;
                PlanAction::Skip(count)
            } else if name.eq_ignore_ascii_case(b"skipafter") {
                needs_value()?;
                PlanAction::SkipAfter(Arc::from(value))
            } else {
                PlanAction::Extension {
                    name: Arc::from(name),
                    argument: Arc::from(value),
                }
            };
            Ok(Some(lowered))
        })
        .collect::<Result<Vec<_>, CompileError>>()
        .map(|items| items.into_iter().flatten().collect())
}

fn lower_setvar(value: &[u8], span: Span) -> Result<PlanAction, CompileError> {
    let unset = value.first() == Some(&b'!');
    let value = if unset { &value[1..] } else { value };
    let separator = value
        .iter()
        .position(|byte| *byte == b'=')
        .ok_or(CompileError {
            kind: CompileErrorKind::Action,
            span,
        })?;
    let (key, rhs) = value.split_at(separator);
    let value = &rhs[1..];
    let key = key.strip_prefix(b"tx.").unwrap_or(key);
    if key.is_empty() {
        return Err(CompileError {
            kind: CompileErrorKind::Action,
            span,
        });
    }
    if unset || value.is_empty() {
        return Ok(PlanAction::UnsetTransaction {
            key: Arc::from(key),
        });
    }
    let (key, value) = if matches!(value.first(), Some(b'+' | b'-')) {
        let mut compound_key = key.to_vec();
        compound_key.push(b' ');
        compound_key.push(value[0]);
        (compound_key, &value[1..])
    } else {
        (key.to_vec(), value)
    };
    Ok(PlanAction::SetTransaction {
        key: Arc::from(key),
        value: Arc::from(value),
    })
}

fn transformations(actions: &[Action]) -> Vec<Arc<[u8]>> {
    let mut result = Vec::new();
    for action in actions {
        if action.name.eq_ignore_ascii_case(b"t")
            && let Some(transform) = &action.value
        {
            let name = transform.to_ascii_lowercase();
            if name == b"none" {
                result.clear();
            } else {
                result.push(Arc::from(name));
            }
        }
    }
    result
}

fn action_value(actions: &[PlanAction], name: &[u8]) -> Option<Arc<[u8]>> {
    actions.iter().find_map(|action| match action {
        PlanAction::Extension {
            name: found,
            argument,
        } if found.eq_ignore_ascii_case(name) => Some(argument.clone()),
        _ => None,
    })
}

fn phase_in(actions: &[PlanAction]) -> Option<Phase> {
    actions.iter().find_map(|action| {
        if let PlanAction::Phase(phase) = action {
            Some(*phase)
        } else {
            None
        }
    })
}

fn parse_phase(value: &[u8]) -> Option<Phase> {
    if value.eq_ignore_ascii_case(b"1")
        || value.eq_ignore_ascii_case(b"request")
        || value.eq_ignore_ascii_case(b"requestheaders")
    {
        Some(Phase::RequestHeaders)
    } else if value.eq_ignore_ascii_case(b"2") || value.eq_ignore_ascii_case(b"requestbody") {
        Some(Phase::RequestBody)
    } else if value.eq_ignore_ascii_case(b"3") || value.eq_ignore_ascii_case(b"responseheaders") {
        Some(Phase::ResponseHeaders)
    } else if value.eq_ignore_ascii_case(b"4") || value.eq_ignore_ascii_case(b"responsebody") {
        Some(Phase::ResponseBody)
    } else if value.eq_ignore_ascii_case(b"5") || value.eq_ignore_ascii_case(b"logging") {
        Some(Phase::Logging)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::{ActionList, Directive, Operator, Rule as AstRule};

    fn span(at: usize) -> Span {
        Span::new(1, at, at + 1)
    }
    fn action(name: &[u8], value: Option<&[u8]>, at: usize) -> Action {
        Action {
            name: name.to_vec(),
            value: value.map(<[u8]>::to_vec),
            span: span(at),
        }
    }
    fn rule(actions: Vec<Action>, chain: bool, at: usize) -> Directive {
        Directive {
            kind: DirectiveKind::SecRule(AstRule {
                targets: vec![Target {
                    negated: false,
                    variable: b"ARGS".to_vec(),
                    selector: Some(b"x".to_vec()),
                    span: span(at),
                }],
                operator: Operator {
                    negated: false,
                    name: b"streq".to_vec(),
                    argument: Some(b"bad".to_vec()),
                    span: span(at),
                },
                actions: ActionList {
                    actions,
                    span: span(at),
                },
                chain,
            }),
            span: span(at),
        }
    }

    #[test]
    fn lowers_ast_targets_defaults_phases_mutations_and_chains() {
        let ast = RuleSetAst {
            directives: vec![
                Directive {
                    kind: DirectiveKind::SecDefaultAction(ActionList {
                        actions: vec![action(b"phase", Some(b"2"), 1), action(b"log", None, 2)],
                        span: span(1),
                    }),
                    span: span(1),
                },
                rule(
                    vec![
                        action(b"setvar", Some(b"tx.flag=1"), 3),
                        action(b"chain", None, 4),
                    ],
                    true,
                    3,
                ),
                rule(vec![action(b"deny", None, 5)], false, 5),
            ],
        };
        let plan = lower(&ast).expect("valid AST");
        assert_eq!(plan.phases[3], vec![0]);
        assert_eq!(plan.rules[0].next_in_chain, Some(1));
        assert_eq!(plan.rules[1].phase, Phase::RequestBody);
        assert_eq!(plan.rules[0].targets[0].key.as_deref(), Some(&b"x"[..]));
        assert!(matches!(
            plan.rules[0].actions[2],
            PlanAction::SetTransaction { .. }
        ));
        assert!(matches!(
            plan.rules[1].actions.last(),
            Some(PlanAction::Deny { .. })
        ));
    }

    #[test]
    fn rejects_missing_chain_member_and_invalid_action_value() {
        let orphan = RuleSetAst {
            directives: vec![rule(vec![action(b"chain", None, 8)], true, 8)],
        };
        assert_eq!(
            lower(&orphan).expect_err("orphan chain").kind,
            CompileErrorKind::Chain
        );
        let bad_status = RuleSetAst {
            directives: vec![rule(vec![action(b"status", Some(b"700"), 9)], false, 9)],
        };
        assert_eq!(
            lower(&bad_status).expect_err("invalid HTTP status").kind,
            CompileErrorKind::Action
        );
    }

    #[test]
    fn transformations_are_case_insensitive_and_none_resets_prior_steps() {
        let parsed = vec![
            action(b"t", Some(b"lowercase"), 1),
            action(b"t", Some(b"removeWhitespace"), 2),
            action(b"t", Some(b"NONE"), 3),
            action(b"t", Some(b"compressWhitespace"), 4),
        ];
        assert_eq!(
            transformations(&parsed),
            vec![Arc::<[u8]>::from(&b"compresswhitespace"[..])]
        );
    }

    #[test]
    fn status_does_not_imply_deny_and_engine_mode_is_ruleset_wide() {
        let ast = RuleSetAst {
            directives: vec![
                rule(vec![action(b"status", Some(b"403"), 1)], false, 1),
                Directive {
                    kind: DirectiveKind::Generic {
                        name: b"SecRuleEngine".to_vec(),
                        arguments: vec![crate::ast::AstArgument {
                            raw: b"DetectionOnly".to_vec(),
                            cooked: b"DetectionOnly".to_vec(),
                            span: span(2),
                        }],
                    },
                    span: span(2),
                },
            ],
        };
        let plan = lower(&ast).expect("valid settings");
        assert!(
            plan.rules[0]
                .actions
                .iter()
                .any(|item| matches!(item, PlanAction::Status(403)))
        );
        assert!(
            !plan.rules[0]
                .actions
                .iter()
                .any(|item| matches!(item, PlanAction::Deny { .. }))
        );
        assert_eq!(plan.engine_mode, RuleEngineMode::DetectionOnly);
    }
}
