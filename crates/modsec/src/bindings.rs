//! Resolve extension factories once, when publishing an immutable engine.
//! Each entry mirrors one compiled rule; inherited actions are already in
//! execution order and repeated actions have distinct slots.
use crate::{
    compile::ir::{Action, Rule, Ruleset},
    error::{EngineError, ErrorKind, Result},
    extension as ext,
    registry::Registry,
    runtime::{Intervention, State},
};
use std::borrow::Cow;

#[derive(Default)]
pub(crate) struct Bindings {
    pub operator: Option<Box<dyn ext::Operator>>,
    pub variables: Vec<Option<Box<dyn ext::Variable>>>,
    pub transforms: Vec<Option<Box<dyn ext::Transformation>>>,
    pub actions: Vec<Option<Box<dyn ext::Action>>>,
}

pub(crate) fn failure(err: ext::ExtensionError) -> EngineError {
    EngineError::new(ErrorKind::Extension, "extension callback failed").with_source(err)
}

pub(crate) fn compile(plan: &Ruleset, registry: &Registry) -> Result<Vec<Bindings>> {
    plan.rules
        .iter()
        .map(|rule| {
            bind(rule, registry)
                .map_err(|cause| failure(cause).context(format!("binding rule {}", rule.ordinal)))
        })
        .collect()
}

fn bind(rule: &Rule, registry: &Registry) -> std::result::Result<Bindings, ext::ExtensionError> {
    let op = &rule.operator;
    let operator = std::str::from_utf8(&op.name)
        .ok()
        .and_then(|name| registry.operator(name))
        .map(|factory| factory.compile(&op.argument))
        .transpose()?;
    let variables = rule
        .targets
        .iter()
        .map(|target| {
            let name = target
                .variable
                .strip_prefix(b"&")
                .unwrap_or(&target.variable);
            std::str::from_utf8(name)
                .ok()
                .and_then(|name| registry.variable(name))
                .map(|factory| factory.compile(target.key.as_deref().unwrap_or_default()))
                .transpose()
        })
        .collect::<std::result::Result<_, _>>()?;
    let transforms = rule
        .transformations
        .iter()
        .map(|name| {
            std::str::from_utf8(name)
                .ok()
                .and_then(|name| registry.transformation(name))
                .map(|factory| factory.compile(&[]))
                .transpose()
        })
        .collect::<std::result::Result<_, _>>()?;
    let actions = rule
        .actions
        .iter()
        .map(|action| {
            let Action::Extension { name, argument } = action else {
                return Ok(None);
            };
            std::str::from_utf8(name)
                .ok()
                .and_then(|name| registry.action(name))
                .map(|factory| factory.compile(argument))
                .transpose()
        })
        .collect::<std::result::Result<_, _>>()?;
    Ok(Bindings {
        operator,
        variables,
        transforms,
        actions,
    })
}

impl ext::ReadContext for State {
    fn transaction_variable<'a>(&'a self, name: &[u8]) -> Option<&'a [u8]> {
        self.tx.get(&name.to_ascii_lowercase())
    }
}

impl ext::MutationContext for State {
    fn set_transaction_variable(
        &mut self,
        name: &[u8],
        value: Cow<'_, [u8]>,
    ) -> std::result::Result<(), ext::ExtensionError> {
        self.tx.set(name.to_ascii_lowercase(), value.into_owned());
        Ok(())
    }
    fn remove_transaction_variable(
        &mut self,
        name: &[u8],
    ) -> std::result::Result<bool, ext::ExtensionError> {
        Ok(self.tx.unset(&name.to_ascii_lowercase()).is_some())
    }
    fn propose_intervention(
        &mut self,
        status: u16,
    ) -> std::result::Result<(), ext::ExtensionError> {
        self.pending = Some(Intervention::Deny(Some(status)));
        self.status = Some(status);
        Ok(())
    }
}

#[derive(Default)]
pub(crate) struct Observers(Vec<Box<dyn ext::TransactionObserver>>);

