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
    /// A top-level SecRule has no nonzero ID.
    MissingId,
    /// An earlier top-level SecRule has the same ID.
    DuplicateId,
    /// A default action list is invalid or duplicated within the phase.
    DefaultAction,
}

impl std::fmt::Display for CompileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "invalid {:?} at source {} bytes {}..{}",
            self.kind, self.span.source, self.span.start, self.span.end
        )
    }
}

impl std::error::Error for CompileError {}

#[derive(Default)]
struct Defaults {
    runtime: Vec<PlanAction>,
    disruptive: Vec<PlanAction>,
    transforms: Vec<Arc<[u8]>>,
}

fn disruptive(action: &PlanAction) -> bool {
    match action {
        PlanAction::Deny { .. } | PlanAction::Pass | PlanAction::Redirect(_) => true,
        PlanAction::Extension { name, .. } => {
            name.eq_ignore_ascii_case(b"allow") || name.eq_ignore_ascii_case(b"drop")
        }
        _ => false,
    }
}

fn is_block(action: &PlanAction) -> bool {
    matches!(action,PlanAction::Extension{name,..} if name.eq_ignore_ascii_case(b"block"))
}

// Defaults are per configuration context, not a lexical prefix. A default
// disruption takes effect through 'block', not merely because a rule matched.
fn defaults(ast: &RuleSetAst) -> Result<[Defaults; 7], CompileError> {
    let mut phases: [Defaults; 7] = std::array::from_fn(|_| Defaults::default());
    for directive in &ast.directives {
        let DirectiveKind::SecDefaultAction(list) = &directive.kind else {
            continue;
        };
        let fail = CompileError {
            kind: CompileErrorKind::DefaultAction,
            span: list.span,
        };
        for a in &list.actions {
            if matches!(
                a.name.to_ascii_lowercase().as_slice(),
                b"id" | b"chain" | b"rev" | b"ver" | b"maturity" | b"accuracy"
            ) || (a.name.eq_ignore_ascii_case(b"t")
                && a.value
                    .as_deref()
                    .is_some_and(|v| v.eq_ignore_ascii_case(b"none")))
            {
                return Err(CompileError {
                    span: a.span,
                    ..fail
                });
            }
        }
        let actions = lower_actions(&list.actions, list.span)?;
        let phase = phase_in(&actions).unwrap_or(Phase::RequestHeaders);
        let bucket = &mut phases[ir::phase_index(phase)];
        if !bucket.disruptive.is_empty() {
            return Err(fail);
        }
        bucket.transforms = transformations(&list.actions);
        for a in actions {
            if disruptive(&a) {
                bucket.disruptive.push(a)
            } else if !matches!(a, PlanAction::Phase(_)) && !is_block(&a) {
                bucket.runtime.push(a)
            }
        }
        if bucket.disruptive.is_empty() {
            return Err(fail);
        }
    }
    Ok(phases)
}

impl Defaults {
    fn schedule(&self, actions: Vec<PlanAction>) -> Vec<PlanAction> {
        let mut out = self.runtime.clone();
        let mut last = None;
        for item in actions {
            if is_block(&item) {
                out.extend_from_slice(&self.disruptive);
            } else if disruptive(&item) {
                last = Some(item);
            } else {
                out.push(item);
            }
        }
        out.extend(last);
        out
    }
}

