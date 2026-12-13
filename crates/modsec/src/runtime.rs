//! Transaction-local state and phase execution.

use crate::{
    bindings::{Bindings, Observers, failure},
    builtins::{
        action::{self, ActionContext, MacroResolver},
        collections::Collection,
        operator::predicate,
        transformation::Transform,
    },
    compile::ir::{self, Action, Rule, Ruleset},
    execute::{self, Candidate, MatchResult, Runtime},
    input::TransactionInput,
};

/// A proposed host intervention. The engine never writes to a connection itself.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Intervention {
    /// Reject the request with the optional status.
    Deny(Option<u16>),
    /// Redirect to this byte string.
    Redirect(Vec<u8>),
}

/// A transaction's observable rule execution record.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LogEvent {
    /// Rule ordinal.
    pub rule: usize,
    /// Message bytes.
    pub message: Vec<u8>,
}

/// Mutable state for one transaction. The input itself remains host-owned.
#[derive(Clone, Debug, Default)]
pub struct State {
    /// Transaction variables.
    pub tx: Collection,
    /// Pending disruptive result.
    pub pending: Option<Intervention>,
    /// Emitted message events.
    pub logs: Vec<LogEvent>,
    /// Response status proposed by `status`.
    pub status: Option<u16>,
    /// Current logging policy.
    pub logging: bool,
    /// Remaining ordered skip count.
    pub cursor: execute::Cursor,
    captures: Vec<Vec<u8>>,
    staged: Vec<Vec<u8>>,
    skip_after: Option<Vec<u8>>,
}

impl State {
    /// Executes one ruleset phase against borrowed or owned transaction inputs.
    pub fn process_phase(
        &mut self,
        phase: ir::Phase,
        input: &TransactionInput<'_>,
        rules: &Ruleset,
    ) -> crate::error::Result<()> {
        self.process_bound(phase, input, rules, &[], &mut Observers::default())
    }
    pub(crate) fn process_bound(
        &mut self,
        phase: ir::Phase,
        input: &TransactionInput<'_>,
        rules: &Ruleset,
        bindings: &[Bindings],
        observers: &mut Observers,
    ) -> crate::error::Result<()> {
        if rules.engine_mode == ir::RuleEngineMode::Off {
            return Ok(());
        }
        let slot = ir::phase_index(phase);
        let entries = rules
            .phases
            .get(slot)
            .map(Vec::as_slice)
            .unwrap_or_default();
        let markers: Vec<_> = rules
            .markers
            .iter()
            .map(|(m, i)| (m.to_vec(), *i))
            .collect();
        let plan = execute::PhasePlan {
            rules: &rules.rules,
            entries,
            markers: &markers,
        };
        let mut cursor = std::mem::take(&mut self.cursor);
        observers.emit("phase.enter", None, Some(&[slot as u8]));
        let mut adapter = Adapter {
            bindings,
            observers,
            rules,
            state: self,
            input,
            mode: rules.engine_mode,
        };
        let outcome = execute::execute_phase(plan, &mut adapter, &mut cursor);
        adapter.state.cursor = cursor;
        adapter.observers.emit(
            if outcome.is_ok() {
                "phase.exit"
            } else {
                "phase.error"
            },
            None,
            Some(&[slot as u8]),
        );
        outcome
    }
}

struct Adapter<'s, 'i> {
    state: &'s mut State,
    input: &'i TransactionInput<'i>,
    mode: ir::RuleEngineMode,
    bindings: &'s [Bindings],
    observers: &'s mut Observers,
    rules: &'s Ruleset,
}

