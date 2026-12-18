//! Per-loader registrations for user-defined rule extensions.
use std::{collections::BTreeMap, error::Error, fmt, sync::Arc};

/// Owned byte labels scoped to one transaction's extension evaluation.
///
/// This deliberately exposes only named byte values, not engine state. The
/// context is owned by a transaction; values cannot borrow request input.
#[derive(Debug, Default, Clone)]
pub struct ExtensionContext {
    values: BTreeMap<Vec<u8>, Vec<Vec<u8>>>,
}

impl ExtensionContext {
    /// Create an empty transaction-local context.
    pub fn new() -> Self {
        Self::default()
    }

    /// Replace the values stored for a label, copying the supplied bytes.
    pub fn set_values(&mut self, label: impl AsRef<[u8]>, values: Vec<Vec<u8>>) {
        self.values.insert(label.as_ref().to_vec(), values);
    }

    /// Read values for a label. `None` means absent; an empty slice is present-empty.
    pub fn values(&self, label: &[u8]) -> Option<&[Vec<u8>]> {
        self.values.get(label).map(Vec::as_slice)
    }
}

/// Synchronous custom variable provider. Providers are stored in the compiled
/// ruleset and must be safe to share across transactions. A scalar provider
/// implements `resolve`; collection providers may additionally override
/// `resolve_values` or the borrowed resolver.
///
/// ```
/// use std::borrow::Cow;
/// use modsec::{CustomVariableValueRef, Engine, Header, Request, Variable,
///     VariableError, VariableRegistry, Outcome};
/// #[derive(Debug)] struct HeaderValue;
/// impl Variable for HeaderValue {
///     fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> { None }
///     fn try_resolve_borrowed_values_with_context<'a>(
///         &self, selector: &[u8], request: &'a Request<'_>, _: &modsec::ExtensionContext,
///     ) -> Result<Option<Vec<CustomVariableValueRef<'a>>>, VariableError> {
///         if selector != b"FRUIT" { return Ok(None); }
///         Ok(request.headers().iter().find(|h| h.name == b"x-fruit")
///             .map(|h| vec![CustomVariableValueRef { key: None,
///                 value: Cow::Borrowed(h.value) }]))
///     }
/// }
/// let mut variables = VariableRegistry::new();
/// variables.register("fruit", HeaderValue)?;
/// let rules = Engine.load_with_variables(
///     r#"SecRuleEngine On
/// SecRule FRUIT "@streq pear" "id:42,phase:1,deny,status:403""#,
///     &variables,
/// )?;
/// let header_name = b"x-fruit".to_vec();
/// let header_value = b"pear".to_vec();
/// let headers = [Header { name: &header_name, value: &header_value }];
/// let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
/// assert_eq!(tx.process_request_headers()?, Outcome::Deny { status: 403, rule_id: 42 });
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// Multiple named exclusions on one registered collection compose by key.
/// Matching is ASCII-case-insensitive for keys; absent and unkeyed members
/// remain eligible, repeated exclusions are harmless, and duplicate retained
/// members preserve provider order:
///
/// ```
/// use modsec::{CustomVariableValue, Engine, EngineConfig, Outcome, Request, Variable};
/// #[derive(Debug)] struct Fruit;
/// impl Variable for Fruit {
///     fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> { None }
///     fn resolve_values(&self, name: &[u8]) -> Option<Vec<CustomVariableValue>> {
///         (name == b"FRUIT").then(|| vec![
///             CustomVariableValue { key: Some(b"keep".to_vec()), value: b"pear".to_vec() },
///             CustomVariableValue { key: Some(b"keep".to_vec()), value: b"pear".to_vec() },
///             CustomVariableValue { key: Some(b"drop".to_vec()), value: b"pear".to_vec() },
///         ])
///     }
/// }
/// let mut config = EngineConfig::new();
/// config.variables_mut().register("FRUIT", Fruit)?;
/// let rules = Engine.load_with_config(
///     "SecRuleEngine On\nSecRule FRUIT|!FRUIT:drop|!FRUIT:other \"@streq pear\" \"id:42,phase:1,deny,status:403\"",
///     &config,
/// )?;
/// assert_eq!(rules.transaction(Request::new("GET")).process_request_headers()?,
///     Outcome::Deny { status: 403, rule_id: 42 });
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub trait Variable: Send + Sync + fmt::Debug {
    /// Resolve a selector. `None` means unknown; an empty vector means known-empty.
    fn resolve(&self, selector: &[u8]) -> Option<Vec<Vec<u8>>>;

    /// Resolve values with optional observable collection keys. Existing scalar
    /// providers need only implement `resolve`; collection providers may override.
    /// A registered scalar can also be used by a direct matching rule's retained
    /// ordinary `msg` and `logdata` via `%{NAME}`. Bare selectors accept at
    /// most one unkeyed value; retained logdata also supports a static keyed
    /// selector. Ordinary non-chain TX assignments support a complete RHS such
    /// as `setvar:tx.fruit=%{NAME}` and a static keyed selector such as
    /// `%{NAME:key}`. A missing key or zero-valued bare selector yields empty
    /// bytes. Multiple values, keyed values in a bare scalar, or ambiguous key
    /// selection return typed transaction errors; a failed assignment leaves
    /// its destination unchanged. Resolution is lazy at each effective action
    /// slot, using the current request and extension context. Returned bytes are
    /// data, not another macro template. Mixed RHS templates, relative or
    /// dynamic destinations, and chain assignments are unsupported and rejected
    /// during rule loading; retained registered-variable message expansion is
    /// likewise limited to ordinary non-chain rules. This is Rust extension
    /// behavior, not a claim of native provider parity.
    fn resolve_values(&self, selector: &[u8]) -> Option<Vec<CustomVariableValue>> {
        self.resolve(selector).map(|values| {
            values
                .into_iter()
                .map(|value| CustomVariableValue { key: None, value })
                .collect()
        })
    }

    /// Resolve values using this evaluation's borrowed request. Existing
    /// implementations remain source-compatible and retain their `resolve_values`
    /// behavior. Override this method to derive values from request fields; the
    /// request is borrowed only for this synchronous call and is never retained.
    fn resolve_values_with_request(
        &self,
        selector: &[u8],
        request: &crate::Request<'_>,
    ) -> Option<Vec<CustomVariableValue>> {
        let _ = request;
        self.resolve_values(selector)
    }

    /// Fallible request-aware resolution. `Ok(None)` means unknown and
    /// `Ok(Some(vec![]))` means known-empty; `Err` aborts rule evaluation.
    /// The default preserves existing providers and request-aware overrides.
    fn try_resolve_values_with_request(
        &self,
        selector: &[u8],
        request: &crate::Request<'_>,
    ) -> Result<Option<Vec<CustomVariableValue>>, VariableError> {
        Ok(self.resolve_values_with_request(selector, request))
    }

    /// Resolve using the current transaction's read-only custom action context.
    /// The default delegates to the existing fallible request-aware method, so
    /// existing implementations (including overrides) retain their behavior.
    ///
    /// ```
    /// use modsec::{CustomVariableValue, ExtensionContext, Request, Variable, VariableError};
    /// #[derive(Debug)] struct FromAction;
    /// impl Variable for FromAction {
    ///     fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> { None }
    ///     fn try_resolve_values_with_context(
    ///         &self, selector: &[u8], _: &Request<'_>, context: &ExtensionContext,
    ///     ) -> Result<Option<Vec<CustomVariableValue>>, VariableError> {
    ///         Ok((selector == b"FROM_ACTION").then(|| {
    ///             context.values(b"payload").unwrap_or_default().iter()
    ///                 .map(|value| CustomVariableValue { key: None, value: value.clone() }).collect()
    ///         }))
    ///     }
    /// }
    /// let mut context = ExtensionContext::new();
    /// context.set_values(b"payload", vec![b"\xff".to_vec()]);
    /// let values = FromAction.try_resolve_values_with_context(
    ///     b"FROM_ACTION", &Request::new("GET"), &context,
    /// )?.unwrap();
    /// assert_eq!(values[0].value, b"\xff");
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    fn try_resolve_values_with_context(
        &self,
        selector: &[u8],
        request: &crate::Request<'_>,
        context: &ExtensionContext,
    ) -> Result<Option<Vec<CustomVariableValue>>, VariableError> {
        let _ = context;
        self.try_resolve_values_with_request(selector, request)
    }

    /// Resolve values that may borrow directly from this call's request data.
    ///
    /// The returned lifetime is tied to `request`; providers must not retain
    /// either the request or these results. The default adapts legacy owned
    /// providers without changing their fallible/context-aware dispatch.
    fn try_resolve_borrowed_values_with_context<'a>(
        &self,
        selector: &[u8],
        request: &'a crate::Request<'_>,
        context: &ExtensionContext,
    ) -> Result<Option<Vec<CustomVariableValueRef<'a>>>, VariableError> {
        Ok(self
            .try_resolve_values_with_context(selector, request, context)?
            .map(|values| {
                values
                    .into_iter()
                    .map(|value| CustomVariableValueRef {
                        key: value.key.map(std::borrow::Cow::Owned),
                        value: std::borrow::Cow::Owned(value.value),
                    })
                    .collect()
            }))
    }
}

