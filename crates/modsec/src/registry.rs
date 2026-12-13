//! Mutable registration builder and immutable extension registry snapshot.
use crate::extension::{
    ActionFactory, Observer, OperatorFactory, TransformationFactory, VariableFactory,
};
use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

/// Extension category used in registration diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtensionKind {
    Operator,
    Transformation,
    Action,
    Variable,
    Observer,
}
impl fmt::Display for ExtensionKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
/// Registration failure, including duplicate names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistryError {
    EmptyName(ExtensionKind),
    Duplicate { kind: ExtensionKind, name: String },
}
impl fmt::Display for RegistryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName(k) => write!(f, "empty {k} extension name"),
            Self::Duplicate { kind, name } => write!(f, "duplicate {kind} extension name: {name}"),
        }
    }
}
impl std::error::Error for RegistryError {}

/// Extensible registry builder. Names are exact and category-local; built-ins
/// may not be silently replaced. Clone an immutable snapshot for compilation.
#[derive(Default)]
pub struct RegistryBuilder {
    operators: BTreeMap<String, Arc<dyn OperatorFactory>>,
    transformations: BTreeMap<String, Arc<dyn TransformationFactory>>,
    actions: BTreeMap<String, Arc<dyn ActionFactory>>,
    variables: BTreeMap<String, Arc<dyn VariableFactory>>,
    observers: BTreeMap<String, Arc<dyn Observer>>,
}
impl RegistryBuilder {
    /// Creates an empty registry builder.
    pub fn new() -> Self {
        Self::default()
    }
    fn validate<T>(
        map: &BTreeMap<String, T>,
        kind: ExtensionKind,
        name: &str,
    ) -> Result<(), RegistryError> {
        if name.is_empty() {
            return Err(RegistryError::EmptyName(kind));
        }
        if map.contains_key(name) {
            return Err(RegistryError::Duplicate {
                kind,
                name: name.into(),
            });
        }
        Ok(())
    }
    /// Registers an operator factory.
    pub fn operator(
        &mut self,
        name: impl Into<String>,
        factory: impl OperatorFactory + 'static,
    ) -> Result<&mut Self, RegistryError> {
        let name = name.into();
        Self::validate(&self.operators, ExtensionKind::Operator, &name)?;
        self.operators.insert(name, Arc::new(factory));
        Ok(self)
    }
    /// Registers a transformation factory.
    pub fn transformation(
        &mut self,
        name: impl Into<String>,
        factory: impl TransformationFactory + 'static,
    ) -> Result<&mut Self, RegistryError> {
        let name = name.into().to_ascii_lowercase();
        Self::validate(&self.transformations, ExtensionKind::Transformation, &name)?;
        self.transformations.insert(name, Arc::new(factory));
        Ok(self)
    }
    /// Registers an action factory.
    pub fn action(
        &mut self,
        name: impl Into<String>,
        factory: impl ActionFactory + 'static,
    ) -> Result<&mut Self, RegistryError> {
        let name = name.into();
        Self::validate(&self.actions, ExtensionKind::Action, &name)?;
        self.actions.insert(name, Arc::new(factory));
        Ok(self)
    }
    /// Registers a variable factory.
    pub fn variable(
        &mut self,
        name: impl Into<String>,
        factory: impl VariableFactory + 'static,
    ) -> Result<&mut Self, RegistryError> {
        let name = name.into();
        Self::validate(&self.variables, ExtensionKind::Variable, &name)?;
        self.variables.insert(name, Arc::new(factory));
        Ok(self)
    }
    /// Registers an observer factory.
    pub fn observer(
        &mut self,
        name: impl Into<String>,
        observer: impl Observer + 'static,
    ) -> Result<&mut Self, RegistryError> {
        let name = name.into();
        Self::validate(&self.observers, ExtensionKind::Observer, &name)?;
        self.observers.insert(name, Arc::new(observer));
        Ok(self)
    }
    /// Freezes registrations into a shareable immutable snapshot.
    pub fn build(self) -> Registry {
        Registry {
            operators: self.operators,
            transformations: self.transformations,
            actions: self.actions,
            variables: self.variables,
            observers: self.observers,
        }
    }
}
/// Immutable, shareable snapshot of registered extension factories.
#[derive(Clone, Default)]
pub struct Registry {
    operators: BTreeMap<String, Arc<dyn OperatorFactory>>,
    transformations: BTreeMap<String, Arc<dyn TransformationFactory>>,
    actions: BTreeMap<String, Arc<dyn ActionFactory>>,
    variables: BTreeMap<String, Arc<dyn VariableFactory>>,
    observers: BTreeMap<String, Arc<dyn Observer>>,
}
impl Registry {
    /// Finds an operator factory by its exact registered name.
    pub fn operator(&self, name: &str) -> Option<&dyn OperatorFactory> {
        self.operators.get(name).map(Arc::as_ref)
    }
    /// Finds a transformation using the case-insensitive SecLang spelling.
    pub fn transformation(&self, name: &str) -> Option<&dyn TransformationFactory> {
        self.transformations
            .get(&name.to_ascii_lowercase())
            .map(Arc::as_ref)
    }
    /// Finds an action factory by exact registered name.
    pub fn action(&self, name: &str) -> Option<&dyn ActionFactory> {
        self.actions.get(name).map(Arc::as_ref)
    }
    /// Finds a variable factory by exact registered name.
    pub fn variable(&self, name: &str) -> Option<&dyn VariableFactory> {
        self.variables.get(name).map(Arc::as_ref)
    }
    /// Finds an observer by exact registered name.
    pub fn observer(&self, name: &str) -> Option<&dyn Observer> {
        self.observers.get(name).map(Arc::as_ref)
    }
    pub(crate) fn observers(&self) -> impl Iterator<Item = &dyn Observer> {
        self.observers.values().map(Arc::as_ref)
    }
    /// Returns the number of registered items in a category.
    pub fn count(&self, kind: ExtensionKind) -> usize {
        match kind {
            ExtensionKind::Operator => self.operators.len(),
            ExtensionKind::Transformation => self.transformations.len(),
            ExtensionKind::Action => self.actions.len(),
            ExtensionKind::Variable => self.variables.len(),
            ExtensionKind::Observer => self.observers.len(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extension::{ExtensionError, Operator};
    struct Factory;
    struct Always;
    impl OperatorFactory for Factory {
        fn compile(&self, _: &[u8]) -> Result<Box<dyn Operator>, ExtensionError> {
            Ok(Box::new(Always))
        }
    }
    impl Operator for Always {
        fn evaluate(
            &self,
            input: &[u8],
            _: &dyn crate::extension::ReadContext,
        ) -> Result<bool, ExtensionError> {
            Ok(input == b"match")
        }
    }
    #[test]
    fn snapshot_resolves_factories_and_rejects_duplicate_names() {
        let mut builder = RegistryBuilder::new();
        builder.operator("custom", Factory).unwrap();
        assert_eq!(
            builder.operator("custom", Factory).err(),
            Some(RegistryError::Duplicate {
                kind: ExtensionKind::Operator,
                name: "custom".into()
            })
        );
        let registry = builder.build();
        assert_eq!(registry.count(ExtensionKind::Operator), 1);
        let factory = registry.operator("custom").unwrap();
        let operator = factory.compile(b"payload").unwrap();
        struct Context;
        impl crate::extension::ReadContext for Context {
            fn transaction_variable<'a>(&'a self, _: &[u8]) -> Option<&'a [u8]> {
                None
            }
        }
        assert!(operator.evaluate(b"match", &Context).unwrap());
        assert!(!operator.evaluate(b"other", &Context).unwrap());
        assert!(registry.operator("missing").is_none());
    }
    #[test]
    fn empty_names_fail_without_mutating_builder() {
        let mut builder = RegistryBuilder::new();
        assert_eq!(
            builder.operator("", Factory).err(),
            Some(RegistryError::EmptyName(ExtensionKind::Operator))
        );
        assert_eq!(builder.build().count(ExtensionKind::Operator), 0);
    }
}