/// Lower the syntax tree to immutable, source-ordered rule plans.
///
/// The caller resolves resources and consumes configuration directives
/// before lowering. IDs are unique across phases for top-level SecRules;
/// neither SecAction nor chain children occupy a rule-ID slot.
pub fn lower(ast: &RuleSetAst) -> Result<Ruleset, CompileError> {
    let mut result = Ruleset::default();
    let defaults = defaults(ast)?;
    let mut pending_chain: Option<usize> = None;
    let mut ids = std::collections::BTreeSet::new();
    let mut target_updates = Vec::new();
    for directive in &ast.directives {
        let error = |kind| CompileError {
            kind,
            span: directive.span,
        };
        match &directive.kind {
            DirectiveKind::SecDefaultAction(_) => {}
            DirectiveKind::SecRule(rule) => {
                let explicit = lower_actions(&rule.actions.actions, rule.actions.span)?;
                let index = result.rules.len();
                let phase = if let Some(parent) = pending_chain.take() {
                    if explicit.iter().any(disruptive) {
                        return Err(error(CompileErrorKind::Chain));
                    }
                    result.rules[parent].next_in_chain = Some(index);
                    result.rules[parent].phase
                } else {
                    let id = action_value(&explicit, b"id")
                        .filter(|v| v.as_ref() != b"0")
                        .ok_or_else(|| error(CompileErrorKind::MissingId))?;
                    if !ids.insert(id) {
                        return Err(error(CompileErrorKind::DuplicateId));
                    }
                    phase_in(&explicit).unwrap_or(Phase::RequestHeaders)
                };
                if rule.chain || explicit.contains(&PlanAction::Chain) {
                    pending_chain = Some(index)
                }
                let default = &defaults[ir::phase_index(phase)];
                let mut plan = lower_rule(rule, index, phase, default.schedule(explicit));
                if !rule.actions.actions.iter().any(|a| {
                    a.name.eq_ignore_ascii_case(b"t")
                        && a.value
                            .as_deref()
                            .is_some_and(|v| v.eq_ignore_ascii_case(b"none"))
                }) {
                    plan.transformations
                        .splice(0..0, default.transforms.iter().cloned());
                }
                result.push(plan);
            }
            DirectiveKind::SecAction(list) => {
                let explicit = lower_actions(&list.actions, list.span)?;
                let phase = phase_in(&explicit).unwrap_or(Phase::RequestHeaders);
                result.push(PlanRule {
                    ordinal: result.rules.len(),
                    id: action_value(&explicit, b"id"),
                    phase,
                    targets: Vec::new(),
                    operator: OperatorCall {
                        name: Arc::from(b"always".as_slice()),
                        argument: Arc::from([]),
                        negated: false,
                    },
                    transformations: Vec::new(),
                    actions: defaults[ir::phase_index(phase)].schedule(explicit),
                    next_in_chain: None,
                });
            }
            DirectiveKind::SecRuleUpdateTargetById {
                rule_ids,
                remove,
                targets,
            } => {
                for id in rule_ids {
                    let number = std::str::from_utf8(id)
                        .ok()
                        .filter(|id| id.as_bytes().iter().all(u8::is_ascii_digit))
                        .and_then(|id| id.parse::<i64>().ok())
                        .ok_or_else(|| error(CompileErrorKind::Directive))?;
                    target_updates.push((number.to_string(), *remove, targets));
                }
            }
            DirectiveKind::SecMarker(name) => result
                .markers
                .push((Arc::from(name.as_slice()), result.rules.len())),
            DirectiveKind::Generic { name, arguments }
                if name.eq_ignore_ascii_case(b"SecRuleEngine") && arguments.len() == 1 =>
            {
                result.engine_mode = match arguments[0].cooked.to_ascii_lowercase().as_slice() {
                    b"on" => RuleEngineMode::On,
                    b"off" => RuleEngineMode::Off,
                    b"detectiononly" => RuleEngineMode::DetectionOnly,
                    _ => return Err(error(CompileErrorKind::Directive)),
                }
            }
            _ => return Err(error(CompileErrorKind::Directive)),
        }
    }
    // The target table is consulted at evaluation time in v3, so an
    // exception is effective before or after the corresponding declaration.
    for (id, remove, targets) in target_updates {
        let specs = crate::exclusions::targets_from_ast(targets);
        for rule in &mut result.rules {
            if rule.id.as_deref() == Some(id.as_bytes()) {
                crate::exclusions::apply_targets(rule, true, remove, &specs);
            }
        }
    }
    // A chain starter at EOF is accepted by v3; the chain cannot complete.
    Ok(result)
}