/// A registered variable used in retained logdata returned a non-scalar shape.
/// The retained-logdata route supports at most one unkeyed value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegisteredLogdataShapeError;
impl fmt::Display for RegisteredLogdataShapeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("registered logdata requires at most one unkeyed value")
    }
}
impl Error for RegisteredLogdataShapeError {}

/// A registered assignment RHS returned multiple or keyed values.
#[derive(Debug)]
pub struct RegisteredAssignmentShapeError;
impl fmt::Display for RegisteredAssignmentShapeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("registered assignment requires at most one unkeyed value")
    }
}
impl Error for RegisteredAssignmentShapeError {}

/// An operational failure reported by a custom variable provider.
#[derive(Debug)]
pub struct VariableError(Box<dyn Error + Send + Sync + 'static>);
impl VariableError {
    /// Preserve a provider's typed error as the source.
    pub fn new(error: impl Error + Send + Sync + 'static) -> Self {
        Self(Box::new(error))
    }
}
impl fmt::Display for VariableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
impl Error for VariableError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self.0.as_ref())
    }
}

/// One custom-variable result; a key identifies a named collection member.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomVariableValue {
    /// Optional byte-preserving member name.
    pub key: Option<Vec<u8>>,
    /// Byte-preserving member value.
    pub value: Vec<u8>,
}

/// A byte-preserving custom-variable result whose fields may borrow from the
/// current request. Owned fields remain available for data that must be kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomVariableValueRef<'a> {
    /// Optional collection-member name.
    pub key: Option<std::borrow::Cow<'a, [u8]>>,
    /// Variable bytes.
    pub value: std::borrow::Cow<'a, [u8]>,
}

/// Per-loader registry of custom variables.
#[derive(Clone, Default)]
pub struct VariableRegistry {
    variables: BTreeMap<String, Arc<dyn Variable>>,
}
impl VariableRegistry {
    /// Create an empty registry.
    pub fn new() -> Self {
        Self::default()
    }
    /// Register a provider.
    pub fn register<V: Variable + 'static>(
        &mut self,
        name: impl Into<String>,
        variable: V,
    ) -> Result<(), VariableRegistrationError> {
        self.register_arc(name, Arc::new(variable))
    }
    /// Register a shared provider.
    pub fn register_arc(
        &mut self,
        name: impl Into<String>,
        variable: Arc<dyn Variable>,
    ) -> Result<(), VariableRegistrationError> {
        let name = name.into().to_ascii_uppercase();
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            return Err(VariableRegistrationError::InvalidName(name));
        }
        if is_builtin_variable(&name) {
            return Err(VariableRegistrationError::Builtin(name));
        }
        if self.variables.contains_key(&name) {
            return Err(VariableRegistrationError::Duplicate(name));
        }
        self.variables.insert(name, variable);
        Ok(())
    }
    /// Retrieve a provider by its registered name.
    pub fn get(&self, name: &str) -> Option<Arc<dyn Variable>> {
        self.variables.get(&name.to_ascii_uppercase()).cloned()
    }
}

fn is_builtin_variable(name: &str) -> bool {
    crate::variables::supports_name(name)
}

/// Invalid or duplicate variable registration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VariableRegistrationError {
    InvalidName(String),
    Duplicate(String),
    /// Name is reserved for a native variable and cannot be shadowed.
    Builtin(String),
}
impl fmt::Display for VariableRegistrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidName(n) => write!(f, "invalid variable name: {n}"),
            Self::Duplicate(n) => write!(f, "variable already registered: {n}"),
            Self::Builtin(n) => write!(f, "variable name is reserved for a built-in: {n}"),
        }
    }
}
impl Error for VariableRegistrationError {}

#[cfg(test)]
mod variable_registration_tests {
    use super::*;
    #[derive(Debug)]
    struct Fruit;
    impl Variable for Fruit {
        fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
            Some(vec![b"pear".to_vec()])
        }
    }
    #[test]
    fn typed_registration_rejects_duplicate_and_invalid_names() {
        let mut registry = VariableRegistry::new();
        registry.register("fruit", Fruit).unwrap();
        assert_eq!(
            registry.get("fruit").unwrap().resolve(b"fruit"),
            Some(vec![b"pear".to_vec()])
        );
        assert!(matches!(
            registry.register("FRUIT", Fruit),
            Err(VariableRegistrationError::Duplicate(_))
        ));
        assert!(matches!(
            registry.register("bad-name", Fruit),
            Err(VariableRegistrationError::InvalidName(_))
        ));
        assert!(matches!(
            registry.register("request_method", Fruit),
            Err(VariableRegistrationError::Builtin(name)) if name == "REQUEST_METHOD"
        ));
    }

    #[test]
    fn native_resolver_names_cannot_be_shadowed() {
        let mut registry = VariableRegistry::new();
        for name in [
            "MSC_PCRE_ERROR",
            "msc_pcre_limits_exceeded",
            "REQBODY_ERROR",
            "REQBODY_PROCESSOR_ERROR",
            "REQBODY_ERROR_MSG",
            "REQBODY_PROCESSOR",
            "REQUEST_URI_PATH",
            "PATH_INFO",
            "REQUEST_BASENAME",
            "MULTIPART_PART_HEADERS",
            "multipart_part_headers",
        ] {
            assert!(
                matches!(
                    registry.register(name, Fruit),
                    Err(VariableRegistrationError::Builtin(_))
                ),
                "{name}"
            );
        }
    }
}