impl MacroResolver for State {
    fn resolve_macro(&self, name: &[u8]) -> Option<Vec<u8>> {
        name.get(0..3)
            .filter(|p| p.eq_ignore_ascii_case(b"tx.") || p.eq_ignore_ascii_case(b"tx:"))
            .map(|_| &name[3..])
            .and_then(|key| {
                self.tx
                    .iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case(key))
                    .map(|(_, v)| v)
            })
            .map(<[u8]>::to_vec)
    }
}
impl ActionContext for State {
    fn set_transaction(&mut self, key: &[u8], value: Vec<u8>) {
        let normalized: Vec<u8> = key.iter().map(u8::to_ascii_lowercase).collect();
        self.tx.set(normalized, value);
    }
    fn unset_transaction(&mut self, key: &[u8]) {
        self.tx.unset(&key.to_ascii_lowercase());
    }
    fn stage_message(&mut self, message: Vec<u8>) {
        self.staged.push(message);
    }
    fn set_logging(&mut self, enabled: bool) {
        self.logging = enabled;
    }
    fn propose_deny(&mut self, status: Option<u16>) {
        self.pending = Some(Intervention::Deny(status));
    }
    fn propose_redirect(&mut self, target: Vec<u8>) {
        self.pending = Some(Intervention::Redirect(target));
    }
    fn select_phase(&mut self, _: ir::Phase) {}
    fn skip_rules(&mut self, count: usize) {
        self.cursor.skip(count);
    }
    fn skip_after(&mut self, marker: &[u8]) {
        self.skip_after = Some(marker.to_vec());
    }
    fn invoke_extension(&mut self, _: &[u8], _: Vec<u8>) {}
}

impl execute::Rule for Rule {
    fn identity(&self) -> u64 {
        self.ordinal as u64
    }
    fn always(&self) -> bool {
        self.operator.name.eq_ignore_ascii_case(b"always")
    }
    fn negated(&self) -> bool {
        self.operator.negated
    }
    fn multi_match(&self) -> bool {
        self.actions.iter().any(|a| matches!(a, Action::MultiMatch))
    }
    fn transform_count(&self) -> usize {
        self.transformations.len()
    }
    fn children(&self) -> &[usize] {
        self.next_in_chain.as_slice()
    }
    fn expects_chain(&self) -> bool {
        self.actions.contains(&Action::Chain)
    }
    fn transform(&self, index: usize, value: &mut Vec<u8>) {
        if let Some(name) = self.transformations.get(index)
            && let Some(t) = Transform::parse(name)
        {
            t.apply(value, None);
        }
    }
    fn evaluate(&self, value: &[u8]) -> MatchResult {
        let parsed = predicate::parse(&self.operator.name, &self.operator.argument)
            .ok()
            .flatten();
        let result = parsed.as_ref().map(|p| predicate::evaluate(p, value));
        result.map_or(
            MatchResult {
                matched: false,
                offset: None,
                length: None,
            },
            |m| MatchResult {
                matched: m.matched,
                offset: m.offset,
                length: m.length,
            },
        )
    }
}

