//! Synchronous byte-oriented rule loading and transaction processing.
pub mod ast;
pub mod builtins;
pub mod compile;
pub mod config;
pub mod error;
pub mod execute;
pub mod extension;
pub mod input;
pub mod load;
pub mod registry;
pub mod seclang;
pub mod source;
pub mod store;

use std::sync::Arc;

use crate::{
    ast::RuleSetAst,
    compile::{ir::Ruleset, lower},
    error::{EngineError, ErrorKind, Result},
    registry::{Registry, RegistryBuilder},
};

/// Immutable compiled rules and extension snapshot.
#[derive(Clone)]
pub struct Engine {
    ruleset: Arc<Ruleset>,
    registry: Arc<Registry>,
}

impl Engine {
    /// Compile a parsed ruleset with the built-in extension registry.
    pub fn compile(ast: &RuleSetAst) -> Result<Self> {
        Self::compile_with(ast, RegistryBuilder::new().build())
    }

    /// Compile a parsed ruleset using an immutable extension registry snapshot.
    pub fn compile_with(ast: &RuleSetAst, registry: Registry) -> Result<Self> {
        let ruleset = lower(ast).map_err(|error| {
            EngineError::new(ErrorKind::Compile, format!("{:?}", error.kind)).at(error.span)
        })?;
        Ok(Self {
            ruleset: Arc::new(ruleset),
            registry: Arc::new(registry),
        })
    }

    /// Returns the immutable compiled ruleset.
    #[must_use]
    pub fn ruleset(&self) -> &Ruleset {
        &self.ruleset
    }

    /// Returns the immutable extension registry.
    #[must_use]
    pub fn registry(&self) -> &Registry {
        &self.registry
    }
}

/// Immutable compiled rule plan shared by engine instances.
pub use compile::ir::Ruleset as CompiledRuleset;