/// Synchronous byte-oriented custom operator. Implementations must be thread-safe
/// because prepared rulesets may be shared between request threads.
///
/// ```
/// use modsec::{Engine, Operator, OperatorError, OperatorRegistry, Request, Outcome};
/// #[derive(Debug)] struct Equals;
/// impl Operator for Equals {
///     fn evaluate(&self, value: &[u8], parameter: &[u8]) -> Result<bool, OperatorError> {
///         Ok(value == parameter)
///     }
/// }
/// let mut operators = OperatorRegistry::new();
/// operators.register("equals", Equals)?;
/// let rules = Engine.load_with_operators(
///     "SecRuleEngine On\nSecRule REQUEST_METHOD \"@equals POST\" \"id:1,phase:1,deny,status:403\"",
///     &operators,
/// )?;
/// let mut tx = rules.transaction(Request::new("POST"));
/// assert_eq!(tx.process_request_headers()?, Outcome::Deny { status: 403, rule_id: 1 });
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub trait Operator: Send + Sync + fmt::Debug {
    /// Evaluate one candidate value against the compiled parameter.
    fn evaluate(&self, value: &[u8], parameter: &[u8]) -> Result<bool, OperatorError>;
    /// Execute with an optionally source-preserving failure; default preserves legacy behavior.
    /// Override this method to return `OperatorFailure::new(your_error)` when
    /// callers need to downcast the provider's concrete error via
    /// [`std::error::Error::source`] on [`crate::TransactionError`].
    fn try_evaluate(&self, value: &[u8], parameter: &[u8]) -> Result<bool, OperatorFailure> {
        self.evaluate(value, parameter)
            .map_err(OperatorFailure::from_legacy)
    }
}

/// Synchronous, byte-oriented transformation applied before operator evaluation.
/// Implementations are shared by immutable rulesets and must be thread-safe.
pub trait Transformation: Send + Sync + fmt::Debug {
    /// Transform the input bytes and return owned output bytes.
    fn transform(&self, value: &[u8]) -> Result<Vec<u8>, TransformationError>;
    /// Execute with an optionally source-preserving failure; default preserves legacy behavior.
    ///
    /// Override this method to return [`TransformationFailure::new`] for typed
    /// causes. The concrete cause is available from the returned
    /// [`crate::TransactionError`] through its `std::error::Error::source()`.
    /// Existing implementations only need to implement [`Self::transform`].
    fn try_transform(&self, value: &[u8]) -> Result<Vec<u8>, TransformationFailure> {
        self.transform(value)
            .map_err(TransformationFailure::from_legacy)
    }
}

macro_rules! provider_failure {
    ($name:ident, $variant:ident, $legacy:ty) => {
        #[doc = "Source-preserving failure from a custom provider."]
        #[derive(Debug)]
        pub struct $name {
            source: Box<dyn Error + Send + Sync>,
            #[allow(dead_code)]
            legacy: Option<$legacy>,
        }
        impl $name {
            /// Preserve a provider-defined typed error.
            pub fn new(error: impl Error + Send + Sync + 'static) -> Self {
                Self {
                    source: Box::new(error),
                    legacy: None,
                }
            }
            fn from_legacy(error: $legacy) -> Self {
                Self {
                    source: Box::new(error.clone()),
                    legacy: Some(error),
                }
            }
            #[allow(dead_code)]
            pub(crate) fn into_transaction_error(self) -> crate::TransactionError {
                match self.legacy {
                    Some(error) => crate::TransactionError::$variant(error),
                    None => crate::TransactionError::$name(self),
                }
            }
        }
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.source.fmt(f)
            }
        }
        impl Error for $name {
            fn source(&self) -> Option<&(dyn Error + 'static)> {
                Some(self.source.as_ref())
            }
        }
    };
}
provider_failure!(OperatorFailure, Operator, OperatorError);
provider_failure!(TransformationFailure, Transformation, TransformationError);

/// Structured failure raised while applying a custom transformation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransformationError(pub String);
impl fmt::Display for TransformationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl Error for TransformationError {}

/// Per-loader registry for custom byte transformations.
#[derive(Clone, Default)]
pub struct TransformationRegistry {
    transformations: BTreeMap<String, Arc<dyn Transformation>>,
}
impl TransformationRegistry {
    /// Create an empty registry.
    pub fn new() -> Self {
        Self::default()
    }
    /// Look up a registered transformation by its SecLang name.
    pub fn get(&self, name: &str) -> Option<Arc<dyn Transformation>> {
        self.transformations
            .get(&name.to_ascii_lowercase())
            .cloned()
    }
    /// Resolve a built-in or registered transformation into an immutable execution plan.
    ///
    /// ```
    /// use modsec::{CustomTransformation, TransformationRegistry, TransformationError, apply_prepared};
    /// #[derive(Debug)] struct Fruit;
    /// impl CustomTransformation for Fruit {
    ///     fn transform(&self, input: &[u8]) -> Result<Vec<u8>, TransformationError> {
    ///         Ok([b"fruit:".as_slice(), input].concat())
    ///     }
    /// }
    /// let mut registry = TransformationRegistry::new();
    /// registry.register("fruit", Fruit)?;
    /// let plan = registry.prepare("fruit")?;
    /// assert_eq!(apply_prepared(b"pear", &plan)?, b"fruit:pear");
    /// assert!(registry.prepare("missing").is_err());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn prepare(
        &self,
        name: &str,
    ) -> Result<
        crate::transformations::PreparedTransformation,
        crate::transformations::TransformationResolutionError,
    > {
        crate::transformations::prepare_registered(name, self)
    }
    /// Register a transformation name without the `t:` prefix.
    pub fn register<T: Transformation + 'static>(
        &mut self,
        name: impl Into<String>,
        value: T,
    ) -> Result<(), TransformationRegistrationError> {
        self.register_arc(name, Arc::new(value))
    }
    /// Register a shared transformation implementation.
    pub fn register_arc(
        &mut self,
        name: impl Into<String>,
        value: Arc<dyn Transformation>,
    ) -> Result<(), TransformationRegistrationError> {
        let name = name.into();
        if name.is_empty()
            || name.starts_with("t:")
            || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        {
            return Err(TransformationRegistrationError::InvalidName(name));
        }
        if crate::transformations::resolve_builtin(&name).is_some() {
            return Err(TransformationRegistrationError::Builtin(name));
        }
        let key = name.to_ascii_lowercase();
        if self.transformations.contains_key(&key) {
            return Err(TransformationRegistrationError::Duplicate(name));
        }
        self.transformations.insert(key, value);
        Ok(())
    }
}

/// Invalid or duplicate transformation registration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransformationRegistrationError {
    InvalidName(String),
    Duplicate(String),
    /// Name is always resolved as a native transformation and cannot be overridden.
    Builtin(String),
}
impl fmt::Display for TransformationRegistrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidName(n) => write!(f, "invalid transformation name: {n}"),
            Self::Duplicate(n) => write!(f, "transformation already registered: {n}"),
            Self::Builtin(n) => write!(f, "transformation name is reserved for a built-in: {n}"),
        }
    }
}
impl Error for TransformationRegistrationError {}

/// Structured failure raised while evaluating an extension.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperatorError(pub String);
impl fmt::Display for OperatorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl Error for OperatorError {}

/// Owned, immutable operator registrations, isolated to one loader/ruleset.
#[derive(Clone, Default)]
pub struct OperatorRegistry {
    operators: BTreeMap<String, Arc<dyn Operator>>,
}
impl OperatorRegistry {
    /// Create an empty registry.
    pub fn new() -> Self {
        Self::default()
    }
    /// Look up a registered operator case-insensitively, without the `@` prefix.
    pub fn get(&self, name: &str) -> Option<Arc<dyn Operator>> {
        self.operators.get(&name.to_ascii_lowercase()).cloned()
    }
    /// Register an operator under a case-insensitive SecLang name without `@`.
    /// Built-in names (including `containsWord` and `strmatch`) are reserved
    /// irrespective of case; custom names are resolved case-insensitively.
    ///
    /// ```
    /// use modsec::{Operator, OperatorError, OperatorRegistry};
    /// #[derive(Debug)]
    /// struct Fruit;
    /// impl Operator for Fruit {
    ///     fn evaluate(&self, value: &[u8], parameter: &[u8]) -> Result<bool, OperatorError> {
    ///         Ok(value == parameter)
    ///     }
    /// }
    /// let mut registry = OperatorRegistry::new();
    /// registry.register("fruitLabel", Fruit)?;
    /// assert!(registry.get("FRUITLABEL").is_some());
    /// assert!(registry.register("CONTAINSWORD", Fruit).is_err());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn register<O: Operator + 'static>(
        &mut self,
        name: impl Into<String>,
        operator: O,
    ) -> Result<(), OperatorRegistrationError> {
        self.register_arc(name, Arc::new(operator))
    }
    /// Register a shared operator implementation.
    pub fn register_arc(
        &mut self,
        name: impl Into<String>,
        operator: Arc<dyn Operator>,
    ) -> Result<(), OperatorRegistrationError> {
        let name = name.into();
        if name.is_empty()
            || name.starts_with('@')
            || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        {
            return Err(OperatorRegistrationError::InvalidName(name));
        }
        if crate::compile::is_builtin_operator_name(&name) {
            return Err(OperatorRegistrationError::Builtin(name));
        }
        let key = name.to_ascii_lowercase();
        if self.operators.contains_key(&key) {
            return Err(OperatorRegistrationError::Duplicate(name));
        }
        self.operators.insert(key, operator);
        Ok(())
    }
}