impl Runtime<Rule> for Adapter<'_, '_> {
    fn transform(
        &mut self,
        rule: &Rule,
        index: usize,
        value: &mut Vec<u8>,
    ) -> crate::error::Result<()> {
        if let Some(transform) = self
            .bindings
            .get(rule.ordinal)
            .and_then(|b| b.transforms.get(index))
            .and_then(Option::as_ref)
        {
            let before = std::mem::take(value);
            *value = transform
                .transform(std::borrow::Cow::Owned(before), self.state)
                .map_err(failure)?
                .into_owned();
        } else {
            execute::Rule::transform(rule, index, value);
        }
        Ok(())
    }
    fn evaluate(&mut self, rule: &Rule, value: &[u8]) -> crate::error::Result<MatchResult> {
        if let Some(operator) = self
            .bindings
            .get(rule.ordinal)
            .and_then(|b| b.operator.as_ref())
        {
            let matched = operator.evaluate(value, self.state).map_err(failure)?;
            return Ok(MatchResult {
                matched,
                offset: None,
                length: None,
            });
        }
        let argument = action::expand_macros(&rule.operator.argument, self.state);
        if let Some(list) =
            crate::builtins::operator::lists::Lists::parse(&rule.operator.name, &argument).map_err(
                |e| {
                    crate::error::EngineError::new(
                        crate::error::ErrorKind::Compile,
                        "invalid list operator parameter",
                    )
                    .with_source(e)
                },
            )?
        {
            return Ok(MatchResult {
                matched: list.is_match(value),
                offset: None,
                length: None,
            });
        }
        let operator_name = rule
            .operator
            .name
            .strip_prefix(b"@")
            .unwrap_or(&rule.operator.name);
        if operator_name.eq_ignore_ascii_case(b"rx")
            || operator_name.eq_ignore_ascii_case(b"rxGlobal")
        {
            let regex = modsec_pcre2::CompiledRegex::compile(
                &argument,
                modsec_pcre2::CompileOptions::default(),
            )
            .map_err(|e| {
                crate::error::EngineError::new(
                    crate::error::ErrorKind::Compile,
                    "invalid regular expression",
                )
                .with_source(e)
            })?;
            let captures = regex
                .captures(
                    value,
                    modsec_pcre2::MatchOptions {
                        global: operator_name.eq_ignore_ascii_case(b"rxGlobal"),
                        ..Default::default()
                    },
                )
                .map_err(|e| {
                    crate::error::EngineError::new(
                        crate::error::ErrorKind::Processor,
                        "regular expression execution failed",
                    )
                    .with_source(e)
                })?;
            let matched = captures.iter().any(|capture| capture.group == 0);
            if matched && rule.actions.iter().any(|a| matches!(a, Action::Capture)) {
                for capture in captures {
                    if let Some(bytes) = value.get(capture.range) {
                        self.state
                            .tx
                            .set(capture.group.to_string().into_bytes(), bytes.to_vec());
                    }
                }
            }
            let first = regex
                .captures(value, Default::default())
                .ok()
                .and_then(|c| c.into_iter().find(|x| x.group == 0));
            return Ok(MatchResult {
                matched,
                offset: first.as_ref().map(|c| c.range.start),
                length: first.map(|c| c.range.len()),
            });
        }
        let parsed = predicate::parse(&rule.operator.name, &argument).map_err(|e| {
            crate::error::EngineError::new(
                crate::error::ErrorKind::Compile,
                "invalid operator parameter",
            )
            .with_source(e)
        })?;
        if let Some(p) = parsed {
            let m = predicate::evaluate(&p, value);
            return Ok(MatchResult {
                matched: m.matched,
                offset: m.offset,
                length: m.length,
            });
        }
        Ok(execute::Rule::evaluate(rule, value))
    }
    fn candidates(&mut self, rule: &Rule) -> crate::error::Result<Vec<Candidate>> {
        let mut out = Vec::new();
        for (slot, target) in rule.targets.iter().enumerate() {
            if target.excluded {
                continue;
            }
            let count = target.variable.starts_with(b"&");
            let variable = target
                .variable
                .strip_prefix(b"&")
                .unwrap_or(&target.variable);
            let start = out.len();
            if let Some(provider) = self
                .bindings
                .get(rule.ordinal)
                .and_then(|b| b.variables.get(slot))
                .and_then(Option::as_ref)
            {
                provider
                    .resolve(
                        self.state,
                        target.key.as_deref().unwrap_or_default(),
                        &mut |entry| {
                            let mut name = variable.to_vec();
                            if let Some(key) = entry.name {
                                name.push(b':');
                                name.extend_from_slice(key);
                            }
                            out.push(Candidate {
                                name,
                                value: entry.value.to_vec(),
                            });
                        },
                    )
                    .map_err(failure)?;
            } else {
                let selection = crate::builtins::variable::TargetSelection::default();
                let resolved = match variable.to_ascii_uppercase().as_slice() {
                    b"REQUEST_METHOD" => crate::builtins::variable::resolve(
                        crate::builtins::variable::BuiltinVariable::RequestMethod,
                        &self.input.request,
                        &selection,
                    ),
                    b"REQUEST_URI" | b"REQUEST_URI_RAW" => crate::builtins::variable::resolve(
                        crate::builtins::variable::BuiltinVariable::RequestUri,
                        &self.input.request,
                        &selection,
                    ),
                    b"REQUEST_BODY" => crate::builtins::variable::resolve(
                        crate::builtins::variable::BuiltinVariable::RequestBody,
                        &self.input.request,
                        &selection,
                    ),
                    b"ARGS" | b"ARGS_GET" | b"ARGS_NAMES" => crate::builtins::variable::resolve(
                        if variable == b"ARGS_GET" {
                            crate::builtins::variable::BuiltinVariable::ArgsGet
                        } else if variable == b"ARGS_NAMES" {
                            crate::builtins::variable::BuiltinVariable::ArgsNames
                        } else {
                            crate::builtins::variable::BuiltinVariable::Args
                        },
                        &self.input.request,
                        &selection,
                    ),
                    b"REQUEST_HEADERS" => crate::builtins::variable::resolve(
                        crate::builtins::variable::BuiltinVariable::RequestHeaders,
                        &self.input.request,
                        &selection,
                    ),
                    b"RESPONSE_BODY" => vec![crate::builtins::variable::VariableValue {
                        name: std::borrow::Cow::Borrowed(&[]),
                        value: self.input.response.body.clone(),
                    }],
                    b"RESPONSE_HEADERS" => self
                        .input
                        .response
                        .headers
                        .iter()
                        .map(|h| crate::builtins::variable::VariableValue {
                            name: h.name.clone(),
                            value: h.value.clone(),
                        })
                        .collect(),
                    b"RESPONSE_STATUS" => self
                        .input
                        .response
                        .status
                        .into_iter()
                        .map(|status| crate::builtins::variable::VariableValue {
                            name: std::borrow::Cow::Borrowed(&[]),
                            value: std::borrow::Cow::Owned(status.to_string().into_bytes()),
                        })
                        .collect(),
                    b"TX" => self
                        .state
                        .tx
                        .iter()
                        .map(|(name, value)| crate::builtins::variable::VariableValue {
                            name: std::borrow::Cow::Borrowed(name),
                            value: std::borrow::Cow::Borrowed(value),
                        })
                        .collect(),
                    _ => Vec::new(),
                };
                for value in resolved {
                    if target.excluded
                        || target
                            .key
                            .as_deref()
                            .is_some_and(|k| !k.eq_ignore_ascii_case(&value.name))
                    {
                        continue;
                    }
                    let mut name = variable.to_vec();
                    if !value.name.is_empty() {
                        name.push(b':');
                        name.extend_from_slice(&value.name);
                    }
                    out.push(Candidate {
                        name,
                        value: value.value.into_owned(),
                    });
                }
            }
            for exclude in rule
                .targets
                .iter()
                .filter(|e| e.excluded && e.variable.eq_ignore_ascii_case(variable))
            {
                let mut i = 0;
                out.retain(|entry| {
                    let keep = i < start
                        || exclude.key.as_deref().is_some_and(|key| {
                            !entry
                                .name
                                .get(variable.len() + 1..)
                                .is_some_and(|n| n.eq_ignore_ascii_case(key))
                        });
                    i += 1;
                    keep
                });
            }
            if count {
                let total = out.len() - start;
                out.truncate(start);
                out.push(Candidate {
                    name: variable.to_vec(),
                    value: total.to_string().into_bytes(),
                });
            }
        }
        Ok(out)
    }
    fn before_attempt(&mut self, rule: &Rule) {
        self.observers.emit("rule.enter", rule.id.as_deref(), None);
        self.staged_clear();
    }
    fn candidate_matched(&mut self, rule: &Rule, _: &Candidate, value: &[u8], result: MatchResult) {
        self.observers
            .emit("candidate.match", rule.id.as_deref(), Some(value));
        if rule.actions.iter().any(|a| matches!(a, Action::Capture))
            && let (Some(start), Some(len)) = (result.offset, result.length)
            && let Some(end) = start.checked_add(len).filter(|end| *end <= value.len())
        {
            self.state.captures.push(value[start..end].to_vec());
            if let Some(capture) = self.state.captures.last() {
                self.state.tx.set(b"0".to_vec(), capture.clone());
            }
        }
    }
    fn link_matched(&mut self, rule: &Rule) -> crate::error::Result<()> {
        for (slot, action_item) in rule.actions.iter().enumerate() {
            if let Some(action) = self
                .bindings
                .get(rule.ordinal)
                .and_then(|b| b.actions.get(slot))
                .and_then(Option::as_ref)
            {
                action.execute(self.state).map_err(failure)?;
                self.observers
                    .emit("action.execute", rule.id.as_deref(), None);
                continue;
            }
            if self.mode == ir::RuleEngineMode::DetectionOnly
                && matches!(action_item, Action::Deny { .. } | Action::Redirect(_))
            {
                continue;
            }
            match action_item {
                Action::SetTransaction { .. }
                | Action::UnsetTransaction { .. }
                | Action::AdjustTransaction { .. } => continue,
                Action::Status(code) => self.state.status = Some(*code),
                _ => {
                    action::apply_action(action_item, self.state);
                }
            }
        }
        if self.state.logging {
            for message in self.state.staged.drain(..) {
                self.state.logs.push(LogEvent {
                    rule: rule.ordinal,
                    message,
                });
            }
        }
        Ok(())
    }
    fn parent_matched(&mut self, rule: &Rule) {
        for item in &rule.actions {
            if matches!(
                item,
                Action::SetTransaction { .. }
                    | Action::UnsetTransaction { .. }
                    | Action::AdjustTransaction { .. }
            ) {
                action::apply_action(item, self.state);
                self.observers
                    .emit("transaction.change", rule.id.as_deref(), None);
            }
        }
    }
    fn observed(&mut self, ordinal: u64, matched: bool) {
        let id = self
            .rules
            .rules
            .get(ordinal as usize)
            .and_then(|r| r.id.as_deref());
        self.observers
            .emit(if matched { "rule.match" } else { "rule.miss" }, id, None);
    }
    fn take_skip(&mut self) -> usize {
        std::mem::take(&mut self.state.cursor).remaining()
    }
    fn take_skip_after(&mut self, _: &Rule) -> Option<Vec<u8>> {
        self.state.skip_after.take()
    }
    fn should_stop(&self) -> bool {
        self.state.pending.is_some()
    }
}
impl Adapter<'_, '_> {
    fn staged_clear(&mut self) {
        self.state.staged.clear();
    }
}