impl Observers {
    pub(crate) fn start(registry: &Registry) -> Self {
        Self(
            registry
                .observers()
                .map(|observer| observer.start(None))
                .collect(),
        )
    }
    pub(crate) fn emit(&mut self, kind: &str, rule_id: Option<&[u8]>, data: Option<&[u8]>) {
        let event = ext::ObserverEvent {
            kind,
            rule_id,
            data,
        };
        for observer in &mut self.0 {
            observer.observe(event);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extension::*;
    use crate::{Engine, compile::ir::Phase, input::TransactionInput, registry::RegistryBuilder};
    use std::sync::{Arc, Mutex};

    struct Field;
    impl VariableFactory for Field {
        fn compile(
            &self,
            selector: &[u8],
        ) -> std::result::Result<Box<dyn Variable>, ExtensionError> {
            assert_eq!(selector, b"first");
            Ok(Box::new(Field))
        }
    }
    impl Variable for Field {
        fn resolve<'a>(
            &'a self,
            ctx: &'a dyn ReadContext,
            selector: &[u8],
            yield_value: &mut dyn FnMut(VariableValue<'a>),
        ) -> std::result::Result<(), ExtensionError> {
            assert_eq!(selector, b"first");
            if let Some(value) = ctx.transaction_variable(b"earlier") {
                yield_value(VariableValue { name: None, value });
            }
            Ok(())
        }
    }
    struct Suffix;
    impl TransformationFactory for Suffix {
        fn compile(
            &self,
            _: &[u8],
        ) -> std::result::Result<Box<dyn Transformation>, ExtensionError> {
            Ok(Box::new(Suffix))
        }
    }
    impl Transformation for Suffix {
        fn transform<'a>(
            &self,
            mut bytes: Cow<'a, [u8]>,
            _: &dyn ReadContext,
        ) -> std::result::Result<Cow<'a, [u8]>, ExtensionError> {
            bytes.to_mut().push(0xff);
            Ok(bytes)
        }
    }
    struct Equals(Vec<u8>);
    impl OperatorFactory for Equals {
        fn compile(
            &self,
            operand: &[u8],
        ) -> std::result::Result<Box<dyn Operator>, ExtensionError> {
            if operand.is_empty() {
                return Err(ExtensionError::new("missing operand"));
            }
            Ok(Box::new(Self(operand.to_vec())))
        }
    }
    impl Operator for Equals {
        fn evaluate(
            &self,
            input: &[u8],
            _: &dyn ReadContext,
        ) -> std::result::Result<bool, ExtensionError> {
            if self.0 == b"error" {
                return Err(ExtensionError::new("bad state"));
            }
            Ok(self.0 == input)
        }
    }
    struct Record(Vec<u8>);
    impl ActionFactory for Record {
        fn compile(
            &self,
            value: &[u8],
        ) -> std::result::Result<Box<dyn ext::Action>, ExtensionError> {
            Ok(Box::new(Self(value.into())))
        }
    }
    impl ext::Action for Record {
        fn execute(
            &self,
            ctx: &mut dyn MutationContext,
        ) -> std::result::Result<(), ExtensionError> {
            ctx.set_transaction_variable(b"later", Cow::Borrowed(&self.0))
        }
    }
    #[derive(Default, Clone)]
    struct Trace(Arc<Mutex<Vec<String>>>);
    impl Observer for Trace {
        fn start(&self, _: Option<&[u8]>) -> Box<dyn TransactionObserver> {
            Box::new(self.clone())
        }
    }
    impl TransactionObserver for Trace {
        fn observe(&mut self, event: ObserverEvent<'_>) {
            if event.rule_id == Some(b"3".as_slice()) {
                self.0.lock().unwrap().push(event.kind.to_owned());
            }
        }
    }
    fn plugins(trace: Trace) -> Registry {
        let mut registry = RegistryBuilder::new();
        registry
            .variable("EXTRA", Field)
            .unwrap()
            .operator("same", Equals(vec![]))
            .unwrap()
            .transformation("AppendByte", Suffix)
            .unwrap()
            .action("record", Record(vec![]))
            .unwrap()
            .observer("trace", trace)
            .unwrap();
        registry.build()
    }
    #[test]
    fn extensions_share_a_rule_and_survive_thread_transfer() {
        let trace = Trace::default();
        let ast=crate::seclang::parse(0,b"SecAction \"phase:1,setvar:tx.earlier=abc\"\nSecRule EXTRA:first \"@same abc\xff\" \"id:3,t:AppendByte,record:observed,phase:2\"").unwrap();
        let engine = Engine::compile_with(&ast, plugins(trace.clone())).unwrap();
        let input = TransactionInput::default();
        let mut tx = engine.transaction(&input);
        tx.process_phase(Phase::RequestHeaders).unwrap();
        assert!(tx.state().tx.get(b"later").is_none());
        std::thread::scope(|scope| {
            scope
                .spawn(move || {
                    tx.process_phase(Phase::RequestBody).unwrap();
                    assert_eq!(tx.state().tx.get(b"later"), Some(b"observed".as_slice()));
                })
                .join()
                .unwrap();
        });
        assert_eq!(
            *trace.0.lock().unwrap(),
            [
                "rule.enter",
                "candidate.match",
                "action.execute",
                "rule.match"
            ]
        );
        assert!(engine.transaction(&input).state().tx.is_empty());
    }
    #[test]
    fn factory_and_evaluation_failures_keep_the_source_and_stop_the_rule() {
        use std::error::Error;
        let empty = crate::seclang::parse(0, br#"SecRule REQUEST_URI "@same" "id:1""#).unwrap();
        let error = Engine::compile_with(&empty, plugins(Trace::default()))
            .err()
            .unwrap();
        assert_eq!(error.kind, ErrorKind::Extension);
        assert_eq!(error.source().unwrap().to_string(), "missing operand");
        let bad = crate::seclang::parse(
            0,
            br#"SecRule REQUEST_METHOD "!@same error" "id:3,record:wrong""#,
        )
        .unwrap();
        let engine = Engine::compile_with(&bad, plugins(Trace::default())).unwrap();
        let mut input = TransactionInput::default();
        input.request.method = Cow::Borrowed(b"GET");
        let mut tx = engine.transaction(&input);
        let error = tx.process_phase(Phase::RequestHeaders).unwrap_err();
        assert_eq!(error.kind, ErrorKind::Extension);
        assert_eq!(error.source().unwrap().to_string(), "bad state");
        assert!(tx.state().tx.is_empty());
    }

    #[test]
    fn skip_after_resumes_at_next_ordinal_and_adjustment_runs_once() {
        let source = br#"SecAction "setvar:tx.score=+2,skipAfter:end"
SecAction "setvar:tx.score=+100"
SecMarker end
SecRule TX:score "@eq 2" "id:4,setvar:tx.score=+3,skip:1"
SecAction "setvar:tx.score=+1000"
SecAction "setvar:tx.score=+7""#;
        let engine = Engine::compile_source(1, source).unwrap();
        let input = TransactionInput::default();
        let mut tx = engine.transaction(&input);
        tx.process_phase(Phase::RequestHeaders).unwrap();
        assert_eq!(tx.state().tx.get(b"score"), Some(b"12".as_slice()));
    }
}
