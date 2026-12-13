//! Runtime effects for compiled actions and byte-oriented macro expansion.
//!

use crate::compile::ir::Action;

/// A variable lookup used to expand `%{NAME}` macros.
pub trait MacroResolver {
    /// Resolves a macro name to bytes; `None` denotes an unavailable value.
    fn resolve_macro(&self, name: &[u8]) -> Option<Vec<u8>>;
}

/// Mutable transaction effects exposed to the action interpreter.
pub trait ActionContext: MacroResolver {
    /// Assigns a transaction-local key/value pair.
    fn set_transaction(&mut self, key: &[u8], value: Vec<u8>);
    /// Removes a transaction-local key.
    fn unset_transaction(&mut self, key: &[u8]);
    /// Stages a rule-associated message event.
    fn stage_message(&mut self, message: Vec<u8>);
    /// Enables logging for the current rule.
    fn set_logging(&mut self, enabled: bool);
    /// Proposes denial with an optional status code.
    fn propose_deny(&mut self, status: Option<u16>);
    /// Proposes a redirect to a resolved target.
    fn propose_redirect(&mut self, target: Vec<u8>);
    /// Selects a phase for ruleset compilation/execution metadata.
    fn select_phase(&mut self, phase: crate::compile::ir::Phase);
    /// Requests skipping the next `count` source-order rules.
    fn skip_rules(&mut self, count: usize);
    /// Requests skipping through a marker.
    fn skip_after(&mut self, marker: &[u8]);
    /// Invokes a registered action extension.
    fn invoke_extension(&mut self, name: &[u8], argument: Vec<u8>);
}

/// The action interpreter's control-flow result.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ActionControl {
    /// Continue evaluating the current execution plan.
    Continue,
    /// A disruptive action was proposed; the executor decides whether to stop.
    Disruptive,
}

/// Expands ModSecurity-style `%{NAME}` macros in a byte template.
///
/// Unknown names expand to empty bytes. A percent sign not followed by an
/// opening brace, or an opening brace without a closing brace, is copied
/// literally. Values and templates need not be UTF-8.
pub fn expand_macros(template: &[u8], resolver: &impl MacroResolver) -> Vec<u8> {
    let mut output = Vec::with_capacity(template.len());
    let mut cursor = 0;
    while cursor < template.len() {
        if template[cursor] == b'%'
            && template.get(cursor + 1) == Some(&b'{')
            && let Some(relative_end) = template[cursor + 2..].iter().position(|byte| *byte == b'}')
        {
            let end = cursor + 2 + relative_end;
            if let Some(value) = resolver.resolve_macro(&template[cursor + 2..end]) {
                output.extend_from_slice(&value);
            }
            cursor = end + 1;
            continue;
        }
        output.push(template[cursor]);
        cursor += 1;
    }
    output
}