/// Invalid or duplicate operator registration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OperatorRegistrationError {
    InvalidName(String),
    Duplicate(String),
    /// Name is always resolved as a native operator and cannot be overridden.
    Builtin(String),
}
impl fmt::Display for OperatorRegistrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidName(n) => write!(f, "invalid operator name: {n}"),
            Self::Duplicate(n) => write!(f, "operator already registered: {n}"),
            Self::Builtin(n) => write!(f, "operator name is reserved for a built-in: {n}"),
        }
    }
}
impl Error for OperatorRegistrationError {}

/// Synchronous caller-defined rule action. Implementations are shared by rulesets.
///
/// An action can opt into literal arguments on individual rule occurrences
/// without changing the legacy no-argument execution path:
///
/// ```
/// use modsec::{Action, ActionContext, ActionError, ActionRegistry, Engine, Request};
/// #[derive(Debug)] struct Label;
/// impl Action for Label {
///     fn execute(&self, context: &mut ActionContext<'_>) -> Result<(), ActionError> {
///         context.add_label("legacy");
///         Ok(())
///     }
///     fn supports_arguments(&self) -> bool { true }
///     fn execute_with_argument(&self, context: &mut ActionContext<'_>, value: &str)
///         -> Result<(), ActionError> {
///         context.add_label(value);
///         Ok(())
///     }
/// }
/// let mut actions = ActionRegistry::new();
/// actions.register("label", Label)?;
/// let rules = Engine.load_with_actions(
///     r#"SecRuleEngine On
/// SecAction "id:9001,phase:1,pass,label:pear"
/// "#,
///     &actions,
/// )?;
/// let mut tx = rules.transaction(Request::new("GET"));
/// tx.process_request_headers()?;
/// assert_eq!(tx.labels(), &["pear"]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub trait Action: Send + Sync + fmt::Debug {
    /// Apply this action to the matched rule's transaction context.
    fn execute(&self, context: &mut ActionContext<'_>) -> Result<(), ActionError>;

    /// Apply this occurrence with a read-only borrowed view of its request and
    /// processing phase. The default delegates to [`Action::execute`], so
    /// existing actions remain compatible. The request is available only during
    /// this synchronous call; it is `None` for contexts without a request,
    /// including unconditional `SecAction` rules. This view does not expose the
    /// selected variable's match value or chain member identity.
    ///
    /// ```
    /// use modsec::{Action, ActionContext, ActionError, ActionRegistry, Engine, Request};
    /// #[derive(Debug)] struct Inspect;
    /// impl Action for Inspect {
    ///     fn execute(&self, _: &mut ActionContext<'_>) -> Result<(), ActionError> { Ok(()) }
    ///     fn execute_with_view(&self, c: &mut ActionContext<'_>, request: Option<&Request<'_>>,
    ///         phase: modsec::defaults::Phase) -> Result<(), ActionError> {
    ///         if let Some(request) = request {
    ///             c.add_label(format!("{}:{phase:?}", request.method() == b"GET"));
    ///         }
    ///         Ok(())
    ///     }
    /// }
    /// let mut actions = ActionRegistry::new();
    /// actions.register("inspect", Inspect)?;
    /// let rules = Engine.load_with_actions(
    ///     "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:9002,phase:1,pass,inspect\"",
    ///     &actions,
    /// )?;
    /// let mut tx = rules.transaction(Request::new("GET"));
    /// tx.process_request_headers()?;
    /// assert_eq!(tx.labels(), &["true:RequestHeaders"]);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    fn execute_with_view(
        &self,
        context: &mut ActionContext<'_>,
        request: Option<&crate::Request<'_>>,
        phase: crate::defaults::Phase,
    ) -> Result<(), ActionError> {
        let _ = (request, phase);
        self.execute(context)
    }

    /// Argument-bearing counterpart to [`Action::execute_with_view`]. Its
    /// default preserves the existing argument hook and validation behavior.
    fn execute_with_argument_and_view(
        &self,
        context: &mut ActionContext<'_>,
        argument: &str,
        request: Option<&crate::Request<'_>>,
        phase: crate::defaults::Phase,
    ) -> Result<(), ActionError> {
        let _ = (request, phase);
        self.execute_with_argument(context, argument)
    }

    /// Fallible, source-preserving counterpart to [`Action::execute_with_view`].
    /// Override this opt-in hook to return an arbitrary typed error; the default
    /// delegates through the legacy hook without changing existing implementors.
    fn try_execute_with_view(
        &self,
        context: &mut ActionContext<'_>,
        request: Option<&crate::Request<'_>>,
        phase: crate::defaults::Phase,
    ) -> Result<(), ActionFailure> {
        self.execute_with_view(context, request, phase)
            .map_err(ActionFailure::from_legacy)
    }

    /// Source-preserving argument-bearing counterpart to the legacy argument hook.
    /// The default retains existing validation and delegation behavior.
    fn try_execute_with_argument_and_view(
        &self,
        context: &mut ActionContext<'_>,
        argument: &str,
        request: Option<&crate::Request<'_>>,
        phase: crate::defaults::Phase,
    ) -> Result<(), ActionFailure> {
        self.execute_with_argument_and_view(context, argument, request, phase)
            .map_err(ActionFailure::from_legacy)
    }

    /// Whether this provider accepts literal arguments on an individual use.
    fn supports_arguments(&self) -> bool {
        false
    }

    /// Apply this occurrence with its literal SecLang argument.
    ///
    /// Implementations must opt in by overriding this method; parameterized
    /// uses of other actions are rejected while loading rules.
    fn execute_with_argument(
        &self,
        context: &mut ActionContext<'_>,
        argument: &str,
    ) -> Result<(), ActionError> {
        let _ = (context, argument);
        Err(ActionError("action does not support arguments".to_owned()))
    }
}

