//! Register one example for each of the five extension contracts.

use std::{borrow::Cow, sync::Arc};

use modsec::{
    Engine,
    extension::{
        Action, ActionFactory, ExtensionError, MutationContext, Observer, ObserverEvent, Operator,
        OperatorFactory, ReadContext, TransactionObserver, Transformation, TransformationFactory,
        Variable, VariableFactory, VariableValue,
    },
    registry::RegistryBuilder,
};

struct OpFactory;
struct Op;
impl OperatorFactory for OpFactory {
    fn compile(&self, _: &[u8]) -> Result<Box<dyn Operator>, ExtensionError> {
        Ok(Box::new(Op))
    }
}
impl Operator for Op {
    fn evaluate(&self, input: &[u8], _: &dyn ReadContext) -> Result<bool, ExtensionError> {
        Ok(input == b"approved")
    }
}

struct LowerFactory;
struct Lower;
impl TransformationFactory for LowerFactory {
    fn compile(&self, _: &[u8]) -> Result<Box<dyn Transformation>, ExtensionError> {
        Ok(Box::new(Lower))
    }
}
impl Transformation for Lower {
    fn transform<'a>(
        &self,
        input: Cow<'a, [u8]>,
        _: &dyn ReadContext,
    ) -> Result<Cow<'a, [u8]>, ExtensionError> {
        Ok(Cow::Owned(
            input.iter().map(u8::to_ascii_lowercase).collect(),
        ))
    }
}

struct ActFactory;
struct Act;
impl ActionFactory for ActFactory {
    fn compile(&self, _: &[u8]) -> Result<Box<dyn Action>, ExtensionError> {
        Ok(Box::new(Act))
    }
}
impl Action for Act {
    fn execute(&self, context: &mut dyn MutationContext) -> Result<(), ExtensionError> {
        context.set_transaction_variable(b"example", Cow::Borrowed(b"ran"))
    }
}

struct VarFactory;
struct Var;
impl VariableFactory for VarFactory {
    fn compile(&self, _: &[u8]) -> Result<Box<dyn Variable>, ExtensionError> {
        Ok(Box::new(Var))
    }
}
impl Variable for Var {
    fn resolve<'a>(
        &'a self,
        _: &'a dyn ReadContext,
        _: &[u8],
        sink: &mut dyn FnMut(VariableValue<'a>),
    ) -> Result<(), ExtensionError> {
        sink(VariableValue {
            name: None,
            value: b"value",
        });
        Ok(())
    }
}

struct Trace;
struct TraceTransaction;
impl Observer for Trace {
    fn start(&self, _: Option<&[u8]>) -> Box<dyn TransactionObserver> {
        Box::new(TraceTransaction)
    }
}
impl TransactionObserver for TraceTransaction {
    fn observe(&mut self, event: ObserverEvent<'_>) {
        assert!(!event.kind.is_empty());
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut registry = RegistryBuilder::new();
    registry
        .operator("approved", OpFactory)?
        .transformation("lower", LowerFactory)?
        .action("remember", ActFactory)?
        .variable("EXAMPLE", VarFactory)?
        .observer("trace", Trace)?;
    let registry = Arc::new(registry.build());
    assert_eq!(registry.count(modsec::registry::ExtensionKind::Operator), 1);
    assert_eq!(
        registry.count(modsec::registry::ExtensionKind::Transformation),
        1
    );
    assert_eq!(registry.count(modsec::registry::ExtensionKind::Action), 1);
    assert_eq!(registry.count(modsec::registry::ExtensionKind::Variable), 1);
    assert_eq!(registry.count(modsec::registry::ExtensionKind::Observer), 1);
    let engine = Engine::compile_with(
        &modsec::ast::RuleSetAst::default(),
        Arc::unwrap_or_clone(registry),
    )?;
    assert_eq!(
        engine
            .registry()
            .count(modsec::registry::ExtensionKind::Observer),
        1
    );
    Ok(())
}