/// Applies one compiled IR action to transaction effects.
///
/// Macro expansion happens at application time, so TX assignments and
/// messages observe preceding mutations in action order.
pub fn apply_action(action: &Action, context: &mut impl ActionContext) -> ActionControl {
    match action {
        Action::SetTransaction { key, value } => {
            let key = expand_macros(key, context);
            let value = expand_macros(value, context);
            context.set_transaction(&key, value);
            ActionControl::Continue
        }
        Action::UnsetTransaction { key } => {
            let key = expand_macros(key, context);
            context.unset_transaction(&key);
            ActionControl::Continue
        }
        Action::Message(template) => {
            let message = expand_macros(template, context);
            context.stage_message(message);
            ActionControl::Continue
        }
        Action::Log => {
            context.set_logging(true);
            ActionControl::Continue
        }
        Action::NoLog => {
            context.set_logging(false);
            ActionControl::Continue
        }
        Action::Deny { status } => {
            context.propose_deny(*status);
            ActionControl::Disruptive
        }
        Action::Redirect(target) => {
            let target = expand_macros(target, context);
            context.propose_redirect(target);
            ActionControl::Disruptive
        }
        Action::Phase(phase) => {
            context.select_phase(*phase);
            ActionControl::Continue
        }
        // Metadata is consumed by scheduling and intervention policy, not a side effect.
        Action::Pass | Action::Status(_) | Action::Capture | Action::MultiMatch | Action::Chain => {
            ActionControl::Continue
        }
        Action::Skip(count) => {
            context.skip_rules(*count);
            ActionControl::Continue
        }
        Action::SkipAfter(marker) => {
            let marker = expand_macros(marker, context);
            context.skip_after(&marker);
            ActionControl::Continue
        }
        Action::Extension { name, argument } => {
            let argument = expand_macros(argument, context);
            context.invoke_extension(name, argument);
            ActionControl::Continue
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ActionContext, ActionControl, MacroResolver, apply_action};
    use crate::compile::ir::{Action, Phase};

    #[derive(Default)]
    struct Context {
        values: Vec<(Vec<u8>, Vec<u8>)>,
        messages: Vec<Vec<u8>>,
        denial: Option<u16>,
        redirect: Option<Vec<u8>>,
        logging: bool,
        skipped: usize,
    }
    impl MacroResolver for Context {
        fn resolve_macro(&self, name: &[u8]) -> Option<Vec<u8>> {
            if name == b"TX.x" {
                self.values
                    .iter()
                    .rev()
                    .find(|(key, _)| key == b"x")
                    .map(|(_, value)| value.clone())
            } else {
                None
            }
        }
    }
    impl ActionContext for Context {
        fn set_transaction(&mut self, key: &[u8], value: Vec<u8>) {
            self.values.push((key.to_vec(), value));
        }
        fn unset_transaction(&mut self, key: &[u8]) {
            self.values.retain(|(stored, _)| stored != key);
        }
        fn stage_message(&mut self, message: Vec<u8>) {
            self.messages.push(message);
        }
        fn set_logging(&mut self, enabled: bool) {
            self.logging = enabled;
        }
        fn propose_deny(&mut self, status: Option<u16>) {
            self.denial = status;
        }
        fn propose_redirect(&mut self, target: Vec<u8>) {
            self.redirect = Some(target);
        }
        fn select_phase(&mut self, _phase: Phase) {}
        fn skip_rules(&mut self, count: usize) {
            self.skipped = count;
        }
        fn skip_after(&mut self, marker: &[u8]) {
            self.messages.push(marker.to_vec());
        }
        fn invoke_extension(&mut self, name: &[u8], argument: Vec<u8>) {
            self.messages.push([name, &argument].concat());
        }
    }

    #[test]
    fn transaction_mutations_are_visible_to_later_macro_expansion() {
        let mut context = Context::default();
        apply_action(
            &Action::SetTransaction {
                key: std::sync::Arc::from(&b"x"[..]),
                value: std::sync::Arc::from(&b"hello"[..]),
            },
            &mut context,
        );
        apply_action(
            &Action::Message(std::sync::Arc::from(&b"value=%{TX.x}"[..])),
            &mut context,
        );
        assert_eq!(context.messages, vec![b"value=hello".to_vec()]);
        apply_action(
            &Action::UnsetTransaction {
                key: std::sync::Arc::from(&b"x"[..]),
            },
            &mut context,
        );
        assert!(context.values.is_empty());
    }

    #[test]
    fn disruptive_actions_are_proposals_and_return_control_signal() {
        let mut context = Context::default();
        assert_eq!(
            apply_action(&Action::Deny { status: Some(403) }, &mut context),
            ActionControl::Disruptive
        );
        assert_eq!(context.denial, Some(403));
        assert_eq!(
            apply_action(
                &Action::Redirect(std::sync::Arc::from(&b"/%{TX.x}"[..])),
                &mut context
            ),
            ActionControl::Disruptive
        );
        assert_eq!(context.redirect.as_deref(), Some(&b"/"[..]));
    }

    #[test]
    fn log_control_and_skip_actions_have_observable_effects() {
        let mut context = Context::default();
        apply_action(&Action::Log, &mut context);
        assert!(context.logging);
        apply_action(&Action::NoLog, &mut context);
        assert!(!context.logging);
        apply_action(&Action::Skip(2), &mut context);
        assert_eq!(context.skipped, 2);
    }
}