/// Restricted context exposed to a custom action.
#[derive(Debug)]
pub struct ActionContext<'a> {
    rule_id: crate::RuleId,
    labels: &'a mut Vec<String>,
    extension: Option<&'a mut ExtensionContext>,
    observation: Option<(&'a dyn crate::Observer, u64, u8)>,
    transaction_state: Option<&'a crate::state::TransactionState>,
}
impl<'a> ActionContext<'a> {
    /// Create an action context for the matching rule.
    pub fn new(rule_id: crate::RuleId, labels: &'a mut Vec<String>) -> Self {
        Self {
            rule_id,
            labels,
            extension: None,
            observation: None,
            transaction_state: None,
        }
    }
    pub(crate) fn with_extension(
        rule_id: crate::RuleId,
        labels: &'a mut Vec<String>,
        extension: &'a mut ExtensionContext,
        observer: Option<&'a dyn crate::Observer>,
        transaction_id: u64,
        phase: u8,
        transaction_state: &'a crate::state::TransactionState,
    ) -> Self {
        Self {
            rule_id,
            labels,
            extension: Some(extension),
            observation: observer.map(|o| (o, transaction_id, phase)),
            transaction_state: Some(transaction_state),
        }
    }
    /// ID of the rule that matched.
    pub fn rule_id(&self) -> crate::RuleId {
        self.rule_id
    }
    /// Read the effective ordinary TX value at this action's exact execution point.
    /// Names are case-insensitive; `None` distinguishes absent values from present empty bytes.
    /// Contexts constructed with [`ActionContext::new`] have no transaction state.
    pub fn tx_value(&self, name: &str) -> Result<Option<&[u8]>, crate::state::StateError> {
        match self.transaction_state {
            Some(state) => state.get(name),
            None => Ok(None),
        }
    }
    /// Add a transaction-local label.
    pub fn add_label(&mut self, label: impl Into<String>) {
        self.labels.push(label.into());
    }
    /// Store owned byte values under a name for later registered actions in this transaction.
    /// Values are isolated per transaction and are not persisted or visible to native variables.
    ///
    /// ```
    /// use modsec::{Action, ActionContext, ActionError, ActionRegistry, Engine, Request};
    /// #[derive(Debug)] struct Produce;
    /// impl Action for Produce {
    ///     fn execute(&self, c: &mut ActionContext<'_>) -> Result<(), ActionError> {
    ///         c.set_extension_values(b"FRUIT", vec![b"pear".to_vec()]);
    ///         Ok(())
    ///     }
    /// }
    /// #[derive(Debug)] struct Consume(std::sync::Arc<std::sync::Mutex<Vec<Vec<u8>>>>);
    /// impl Action for Consume {
    ///     fn execute(&self, c: &mut ActionContext<'_>) -> Result<(), ActionError> {
    ///         if let Some(values) = c.extension_values(b"FRUIT") {
    ///             self.0.lock().unwrap().extend_from_slice(values);
    ///         }
    ///         Ok(())
    ///     }
    /// }
    /// let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    /// let mut actions = ActionRegistry::new();
    /// actions.register("produce", Produce)?;
    /// actions.register("consume", Consume(observed.clone()))?;
    /// let rules = Engine.load_with_actions(r#"SecRuleEngine On
    /// SecRule REQUEST_METHOD "@streq POST" "id:99001,phase:1,pass,produce"
    /// SecRule REQUEST_METHOD "@streq POST" "id:99002,phase:2,pass,consume""#, &actions)?;
    /// let mut tx = rules.transaction(Request::new("POST"));
    /// tx.process_request_headers()?;
    /// tx.process_request_body()?;
    /// assert_eq!(*observed.lock().unwrap(), vec![b"pear".to_vec()]);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn set_extension_values(&mut self, name: impl AsRef<[u8]>, values: Vec<Vec<u8>>) {
        let name = name.as_ref();
        if let Some(extension) = self.extension.as_deref_mut() {
            extension.set_values(name, values);
            if let Some((observer, transaction_id, phase)) = self.observation
                && let Some(values) = self.extension.as_deref().and_then(|e| e.values(name))
            {
                let event = crate::ExtensionValuesObservation {
                    transaction_id,
                    phase,
                    rule_id: self.rule_id,
                    name,
                    values,
                };
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    observer.on_extension_values(event)
                }));
            }
        }
    }
    /// Read values stored by an earlier registered action in this transaction.
    pub fn extension_values(&self, name: &[u8]) -> Option<&[Vec<u8>]> {
        self.extension
            .as_deref()
            .and_then(|extension| extension.values(name))
    }
}

/// Typed custom action failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionError(pub String);
impl fmt::Display for ActionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl Error for ActionError {}

/// Custom Action failure retaining its original typed error as an error source.
#[derive(Debug)]
pub struct ActionFailure {
    source: Box<dyn Error + Send + Sync + 'static>,
    legacy: Option<ActionError>,
}
impl ActionFailure {
    /// Preserve an arbitrary typed provider error.
    pub fn new(error: impl Error + Send + Sync + 'static) -> Self {
        Self {
            source: Box::new(error),
            legacy: None,
        }
    }
    fn from_legacy(error: ActionError) -> Self {
        Self {
            source: Box::new(error.clone()),
            legacy: Some(error),
        }
    }
    pub(crate) fn into_transaction_error(self) -> crate::TransactionError {
        match self.legacy {
            Some(error) => crate::TransactionError::Action(error),
            None => crate::TransactionError::ActionFailure(self),
        }
    }
}
impl fmt::Display for ActionFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.source.fmt(f)
    }
}
impl Error for ActionFailure {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self.source.as_ref())
    }
}

/// Per-loader collection of custom action implementations.
#[derive(Clone, Default)]
pub struct ActionRegistry {
    actions: BTreeMap<String, Arc<dyn Action>>,
}
impl ActionRegistry {
    /// Create an empty registry.
    pub fn new() -> Self {
        Self::default()
    }
    /// Look up a registered action.
    pub fn get(&self, name: &str) -> Option<Arc<dyn Action>> {
        self.actions.get(name).cloned()
    }
    /// Register an action by its ASCII SecLang name.
    pub fn register<A: Action + 'static>(
        &mut self,
        name: impl Into<String>,
        action: A,
    ) -> Result<(), ActionRegistrationError> {
        self.register_arc(name, Arc::new(action))
    }
    /// Register a shared action implementation.
    pub fn register_arc(
        &mut self,
        name: impl Into<String>,
        action: Arc<dyn Action>,
    ) -> Result<(), ActionRegistrationError> {
        let name = name.into();
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            return Err(ActionRegistrationError::InvalidName(name));
        }
        if is_builtin_action_name(&name) {
            return Err(ActionRegistrationError::Builtin(name));
        }
        if self.actions.contains_key(&name) {
            return Err(ActionRegistrationError::Duplicate(name));
        }
        self.actions.insert(name, action);
        Ok(())
    }
}

fn is_builtin_action_name(name: &str) -> bool {
    // Keep the comparison mode aligned with the action dispatch branches in
    // compile.rs: most actions are matched ASCII-insensitively, while these
    // spellings are deliberately exact matches there.
    if [
        "id",
        "phase",
        "status",
        "deny",
        "block",
        "pass",
        "skip",
        "skipAfter",
        "log",
        "nolog",
        "auditlog",
        "noauditlog",
        "multiMatch",
        "initcol",
        "setrsc",
        "setsid",
        "capture",
    ]
    .contains(&name)
    {
        return true;
    }
    [
        "chain", "setvar", "msg", "tag", "severity", "ctl", "t", "logdata", "ver", "rev",
        "accuracy", "maturity",
    ]
    .iter()
    .any(|builtin| builtin.eq_ignore_ascii_case(name))
}

/// Invalid or duplicate action registration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionRegistrationError {
    InvalidName(String),
    Duplicate(String),
    /// Name is always consumed by native action dispatch and cannot be overridden.
    Builtin(String),
}
impl fmt::Display for ActionRegistrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidName(n) => write!(f, "invalid action name: {n}"),
            Self::Duplicate(n) => write!(f, "action already registered: {n}"),
            Self::Builtin(n) => write!(f, "action name is reserved for a built-in: {n}"),
        }
    }
}
impl Error for ActionRegistrationError {}

