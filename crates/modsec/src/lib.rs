//! Synchronous byte-oriented rule loading and transaction processing.
pub mod ast;
mod bindings;
pub mod body;
pub mod builtins;
pub mod compile;
pub mod config;
pub mod error;
pub mod exclusions;
pub mod execute;
pub mod extension;
pub mod input;
pub mod load;
pub mod multipart;
pub mod registry;
pub mod runtime;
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
    bindings: Arc<[bindings::Bindings]>,
    config: Arc<config::Config>,
}

impl Engine {
    /// Parses and compiles an in-memory SecLang byte source.
    pub fn compile_source(source_id: source::SourceId, bytes: &[u8]) -> Result<Self> {
        let ast = seclang::parse(source_id, bytes)?;
        Self::compile_configured(&ast, config::Config::default())
    }

    /// Loads a SecLang file, expands local includes, and compiles its settings and rules.
    pub fn compile_file(path: impl AsRef<std::path::Path>) -> Result<Self> {
        let loaded = load::load(path)?;
        Self::compile_loaded(&loaded)
    }

    /// Compiles loaded rules while applying recognized global settings.
    pub fn compile_loaded(loaded: &load::LoadedRules) -> Result<Self> {
        Self::compile_configured(&loaded.ast, config::Config::default())
    }

    fn compile_configured(ast: &RuleSetAst, mut config: config::Config) -> Result<Self> {
        let mut rules = RuleSetAst::default();
        for directive in &ast.directives {
            if !config.apply(directive)? {
                rules.directives.push(directive.clone());
            }
        }
        Self::compile_with_config(&rules, RegistryBuilder::new().build(), config)
    }

    /// Compile a parsed ruleset with the built-in extension registry.
    pub fn compile(ast: &RuleSetAst) -> Result<Self> {
        Self::compile_with(ast, RegistryBuilder::new().build())
    }

    /// Compile a parsed ruleset using an immutable extension registry snapshot.
    pub fn compile_with(ast: &RuleSetAst, registry: Registry) -> Result<Self> {
        Self::compile_with_config(ast, registry, config::Config::default())
    }

    fn compile_with_config(
        ast: &RuleSetAst,
        registry: Registry,
        config: config::Config,
    ) -> Result<Self> {
        let ruleset = lower(ast).map_err(|error| {
            EngineError::new(ErrorKind::Compile, format!("{:?}", error.kind))
                .at(error.span)
                .with_source(error)
        })?;
        Ok(Self {
            bindings: bindings::compile(&ruleset, &registry)?.into(),
            ruleset: Arc::new(ruleset),
            registry: Arc::new(registry),
            config: Arc::new(config),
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

    /// Returns validated global settings captured from the configuration.
    #[must_use]
    pub fn config(&self) -> &config::Config {
        &self.config
    }

    /// Starts an independent transaction borrowing its host-provided inputs.
    pub fn transaction<'engine, 'input>(
        &'engine self,
        input: &'input input::TransactionInput<'input>,
    ) -> Transaction<'engine, 'input> {
        Transaction {
            engine: self,
            input,
            state: runtime::State::default(),
            observers: bindings::Observers::start(&self.registry),
        }
    }
}

/// Transaction-local execution state; input borrows remain valid for its lifetime.
pub struct Transaction<'engine, 'input> {
    engine: &'engine Engine,
    input: &'input input::TransactionInput<'input>,
    state: runtime::State,
    observers: bindings::Observers,
}

impl Transaction<'_, '_> {
    /// Evaluates one phase against the engine's immutable ruleset.
    pub fn process_phase(&mut self, phase: compile::ir::Phase) -> Result<()> {
        self.state.process_bound(
            phase,
            self.input,
            &self.engine.ruleset,
            &self.engine.bindings,
            &mut self.observers,
        )
    }

    /// Returns a read-only view of transaction execution outcomes.
    #[must_use]
    pub fn state(&self) -> &runtime::State {
        &self.state
    }

    /// Returns the pending host intervention, if any.
    #[must_use]
    pub fn intervention(&self) -> Option<&runtime::Intervention> {
        self.state.pending.as_ref()
    }
}

/// Immutable compiled rule plan shared by engine instances.
pub use compile::ir::Ruleset as CompiledRuleset;

#[cfg(test)]
mod integration_tests {
    use super::*;

    #[test]
    fn public_facade_compiles_and_processes_borrowed_inputs() {
        let engine = Engine::compile_source(
            1,
            b"SecRule REQUEST_METHOD \"@streq POST\" \"id:1,phase:1,deny,status:403,msg:'blocked'\"\n",
        ).unwrap();
        let request = input::RequestInput::borrowed(b"POST", b"/", b"");
        let input = input::TransactionInput {
            request,
            ..Default::default()
        };
        let mut transaction = engine.transaction(&input);
        transaction
            .process_phase(compile::ir::Phase::RequestHeaders)
            .unwrap();
        assert_eq!(
            transaction.intervention(),
            Some(&runtime::Intervention::Deny(None))
        );
        assert_eq!(transaction.state().status, Some(403));
    }
}
