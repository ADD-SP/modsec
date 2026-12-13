//! Transaction-local state and phase execution.

use crate::{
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
        let mut adapter = Adapter {
            state: self,
            input,
            mode: rules.engine_mode,
        };
        execute::execute_phase(plan, &mut adapter, &mut cursor);
        if adapter.state.cursor.remaining() > 0 {
            cursor.skip(adapter.state.cursor.remaining());
        }
        adapter.state.cursor = cursor;
        Ok(())
    }
}

struct Adapter<'s, 'i> {
    state: &'s mut State,
    input: &'i TransactionInput<'i>,
    mode: ir::RuleEngineMode,
}

impl MacroResolver for State {
    fn resolve_macro(&self, name: &[u8]) -> Option<Vec<u8>> {
        name.strip_prefix(b"TX.")
            .or_else(|| name.strip_prefix(b"TX:"))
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
        self.tx.unset(key);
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
    fn candidates(&mut self, rule: &Rule) -> Vec<Candidate> {
        let mut out = Vec::new();
        for target in &rule.targets {
            let variable = target.variable.as_ref();
            let selection = crate::builtins::variable::TargetSelection::default();
            let resolved = match variable {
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
                        .is_some_and(|k| k != value.name.as_ref())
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
        out
    }
    fn before_attempt(&mut self, _: &Rule) {
        self.staged_clear();
    }
    fn candidate_matched(&mut self, rule: &Rule, _: &Candidate, value: &[u8], result: MatchResult) {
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
    fn link_matched(&mut self, rule: &Rule) {
        for action_item in &rule.actions {
            if self.mode == ir::RuleEngineMode::DetectionOnly
                && matches!(action_item, Action::Deny { .. } | Action::Redirect(_))
            {
                continue;
            }
            match action_item {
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
    }
    fn parent_matched(&mut self, rule: &Rule) {
        for item in &rule.actions {
            if let Action::SetTransaction { key, value } = item {
                action::apply_action(item, self.state);
                let _ = (key, value);
            }
        }
    }
    fn observed(&mut self, _: u64, _: bool) {}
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