#[cfg(test)]
mod action_registration_tests {
    use super::*;
    #[derive(Debug)]
    struct Label;
    impl Action for Label {
        fn execute(&self, c: &mut ActionContext<'_>) -> Result<(), ActionError> {
            c.add_label("fruit");
            Ok(())
        }
    }
    #[test]
    fn validates_action_registration_and_duplicate_names() {
        let mut registry = ActionRegistry::new();
        registry.register("label", Label).unwrap();
        assert!(
            matches!(registry.register("label", Label), Err(ActionRegistrationError::Duplicate(n)) if n == "label")
        );
        assert!(
            matches!(registry.register("bad-name", Label), Err(ActionRegistrationError::InvalidName(n)) if n == "bad-name")
        );
        let mut labels = Vec::new();
        let mut ctx = ActionContext::new(9, &mut labels);
        registry.get("label").unwrap().execute(&mut ctx).unwrap();
        assert_eq!(ctx.rule_id(), 9);
        assert_eq!(labels, ["fruit"]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Debug)]
    struct Always;
    impl Operator for Always {
        fn evaluate(&self, _: &[u8], _: &[u8]) -> Result<bool, OperatorError> {
            Ok(true)
        }
    }
    #[test]
    fn registration_validates_and_is_per_registry() {
        let mut a = OperatorRegistry::new();
        a.register("fruit", Always).unwrap();
        assert!(matches!(
            a.register("fruit", Always),
            Err(OperatorRegistrationError::Duplicate(_))
        ));
        assert!(matches!(
            a.register("@bad", Always),
            Err(OperatorRegistrationError::InvalidName(_))
        ));
    }

    #[test]
    fn built_in_names_are_rejected_without_reserving_unknown_names() {
        #[derive(Debug)]
        struct Label;
        impl Action for Label {
            fn execute(&self, _: &mut ActionContext<'_>) -> Result<(), ActionError> {
                Ok(())
            }
        }
        let mut operators = OperatorRegistry::new();
        assert!(matches!(
            operators.register("streq", Always),
            Err(OperatorRegistrationError::Builtin(_))
        ));
        assert!(matches!(
            operators.register_arc("PMF", Arc::new(Always)),
            Err(OperatorRegistrationError::Builtin(_))
        ));
        operators.register("streq_custom", Always).unwrap();

        let mut transformations = TransformationRegistry::new();
        transformations
            .register("normalizePath", Prefix)
            .unwrap_err();
        transformations
            .register_arc("lowercase", Arc::new(Prefix))
            .unwrap_err();
        transformations.register("fruit", Prefix).unwrap();

        let mut actions = ActionRegistry::new();
        assert!(matches!(
            actions.register("status", Label),
            Err(ActionRegistrationError::Builtin(_))
        ));
        actions
            .register_arc("fruitAction", Arc::new(Label))
            .unwrap();
        for builtin in [
            "auditlog",
            "noauditlog",
            "logdata",
            "multiMatch",
            "ver",
            "rev",
            "accuracy",
            "maturity",
        ] {
            assert!(
                matches!(
                    actions.register(builtin, Label),
                    Err(ActionRegistrationError::Builtin(name)) if name == builtin
                ),
                "expected built-in collision for {builtin}"
            );
        }
        // These compiler branches compare exact spellings. Non-dispatching
        // case variants remain available to custom registrations.
        actions.register("AUDITLOG", Label).unwrap();
        actions.register("STATUS", Label).unwrap();
        actions.register("MULTIMATCH", Label).unwrap();
        actions.register("SKIPAFTER", Label).unwrap();
        assert!(matches!(
            actions.register_arc("VER", Arc::new(Label)),
            Err(ActionRegistrationError::Builtin(name)) if name == "VER"
        ));
    }

    #[test]
    fn public_engine_custom_operator_matches_fruit_label_and_misses_other_values() {
        #[derive(Debug)]
        struct Fruit;
        impl Operator for Fruit {
            fn evaluate(&self, value: &[u8], parameter: &[u8]) -> Result<bool, OperatorError> {
                Ok(value == b"apple" && parameter == b"ripe")
            }
        }

        let mut config = crate::EngineConfig::new();
        config.operators_mut().register("fruit", Fruit).unwrap();
        #[derive(Debug)]
        struct LabelFruit;
        impl Action for LabelFruit {
            fn execute(&self, context: &mut ActionContext<'_>) -> Result<(), ActionError> {
                context.add_label("fruit");
                Ok(())
            }
        }
        config
            .actions_mut()
            .register("fruit_label", LabelFruit)
            .unwrap();
        let rules = crate::Engine
            .load_with_config(
                "SecRuleEngine On\nSecRule REQUEST_HEADERS:X \"@fruit ripe\" \"id:731,phase:1,fruit_label,deny,status:403\"",
                &config,
            )
            .unwrap();
        for (value, expected) in [(b"apple".as_slice(), true), (b"pear".as_slice(), false)] {
            let headers = [crate::Header { name: b"X", value }];
            let mut tx = rules.transaction(crate::Request::new("GET").with_headers(&headers));
            let outcome = tx.process_request_headers().unwrap();
            if expected {
                assert_eq!(
                    outcome,
                    crate::Outcome::Deny {
                        status: 403,
                        rule_id: 731
                    }
                );
                assert_eq!(tx.labels(), ["fruit"]);
            } else {
                assert_eq!(outcome, crate::Outcome::Continue);
                assert!(tx.labels().is_empty());
            }
        }
    }

    #[derive(Debug)]
    struct Prefix;
    impl Transformation for Prefix {
        fn transform(&self, value: &[u8]) -> Result<Vec<u8>, TransformationError> {
            let mut out = b"fruit:".to_vec();
            out.extend_from_slice(value);
            Ok(out)
        }
    }

    #[test]
    fn transformation_registration_validates_duplicate_and_keeps_bytes() {
        let mut registry = TransformationRegistry::new();
        registry.register("fruit", Prefix).unwrap();
        let duplicate = registry.register("fruit", Prefix).unwrap_err();
        assert!(matches!(
            duplicate,
            TransformationRegistrationError::Duplicate(_)
        ));
        assert_eq!(
            duplicate.to_string(),
            "transformation already registered: fruit"
        );
        let invalid = registry.register("t:bad", Prefix).unwrap_err();
        assert!(matches!(
            invalid,
            TransformationRegistrationError::InvalidName(_)
        ));
        assert_eq!(invalid.to_string(), "invalid transformation name: t:bad");
        assert_eq!(
            registry.get("fruit").unwrap().transform(&[0xff]).unwrap(),
            b"fruit:\xff"
        );
        assert!(registry.get("missing").is_none());
    }
}