#[cfg(test)]
mod regex_engine_tests {
    use super::*;
    use crate::{Engine, compile::ir::Phase, input::RequestInput};

    #[test]
    fn regex_and_global_captures_are_written_to_tx() {
        let source = br#"SecRule REQUEST_URI "@rx (a)(b)" "id:91,phase:1,capture"
SecRule REQUEST_URI "@rxGlobal a+" "id:92,phase:1,capture""#;
        let engine = Engine::compile_source(1, source).unwrap();
        let input = TransactionInput {
            request: RequestInput::borrowed(b"GET", b"/ab aa", b""),
            ..Default::default()
        };
        let mut state = State::default();
        state
            .process_phase(Phase::RequestHeaders, &input, engine.ruleset())
            .unwrap();
        assert_eq!(state.tx.get(b"0"), Some(b"a".as_slice()));
        assert_eq!(state.tx.get(b"1"), Some(b"a".as_slice()));
        assert_eq!(state.tx.get(b"2"), Some(b"b".as_slice()));
    }

    #[test]
    fn phrase_operator_matches_bytes_case_insensitively() {
        let source = br#"SecRule REQUEST_URI "@pm alpha beta" "id:93,phase:1,setvar:tx.hit=1""#;
        let engine = Engine::compile_source(1, source).unwrap();
        let input = TransactionInput {
            request: RequestInput::borrowed(b"GET", b"xxBETAxx", b""),
            ..Default::default()
        };
        let mut state = State::default();
        state
            .process_phase(Phase::RequestHeaders, &input, engine.ruleset())
            .unwrap();
        assert_eq!(state.tx.get(b"hit"), Some(b"1".as_slice()));
    }
}