fn lower_rule(rule: &Rule, ordinal: usize, phase: Phase, actions: Vec<PlanAction>) -> PlanRule {
    let operator = &rule.operator;
    let name = if operator.name.is_empty() {
        b"rx".as_slice()
    } else {
        operator.name.as_slice()
    };
    PlanRule {
        ordinal,
        id: action_value(&actions, b"id"),
        phase,
        targets: rule.targets.iter().map(lower_target).collect(),
        operator: OperatorCall {
            name: Arc::from(name),
            argument: Arc::from(operator.argument.as_deref().unwrap_or_default()),
            negated: operator.negated,
        },
        transformations: transformations(&rule.actions.actions),
        actions,
        next_in_chain: None,
    }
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
            if name.eq_ignore_ascii_case(b"id") {
                let id = std::str::from_utf8(value)
                    .ok()
                    .and_then(|s| s.parse::<i64>().ok());
                if !id.is_some_and(|n| {
                    n >= 0
                        && n.to_string().as_bytes() == value
                        && ((n as f64) as i128) == (n as i128)
                }) {
                    return Err(CompileError {
                        kind: CompileErrorKind::Action,
                        span: action.span,
                    });
                }
            }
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
            } else if name.eq_ignore_ascii_case(b"deny") {
                PlanAction::Deny { status: None }
            } else if name.eq_ignore_ascii_case(b"status") {
                needs_value()?;
                let status = std::str::from_utf8(value)
                    .ok()
                    .and_then(|s| s.parse::<u16>().ok())
                    .filter(|_| value.iter().all(u8::is_ascii_digit))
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
    let error = CompileError {
        kind: CompileErrorKind::Action,
        span,
    };
    let unset = value.starts_with(b"!");
    let expression = value.strip_prefix(b"!").unwrap_or(value);
    let mut parts = expression.splitn(2, |b| *b == b'=');
    let name = parts.next().unwrap_or_default();
    let rhs = parts.next();
    if name.is_empty() || (unset && rhs.is_some()) || matches!(rhs, Some(b"" | b"+" | b"-")) {
        return Err(error);
    }
    let key = if name.len() >= 3
        && name[..2].eq_ignore_ascii_case(b"tx")
        && matches!(name[2], b'.' | b':')
    {
        &name[3..]
    } else {
        // Non-TX destinations retain their namespace for collection dispatch.
        name
    };
    if key.is_empty() {
        return Err(error);
    }
    let key = Arc::from(key);
    if unset {
        return Ok(PlanAction::UnsetTransaction { key });
    }
    let value = rhs.unwrap_or(b"1");
    // The operation is decided at load time. A macro whose *result* starts
    // with a sign is a string assignment, never arithmetic.
    Ok(match value {
        [sign @ (b'+' | b'-'), amount @ ..] => PlanAction::AdjustTransaction {
            key,
            amount: Arc::from(amount),
            subtract: *sign == b'-',
        },
        _ => PlanAction::SetTransaction {
            key,
            value: Arc::from(value),
        },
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
    actions.iter().rev().find_map(|action| match action {
        PlanAction::Extension {
            name: found,
            argument,
        } if found.eq_ignore_ascii_case(name) => Some(argument.clone()),
        _ => None,
    })
}

fn phase_in(actions: &[PlanAction]) -> Option<Phase> {
    actions.iter().rev().find_map(|action| {
        if let PlanAction::Phase(phase) = action {
            Some(*phase)
        } else {
            None
        }
    })
}

fn parse_phase(value: &[u8]) -> Option<Phase> {
    match value.to_ascii_lowercase().as_slice() {
        b"request" => Some(Phase::RequestBody),
        b"response" => Some(Phase::ResponseBody),
        b"logging" => Some(Phase::Logging),
        _ if value.iter().all(u8::is_ascii_digit) => {
            match std::str::from_utf8(value).ok()?.parse::<u8>().ok()? {
                0 => Some(Phase::Connection),
                1 => Some(Phase::RequestHeaders),
                2 => Some(Phase::RequestBody),
                3 => Some(Phase::ResponseHeaders),
                4 => Some(Phase::ResponseBody),
                5 => Some(Phase::Logging),
                _ => None,
            }
        }
        _ => None,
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
                        actions: vec![
                            action(b"phase", Some(b"2"), 1),
                            action(b"log", None, 2),
                            action(b"pass", None, 2),
                        ],
                        span: span(1),
                    }),
                    span: span(1),
                },
                rule(
                    vec![
                        action(b"id", Some(b"10"), 3),
                        action(b"phase", Some(b"request"), 3),
                        action(b"setvar", Some(b"tx.flag=1"), 3),
                        action(b"chain", None, 4),
                    ],
                    true,
                    3,
                ),
                rule(vec![action(b"nolog", None, 5)], false, 5),
            ],
        };
        let plan = lower(&ast).expect("valid AST");
        assert_eq!(plan.phases[3], vec![0]);
        assert_eq!(plan.rules[0].next_in_chain, Some(1));
        assert_eq!(plan.rules[1].phase, Phase::RequestBody);
        assert_eq!(plan.rules[0].targets[0].key.as_deref(), Some(&b"x"[..]));
        assert!(matches!(
            plan.rules[0].actions[3],
            PlanAction::SetTransaction { .. }
        ));
        assert!(matches!(
            plan.rules[1].actions.last(),
            Some(PlanAction::NoLog)
        ));
    }

    fn compile(bytes: &[u8]) -> Result<Ruleset, CompileError> {
        lower(&crate::seclang::parse(1, bytes).unwrap())
    }

    #[test]
    fn id_validation_distinguishes_rule_kinds_and_points_at_duplicate() {
        for rule in [b"SecRule ARGS x".as_slice(), br#"SecRule ARGS x "id:0""#] {
            assert_eq!(compile(rule).unwrap_err().kind, CompileErrorKind::MissingId);
        }
        let source =
            b"SecMarker m\nSecRule ARGS x id:1\nSecAction id:1\nSecRule ARGS y \"phase:2,id:1\"";
        let err = compile(source).unwrap_err();
        assert_eq!(err.kind, CompileErrorKind::DuplicateId);
        assert!(source[err.span.start..].starts_with(b"SecRule ARGS y"));
        assert!(compile(b"SecAction id:1\nSecAction id:1\nSecRule ARGS x id:1").is_ok());
        for value in ["01", "-1", "9007199254740993", "notanid"] {
            let rule = format!("SecRule ARGS x id:{value}");
            assert_eq!(
                compile(rule.as_bytes()).unwrap_err().kind,
                CompileErrorKind::Action
            );
        }
    }

    #[test]
    fn chain_child_inherits_phase_and_cannot_disrupt() {
        let rules = compile(
            br#"SecRule ARGS x "id:1,phase:1,chain"
SecRule ARGS y "phase:3,chain"
SecRule ARGS z "log""#,
        )
        .unwrap();
        assert_eq!(rules.phases[2], [0]);
        assert!(rules.rules.iter().all(|r| r.phase == Phase::RequestHeaders));
        for action in ["deny", "pass", "redirect:/there"] {
            let input = format!("SecRule ARGS x \"id:1,chain\"\nSecRule ARGS y \"{action}\"");
            assert_eq!(
                compile(input.as_bytes()).unwrap_err().kind,
                CompileErrorKind::Chain
            );
        }
        let incomplete = compile(br#"SecRule ARGS x "id:1,chain""#).unwrap();
        assert!(incomplete.rules[0].next_in_chain.is_none());
        assert!(incomplete.rules[0].actions.contains(&PlanAction::Chain));
    }

    #[test]
    fn phase_defaults_apply_to_block_not_pass_and_none_resets_transforms() {
        let rules = compile(
            br#"SecDefaultAction "phase:2,log,deny,t:lowercase"
SecRule ARGS x "id:1,phase:request,block"
SecRule ARGS y "id:2,phase:2,t:none,pass"
SecRule ARGS z "id:3""#,
        )
        .unwrap();
        assert_eq!(rules.rules[0].phase, Phase::RequestBody);
        assert_eq!(rules.rules[0].transformations[0].as_ref(), b"lowercase");
        assert!(
            rules.rules[0]
                .actions
                .contains(&PlanAction::Deny { status: None })
        );
        assert!(rules.rules[1].actions.contains(&PlanAction::Log));
        assert!(
            !rules.rules[1]
                .actions
                .contains(&PlanAction::Deny { status: None })
        );
        assert!(rules.rules[1].transformations.is_empty());
        assert_eq!(rules.rules[2].phase, Phase::RequestHeaders);
        assert!(!rules.rules[2].actions.contains(&PlanAction::Log));
        assert_eq!(parse_phase(b"0"), Some(Phase::Connection));
        assert_eq!(parse_phase(b"Response"), Some(Phase::ResponseBody));
        assert_eq!(parse_phase(b"LOGGING"), Some(Phase::Logging));
        assert_eq!(parse_phase(b"requestbody"), None);
    }

    #[test]
    fn malformed_default_and_action_policies() {
        for list in [
            "log",
            "block",
            "phase:2,pass,t:none",
            "id:1,pass",
            "chain,deny",
        ] {
            let rule = format!("SecDefaultAction \"{list}\"");
            assert_eq!(
                compile(rule.as_bytes()).unwrap_err().kind,
                CompileErrorKind::DefaultAction
            );
        }
        assert_eq!(
            compile(b"SecDefaultAction pass\nSecDefaultAction deny")
                .unwrap_err()
                .kind,
            CompileErrorKind::DefaultAction
        );
        assert_eq!(
            compile(b"SecAction phase:6").unwrap_err().kind,
            CompileErrorKind::Phase
        );
        for a in ["status:bad", "setvar:!tx.x=a", "setvar:tx.x=", "setvar:tx."] {
            let rule = format!("SecAction {a}");
            assert_eq!(
                compile(rule.as_bytes()).unwrap_err().kind,
                CompileErrorKind::Action
            );
        }
        let ok = compile(b"SecAction status:700").unwrap();
        assert!(ok.rules[0].actions.contains(&PlanAction::Status(700)));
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
                rule(
                    vec![
                        action(b"id", Some(b"7"), 1),
                        action(b"status", Some(b"403"), 1),
                    ],
                    false,
                    1,
                ),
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