#[cfg(test)]
mod compiler_lookup_tests {
    use super::*;
    #[test]
    fn configured_variable_is_resolved_during_rule_execution() {
        #[derive(Debug)]
        struct Fruit;
        impl Variable for Fruit {
            fn resolve(&self, selector: &[u8]) -> Option<Vec<Vec<u8>>> {
                (selector == b"FRUIT").then(|| vec![b"pear".to_vec()])
            }
        }
        let mut variables = VariableRegistry::new();
        variables.register("fruit", Fruit).unwrap();
        let rules = crate::Engine.load_with_variables(
            "SecRuleEngine On\nSecRule FRUIT \"@streq pear\" \"id:901,phase:1,deny,status:403\"",
            &variables,
        ).unwrap();
        let mut yes = rules.transaction(crate::Request::new("GET"));
        assert_eq!(
            yes.process_request_headers().unwrap(),
            crate::Outcome::Deny {
                status: 403,
                rule_id: 901
            }
        );
        let rules = crate::Engine
            .load("SecRuleEngine On\nSecRule FRUIT \"@streq pear\" \"id:902,phase:1,pass\"")
            .unwrap_err();
        assert!(rules.to_string().contains("unsupported variable"));
        let rules = crate::Engine.load_with_variables(
            "SecRuleEngine On\nSecRule FRUIT \"@streq plum\" \"id:906,phase:1,deny,status:403\"",
            &variables,
        ).unwrap();
        let mut tx = rules.transaction(crate::Request::new("GET"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            crate::Outcome::Continue
        );
    }

    #[test]
    fn configured_collection_preserves_order_keys_empty_and_absent() {
        #[derive(Debug)]
        struct Fruit;
        impl Variable for Fruit {
            fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
                None
            }
            fn resolve_values(&self, selector: &[u8]) -> Option<Vec<CustomVariableValue>> {
                match selector {
                    b"FRUIT" => Some(vec![
                        CustomVariableValue {
                            key: Some(b"first".to_vec()),
                            value: b"pear".to_vec(),
                        },
                        CustomVariableValue {
                            key: Some(b"second".to_vec()),
                            value: b"plum".to_vec(),
                        },
                    ]),
                    b"FRUIT:empty" => Some(Vec::new()),
                    _ => None,
                }
            }
        }
        let mut registry = VariableRegistry::new();
        registry.register("fruit", Fruit).unwrap();
        let rules = crate::Engine.load_with_variables(
            "SecRuleEngine On\nSecRule FRUIT \"@streq plum\" \"id:903,phase:1,deny,status:403\"",
            &registry,
        ).unwrap();
        let mut tx = rules.transaction(crate::Request::new("GET"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            crate::Outcome::Deny {
                status: 403,
                rule_id: 903
            }
        );
        let rules = crate::Engine.load_with_variables(
            "SecRuleEngine On\nSecRule FRUIT:empty \"@streq pear\" \"id:904,phase:1,deny,status:403\"",
            &registry,
        ).unwrap();
        let mut empty = rules.transaction(crate::Request::new("GET"));
        assert_eq!(
            empty.process_request_headers().unwrap(),
            crate::Outcome::Continue
        );
        let rules = crate::Engine.load_with_variables(
            "SecRuleEngine On\nSecRule FRUIT:missing \"@streq pear\" \"id:905,phase:1,deny,status:403\"",
            &registry,
        ).unwrap();
        let mut absent = rules.transaction(crate::Request::new("GET"));
        assert_eq!(
            absent.process_request_headers().unwrap(),
            crate::Outcome::Continue
        );
    }

    #[test]
    fn request_aware_provider_is_shared_safely_and_reads_borrowed_value_in_later_phase() {
        use std::thread;
        #[derive(Debug)]
        struct Fruit;
        impl Variable for Fruit {
            fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
                None
            }
            fn resolve_values_with_request(
                &self,
                selector: &[u8],
                request: &crate::Request<'_>,
            ) -> Option<Vec<CustomVariableValue>> {
                if selector != b"FRUIT" {
                    return None;
                }
                request
                    .headers()
                    .iter()
                    .find(|h| h.name.eq_ignore_ascii_case(b"x-fruit"))
                    .map(|h| {
                        vec![CustomVariableValue {
                            key: None,
                            value: h.value.to_vec(),
                        }]
                    })
            }
        }
        fn assert_send<T: Send>() {}
        assert_send::<crate::Transaction<'_, '_>>();
        let mut registry = VariableRegistry::new();
        registry.register("fruit", Fruit).unwrap();
        let rules = crate::Engine.load_with_variables("SecRuleEngine On\nSecRule FRUIT \"@streq apple\" \"id:907,phase:2,deny,status:403\"", &registry).unwrap();
        let shared = &rules;
        thread::scope(|scope| {
            for label in [&b"apple"[..], &b"pear"[..]] {
                scope.spawn(move || {
                    let headers = [crate::Header {
                        name: b"X-Fruit",
                        value: label,
                    }];
                    let request = crate::Request::with_uri(b"GET", b"/").with_headers(&headers);
                    let mut tx = shared.transaction(request);
                    assert_eq!(
                        tx.process_request_headers().unwrap(),
                        crate::Outcome::Continue
                    );
                    let result = tx.process_request_body().unwrap();
                    assert_eq!(
                        result,
                        if label == b"apple" {
                            crate::Outcome::Deny {
                                status: 403,
                                rule_id: 907,
                            }
                        } else {
                            crate::Outcome::Continue
                        }
                    );
                });
            }
        });
    }

