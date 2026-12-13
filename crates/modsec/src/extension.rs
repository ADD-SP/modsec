//! Safe synchronous extension contracts for engine integrations.
//!
//! Contracts deliberately expose scoped byte views and capability traits rather
//! than a concrete transaction, so plugins cannot retain transaction borrows.
use std::borrow::Cow;
use std::error::Error;
use std::fmt;

/// Failure returned by an extension or its factory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtensionError {
    /// Human-readable explanation suitable for diagnostics.
    pub message: String,
}
impl ExtensionError {
    /// Creates an extension failure from a message.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}
impl fmt::Display for ExtensionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}
impl Error for ExtensionError {}

/// A named byte value yielded by a variable provider.
#[derive(Debug, Clone, Copy)]
pub struct VariableValue<'a> {
    /// Optional collection key, represented as bytes to preserve non-UTF-8 data.
    pub name: Option<&'a [u8]>,
    /// Value bytes.
    pub value: &'a [u8],
}

/// Read-only transaction capabilities, valid only for the callback duration.
pub trait ReadContext {
    /// Returns the current transaction identifier, if supplied by the host.
    fn transaction_id(&self) -> Option<&[u8]> {
        None
    }
    /// Reads a transaction variable; returned bytes cannot outlive this context.
    fn transaction_variable<'a>(&'a self, name: &[u8]) -> Option<&'a [u8]>;
}

/// Restricted mutation capabilities exposed to actions and writable variables.
pub trait MutationContext: ReadContext {
    /// Sets or replaces a transaction-local byte value.
    fn set_transaction_variable(
        &mut self,
        name: &[u8],
        value: Cow<'_, [u8]>,
    ) -> Result<(), ExtensionError>;
    /// Removes a transaction-local value; returns whether one existed.
    fn remove_transaction_variable(&mut self, name: &[u8]) -> Result<bool, ExtensionError>;
    /// Proposes an HTTP intervention status. The engine owns precedence/consumption.
    fn propose_intervention(&mut self, status: u16) -> Result<(), ExtensionError>;
}

/// Compiles operator payloads once into immutable executable operators.
pub trait OperatorFactory: Send + Sync {
    /// Compile the operator-specific rule payload.
    fn compile(&self, payload: &[u8]) -> Result<Box<dyn Operator>, ExtensionError>;
}
/// Evaluates byte input against a rule using scoped read capabilities.
pub trait Operator: Send + Sync {
    /// Returns true for a match and false for an ordinary non-match.
    fn evaluate(&self, input: &[u8], context: &dyn ReadContext) -> Result<bool, ExtensionError>;
}

/// Compiles transformation configuration into an immutable transformation.
pub trait TransformationFactory: Send + Sync {
    /// Compile a transformation payload (often empty).
    fn compile(&self, payload: &[u8]) -> Result<Box<dyn Transformation>, ExtensionError>;
}
/// Transforms bytes while permitting unchanged borrowed input or owned output.
pub trait Transformation: Send + Sync {
    /// Returns transformed data without permitting a borrowed temporary to escape.
    fn transform<'a>(
        &self,
        input: Cow<'a, [u8]>,
        context: &dyn ReadContext,
    ) -> Result<Cow<'a, [u8]>, ExtensionError>;
}

/// Compiles action configuration into an immutable executable action.
pub trait ActionFactory: Send + Sync {
    /// Compile an action payload.
    fn compile(&self, payload: &[u8]) -> Result<Box<dyn Action>, ExtensionError>;
}
/// Executes a rule action with narrowly scoped mutable capabilities.
pub trait Action: Send + Sync {
    /// Execute the action. Engine scheduling determines when this is called.
    fn execute(&self, context: &mut dyn MutationContext) -> Result<(), ExtensionError>;
}

/// Compiles a variable provider; resolution can yield zero or many values.
pub trait VariableFactory: Send + Sync {
    /// Compile a selector/payload into a provider.
    fn compile(&self, payload: &[u8]) -> Result<Box<dyn Variable>, ExtensionError>;
}
/// Resolves a variable into zero or more borrowed values.
pub trait Variable: Send + Sync {
    /// Resolve values for this invocation; sink values are callback-scoped.
    fn resolve<'a>(
        &'a self,
        context: &'a dyn ReadContext,
        selector: &[u8],
        sink: &mut dyn FnMut(VariableValue<'a>),
    ) -> Result<(), ExtensionError>;
    /// Mutate a selected variable. Read-only implementations return an error.
    fn mutate(
        &self,
        _context: &mut dyn MutationContext,
        _selector: &[u8],
        _value: Option<Cow<'_, [u8]>>,
    ) -> Result<(), ExtensionError> {
        Err(ExtensionError::new("variable is read-only"))
    }
}

/// A semantic event delivered to observers. Payloads are transient and byte-safe.
#[derive(Debug, Clone, Copy)]
pub struct ObserverEvent<'a> {
    /// Event category, e.g. `rule.match`, `phase.enter`, or `action.error`.
    pub kind: &'a str,
    /// Optional stable rule identifier.
    pub rule_id: Option<&'a [u8]>,
    /// Optional event data.
    pub data: Option<&'a [u8]>,
}
/// Per-transaction observer state; owned and Send, not required to be Sync.
pub trait TransactionObserver: Send {
    /// Receives one callback-scoped event.
    fn observe(&mut self, event: ObserverEvent<'_>);
}
/// Creates independent observer state for each transaction.
pub trait Observer: Send + Sync {
    /// Starts a transaction observer without retaining transaction borrows.
    fn start(&self, transaction_id: Option<&[u8]>) -> Box<dyn TransactionObserver>;
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Ctx;
    impl ReadContext for Ctx {
        fn transaction_variable<'a>(&'a self, key: &[u8]) -> Option<&'a [u8]> {
            (key == b"k").then_some(b"v")
        }
    }
    struct Lower;
    impl Transformation for Lower {
        fn transform<'a>(
            &self,
            input: Cow<'a, [u8]>,
            _: &dyn ReadContext,
        ) -> Result<Cow<'a, [u8]>, ExtensionError> {
            if input.iter().all(u8::is_ascii_lowercase) {
                return Ok(input);
            }
            Ok(Cow::Owned(
                input.iter().map(u8::to_ascii_lowercase).collect(),
            ))
        }
    }
    #[test]
    fn trait_objects_and_input_lifetimes_are_usable() {
        let context = Ctx;
        let plugin: Box<dyn Transformation> = Box::new(Lower);
        let source = b"MiXeD";
        let result = plugin.transform(Cow::Borrowed(source), &context).unwrap();
        assert_eq!(result.as_ref(), b"mixed");
        assert_eq!(context.transaction_variable(b"k"), Some(&b"v"[..]));
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Box<dyn Transformation>>();
    }

    struct TxObserver;
    impl TransactionObserver for TxObserver {
        fn observe(&mut self, event: ObserverEvent<'_>) {
            assert_eq!(event.kind, "test");
        }
    }
    struct Obs;
    impl Observer for Obs {
        fn start(&self, _: Option<&[u8]>) -> Box<dyn TransactionObserver> {
            Box::new(TxObserver)
        }
    }
    #[test]
    fn observer_is_object_safe_and_transaction_scoped() {
        let observer: Box<dyn Observer> = Box::new(Obs);
        observer.start(Some(b"id")).observe(ObserverEvent {
            kind: "test",
            rule_id: None,
            data: None,
        });
    }
}
