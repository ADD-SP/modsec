//! Synchronous byte-oriented rule loading and transaction processing.
pub mod ast;
pub mod audit;
mod bindings;
pub mod body;
pub mod builtins;
pub mod catalogue;
pub mod compile;
pub mod config;
pub mod error;
pub mod exclusions;
pub mod execute;
pub mod extension;
pub mod input;
pub mod json_body;
pub mod load;
pub mod multipart;
pub mod registry;
pub mod runtime;
pub mod seclang;
pub mod source;
pub mod store;
pub mod stream;
pub mod xml_body;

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
        Self::compile(&ast)
    }

    /// Loads a SecLang file, expands local includes, and compiles its settings and rules.
    pub fn compile_file(path: impl AsRef<std::path::Path>) -> Result<Self> {
        let loaded = load::load(path)?;
        Self::compile_loaded(&loaded)
    }

    /// Compiles loaded rules while applying recognized global settings.
    pub fn compile_loaded(loaded: &load::LoadedRules) -> Result<Self> {
        Self::compile(&loaded.ast)
    }

    /// Compile a parsed ruleset with the built-in extension registry.
    pub fn compile(ast: &RuleSetAst) -> Result<Self> {
        Self::compile_with(ast, RegistryBuilder::new().build())
    }

    /// Compile a parsed ruleset using an immutable extension registry snapshot.
    pub fn compile_with(ast: &RuleSetAst, registry: Registry) -> Result<Self> {
        catalogue::validate(ast, &registry)?;
        let mut config = config::Config::default();
        let mut rules = RuleSetAst::default();
        for directive in &ast.directives {
            if !config.apply(directive)? {
                rules.directives.push(directive.clone());
            }
        }
        let ruleset = lower(&rules).map_err(|error| {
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
    fn public_core_types_keep_the_documented_thread_contract() {
        fn send_sync<T: Send + Sync>() {}
        fn send<T: Send>() {}
        send_sync::<Engine>();
        send_sync::<compile::ir::Ruleset>();
        send::<Transaction<'static, 'static>>();
    }

    #[test]
    fn public_compile_rejects_unknown_symbols_before_lowering() {
        let error = match Engine::compile_source(
            7,
            b"SecRule NO_SUCH_VARIABLE \"@rx x\" \"id:77,phase:1\"\n",
        ) {
            Ok(_) => panic!("unknown variables must be rejected"),
            Err(error) => error,
        };
        assert_eq!(error.kind, ErrorKind::Compile);
        assert!(
            error
                .to_string()
                .contains("unknown or unsupported variable")
        );
    }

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

    #[test]
    fn parsed_and_byte_entrypoints_apply_settings_without_swallowing_the_engine_mode() {
        let source = br#"SecComponentSignature "first component"
SecComponentSignature second
SecRuleEngine DetectionOnly
SecRequestBodyAccess On
SecRule REQUEST_METHOD "@streq GET" "id:5,deny,setvar:tx.seen=1""#;
        let ast = seclang::parse(0, source).unwrap();
        for engine in [
            Engine::compile_source(0, source).unwrap(),
            Engine::compile(&ast).unwrap(),
        ] {
            assert_eq!(
                engine.config().components,
                [b"first component".to_vec(), b"second".to_vec()]
            );
            assert_eq!(
                engine.config().values["secrequestbodyaccess"],
                [b"On".to_vec()]
            );
            let input = input::TransactionInput {
                request: input::RequestInput::borrowed(b"GET", b"/", b""),
                ..Default::default()
            };
            let mut tx = engine.transaction(&input);
            tx.process_phase(compile::ir::Phase::RequestHeaders)
                .unwrap();
            assert!(tx.intervention().is_none());
            assert_eq!(tx.state().tx.get(b"seen"), Some(b"1".as_slice()));
        }
        for bad in [
            b"SecConnEngine On".as_slice(),
            b"SecArgumentSeparator xx",
            b"SecRuleEngine perhaps",
        ] {
            assert!(Engine::compile_source(0, bad).is_err());
        }
    }

    #[test]
    fn rule_target_updates_change_the_actual_collection_selection() {
        let engine = Engine::compile_source(
            0,
            br#"SecRuleUpdateTargetById 8 "!ARGS:except"
SecRule ARGS "@streq present" "id:8,deny"
SecRuleUpdateTargetById 8 "!ARGS:also""#,
        )
        .unwrap();
        for (uri, matched) in [
            (b"/?except=present&also=present".as_slice(), false),
            (b"/?other=present", true),
        ] {
            let input = input::TransactionInput {
                request: input::RequestInput::borrowed(b"GET", uri, b""),
                ..Default::default()
            };
            let mut tx = engine.transaction(&input);
            tx.process_phase(compile::ir::Phase::RequestHeaders)
                .unwrap();
            assert_eq!(tx.intervention().is_some(), matched);
        }
        assert!(Engine::compile_source(1, b"SecRuleUpdateTargetById oops ARGS").is_err());
    }
}