    #[test]
    fn borrowed_provider_values_reach_rule_consumer_without_copying_request_bytes() {
        use std::borrow::Cow;
        #[derive(Debug)]
        struct Borrowed;
        impl Variable for Borrowed {
            fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
                None
            }
            fn try_resolve_borrowed_values_with_context<'a>(
                &self,
                selector: &[u8],
                request: &'a crate::Request<'_>,
                _: &ExtensionContext,
            ) -> Result<Option<Vec<CustomVariableValueRef<'a>>>, VariableError> {
                if selector != b"BORROWED" {
                    return Ok(None);
                }
                let value = request
                    .headers()
                    .iter()
                    .find(|h| h.name == b"X-Borrowed")
                    .map(|h| {
                        assert_eq!(h.value.as_ptr(), request.headers()[0].value.as_ptr());
                        CustomVariableValueRef {
                            key: None,
                            value: Cow::Borrowed(h.value),
                        }
                    });
                Ok(value.map(|v| vec![v]))
            }
        }
        let mut registry = VariableRegistry::new();
        registry.register("borrowed", Borrowed).unwrap();
        let rules = crate::Engine.load_with_variables(
            "SecRuleEngine On\nSecRule BORROWED \"@streq apple\" \"id:9901,phase:1,deny,status:403\"", &registry,
        ).unwrap();
        let name = b"X-Borrowed".to_vec();
        let value = b"apple".to_vec();
        let headers = [crate::Header {
            name: &name,
            value: &value,
        }];
        let mut tx = rules.transaction(crate::Request::new("GET").with_headers(&headers));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            crate::Outcome::Deny {
                status: 403,
                rule_id: 9901
            }
        );
    }

    #[test]
    fn borrowed_provider_is_used_by_count_target() {
        use std::borrow::Cow;
        #[derive(Debug)]
        struct BorrowedCount;
        impl Variable for BorrowedCount {
            fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
                None
            }
            fn try_resolve_borrowed_values_with_context<'a>(
                &self,
                _: &[u8],
                request: &'a crate::Request<'_>,
                _: &ExtensionContext,
            ) -> Result<Option<Vec<CustomVariableValueRef<'a>>>, VariableError> {
                Ok(Some(
                    request
                        .headers()
                        .iter()
                        .map(|header| CustomVariableValueRef {
                            key: None,
                            value: Cow::Borrowed(header.value),
                        })
                        .collect(),
                ))
            }
        }
        let mut registry = VariableRegistry::new();
        registry.register("borrowed_count", BorrowedCount).unwrap();
        let rules = crate::Engine.load_with_variables(
            "SecRuleEngine On\nSecRule &BORROWED_COUNT \"@eq 1\" \"id:9902,phase:1,deny,status:403\"", &registry,
        ).unwrap();
        let name = b"X".to_vec();
        let value = b"body-backed".to_vec();
        let headers = [crate::Header {
            name: &name,
            value: &value,
        }];
        let mut tx = rules.transaction(crate::Request::new("GET").with_headers(&headers));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            crate::Outcome::Deny {
                status: 403,
                rule_id: 9902
            }
        );
    }
    #[test]
    fn configured_loader_executes_registered_operator_and_unregistered_loader_rejects_it() {
        #[derive(Debug)]
        struct Equals;
        impl Operator for Equals {
            fn evaluate(&self, value: &[u8], parameter: &[u8]) -> Result<bool, OperatorError> {
                Ok(value == parameter)
            }
        }
        let mut registry = OperatorRegistry::new();
        registry.register("fruit", Equals).unwrap();
        let rules = crate::Engine
            .load_with_operators(
                "SecRuleEngine On\nSecRule REQUEST_METHOD \"@fruit GET\" \"id:9,phase:1,deny,status:403\"",
                &registry,
            )
            .unwrap();
        let mut tx = rules.transaction(crate::Request::new("GET"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            crate::Outcome::Deny {
                status: 403,
                rule_id: 9
            }
        );
        let error = crate::Engine
            .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@fruit\" \"id:9,phase:1,pass\"")
            .unwrap_err();
        assert!(error.to_string().contains("unsupported operator"));
    }

    #[test]
    fn custom_operator_nonmatch_and_runtime_error_are_observable() {
        #[derive(Debug)]
        struct Fail;
        impl Operator for Fail {
            fn evaluate(&self, _: &[u8], _: &[u8]) -> Result<bool, OperatorError> {
                Err(OperatorError("fruit failure".into()))
            }
        }
        let mut registry = OperatorRegistry::new();
        #[derive(Debug)]
        struct Equals;
        impl Operator for Equals {
            fn evaluate(&self, value: &[u8], parameter: &[u8]) -> Result<bool, OperatorError> {
                Ok(value == parameter)
            }
        }
        registry.register("fruit", Equals).unwrap();
        let source = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@fruit POST\" \"id:9,phase:1,deny,status:418\"";
        let rules = crate::Engine
            .load_with_operators(source, &registry)
            .unwrap();
        let mut yes = rules.transaction(crate::Request::new("POST"));
        assert_eq!(
            yes.process_request_headers().unwrap(),
            crate::Outcome::Deny {
                status: 418,
                rule_id: 9
            }
        );
        let mut no = rules.transaction(crate::Request::new("GET"));
        assert_eq!(
            no.process_request_headers().unwrap(),
            crate::Outcome::Continue
        );

        registry.register("fail", Fail).unwrap();
        let rules = crate::Engine
            .load_with_operators(
                "SecRuleEngine On\nSecRule REQUEST_METHOD \"@fail\" \"id:10,phase:1,pass\"",
                &registry,
            )
            .unwrap();
        let mut tx = rules.transaction(crate::Request::new("GET"));
        assert!(matches!(
            tx.process_request_headers(),
            Err(crate::TransactionError::Operator(_))
        ));
    }

    #[test]
    fn header_values_borrow_scoped_data_and_operator_registries_are_isolated() {
        #[derive(Debug)]
        struct Equals;
        impl Operator for Equals {
            fn evaluate(&self, value: &[u8], parameter: &[u8]) -> Result<bool, OperatorError> {
                Ok(value == parameter)
            }
        }
        let mut registry = OperatorRegistry::new();
        registry.register("fruit", Equals).unwrap();
        let source = r#"SecRuleEngine On
SecRule REQUEST_HEADERS:X "@fruit ripe" "id:21,phase:1,deny,status:419""#;
        let rules = crate::Engine
            .load_with_operators(source, &registry)
            .unwrap();
        let headers = [
            crate::Header {
                name: b"X",
                value: b"green",
            },
            crate::Header {
                name: b"X",
                value: b"ripe",
            },
        ];
        std::thread::scope(|scope| {
            scope
                .spawn(|| {
                    let mut tx =
                        rules.transaction(crate::Request::new("GET").with_headers(&headers));
                    assert_eq!(
                        tx.process_request_headers().unwrap(),
                        crate::Outcome::Deny {
                            status: 419,
                            rule_id: 21
                        }
                    );
                })
                .join()
                .unwrap();
        });

        // Loading the same spelling without this registry fails; another configured
        // ruleset can independently bind that spelling to different behavior.
        assert!(crate::Engine.load(source).is_err());
        #[derive(Debug)]
        struct Never;
        impl Operator for Never {
            fn evaluate(&self, _: &[u8], _: &[u8]) -> Result<bool, OperatorError> {
                Ok(false)
            }
        }
        let mut other = OperatorRegistry::new();
        other.register("fruit", Never).unwrap();
        let other_rules = crate::Engine.load_with_operators(source, &other).unwrap();
        let first = rules.clone();
        let second = other_rules.clone();
        std::thread::scope(|scope| {
            scope.spawn(|| {
                for _ in 0..16 {
                    let mut tx =
                        first.transaction(crate::Request::new("GET").with_headers(&headers));
                    assert!(matches!(
                        tx.process_request_headers().unwrap(),
                        crate::Outcome::Deny { rule_id: 21, .. }
                    ));
                }
            });
            scope.spawn(|| {
                for _ in 0..16 {
                    let mut tx =
                        second.transaction(crate::Request::new("GET").with_headers(&headers));
                    assert_eq!(
                        tx.process_request_headers().unwrap(),
                        crate::Outcome::Continue
                    );
                }
            });
        });
    }

    #[test]
    fn custom_operator_preserves_chain_and_multi_match_behavior() {
        #[derive(Debug)]
        struct Equals;
        impl Operator for Equals {
            fn evaluate(&self, value: &[u8], parameter: &[u8]) -> Result<bool, OperatorError> {
                Ok(value == parameter)
            }
        }
        let mut registry = OperatorRegistry::new();
        registry.register("fruit", Equals).unwrap();
        let rules = crate::Engine.load_with_operators(
            concat!(
                "SecRuleEngine On\n",
                "SecRule REQUEST_HEADERS:X \"@fruit ripe\" \"id:31,phase:1,deny,status:420,multiMatch,t:lowercase,chain\"\n",
                "SecRule REQUEST_METHOD \"@streq POST\" \"msg:matched\"\n",
            ),
            &registry,
        ).unwrap();
        let matching_headers = [
            crate::Header {
                name: b"X",
                value: b"green",
            },
            crate::Header {
                name: b"X",
                value: b"RIPE",
            },
        ];
        let mut matching =
            rules.transaction(crate::Request::new("POST").with_headers(&matching_headers));
        assert_eq!(
            matching.process_request_headers().unwrap(),
            crate::Outcome::Deny {
                status: 420,
                rule_id: 31,
            }
        );

        let nonmatching_headers = [crate::Header {
            name: b"X",
            value: b"green",
        }];
        let mut nonmatching =
            rules.transaction(crate::Request::new("POST").with_headers(&nonmatching_headers));
        assert_eq!(
            nonmatching.process_request_headers().unwrap(),
            crate::Outcome::Continue
        );
    }

    #[test]
    fn keyed_custom_match_exposes_exact_member_identity() {
        #[derive(Debug)]
        struct Fruit;
        impl Variable for Fruit {
            fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
                None
            }
            fn resolve_values(&self, selector: &[u8]) -> Option<Vec<CustomVariableValue>> {
                (selector == b"FRUIT").then(|| {
                    vec![
                        CustomVariableValue {
                            key: Some(b"first\xff".to_vec()),
                            value: b"pear".to_vec(),
                        },
                        CustomVariableValue {
                            key: Some(b"second".to_vec()),
                            value: b"pear".to_vec(),
                        },
                    ]
                })
            }
        }
        let mut registry = VariableRegistry::new();
        registry.register("fruit", Fruit).unwrap();
        let rules = crate::Engine.load_with_variables(
            "SecRuleEngine On\nSecRule FRUIT \"@streq pear\" \"id:907,phase:1,pass,nolog,setvar:TX.member=%{MATCHED_VAR_NAME}\"\n",
            &registry,
        ).unwrap();
        let mut tx = rules.transaction(crate::Request::new("GET"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            crate::Outcome::Continue
        );
        assert_eq!(
            tx.tx_get("TX.member").unwrap(),
            Some(&b"FRUIT:first\xff"[..])
        );
    }
}
