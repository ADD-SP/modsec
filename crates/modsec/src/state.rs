//! Safe, per-transaction byte storage and basic SecLang TX macro expansion.
//!
//! This component handles transaction-local `TX` names and references.

use std::collections::BTreeMap;
type EnvironmentEntries = Vec<(Vec<u8>, Vec<u8>)>;

/// Host-owned environment values shared by transactions when explicitly attached.
/// This never reads or mutates the process environment. Clones share one scope.
#[derive(Debug, Clone, Default)]
pub struct SharedEnvironment {
    values: std::sync::Arc<std::sync::RwLock<BTreeMap<Vec<u8>, Vec<u8>>>>,
}

impl PartialEq for SharedEnvironment {
    fn eq(&self, other: &Self) -> bool {
        std::sync::Arc::ptr_eq(&self.values, &other.values)
    }
}
impl Eq for SharedEnvironment {}

impl SharedEnvironment {
    pub(crate) fn snapshot(&self) -> Result<EnvironmentEntries, StateError> {
        self.values
            .read()
            .map(|values| values.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
            .map_err(|_| StateError::EnvironmentPoisoned)
    }
    /// Set a byte-valued variable using the platform's ENV name matching
    /// (ASCII case-insensitive on Windows, byte-exact on POSIX).
    pub fn set(&self, name: &[u8], value: &[u8]) -> Result<(), StateError> {
        if name.is_empty() || name.contains(&0) || name.contains(&b'=') || value.contains(&0) {
            return Err(StateError::InvalidEnvironmentEntry);
        }
        let mut values = self
            .values
            .write()
            .map_err(|_| StateError::EnvironmentPoisoned)?;
        if let Some((_, existing)) = values
            .iter_mut()
            .find(|(key, _)| crate::variables::environment_names_match(key, name))
        {
            *existing = value.to_vec();
        } else {
            values.insert(name.to_vec(), value.to_vec());
        }
        Ok(())
    }

    /// Read a value by name.
    pub fn get(&self, name: &[u8]) -> Result<Option<Vec<u8>>, StateError> {
        let values = self
            .values
            .read()
            .map_err(|_| StateError::EnvironmentPoisoned)?;
        Ok(values
            .iter()
            .find(|(key, _)| crate::variables::environment_names_match(key, name))
            .map(|(_, value)| value.clone()))
    }

    /// Remove a value by name, returning whether it existed.
    pub fn remove(&self, name: &[u8]) -> Result<bool, StateError> {
        let mut values = self
            .values
            .write()
            .map_err(|_| StateError::EnvironmentPoisoned)?;
        let key = values
            .keys()
            .find(|key| crate::variables::environment_names_match(key, name))
            .cloned();
        Ok(key.is_some_and(|key| values.remove(&key).is_some()))
    }
}

#[cfg(test)]
mod shared_environment_tests {
    use super::SharedEnvironment;

    #[test]
    fn clones_share_safe_host_owned_values_and_validate_entries() {
        let env = SharedEnvironment::default();
        let other = env.clone();
        env.set(b"PATH", b"first").unwrap();
        other.set(b"PATH", b"second").unwrap();
        assert_eq!(env.get(b"PATH").unwrap().as_deref(), Some(&b"second"[..]));
        assert!(env.remove(b"PATH").unwrap());
        assert_eq!(other.get(b"PATH").unwrap(), None);
        assert!(!env.remove(b"PATH").unwrap());
        assert!(env.set(b"bad=name", b"x").is_err());
        assert!(env.set(b"X", b"bad\0value").is_err());
    }
}

type MatchedContext<'a> = Option<(&'a [u8], &'a [u8])>;

/// Classification of a PCRE execution failure for transaction marker state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PcreFailure {
    /// An execution failure unrelated to configured PCRE resource limits.
    Error,
    /// PCRE reported a match/depth limit failure.
    Limit,
}

// Native normalizes the dictionary family, but not the member bytes.
fn rule_metadata_member(selector: &[u8]) -> Option<&[u8]> {
    let family = selector.get(..5)?;
    (family[..4].eq_ignore_ascii_case(b"RULE")
        && matches!(family[4], b':' | b'.')
        && selector.len() > 5)
        .then_some(&selector[5..])
}

fn is_rule_logdata_selector(selector: &[u8]) -> bool {
    let Some(family) = selector.get(..5) else {
        return false;
    };
    family[..4].eq_ignore_ascii_case(b"RULE")
        && matches!(family[4], b':' | b'.')
        && &selector[5..] == b"logdata"
}

/// Mutable transaction-local byte variables. Create one per request; values
/// never share storage with another transaction. Names remain ASCII identifiers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransactionState {
    pub(crate) shared_environment: Option<SharedEnvironment>,
    pub(crate) request_body_access: Option<crate::request_body::BodyAccess>,
    pub(crate) allow_scope: Option<crate::AllowScope>,
    pub(crate) ordinary_retained: Vec<crate::RuleMessage>,
    pub(crate) audit_message_facts: Vec<crate::audit_message::RetainedFacts>,
    pub(crate) ordinary_server_log: Vec<bool>,
    pub(crate) ordinary_relevant: bool,
    pub(crate) ordinary_logdata: Vec<Option<Vec<u8>>>,
    pub(crate) geo_database: Option<std::sync::Arc<crate::GeoDatabase>>,
    pub(crate) geo_values: BTreeMap<String, Vec<u8>>,
    values: BTreeMap<String, Vec<u8>>,
    environment_updates: Vec<(Vec<u8>, Vec<u8>)>,
    whole_tx_names: Vec<String>,
    matched_value: Option<Vec<u8>>,
    matched_name: Option<Vec<u8>>,
    // Rule-local collection projection used by MATCHED_VARS(_NAMES).
    plural_matched: Option<(Vec<u8>, Vec<u8>)>,
    web_app_id: Option<Vec<u8>>,
    pub(crate) session_id: Option<Vec<u8>>,
    pub(crate) user_id: Option<Vec<u8>>,
    highest_severity: i32,
    pcre_error: bool,
    pcre_limits_exceeded: bool,
    request_body_processor_error: Option<bool>,
    inbound_data_error: Option<bool>,
    outbound_data_error: Option<bool>,
    urlencoded_error: bool,
    request_body_error: Option<bool>,
    // SecLang skip counts span phase boundaries within this transaction.
    skip_remaining: usize,
}

impl Default for TransactionState {
    fn default() -> Self {
        Self {
            request_body_access: None,
            shared_environment: None,
            allow_scope: None,
            ordinary_retained: Vec::new(),
            audit_message_facts: Vec::new(),
            ordinary_server_log: Vec::new(),
            ordinary_relevant: false,
            ordinary_logdata: Vec::new(),
            geo_database: None,
            geo_values: BTreeMap::new(),
            values: BTreeMap::new(),
            environment_updates: Vec::new(),
            whole_tx_names: Vec::new(),
            matched_value: None,
            matched_name: None,
            plural_matched: None,
            web_app_id: None,
            session_id: None,
            user_id: None,
            highest_severity: 255,
            pcre_error: false,
            pcre_limits_exceeded: false,
            request_body_processor_error: None,
            inbound_data_error: None,
            outbound_data_error: None,
            urlencoded_error: false,
            request_body_error: None,
            skip_remaining: 0,
        }
    }
}

impl TransactionState {
    // Prototype snapshot boundary: every top-level rule sees preceding ENV writes.
    // Keep Request Copy and all resolver entry points on one coherent view.
    pub(crate) fn environment_snapshot(
        &self,
        request: &crate::Request<'_>,
    ) -> Result<EnvironmentEntries, StateError> {
        let mut values: Vec<_> = request
            .environment()
            .iter()
            .filter(|(name, _)| {
                !self
                    .environment_updates
                    .iter()
                    .any(|(key, _)| crate::variables::environment_names_match(name, key))
            })
            .map(|(name, value)| (name.to_vec(), value.to_vec()))
            .collect();
        if let Some(environment) = &self.shared_environment {
            for (name, value) in environment.snapshot()? {
                values.retain(|(existing, _)| {
                    !crate::variables::environment_names_match(existing, &name)
                });
                values.push((name, value));
            }
        }
        values.extend(self.environment_updates.iter().cloned());
        Ok(values)
    }

    pub(crate) fn apply_setenv(
        &mut self,
        expression: &[u8],
        request: &crate::Request<'_>,
        matched: MatchedContext<'_>,
    ) -> Result<(), StateError> {
        let expanded = self.expand_bytes_with_request(
            expression,
            matched,
            Some(request.method()),
            Some(request),
        )?;
        let equals = expanded.iter().position(|byte| *byte == b'=');
        let (name, value) = equals.map_or((expanded.as_slice(), b"".as_slice()), |index| {
            (&expanded[..index], &expanded[index + 1..])
        });
        // Native passes each side to C strings and ignores invalid-name failures.
        let name = name.split(|byte| *byte == 0).next().unwrap_or_default();
        let value = value.split(|byte| *byte == 0).next().unwrap_or_default();
        if name.is_empty() || name.contains(&b'=') {
            return Ok(());
        }
        if let Some((_, existing)) = self
            .environment_updates
            .iter_mut()
            .find(|(key, _)| crate::variables::environment_names_match(key, name))
        {
            *existing = value.to_vec();
        } else {
            self.environment_updates
                .push((name.to_vec(), value.to_vec()));
        }
        if let Some(environment) = &self.shared_environment {
            environment.set(name, value)?;
        }
        Ok(())
    }

    pub(crate) fn lookup_geo(&mut self, input: &[u8]) -> Result<bool, crate::TransactionError> {
        let Some(database) = &self.geo_database else {
            return Ok(false);
        };
        let Some(values) = database
            .lookup(input)
            .map_err(crate::TransactionError::Geo)?
        else {
            return Ok(false);
        };
        self.geo_values.extend(values);
        Ok(true)
    }

    /// Returns the transaction's PCRE error marker.
    ///
    /// Ordinary matches and misses leave this marker unchanged.
    pub fn pcre_error(&self) -> bool {
        self.pcre_error
    }

    /// Returns the transaction's PCRE limit-exceeded marker.
    ///
    /// This is separate from the user-writable `TX.MSC_PCRE_LIMITS_EXCEEDED`
    /// member.
    pub fn pcre_limits_exceeded(&self) -> bool {
        self.pcre_limits_exceeded
    }

    /// Record a classified PCRE execution failure. Failure markers are sticky
    /// for the remainder of this transaction; setting one does not clear the
    /// other, matching the stateful native marker model.
    pub(crate) fn record_pcre_failure(&mut self, failure: PcreFailure) {
        match failure {
            PcreFailure::Error => self.pcre_error = true,
            PcreFailure::Limit => self.pcre_limits_exceeded = true,
        }
    }

    pub(crate) fn skip_remaining(&self) -> usize {
        self.skip_remaining
    }

    pub(crate) fn set_skip_remaining(&mut self, count: usize) {
        self.skip_remaining = count;
    }

    /// Records the body processor outcome independently from REQBODY_ERROR.
    pub(crate) fn set_request_body_processor_error(&mut self, value: bool) {
        self.request_body_processor_error = Some(value);
    }

    /// Returns the body processor outcome, preserving unset versus false.
    pub(crate) fn request_body_processor_error(&self) -> Option<bool> {
        self.request_body_processor_error
    }

    pub(crate) fn inbound_data_error(&self) -> Option<bool> {
        self.inbound_data_error
    }

    pub(crate) fn outbound_data_error(&self) -> Option<bool> {
        self.outbound_data_error
    }

    pub(crate) fn set_outbound_data_error(&mut self, value: bool) {
        self.outbound_data_error = Some(value);
    }

    pub(crate) fn record_urlencoded_error(&mut self, value: bool) {
        self.urlencoded_error |= value;
    }

    pub(crate) fn urlencoded_error(&self) -> bool {
        self.urlencoded_error
    }

    pub(crate) fn set_inbound_data_error(&mut self, value: bool) {
        self.inbound_data_error = Some(value);
    }

    pub(crate) fn set_request_body_error(&mut self, value: bool) {
        self.request_body_error = Some(value);
    }

    pub(crate) fn request_body_error(&self) -> Option<bool> {
        self.request_body_error
    }

    /// Project the ordinary, unkeyed DURATION macro in retained diagnostic
    /// text. The process clock is sampled only when that exact macro occurs.
    pub(crate) fn project_duration_text(
        &self,
        input: &[u8],
        start: Result<f64, nix::errno::Errno>,
        case_insensitive: bool,
    ) -> Result<Vec<u8>, StateError> {
        const MACRO: &[u8] = b"%{DURATION}";
        let matches = |window: &[u8]| {
            if case_insensitive {
                window.eq_ignore_ascii_case(MACRO)
            } else {
                window == MACRO
            }
        };
        let has_native = input.windows(MACRO.len()).any(|window| {
            if case_insensitive {
                matches(window)
            } else {
                window == MACRO
            }
        });
        let has_any = input.windows(MACRO.len()).any(matches);
        if !has_any {
            return Ok(input.to_vec());
        }
        let value = if has_native {
            let start = start.map_err(StateError::ProcessClock)?;
            let now =
                crate::process_clock::process_cpu_seconds().map_err(StateError::ProcessClock)?;
            Some(format!("{:.6}", now - start))
        } else {
            None
        };
        let mut output = Vec::with_capacity(input.len());
        let mut rest = input;
        while let Some(index) = rest.windows(MACRO.len()).position(matches) {
            output.extend_from_slice(&rest[..index]);
            if (case_insensitive || rest[index..index + MACRO.len()] == *MACRO)
                && let Some(value) = &value
            {
                output.extend_from_slice(value.as_bytes());
            }
            rest = &rest[index + MACRO.len()..];
        }
        output.extend_from_slice(rest);
        Ok(output)
    }

    pub(crate) fn highest_severity(&self) -> i32 {
        self.highest_severity
    }

    pub(crate) fn update_highest_severity(&mut self, severity: &crate::Severity) {
        let value = match severity {
            crate::Severity::Emergency => 0,
            crate::Severity::Alert => 1,
            crate::Severity::Critical => 2,
            crate::Severity::Error => 3,
            crate::Severity::Warning => 4,
            crate::Severity::Notice => 5,
            crate::Severity::Info => 6,
            crate::Severity::Debug => 7,
            crate::Severity::Numeric(value) => *value,
        };
        self.highest_severity = self.highest_severity.min(value);
    }
    pub(crate) fn set_web_app_id(&mut self, value: &[u8]) {
        self.web_app_id = Some(value.to_vec());
    }
    pub(crate) fn set_matched(&mut self, value: Vec<u8>, name: Vec<u8>) {
        self.matched_value = Some(value);
        self.matched_name = Some(name);
    }
    pub(crate) fn set_plural_matched(&mut self, matched: Option<(Vec<u8>, Vec<u8>)>) {
        self.plural_matched = matched;
    }
}

/// A parsed reference to a transaction variable. `&TX:key` requests the
/// variable's cardinality, while `TX:key` requests its byte-compatible value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TxReference<'a> {
    name: &'a str,
    count: bool,
}

impl<'a> TxReference<'a> {
    /// Parse `TX:key` or `&TX:key`; collection and key matching are
    /// case-insensitive, while the original key spelling is retained.
    pub fn parse(reference: &'a str) -> Result<Self, StateError> {
        Self::parse_with_name_validator(reference, normalize_name)
    }

    pub(crate) fn parse_rule(reference: &'a str) -> Result<Self, StateError> {
        Self::parse_with_name_validator(reference, normalize_static_rule_name)
    }

    fn parse_with_name_validator(
        reference: &'a str,
        validate: fn(&str) -> Result<String, StateError>,
    ) -> Result<Self, StateError> {
        let (reference, count) = reference
            .strip_prefix('&')
            .map_or((reference, false), |s| (s, true));
        let Some(name) = reference
            .get(..3)
            .filter(|prefix| prefix.eq_ignore_ascii_case("TX:"))
            .map(|_| &reference[3..])
        else {
            return Err(StateError::InvalidName(reference.to_owned()));
        };
        validate(name)?;
        Ok(Self { name, count })
    }

    /// Whether the source reference used the count operator (`&`).
    pub const fn is_count(&self) -> bool {
        self.count
    }
}

/// Result of resolving a TX reference. `Present("")` differs from missing;
/// count references expose 0 or 1 for these scalar TX variables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TxLookup<'a> {
    /// Key spelling from the reference.
    pub name: String,
    /// Resolved scalar value; an empty string is still present.
    pub value: TxValue<'a>,
    /// Scalar collection cardinality (0 when missing, otherwise 1).
    pub count: usize,
}

/// Presence-aware value from a TX lookup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TxValue<'a> {
    Missing,
    Present(&'a [u8]),
}

/// Failures in supported TX reference or action syntax.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StateError {
    /// A host-provided environment entry has an invalid name or value.
    InvalidEnvironmentEntry,
    /// The shared host environment lock was poisoned after a panic.
    EnvironmentPoisoned,
    InvalidName(String),
    InvalidMacro(String),
    /// A request variable failed while resolving a textual macro.
    VariableResolution {
        /// The macro reference being expanded.
        reference: String,
        /// The structured resolver failure.
        source: std::sync::Arc<crate::VariableResolutionError>,
    },
    MissingVariable(String),
    InvalidSetVar(String),
    PreviousExecutionFailed,
    ConnectionPhaseOutOfOrder,
    /// An expanded persistent collection key is not valid UTF-8.
    InvalidCollectionKey,
    Collection(crate::collections::CollectionError),
    /// The transaction process CPU clock failed during DURATION expansion.
    ProcessClock(nix::errno::Errno),
}

#[derive(Clone, Copy)]
pub(crate) struct AssignmentMacroContext<'a> {
    pub(crate) allow_rule_hyphen: bool,
    pub(crate) ordinary_rule: bool,
    pub(crate) rule_revision: Option<&'a [u8]>,
    pub(crate) rule_id: Option<crate::RuleId>,
    pub(crate) rule_severity: Option<&'a crate::Severity>,
    pub(crate) rule_message: Option<&'a [u8]>,
    pub(crate) rule_logdata: Option<&'a [u8]>,
    pub(crate) duration_start: Option<Result<f64, nix::errno::Errno>>,
}

impl std::fmt::Display for StateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidEnvironmentEntry => f.write_str("invalid host environment entry"),
            Self::EnvironmentPoisoned => f.write_str("host environment lock poisoned"),
            Self::InvalidName(name) => write!(f, "invalid TX variable name `{name}`"),
            Self::InvalidMacro(macro_text) => write!(f, "invalid macro `{macro_text}`"),
            Self::VariableResolution { reference, source } => {
                write!(
                    f,
                    "macro `{reference}` variable resolution failed: {source}"
                )
            }
            Self::MissingVariable(name) => write!(f, "missing TX variable `{name}`"),
            Self::InvalidSetVar(action) => write!(f, "invalid setvar action `{action}`"),
            Self::PreviousExecutionFailed => {
                f.write_str("request-header execution previously failed")
            }
            Self::ConnectionPhaseOutOfOrder => {
                f.write_str("connection phase must run before request headers")
            }
            Self::InvalidCollectionKey => {
                f.write_str("expanded IP collection key is not valid UTF-8")
            }
            Self::Collection(error) => write!(f, "persistent collection error: {error}"),
            Self::ProcessClock(error) => write!(f, "process CPU clock failed: {error}"),
        }
    }
}
impl std::error::Error for StateError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::ProcessClock(error) => Some(error),
            Self::Collection(error) => Some(error),
            Self::VariableResolution { source, .. } => Some(source.as_ref()),
            _ => None,
        }
    }
}

impl From<crate::collections::CollectionError> for StateError {
    fn from(error: crate::collections::CollectionError) -> Self {
        Self::Collection(error)
    }
}

impl TransactionState {
    /// Resolve a parsed TX key or count reference without conflating missing
    /// variables with assigned empty values.
    pub fn lookup<'a>(&'a self, reference: TxReference<'_>) -> Result<TxLookup<'a>, StateError> {
        let key = normalize_rule_name(reference.name)?;
        let value = match self.values.get(&key).map(Vec::as_slice) {
            Some(value) => TxValue::Present(value),
            None => TxValue::Missing,
        };
        let count = usize::from(matches!(value, TxValue::Present(_)));
        Ok(TxLookup {
            name: reference.name.to_owned(),
            value,
            count,
        })
    }
    /// Read a TX value by its case-insensitive name.
    pub fn get(&self, name: &str) -> Result<Option<&[u8]>, StateError> {
        let key = normalize_name(name)?;
        Ok(self.values.get(&key).map(Vec::as_slice))
    }

    /// Assign a value to a TX variable.
    pub fn set(&mut self, name: &str, value: impl Into<String>) -> Result<(), StateError> {
        let key = normalize_name(name)?;
        self.store_value(name, key, value.into().into_bytes());
        Ok(())
    }

    /// Assign arbitrary bytes to a TX variable without UTF-8 conversion.
    pub fn set_bytes(&mut self, name: &str, value: impl Into<Vec<u8>>) -> Result<(), StateError> {
        let key = normalize_name(name)?;
        self.store_value(name, key, value.into());
        Ok(())
    }

    /// Store an already resolved ordinary RHS without interpreting its data.
    pub(crate) fn set_resolved_rule_bytes(
        &mut self,
        name: &str,
        value: Vec<u8>,
    ) -> Result<(), StateError> {
        if name.eq_ignore_ascii_case("TX.") {
            return Ok(());
        }
        // Resolved names may contain arbitrary member bytes, but assignment
        // destinations are still TX-qualified at the call sites. Normalize
        // the namespace prefix without reapplying literal-name restrictions.
        let member = name
            .get(..3)
            .filter(|prefix| prefix.eq_ignore_ascii_case("TX."))
            .map_or(name, |_| &name[3..]);
        let key = normalize_resolved_rule_name(member)?;
        self.store_value(name, key, value);
        Ok(())
    }

    fn store_value(&mut self, name: &str, key: String, value: Vec<u8>) {
        if !self.values.contains_key(&key) {
            // Native MyHash folds every byte, including preserved display
            // labels. Hashing raw display bytes would split case-only collisions.
            let bucket = |name: &str| {
                name.bytes()
                    .map(|byte| usize::from(byte.to_ascii_lowercase()))
                    .sum::<usize>()
                    % 1031
            };
            let position = self
                .whole_tx_names
                .iter()
                .rposition(|name| bucket(name) == bucket(&key))
                .map_or(self.whole_tx_names.len(), |position| position + 1);
            // Lookup identity is folded, but the first insertion owns the
            // display label. Case-only updates change neither label nor order.
            let label = name
                .get(..3)
                .filter(|prefix| prefix.eq_ignore_ascii_case("TX."))
                .map_or(name, |_| &name[3..]);
            self.whole_tx_names.insert(position, label.to_owned());
        }
        self.values.insert(key, value);
    }

    // v3.0.17 TX reserves 1000 entries (1031 buckets in the reference
    // libstdc++). resolveMultiMatches reverses unordered-map iteration.
    // Distinct bucket groups therefore retain creation order; colliding names
    // stay together. Updates do not move names. This is not lexical sorting.
    // Rehash beyond the initial capacity is outside the measured scope.
    pub(crate) fn whole_tx_entries(&self) -> Vec<(&str, &[u8])> {
        self.whole_tx_names
            .iter()
            .filter_map(|name| {
                self.values
                    .get(&name.to_ascii_lowercase())
                    .map(|value| (name.as_str(), value.as_slice()))
            })
            .collect()
    }

    /// Read arbitrary bytes by case-insensitive name, borrowing stored memory.
    pub fn get_bytes(&self, name: &str) -> Result<Option<&[u8]>, StateError> {
        self.get(name)
    }

    /// Iterate distinct normalized TX keys and their byte values in stable order.
    pub(crate) fn entries(&self) -> impl Iterator<Item = (&str, &[u8])> {
        self.values
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_slice()))
    }

    /// Remove a TX variable, returning its former value if present.
    pub fn remove(&mut self, name: &str) -> Result<Option<Vec<u8>>, StateError> {
        let key = normalize_name(name)?;
        self.whole_tx_names
            .retain(|name| !name.eq_ignore_ascii_case(&key));
        Ok(self.values.remove(&key))
    }

    /// Expand literals and `%{TX.name}` references using this transaction.
    /// Unclosed or unsupported references are explicit errors.
    pub fn expand(&self, input: &str) -> Result<String, StateError> {
        let bytes = self.expand_bytes(input.as_bytes())?;
        String::from_utf8(bytes)
            .map_err(|_| StateError::InvalidMacro("expanded value is not UTF-8".to_owned()))
    }

    /// Expand `%{TX.name}` references in arbitrary bytes, preserving bytes exactly.
    pub fn expand_bytes(&self, input: &[u8]) -> Result<Vec<u8>, StateError> {
        self.expand_bytes_with_match(input, None)
    }

    /// Expand transaction references plus the current rule match context.
    pub fn expand_bytes_with_match(
        &self,
        input: &[u8],
        matched: Option<(&[u8], &[u8])>,
    ) -> Result<Vec<u8>, StateError> {
        self.expand_bytes_with_context(input, matched, None)
    }

    /// Expand supported macros using the current request and match context.
    pub fn expand_bytes_with_context(
        &self,
        input: &[u8],
        matched: Option<(&[u8], &[u8])>,
        request_method: Option<&[u8]>,
    ) -> Result<Vec<u8>, StateError> {
        self.expand_bytes_with_request(input, matched, request_method, None)
    }

    /// Expand an operator's dynamic string operand. ModSecurity treats an
    /// absent TX macro as an empty byte string in operator operands; the
    /// presence-aware state APIs and other macro contexts retain strict lookup.
    pub(crate) fn expand_operator_operand_with_request(
        &self,
        input: &[u8],
        request_method: Option<&[u8]>,
        request: &crate::Request<'_>,
        matched: Option<(&[u8], &[u8])>,
        missing_matched_is_empty: bool,
    ) -> Result<Vec<u8>, StateError> {
        self.expand_bytes_with_context_inner(
            input,
            matched,
            request_method,
            Some(request),
            (true, missing_matched_is_empty),
            None,
            None,
        )
    }

    /// Expand an ordinary rule message, where an absent TX reference projects
    /// as an empty value (as in ModSecurity's message formatter).
    pub(crate) fn expand_message_with_request(
        &self,
        input: &[u8],
        matched: Option<(&[u8], &[u8])>,
        request_method: Option<&[u8]>,
        request: &crate::Request<'_>,
    ) -> Result<Vec<u8>, StateError> {
        crate::retained_text::expand(input, |input| {
            self.expand_bytes_with_context_inner(
                input,
                matched,
                request_method,
                Some(request),
                (true, true),
                None,
                None,
            )
        })
    }

    /// Expand retained rule messages with the transaction's selected GLOBAL collection.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn expand_message_with_global(
        &self,
        input: &[u8],
        matched: Option<(&[u8], &[u8])>,
        request_method: Option<&[u8]>,
        request: &crate::Request<'_>,
        global: &crate::collections::GlobalBinding,
        scope: &str,
        resource: Option<(
            &crate::collections::CollectionStore,
            &crate::collections::ResourceCollection,
            Option<&str>,
            Option<&str>,
        )>,
    ) -> Result<Vec<u8>, StateError> {
        crate::retained_text::expand(input, |input| {
            let expanded_ip = if let Some((collections, _, key, _)) = resource {
                Self::expand_ip_collection_macros(input, collections, key)?
            } else {
                input.to_vec()
            };
            self.expand_bytes_with_context_inner(
                &expanded_ip,
                matched,
                request_method,
                Some(request),
                (true, true),
                Some((global, scope)),
                resource.map(|(collections, resources, _, key)| (collections, resources, key)),
            )
        })
    }

    fn expand_ip_collection_macros(
        input: &[u8],
        collections: &crate::collections::CollectionStore,
        ip_key: Option<&str>,
    ) -> Result<Vec<u8>, StateError> {
        let mut output = Vec::with_capacity(input.len());
        let mut rest = input;
        while let Some(start) = rest.windows(2).position(|pair| pair == b"%{") {
            output.extend_from_slice(&rest[..start]);
            let after = &rest[start + 2..];
            let end = after.iter().position(|byte| *byte == b'}').ok_or_else(|| {
                StateError::InvalidMacro(String::from_utf8_lossy(&rest[start..]).into_owned())
            })?;
            let selector = &after[..end];
            if let Some(member) = selector
                .get(..3)
                .filter(|prefix| {
                    prefix.eq_ignore_ascii_case(b"IP:") || prefix.eq_ignore_ascii_case(b"IP.")
                })
                .map(|_| &selector[3..])
            {
                if member.is_empty()
                    || !member
                        .iter()
                        .all(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
                {
                    return Err(StateError::InvalidMacro(
                        String::from_utf8_lossy(selector).into_owned(),
                    ));
                }
                let member = std::str::from_utf8(member)
                    .map_err(|_| StateError::InvalidMacro("non-UTF-8 IP member".to_owned()))?;
                let key = crate::collections::ip_storage_key(ip_key.unwrap_or(""), member);
                if let Some(value) = collections
                    .get(crate::collections::Collection::Ip, &key)
                    .map_err(StateError::from)?
                {
                    output.extend_from_slice(&value);
                }
            } else {
                output.extend_from_slice(&rest[start..start + end + 3]);
            }
            rest = &after[end + 1..];
        }
        output.extend_from_slice(rest);
        Ok(output)
    }

    /// Apply native v3.0.17's empty expansion for revision selectors in
    /// retained logdata before the ordinary transaction macro pass.
    pub(crate) fn expand_logdata_for_rule(
        &self,
        input: &[u8],
        matched: Option<(&[u8], &[u8])>,
        logdata_match: Option<(&[u8], &[u8])>,
        request_method: Option<&[u8]>,
        request: &crate::Request<'_>,
        context: (
            &crate::collections::GlobalBinding,
            &str,
            Option<&str>,
            &crate::collections::CollectionStore,
            &crate::collections::ResourceCollection,
            Option<&str>,
            Option<&str>,
        ),
    ) -> Result<Vec<u8>, StateError> {
        crate::retained_text::expand(input, |input| {
            self.expand_logdata_token_for_rule(
                input,
                matched,
                logdata_match,
                request_method,
                request,
                context,
            )
        })
    }

    fn expand_logdata_token_for_rule(
        &self,
        input: &[u8],
        matched: Option<(&[u8], &[u8])>,
        logdata_match: Option<(&[u8], &[u8])>,
        request_method: Option<&[u8]>,
        request: &crate::Request<'_>,
        context: (
            &crate::collections::GlobalBinding,
            &str,
            Option<&str>,
            &crate::collections::CollectionStore,
            &crate::collections::ResourceCollection,
            Option<&str>,
            Option<&str>,
        ),
    ) -> Result<Vec<u8>, StateError> {
        let (global, scope, _revision, collections, resources, ip_key, resource_key) = context;
        let mut staged = Vec::with_capacity(input.len());
        let mut rest = input;
        while let Some(start) = rest.windows(2).position(|w| w == b"%{") {
            staged.extend_from_slice(&rest[..start]);
            let after = &rest[start + 2..];
            let Some(end) = after.iter().position(|b| *b == b'}') else {
                staged.extend_from_slice(&rest[start..]);
                rest = &[];
                break;
            };
            let selector = &after[..end];
            if selector == b"RULE:msg" {
                // A retained logdata macro is expanded independently of the
                // event's message metadata; v3.0.17 yields an empty value for
                // RULE:msg in this context.
                rest = &after[end + 1..];
                continue;
            }
            let has_rule_member = selector.len() > b"RULE:".len()
                && (selector
                    .get(..b"RULE:".len())
                    .is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"RULE:"))
                    || selector
                        .get(..b"RULE.".len())
                        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"RULE.")));
            if selector.eq_ignore_ascii_case(b"RULE") || has_rule_member {
                // Unknown members within the recognized RULE family have
                // native's empty-value behavior. The family and delimiter are
                // case-insensitive in retained logdata. Do not relax unknown
                // families or empty selectors such as RULE: and RULE.
                rest = &after[end + 1..];
                continue;
            }
            // v3.0.17's dictionary selector consumes only through the first
            // closing brace. A nested-looking selector is therefore a
            // literal (missing) collection member, not recursive expansion;
            // the unmatched outer `}` remains ordinary logdata text.
            if selector.windows(2).any(|window| window == b"%{")
                && [
                    b"IP:".as_slice(),
                    b"IP.".as_slice(),
                    b"TX:".as_slice(),
                    b"TX.".as_slice(),
                ]
                .iter()
                .any(|prefix| {
                    selector
                        .get(..prefix.len())
                        .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
                })
            {
                rest = &after[end + 1..];
                continue;
            }
            if selector.eq_ignore_ascii_case(b"RULE:rev")
                || selector.eq_ignore_ascii_case(b"RULE.rev")
            {
                // Native's retained m_data is empty for these selectors even
                // when revision metadata is present. `revision` remains an
                // argument for API-call compatibility but is not projected.
            } else if let Some(member) = selector
                .get(..3)
                .filter(|prefix| {
                    prefix.eq_ignore_ascii_case(b"IP:") || prefix.eq_ignore_ascii_case(b"IP.")
                })
                .map(|_| &selector[3..])
            {
                if member.is_empty()
                    || !member
                        .iter()
                        .all(|b| b.is_ascii_alphanumeric() || *b == b'_')
                {
                    return Err(StateError::InvalidMacro(
                        String::from_utf8_lossy(selector).into_owned(),
                    ));
                }
                let member = std::str::from_utf8(member)
                    .map_err(|_| StateError::InvalidMacro("non-UTF-8 IP member".to_owned()))?;
                let key = crate::collections::ip_storage_key(ip_key.unwrap_or(""), member);
                // The caller supplies one original runtime-string token. Its
                // collection value is data, not another expansion template.
                // In particular, stored `%{...}` bytes must survive readback.
                return Ok(collections
                    .get(crate::collections::Collection::Ip, &key)
                    .map_err(StateError::from)?
                    .unwrap_or_default());
            } else if let Some(member) = selector
                .get(..9)
                .filter(|prefix| {
                    prefix.eq_ignore_ascii_case(b"RESOURCE:")
                        || prefix.eq_ignore_ascii_case(b"RESOURCE.")
                })
                .map(|_| &selector[9..])
            {
                if member.is_empty()
                    || !member
                        .iter()
                        .all(|b| b.is_ascii_alphanumeric() || *b == b'_')
                {
                    return Err(StateError::InvalidMacro(
                        String::from_utf8_lossy(selector).into_owned(),
                    ));
                }
                let member = std::str::from_utf8(member).map_err(|_| {
                    StateError::InvalidMacro("non-UTF-8 RESOURCE member".to_owned())
                })?;
                let member = member.to_ascii_lowercase();
                let value = match resource_key {
                    Some("") => resources
                        .get_resource("", &member)
                        .map_err(StateError::from)?
                        .or(collections
                            .get_unbound_resource(&member)
                            .map_err(StateError::from)?),
                    Some(key) => resources
                        .get_resource(key, &member)
                        .map_err(StateError::from)?,
                    None => collections
                        .get_unbound_resource(&member)
                        .map_err(StateError::from)?,
                };
                // As with IP, preserve stored bytes instead of feeding them
                // back into the generic macro parser below.
                return Ok(value.unwrap_or_default());
            } else {
                staged.extend_from_slice(&rest[start..start + 2 + end + 1]);
            }
            rest = &after[end + 1..];
        }
        staged.extend_from_slice(rest);
        if logdata_match == matched {
            return self.expand_bytes_with_context_inner(
                &staged,
                matched,
                request_method,
                Some(request),
                (true, true),
                Some((global, scope)),
                Some((collections, resources, resource_key)),
            );
        }
        // Keep plural projections and other macros on their original context; only
        // singular MATCHED_VAR tokens use the retained-logdata context.
        let expand = |part: &[u8], context| {
            self.expand_bytes_with_context_inner(
                part,
                context,
                request_method,
                Some(request),
                (true, true),
                Some((global, scope)),
                Some((collections, resources, resource_key)),
            )
        };
        let mut output = Vec::with_capacity(staged.len());
        let mut rest = staged.as_slice();
        while let Some(start) = rest.windows(2).position(|w| w == b"%{") {
            let after = &rest[start + 2..];
            let Some(end) = after.iter().position(|b| *b == b'}') else {
                break;
            };
            let token_end = start + 2 + end + 1;
            let reference = &after[..end];
            if reference.eq_ignore_ascii_case(b"MATCHED_VAR")
                || reference.eq_ignore_ascii_case(b"MATCHED_VAR_NAME")
            {
                output.extend(expand(&rest[..start], logdata_match)?);
                output.extend(expand(&rest[start..token_end], matched)?);
                rest = &rest[token_end..];
            } else {
                // Preserve non-matched tokens for ordinary expansion.
                let next = rest[start + 2 + end + 1..]
                    .windows(2)
                    .position(|w| w == b"%{");
                if let Some(n) = next {
                    let cut = token_end + n;
                    output.extend(expand(&rest[..cut], logdata_match)?);
                    rest = &rest[cut..];
                } else {
                    break;
                }
            }
        }
        output.extend(expand(rest, logdata_match)?);
        Ok(output)
    }

    /// Expand macros using borrowed request fields in addition to transaction state.
    pub fn expand_bytes_with_request(
        &self,
        input: &[u8],
        matched: Option<(&[u8], &[u8])>,
        request_method: Option<&[u8]>,
        request: Option<&crate::Request<'_>>,
    ) -> Result<Vec<u8>, StateError> {
        self.expand_bytes_with_context_inner(
            input,
            matched,
            request_method,
            request,
            (false, false),
            None,
            None,
        )
    }

    /// Expand computed RESOURCE keys without reparsing expanded value bytes.
    /// Request-member macros use the same last-value projection as setvar RHS.
    pub(crate) fn expand_resource_key(
        &self,
        input: &[u8],
        request_method: Option<&[u8]>,
        request: Option<&crate::Request<'_>>,
    ) -> Result<Vec<u8>, StateError> {
        let mut output = Vec::with_capacity(input.len());
        let mut remaining = input;
        while let Some(start) = remaining.windows(2).position(|pair| pair == b"%{") {
            output.extend_from_slice(&remaining[..start]);
            let after = &remaining[start + 2..];
            let end = after.iter().position(|byte| *byte == b'}').ok_or_else(|| {
                StateError::InvalidMacro(String::from_utf8_lossy(&remaining[start..]).into_owned())
            })?;
            let reference = std::str::from_utf8(&after[..end])
                .map_err(|_| StateError::InvalidMacro("non-UTF-8 reference".to_owned()))?;
            let separator = reference
                .find([':', '.'])
                .ok_or_else(|| StateError::InvalidMacro(reference.to_owned()))?;
            let family = &reference[..separator];
            let member = &reference[separator + 1..];
            if member.is_empty() {
                return Err(StateError::InvalidMacro(reference.to_owned()));
            }
            if family.eq_ignore_ascii_case("TX") && reference.as_bytes()[separator] == b'.' {
                let key = normalize_rule_name(member)?;
                if let Some(value) = self.values.get(&key) {
                    output.extend_from_slice(value);
                }
            } else if family.eq_ignore_ascii_case("REQUEST_HEADERS") {
                let request =
                    request.ok_or_else(|| StateError::InvalidMacro(reference.to_owned()))?;
                let mut selector = b"REQUEST_HEADERS:".to_vec();
                selector.extend_from_slice(member.as_bytes());
                if let Some(value) = crate::RequestVariables::try_resolve(request, &selector)
                    .map_err(|source| StateError::VariableResolution {
                        reference: reference.to_owned(),
                        source: std::sync::Arc::new(source),
                    })?
                    .and_then(|values| values.into_iter().last())
                {
                    output.extend_from_slice(&value.bytes);
                }
            } else if ["ARGS", "ARGS_GET", "ARGS_POST", "REQUEST_COOKIES"]
                .iter()
                .any(|name| family.eq_ignore_ascii_case(name))
            {
                output.extend_from_slice(&self.expand_bytes_with_request(
                    &remaining[start..start + end + 3],
                    None,
                    request_method,
                    request,
                )?);
            } else {
                return Err(StateError::InvalidMacro(reference.to_owned()));
            }
            remaining = &after[end + 1..];
        }
        output.extend_from_slice(remaining);
        Ok(output)
    }

    /// Apply ordinary GLOBAL or unbound SESSION member operations.
    /// Returns false for another action family.
    pub(crate) fn apply_persistent_setvar(
        &self,
        expression: &[u8],
        matched: MatchedContext<'_>,
        request: &crate::Request<'_>,
        binding: &crate::collections::GlobalBinding,
        scope: &str,
    ) -> Result<bool, StateError> {
        let Some(mut tail) = expression
            .get(..7)
            .filter(|p| p.eq_ignore_ascii_case(b"setvar:"))
            .map(|_| &expression[7..])
        else {
            return Ok(false);
        };
        let delete = tail.starts_with(b"!");
        if delete {
            tail = &tail[1..];
        }
        let Some((family, body)) = tail
            .iter()
            .position(|b| matches!(b, b'.' | b':'))
            .map(|i| (&tail[..i], &tail[i + 1..]))
        else {
            return Ok(false);
        };
        let session = family.eq_ignore_ascii_case(b"SESSION");
        if !session && !family.eq_ignore_ascii_case(b"GLOBAL") {
            return Ok(false);
        }
        let separator = body.iter().position(|b| *b == b'=');
        let raw_name = separator.map_or(body, |i| &body[..i]);
        let expanded_name = self.expand_global_setvar_value(
            raw_name,
            matched,
            Some(request.method()),
            Some(request),
            binding,
            scope,
        )?;
        let name = std::str::from_utf8(&expanded_name)
            .map_err(|_| {
                StateError::InvalidName(String::from_utf8_lossy(&expanded_name).into_owned())
            })?
            .to_ascii_lowercase();
        if name.is_empty() {
            return Err(StateError::InvalidSetVar(
                String::from_utf8_lossy(expression).into_owned(),
            ));
        }
        if delete {
            if session {
                binding.delete_session(&name)?;
            } else {
                binding.delete_for(scope, &name)?;
            }
            return Ok(true);
        }
        let rhs = separator.map_or(b"1".as_slice(), |i| &body[i + 1..]);
        let (operation, operand) = match rhs.first() {
            Some(b'+') => (Some(true), &rhs[1..]),
            Some(b'-') => (Some(false), &rhs[1..]),
            _ => (None, rhs),
        };
        let mut value = self.expand_global_setvar_value(
            operand,
            matched,
            Some(request.method()),
            Some(request),
            binding,
            scope,
        )?;
        if let Some(add) = operation {
            let current = if session {
                binding.get_session(&name)?
            } else {
                binding.get_for(scope, &name)?
            };
            // Native stoi accepts decimal prefixes and maps invalid/out-of-range
            // input to zero. Avoid its signed-overflow path with a typed error.
            let integer = |v: &[u8]| {
                parse_integer_prefix(v)
                    .and_then(|n| i32::try_from(n).ok())
                    .unwrap_or(0)
            };
            let current = current.as_deref().map_or(0, integer);
            let operand = integer(&value);
            let updated = if add {
                current.checked_add(operand)
            } else {
                current.checked_sub(operand)
            }
            .ok_or(StateError::Collection(
                crate::collections::CollectionError::NumericOverflow,
            ))?;
            value = updated.to_string().into_bytes();
        }
        if session {
            binding.set_session(&name, value)?;
        } else {
            binding.set_for(scope, name, value)?;
        }
        Ok(true)
    }

    /// Expand a GLOBAL assignment value against the rule's selected GLOBAL
    /// namespace, without changing the stored value or transaction state.
    pub(crate) fn expand_global_setvar_value(
        &self,
        input: &[u8],
        matched: Option<(&[u8], &[u8])>,
        request_method: Option<&[u8]>,
        request: Option<&crate::Request<'_>>,
        global: &crate::collections::GlobalBinding,
        scope: &str,
    ) -> Result<Vec<u8>, StateError> {
        self.expand_bytes_with_context_inner(
            input,
            matched,
            request_method,
            request,
            (true, true),
            Some((global, scope)),
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn expand_bytes_with_context_inner(
        &self,
        input: &[u8],
        matched: Option<(&[u8], &[u8])>,
        request_method: Option<&[u8]>,
        request: Option<&crate::Request<'_>>,
        missing_empty: (bool, bool),
        global: Option<(&crate::collections::GlobalBinding, &str)>,
        resource: Option<(
            &crate::collections::CollectionStore,
            &crate::collections::ResourceCollection,
            Option<&str>,
        )>,
    ) -> Result<Vec<u8>, StateError> {
        self.expand_bytes_with_context_inner_and_plural_fallback(
            input,
            (matched, matched),
            request_method,
            request,
            missing_empty,
            global,
            resource,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn expand_bytes_with_context_inner_and_plural_fallback(
        &self,
        input: &[u8],
        matched_contexts: (MatchedContext<'_>, MatchedContext<'_>),
        request_method: Option<&[u8]>,
        request: Option<&crate::Request<'_>>,
        missing_empty: (bool, bool),
        global: Option<(&crate::collections::GlobalBinding, &str)>,
        resource: Option<(
            &crate::collections::CollectionStore,
            &crate::collections::ResourceCollection,
            Option<&str>,
        )>,
    ) -> Result<Vec<u8>, StateError> {
        let (matched, plural_fallback) = matched_contexts;
        let (missing_tx_is_empty, missing_matched_is_empty) = missing_empty;
        let mut output = Vec::with_capacity(input.len());
        let mut remaining = input;
        while let Some(start) = remaining.windows(2).position(|w| w == b"%{") {
            output.extend_from_slice(&remaining[..start]);
            let after = &remaining[start + 2..];
            let Some(end) = after.iter().position(|b| *b == b'}') else {
                return Err(StateError::InvalidMacro(
                    String::from_utf8_lossy(&remaining[start..]).into_owned(),
                ));
            };
            let reference = std::str::from_utf8(&after[..end])
                .map_err(|_| StateError::InvalidMacro("non-UTF-8 reference".to_owned()))?;
            if reference
                .get(..4)
                .is_some_and(|p| p.eq_ignore_ascii_case("GEO.") || p.eq_ignore_ascii_case("GEO:"))
            {
                if let Some(value) = self.geo_values.get(&reference[4..].to_ascii_uppercase()) {
                    output.extend_from_slice(value);
                }
                remaining = &after[end + 1..];
                continue;
            }
            // Retained messages have no current-rule dictionary context.
            // These ordinary metadata references therefore interpolate empty,
            // even though the declaration and setvar readback remain populated.
            if missing_empty == (true, true)
                && rule_metadata_member(reference.as_bytes()).is_some_and(|member| {
                    [
                        b"id".as_slice(),
                        b"rev",
                        b"severity",
                        b"accuracy",
                        b"maturity",
                        b"ver",
                        b"version",
                    ]
                    .iter()
                    .any(|name| member.eq_ignore_ascii_case(name))
                })
            {
                remaining = &after[end + 1..];
                continue;
            }
            if reference.eq_ignore_ascii_case("MATCHED_VAR")
                || reference.eq_ignore_ascii_case("MATCHED_VARS")
            {
                let plural = reference.eq_ignore_ascii_case("MATCHED_VARS");
                let projected = plural
                    .then_some(self.plural_matched.as_ref())
                    .flatten()
                    .map(|(value, name)| (value.as_slice(), name.as_slice()));
                let Some((value, name)) =
                    projected.or(if plural { plural_fallback } else { matched })
                else {
                    if !missing_matched_is_empty {
                        return Err(StateError::MissingVariable(reference.to_owned()));
                    }
                    remaining = &after[end + 1..];
                    continue;
                };
                output.extend_from_slice(value);
                // v3.0.17's textual matched-variable projection formats this
                // aggregate numeric scalar as a floating-point value. Keep
                // the underlying byte-valued variable (and numeric operators)
                // unchanged; this applies only at the macro boundary.
                if name.eq_ignore_ascii_case(b"ARGS_COMBINED_SIZE")
                    && !value.is_empty()
                    && value.iter().all(u8::is_ascii_digit)
                {
                    output.extend_from_slice(b".000000");
                }
                remaining = &after[end + 1..];
                continue;
            }
            // MATCHED_VARS_NAMES is the textual name projection of the
            // current match, just as MATCHED_VAR_NAME is. In retained
            // message metadata v3.0.17 emits the selected matched name (not
            // a joined list of every candidate name).
            if reference.eq_ignore_ascii_case("MATCHED_VARS_NAMES") {
                if let Some((_, name)) = &self.plural_matched {
                    output.extend_from_slice(name);
                    remaining = &after[end + 1..];
                    continue;
                }
                let Some((_, value)) = plural_fallback else {
                    if !missing_matched_is_empty {
                        return Err(StateError::MissingVariable(reference.to_owned()));
                    }
                    remaining = &after[end + 1..];
                    continue;
                };
                output.extend_from_slice(value);
                remaining = &after[end + 1..];
                continue;
            }
            if reference.eq_ignore_ascii_case("MATCHED_VAR_NAME") {
                let Some((_, value)) = matched else {
                    if !missing_matched_is_empty {
                        return Err(StateError::MissingVariable(reference.to_owned()));
                    }
                    remaining = &after[end + 1..];
                    continue;
                };
                output.extend_from_slice(value);
                remaining = &after[end + 1..];
                continue;
            }
            if reference.eq_ignore_ascii_case("REQUEST_METHOD") {
                output.extend_from_slice(
                    request_method.ok_or_else(|| StateError::InvalidMacro(reference.to_owned()))?,
                );
                remaining = &after[end + 1..];
                continue;
            }
            // Ordinary argument collections project their first member when bare,
            // and their last selected member when keyed. Resolve against the
            // current phase snapshot so multipart and urlencoded fields share
            // the same byte-preserving argument projection.
            let separator = reference
                .as_bytes()
                .iter()
                .position(|b| matches!(b, b':' | b'.'));
            let family = separator.map_or(reference, |index| &reference[..index]);
            if family.eq_ignore_ascii_case("TX")
                && separator.is_some_and(|index| reference.as_bytes()[index] == b':')
                && reference
                    .get(separator.unwrap_or_default() + 1..)
                    .is_some_and(|member| member.starts_with('/') && member.ends_with('/'))
            {
                let index = separator.unwrap_or_default();
                let member = &reference[index + 1..];
                let pattern = &member[1..member.len() - 1];
                let regex = pcre2::bytes::RegexBuilder::new()
                    .caseless(true)
                    .build(pattern)
                    .map_err(|_| StateError::InvalidMacro(reference.to_owned()))?;
                for (key, value) in &self.values {
                    // Expansion is fallible: PCRE2 execution failures (for
                    // example a match/depth limit) must not silently erase a
                    // TX member by treating the failure as a nonmatch.
                    if regex
                        .is_match(key.as_bytes())
                        .map_err(|_| StateError::InvalidMacro(reference.to_owned()))?
                    {
                        output.extend_from_slice(value);
                    }
                }
                remaining = &after[end + 1..];
                continue;
            }
            if [
                "ARGS",
                "ARGS_GET",
                "ARGS_POST",
                "ARGS_NAMES",
                "ARGS_GET_NAMES",
                "ARGS_POST_NAMES",
                "MULTIPART_NAME",
            ]
            .iter()
            .any(|name| family.eq_ignore_ascii_case(name))
            {
                let mut selector = reference.as_bytes().to_vec();
                if let Some(index) = separator {
                    if index + 1 == selector.len() {
                        return Err(StateError::InvalidMacro(reference.to_owned()));
                    }
                    selector[index] = b':';
                }
                if let Some(request) = request
                    && let Some(values) = crate::RequestVariables::try_resolve(request, &selector)
                        .map_err(|source| StateError::VariableResolution {
                        reference: reference.to_owned(),
                        source: std::sync::Arc::new(source),
                    })?
                    && let Some(value) = if separator.is_some() {
                        values.last()
                    } else {
                        values.first()
                    }
                {
                    output.extend_from_slice(&value.bytes);
                }
                remaining = &after[end + 1..];
                continue;
            }
            // Native v3 projects a bare header-name collection macro as the
            // first header name, just like its other collection text macros.
            // This is deliberately separate from selector evaluation/counts.
            if reference.eq_ignore_ascii_case("REQUEST_HEADERS_NAMES")
                || reference.eq_ignore_ascii_case("RESPONSE_HEADERS_NAMES")
            {
                if let Some(request) = request
                    && let Some(value) =
                        crate::RequestVariables::resolve(request, reference.as_bytes())
                            .and_then(|values| values.into_iter().next())
                {
                    output.extend_from_slice(value.bytes.as_ref());
                }
                remaining = &after[end + 1..];
                continue;
            }
            if reference.eq_ignore_ascii_case("MSC_PCRE_ERROR")
                || reference.eq_ignore_ascii_case("MSC_PCRE_LIMITS_EXCEEDED")
            {
                let value = if reference.eq_ignore_ascii_case("MSC_PCRE_ERROR") {
                    self.pcre_error()
                } else {
                    self.pcre_limits_exceeded()
                };
                output.extend_from_slice(if value { b"1" } else { b"0" });
                remaining = &after[end + 1..];
                continue;
            }
            if reference.eq_ignore_ascii_case("WEBAPPID") {
                let value = self
                    .web_app_id
                    .as_deref()
                    .ok_or_else(|| StateError::MissingVariable(reference.to_owned()))?;
                output.extend_from_slice(value);
                remaining = &after[end + 1..];
                continue;
            }
            if reference.eq_ignore_ascii_case("USERID") {
                if let Some(value) = self.user_id.as_deref() {
                    output.extend_from_slice(value);
                }
                remaining = &after[end + 1..];
                continue;
            }
            if reference.eq_ignore_ascii_case("SESSIONID") {
                if let Some(value) = self.session_id.as_deref() {
                    output.extend_from_slice(value);
                }
                remaining = &after[end + 1..];
                continue;
            }
            if reference.eq_ignore_ascii_case("HIGHEST_SEVERITY") {
                output.extend_from_slice(self.highest_severity.to_string().as_bytes());
                remaining = &after[end + 1..];
                continue;
            }
            if reference.eq_ignore_ascii_case("URLENCODED_ERROR") {
                output.extend_from_slice(if self.urlencoded_error { b"1" } else { b"0" });
                remaining = &after[end + 1..];
                continue;
            }
            if reference.eq_ignore_ascii_case("INBOUND_DATA_ERROR") {
                // Native v3 exposes the macro as empty before body inspection,
                // then as the literal numeric marker `0` or `1`.
                match self.inbound_data_error {
                    None => {}
                    Some(false) => output.extend_from_slice(b"0"),
                    Some(true) => output.extend_from_slice(b"1"),
                }
                remaining = &after[end + 1..];
                continue;
            }
            if reference.eq_ignore_ascii_case("REQBODY_PROCESSOR_ERROR") {
                // Setvar expansion must use the same transaction-local outcome
                // as direct resolution, not the request-only default context.
                // Unset is distinct from a processor that explicitly succeeded.
                match self.request_body_processor_error {
                    None => {}
                    Some(false) => output.extend_from_slice(b"0"),
                    Some(true) => output.extend_from_slice(b"1"),
                }
                remaining = &after[end + 1..];
                continue;
            }
            if reference.eq_ignore_ascii_case("REQBODY_ERROR") {
                // Retained macros preserve the direct scalar's unset state:
                // forms can remain present-empty after body inspection, while
                // explicit processor or policy outcomes are numeric.
                match self.request_body_error {
                    None => {}
                    Some(false) => output.extend_from_slice(b"0"),
                    Some(true) => output.extend_from_slice(b"1"),
                }
                remaining = &after[end + 1..];
                continue;
            }
            if let Some(name) = reference
                .get(..8)
                .filter(|p| {
                    p.eq_ignore_ascii_case("SESSION.") || p.eq_ignore_ascii_case("SESSION:")
                })
                .map(|_| &reference[8..])
            {
                let (binding, _) =
                    global.ok_or_else(|| StateError::InvalidMacro(reference.to_owned()))?;
                if let Some(value) = binding.get_session(&name.to_ascii_lowercase())? {
                    output.extend_from_slice(&value);
                }
                remaining = &after[end + 1..];
                continue;
            }
            if let Some(name) = reference
                .get(..7)
                .filter(|prefix| prefix.eq_ignore_ascii_case("GLOBAL."))
                .map(|_| &reference[7..])
            {
                if name.is_empty()
                    || !name
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
                {
                    return Err(StateError::InvalidMacro(reference.to_owned()));
                }
                let (binding, scope) =
                    global.ok_or_else(|| StateError::InvalidMacro(reference.to_owned()))?;
                if let Some(value) = binding
                    .get_for(scope, &name.to_ascii_lowercase())
                    .map_err(StateError::from)?
                {
                    output.extend_from_slice(&value);
                }
                remaining = &after[end + 1..];
                continue;
            }
            if let Some(member) = reference
                .get(..9)
                .filter(|prefix| {
                    prefix.eq_ignore_ascii_case("RESOURCE:")
                        || prefix.eq_ignore_ascii_case("RESOURCE.")
                })
                .map(|_| &reference[9..])
            {
                if member.is_empty()
                    || !member
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
                {
                    return Err(StateError::InvalidMacro(reference.to_owned()));
                }
                let (collections, resources, key) =
                    resource.ok_or_else(|| StateError::InvalidMacro(reference.to_owned()))?;
                let member = member.to_ascii_lowercase();
                let value = match key {
                    Some("") => resources
                        .get_resource("", &member)
                        .map_err(StateError::from)?
                        .or(collections
                            .get_unbound_resource(&member)
                            .map_err(StateError::from)?),
                    Some(key) => resources
                        .get_resource(key, &member)
                        .map_err(StateError::from)?,
                    None => collections
                        .get_unbound_resource(&member)
                        .map_err(StateError::from)?,
                };
                if let Some(value) = value {
                    output.extend_from_slice(&value);
                }
                remaining = &after[end + 1..];
                continue;
            }
            if reference.eq_ignore_ascii_case("UNIQUE_ID") {
                let value = request
                    .and_then(crate::Request::effective_unique_id)
                    .ok_or_else(|| StateError::MissingVariable(reference.to_owned()))?;
                output.extend_from_slice(value);
                remaining = &after[end + 1..];
                continue;
            }
            // ENV is resolved only from the request's explicit host snapshot;
            // the engine never consults the process environment. Both native
            // macro spellings (`ENV.NAME` and `ENV:NAME`) are accepted here.
            if let Some((_, member)) = reference
                .split_once([':', '.'])
                .filter(|(family, member)| family.eq_ignore_ascii_case("ENV") && !member.is_empty())
            {
                let updated = self.environment_updates.iter().find(|(name, _)| {
                    crate::variables::environment_names_match(name, member.as_bytes())
                });
                let value = updated.map(|(_, value)| value.as_slice()).or_else(|| {
                    request
                        .and_then(|request| {
                            request.environment().iter().find(|(name, _)| {
                                crate::variables::environment_names_match(name, member.as_bytes())
                            })
                        })
                        .map(|(_, value)| *value)
                });
                if let Some(value) = value {
                    output.extend_from_slice(value);
                }
                remaining = &after[end + 1..];
                continue;
            }
            // Retained metadata may interpolate a concrete response-header
            // member. Values are copied as bytes; no UTF-8 conversion occurs
            // until the public, string-valued RuleMessage projection.
            if let Some((family, member)) = reference.split_once(':')
                && (family.eq_ignore_ascii_case("REQUEST_HEADERS")
                    || family.eq_ignore_ascii_case("RESPONSE_HEADERS")
                    || family.eq_ignore_ascii_case("REQUEST_HEADERS_NAMES")
                    || family.eq_ignore_ascii_case("RESPONSE_HEADERS_NAMES"))
            {
                if member.is_empty() {
                    return Err(StateError::InvalidMacro(reference.to_owned()));
                }
                let header = request.and_then(|request| {
                    if family.eq_ignore_ascii_case("REQUEST_HEADERS_NAMES")
                        || family.eq_ignore_ascii_case("REQUEST_HEADERS")
                    {
                        request
                            .headers()
                            .iter()
                            .rev()
                            .find(|header| header.name.eq_ignore_ascii_case(member.as_bytes()))
                    } else {
                        request.response_headers().and_then(|headers| {
                            headers
                                .iter()
                                .rev()
                                .find(|header| header.name.eq_ignore_ascii_case(member.as_bytes()))
                        })
                    }
                });
                if let Some(header) = header {
                    if family.eq_ignore_ascii_case("REQUEST_HEADERS")
                        || family.eq_ignore_ascii_case("RESPONSE_HEADERS")
                    {
                        output.extend_from_slice(header.value);
                    } else {
                        output.extend_from_slice(header.name);
                    }
                }
                remaining = &after[end + 1..];
                continue;
            }
            // Native message/logdata interpolation expands an unavailable
            // response content length to empty; ordinary rule-target lookup
            // retains its unavailable (no values) semantics.
            if reference.eq_ignore_ascii_case("RESPONSE_CONTENT_LENGTH") {
                if let Some(length) = request
                    .and_then(crate::Request::response_body_for_content_length)
                    .map(|body| body.len())
                {
                    output.extend_from_slice(length.to_string().as_bytes());
                }
                remaining = &after[end + 1..];
                continue;
            }
            // In message/logdata interpolation, an unavailable response-body
            // view is an empty value. This is distinct from rule-target
            // resolution, where an unavailable body has no values to match.
            if reference.eq_ignore_ascii_case("RESPONSE_BODY") {
                if let Some(body) = request.and_then(crate::Request::response_body) {
                    output.extend_from_slice(body);
                }
                remaining = &after[end + 1..];
                continue;
            }
            // Response metadata is transaction-owned. The evaluator applies
            // selector-specific phase visibility before resolving targets.
            if reference.eq_ignore_ascii_case("RESPONSE_STATUS")
                || reference.eq_ignore_ascii_case("STATUS")
                || reference.eq_ignore_ascii_case("STATUS_LINE")
                || reference.eq_ignore_ascii_case("RESPONSE_PROTOCOL")
                || reference.eq_ignore_ascii_case("RESPONSE_CONTENT_TYPE")
            {
                let Some(request) = request else {
                    return Err(StateError::MissingVariable(reference.to_owned()));
                };
                if reference.eq_ignore_ascii_case("RESPONSE_PROTOCOL") {
                    if let Some(protocol) = request.response_protocol() {
                        output.extend_from_slice(protocol);
                    }
                } else if reference.eq_ignore_ascii_case("RESPONSE_CONTENT_TYPE") {
                    if let Some(token) = request.response_content_type() {
                        output.extend_from_slice(token);
                    }
                } else if let Some(status) = request.response_status() {
                    output.extend_from_slice(status.to_string().as_bytes());
                }
                remaining = &after[end + 1..];
                continue;
            }
            if reference.eq_ignore_ascii_case("REQUEST_LINE")
                || reference.eq_ignore_ascii_case("REQUEST_URI")
                || reference.eq_ignore_ascii_case("REQUEST_URI_RAW")
                || reference.eq_ignore_ascii_case("QUERY_STRING")
                || reference.eq_ignore_ascii_case("REQUEST_PROTOCOL")
                || reference.eq_ignore_ascii_case("REQUEST_FILENAME")
                || reference.eq_ignore_ascii_case("REQUEST_BASENAME")
            {
                let Some(request) = request else {
                    return Err(StateError::MissingVariable(reference.to_owned()));
                };
                if reference.eq_ignore_ascii_case("REQUEST_LINE") {
                    if let Some(line) = request.request_line() {
                        output.extend_from_slice(line);
                    } else if let Some(version) = request.protocol() {
                        output.extend_from_slice(request.method());
                        output.push(b' ');
                        output.extend_from_slice(request.uri());
                        output.extend_from_slice(b" HTTP/");
                        output.extend_from_slice(version.strip_prefix(b"HTTP/").unwrap_or(version));
                    } else {
                        return Err(StateError::MissingVariable(reference.to_owned()));
                    }
                } else if reference.eq_ignore_ascii_case("REQUEST_URI") {
                    output.extend_from_slice(&crate::variables::decode_uri(request.uri_semantic()));
                } else if reference.eq_ignore_ascii_case("REQUEST_URI_RAW") {
                    output.extend_from_slice(request.uri());
                } else if reference.eq_ignore_ascii_case("QUERY_STRING") {
                    // A request without a '?' has an empty query string in
                    // ModSecurity, distinct from a request that is unavailable.
                    if let Some(value) = request.uri_query() {
                        output.extend_from_slice(value);
                    }
                } else if reference.eq_ignore_ascii_case("REQUEST_FILENAME") {
                    if let Some(value) =
                        crate::variables::RequestVariables::resolve(request, b"REQUEST_FILENAME")
                            .and_then(|values| values.into_iter().next())
                    {
                        output.extend_from_slice(&value.bytes);
                    }
                } else if reference.eq_ignore_ascii_case("REQUEST_BASENAME") {
                    if let Some(value) =
                        crate::variables::RequestVariables::resolve(request, b"REQUEST_BASENAME")
                            .and_then(|values| values.into_iter().next())
                    {
                        output.extend_from_slice(&value.bytes);
                    }
                } else {
                    let Some(version) = request.protocol() else {
                        return Err(StateError::MissingVariable(reference.to_owned()));
                    };
                    // Match REQUEST_PROTOCOL's host convenience normalization: callers
                    // may provide either a numeric version or an already-prefixed label.
                    output.extend_from_slice(b"HTTP/");
                    output.extend_from_slice(version.strip_prefix(b"HTTP/").unwrap_or(version));
                }
                remaining = &after[end + 1..];
                continue;
            }
            if reference.eq_ignore_ascii_case("REMOTE_ADDR")
                || reference.eq_ignore_ascii_case("REMOTE_HOST")
            {
                let value = request
                    .and_then(crate::Request::remote_addr)
                    .ok_or_else(|| StateError::MissingVariable(reference.to_owned()))?;
                output.extend_from_slice(value);
                remaining = &after[end + 1..];
                continue;
            }
            if [
                "TIME_EPOCH",
                "TIME",
                "TIME_HOUR",
                "TIME_MIN",
                "TIME_SEC",
                "TIME_YEAR",
                "TIME_MON",
                "TIME_DAY",
                "TIME_WDAY",
            ]
            .iter()
            .any(|name| reference.eq_ignore_ascii_case(name))
            {
                let Some(request) = request else {
                    return Err(StateError::MissingVariable(reference.to_owned()));
                };
                let values = crate::RequestVariables::try_resolve(request, reference.as_bytes())
                    .map_err(|source| StateError::VariableResolution {
                        reference: reference.to_owned(),
                        source: std::sync::Arc::new(source),
                    })?
                    .ok_or_else(|| StateError::MissingVariable(reference.to_owned()))?;
                let value = values
                    .first()
                    .ok_or_else(|| StateError::MissingVariable(reference.to_owned()))?;
                output.extend_from_slice(&value.bytes);
                remaining = &after[end + 1..];
                continue;
            }
            if reference.eq_ignore_ascii_case("SERVER_NAME") {
                let value = request
                    .and_then(crate::Request::server_name)
                    .ok_or_else(|| StateError::MissingVariable(reference.to_owned()))?;
                output.extend_from_slice(value);
                remaining = &after[end + 1..];
                continue;
            }
            let reference_bytes = reference.as_bytes();
            // Ordinary FILES metadata macros share rule-target lookup. Missing
            // members expand to empty bytes, including before body processing.
            let file_selector = match reference_bytes
                .iter()
                .position(|byte| *byte == b':' || *byte == b'.')
            {
                Some(separator)
                    if [b"FILES".as_slice(), b"FILES_SIZES".as_slice()]
                        .iter()
                        .any(|name| reference_bytes[..separator].eq_ignore_ascii_case(name)) =>
                {
                    if separator + 1 == reference_bytes.len() {
                        return Err(StateError::InvalidMacro(reference.to_owned()));
                    }
                    let mut selector = reference_bytes.to_vec();
                    selector[separator] = b':';
                    Some(selector)
                }
                None if ["FILES", "FILES_NAMES", "FILES_SIZES"]
                    .iter()
                    .any(|name| reference.eq_ignore_ascii_case(name)) =>
                {
                    Some(reference_bytes.to_vec())
                }
                _ => None,
            };
            if let Some(selector) = file_selector {
                let request =
                    request.ok_or_else(|| StateError::MissingVariable(reference.to_owned()))?;
                let values = crate::RequestVariables::try_resolve(request, &selector)
                    .map_err(|source| StateError::VariableResolution {
                        reference: reference.to_owned(),
                        source: std::sync::Arc::new(source),
                    })?
                    .ok_or_else(|| StateError::MissingVariable(reference.to_owned()))?;
                // A singular size macro uses native resolveFirst: newest
                // equal-name occurrence for a key, selected dictionary order
                // for a bare collection. Rule targets still visit all values.
                let size_keyed = selector
                    .split(|byte| *byte == b':')
                    .next()
                    .is_some_and(|family| family.eq_ignore_ascii_case(b"FILES_SIZES"))
                    && selector.contains(&b':');
                let value = if size_keyed {
                    values.last()
                } else if selector.eq_ignore_ascii_case(b"FILES_SIZES") {
                    let names: Vec<_> = values
                        .iter()
                        .map(|value| value.key.unwrap_or_default())
                        .collect();
                    crate::variables::collection_indices(&names)
                        .and_then(|indices| indices.first().copied())
                        .and_then(|index| values.get(index))
                } else {
                    values.first()
                };
                if let Some(value) = value {
                    output.extend_from_slice(&value.bytes);
                }
                remaining = &after[end + 1..];
                continue;
            }
            // Selected request-cookie values are projected through the same
            // byte-valued resolver used by rule targets. Native resolveFirst
            // chooses the newest equal-name occurrence for textual macros,
            // while rule targets still visit all values. Keep this narrowly
            // scoped: other keyed/macro expressions retain their established
            // handling and errors.
            if let Some(separator) = reference_bytes
                .iter()
                .position(|byte| *byte == b':' || *byte == b'.')
                && (reference_bytes[..separator].eq_ignore_ascii_case(b"REQUEST_COOKIES")
                    || reference_bytes[..separator].eq_ignore_ascii_case(b"MULTIPART_FILENAME"))
            {
                let key = &reference_bytes[separator + 1..];
                if key.is_empty() || request.is_none() {
                    return Err(StateError::InvalidMacro(reference.to_owned()));
                }
                let request =
                    request.ok_or_else(|| StateError::InvalidMacro(reference.to_owned()))?;
                let mut selector = reference_bytes[..separator].to_ascii_uppercase();
                selector.push(b':');
                selector.extend_from_slice(key);
                let values = crate::RequestVariables::try_resolve(request, &selector)
                    .map_err(|source| StateError::VariableResolution {
                        reference: reference.to_owned(),
                        source: std::sync::Arc::new(source),
                    })?
                    .ok_or_else(|| StateError::MissingVariable(reference.to_owned()))?;
                if let Some(value) = values.last() {
                    output.extend_from_slice(&value.bytes);
                }
                remaining = &after[end + 1..];
                continue;
            }
            // Scalar request variables (including aggregate argument sizes)
            // use the same resolver as ordinary rule targets. Preserve the
            // resolver's byte representation and surface resolver failures.
            if !reference_bytes.contains(&b':')
                && !reference_bytes.contains(&b'.')
                && let Some(request) = request
                && let Some(values) = crate::RequestVariables::try_resolve(request, reference_bytes)
                    .map_err(|source| StateError::VariableResolution {
                        reference: reference.to_owned(),
                        source: std::sync::Arc::new(source),
                    })?
                && values.len() == 1
            {
                // In v3.0.17's message/logdata scalar formatter, an empty
                // request body length expands to no text. This is deliberately
                // limited to textual macro expansion: numeric selectors still
                // resolve to the numeric value zero.
                if reference.eq_ignore_ascii_case("REQUEST_BODY_LENGTH")
                    && values[0].bytes.as_ref() == b"0"
                {
                    remaining = &after[end + 1..];
                    continue;
                }
                // Native v3.0.17 formats a present zero-sized argument
                // collection as 0.000000, but keeps an empty collection's
                // scalar macro expansion empty.
                if reference.eq_ignore_ascii_case("ARGS_COMBINED_SIZE") {
                    let query_has_assignment = request
                        .uri()
                        .iter()
                        .position(|byte| *byte == b'?')
                        .is_some_and(|index| request.uri()[index + 1..].contains(&b'='));
                    if values[0].bytes.as_ref() != b"0" || query_has_assignment {
                        output.extend_from_slice(&values[0].bytes);
                        output.extend_from_slice(b".000000");
                    }
                } else {
                    output.extend_from_slice(&values[0].bytes);
                }
                remaining = &after[end + 1..];
                continue;
            }
            let header = reference.as_bytes();
            if header
                .get(..15)
                .is_some_and(|p| p.eq_ignore_ascii_case(b"REQUEST_HEADERS"))
                && header.get(15).is_some_and(|b| *b == b'.' || *b == b':')
            {
                let header = std::str::from_utf8(&header[16..])
                    .map_err(|_| StateError::InvalidMacro(reference.to_owned()))?;
                if header.is_empty() {
                    return Err(StateError::InvalidMacro(reference.to_owned()));
                }
                let req =
                    request.ok_or_else(|| StateError::MissingVariable(reference.to_owned()))?;
                if let Some(value) = req
                    .headers()
                    .iter()
                    .rev()
                    .find(|field| field.name.eq_ignore_ascii_case(header.as_bytes()))
                {
                    output.extend_from_slice(value.value);
                }
                remaining = &after[end + 1..];
                continue;
            }
            let Some(name) = reference
                .get(..3)
                .filter(|prefix| {
                    prefix.eq_ignore_ascii_case("TX.") || prefix.eq_ignore_ascii_case("TX:")
                })
                .map(|_| &reference[3..])
            else {
                return Err(StateError::InvalidMacro(reference.to_owned()));
            };
            let key = normalize_rule_name(name)?;
            match self.values.get(&key).map(Vec::as_slice) {
                Some(value) => output.extend_from_slice(value),
                None if missing_tx_is_empty => {}
                None => return Err(StateError::MissingVariable(name.to_owned())),
            }
            remaining = &after[end + 1..];
        }
        output.extend_from_slice(remaining);
        Ok(output)
    }

    /// Apply the supported `setvar:TX.name=value` or `setvar:!TX.name` action.
    /// The right-hand side is expanded before assignment.
    pub fn apply_setvar(&mut self, action: &str) -> Result<(), StateError> {
        self.apply_setvar_bytes(action.as_bytes())
    }

    /// Apply a setvar action whose expression may contain arbitrary bytes.
    /// The action syntax and variable name remain ASCII; assigned values and
    /// macro expansions are byte-preserving.
    pub fn apply_setvar_bytes(&mut self, action: &[u8]) -> Result<(), StateError> {
        self.apply_setvar_bytes_with_match(action, None)
    }

    /// Apply setvar with matched bytes/name available to macro expansion.
    pub fn apply_setvar_bytes_with_match(
        &mut self,
        action: &[u8],
        matched: Option<(&[u8], &[u8])>,
    ) -> Result<(), StateError> {
        self.apply_setvar_bytes_with_context(action, matched, None)
    }

    /// Apply setvar using the current request method and match context.
    pub fn apply_setvar_bytes_with_context(
        &mut self,
        action: &[u8],
        matched: Option<(&[u8], &[u8])>,
        request_method: Option<&[u8]>,
    ) -> Result<(), StateError> {
        self.apply_setvar_bytes_with_request(action, matched, request_method, None)
    }

    /// Apply setvar with the borrowed request available to value macro expansion.
    pub fn apply_setvar_bytes_with_request(
        &mut self,
        action: &[u8],
        matched: Option<(&[u8], &[u8])>,
        request_method: Option<&[u8]>,
        request: Option<&crate::Request<'_>>,
    ) -> Result<(), StateError> {
        self.apply_setvar_bytes_impl(
            action,
            matched,
            request_method,
            request,
            AssignmentMacroContext {
                allow_rule_hyphen: false,
                ordinary_rule: false,
                rule_message: None,
                rule_logdata: None,
                rule_revision: None,
                rule_id: None,
                rule_severity: None,
                duration_start: None,
            },
        )
    }

    /// Apply an ordinary rule setvar with that rule's revision available to
    /// the assignment RHS. The metadata is deliberately call-scoped.
    pub(crate) fn apply_setvar_bytes_with_rule_revision(
        &mut self,
        action: &[u8],
        matched: Option<(&[u8], &[u8])>,
        request_method: Option<&[u8]>,
        request: Option<&crate::Request<'_>>,
        macro_context: AssignmentMacroContext<'_>,
    ) -> Result<(), StateError> {
        self.apply_setvar_bytes_impl(action, matched, request_method, request, macro_context)
    }

    fn apply_setvar_bytes_impl(
        &mut self,
        action: &[u8],
        matched: Option<(&[u8], &[u8])>,
        request_method: Option<&[u8]>,
        request: Option<&crate::Request<'_>>,
        macro_context: AssignmentMacroContext<'_>,
    ) -> Result<(), StateError> {
        let rule_revision = macro_context.rule_revision;
        let rule_id = macro_context.rule_id;
        let duration_start = macro_context.duration_start;
        let allow_rule_hyphen = macro_context.allow_rule_hyphen;
        let display_action = || String::from_utf8_lossy(action).into_owned();
        let Some(expression) = action
            .get(..7)
            .filter(|prefix| prefix.eq_ignore_ascii_case(b"setvar:"))
            .map(|_| &action[7..])
        else {
            return Err(StateError::InvalidSetVar(display_action()));
        };
        if let Some(name) = expression.strip_prefix(b"!") {
            let name =
                std::str::from_utf8(name).map_err(|_| StateError::InvalidName(display_action()))?;
            let key = normalize_assignment_name(name, allow_rule_hyphen)?;
            self.whole_tx_names
                .retain(|name| !name.eq_ignore_ascii_case(&key));
            self.values.remove(&key);
            return Ok(());
        }
        let separator = if allow_rule_hyphen
            && expression
                .get(..3)
                .is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"TX."))
        {
            let text = std::str::from_utf8(expression)
                .map_err(|_| StateError::InvalidSetVar(display_action()))?;
            crate::action_list::assignment_separator(text)
                .map_err(|_| StateError::InvalidSetVar(display_action()))?
        } else {
            expression.iter().position(|byte| *byte == b'=')
        };
        let raw_name = separator.map_or(expression, |index| &expression[..index]);
        // ModSecurity expands a TX macro in an ordinary TX assignment target
        // once, against the transaction state at this action's execution time.
        // Keep all non-macro targets on the historical validation path.
        let expanded_name;
        let is_ordinary_tx_destination = raw_name
            .get(..3)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"TX."));
        let name_bytes =
            if is_ordinary_tx_destination && raw_name.windows(2).any(|window| window == b"%{") {
                let template = std::str::from_utf8(raw_name)
                    .map_err(|_| StateError::InvalidName(display_action()))?;
                let template = if allow_rule_hyphen {
                    crate::action_list::assignment_destination_template(template)
                        .map_err(|_| StateError::InvalidSetVar(display_action()))?
                } else {
                    template.to_owned()
                };
                expanded_name = self.expand_bytes_with_rule_revision(
                    template.as_bytes(),
                    matched,
                    request_method,
                    request,
                    AssignmentMacroContext {
                        allow_rule_hyphen,
                        ordinary_rule: macro_context.ordinary_rule,
                        rule_message: macro_context.rule_message,
                        rule_logdata: macro_context.rule_logdata,
                        rule_revision,
                        rule_id,
                        rule_severity: macro_context.rule_severity,
                        duration_start: None,
                    },
                    true,
                )?;
                expanded_name.as_slice()
            } else {
                raw_name
            };
        let name = std::str::from_utf8(name_bytes)
            .map_err(|_| StateError::InvalidName(display_action()))?;
        let expanded_destination = allow_rule_hyphen
            && is_ordinary_tx_destination
            && raw_name.windows(2).any(|window| window == b"%{");
        let assignment_key = || {
            if expanded_destination {
                normalize_expanded_rule_name(name)
            } else {
                normalize_assignment_name(name, allow_rule_hyphen)
            }
        };
        let Some(separator) = separator else {
            if expanded_destination && name.eq_ignore_ascii_case("TX.") {
                return Ok(());
            }
            // A free-text destination without an operation is set-to-one,
            // including a destination containing escaped equals or macros.
            let key = assignment_key()?;
            self.store_value(name, key, b"1".to_vec());
            return Ok(());
        };
        let value = &expression[separator + 1..];
        let (operator, operand) = match value.first() {
            Some(b'+') => (Some(1_i64), &value[1..]),
            Some(b'-') => (Some(-1_i64), &value[1..]),
            _ => (None, value),
        };
        let expanded = self.expand_bytes_with_rule_revision(
            operand,
            matched,
            request_method,
            request,
            AssignmentMacroContext {
                allow_rule_hyphen,
                ordinary_rule: macro_context.ordinary_rule,
                rule_message: macro_context.rule_message,
                rule_logdata: macro_context.rule_logdata,
                rule_revision,
                rule_id,
                rule_severity: macro_context.rule_severity,
                duration_start,
            },
            // An unset TX macro in a setvar value is an empty interpolation
            // in ModSecurity's ordinary assignment semantics. This applies
            // to all destinations (including GLOBAL), not just TX targets;
            // the flag above remains specific to TX target-name expansion.
            true,
        )?;
        // Resolve the RHS even when an expanded name is empty, just as for
        // literal empty-member assignments; expansion failures must surface.
        if expanded_destination && name.eq_ignore_ascii_case("TX.") {
            return Ok(());
        }
        // The native rule evaluator accepts a literal empty TX member with a
        // plain assignment as a no-op after resolving the assignment value.
        // Keep this in rule-only context: public host APIs still reject empty
        // names, and relative assignments retain their existing validation.
        if allow_rule_hyphen && operator.is_none() && raw_name.eq_ignore_ascii_case(b"TX.") {
            return Ok(());
        }
        if let Some(sign) = operator {
            // ModSecurity's relative setvar operand uses C-style integer
            // prefix conversion: a numeric prefix is sufficient (unlike the
            // stored value, which uses the same decimal-prefix conversion).
            let amount = parse_integer_prefix(&expanded).unwrap_or(0);
            let key = assignment_key()?;
            let current_bytes = self.values.get(&key).map(Vec::as_slice);
            let current = match current_bytes {
                None => 0,
                Some(bytes) => match parse_integer_prefix(bytes) {
                    Some(value) => value,
                    None if is_integer_syntax(bytes) => {
                        return Err(StateError::InvalidSetVar(display_action()));
                    }
                    None => 0,
                },
            };
            let value = if sign == 1 {
                current.checked_add(amount)
            } else {
                current.checked_sub(amount)
            }
            .ok_or_else(|| StateError::InvalidSetVar(display_action()))?;
            self.store_value(name, key, value.to_string().into_bytes());
            Ok(())
        } else {
            let key = assignment_key()?;
            self.store_value(name, key, expanded);
            Ok(())
        }
    }

    /// Expand a persistent IP operand using native runtime-string boundaries
    /// and the effective metadata of the executing rule. Expanded bytes are
    /// data, never a new template (including the optional closing percent).
    pub(crate) fn expand_ip_assignment_value(
        &self,
        input: &[u8],
        matched: MatchedContext<'_>,
        request: &crate::Request<'_>,
        macro_context: AssignmentMacroContext<'_>,
    ) -> Result<Vec<u8>, StateError> {
        crate::retained_text::expand_assignment(input, |token| {
            self.expand_bytes_with_rule_revision(
                token,
                matched,
                Some(request.method()),
                Some(request),
                macro_context,
                false,
            )
        })
    }

    fn expand_bytes_with_rule_revision(
        &self,
        input: &[u8],
        matched: Option<(&[u8], &[u8])>,
        request_method: Option<&[u8]>,
        request: Option<&crate::Request<'_>>,
        macro_context: AssignmentMacroContext<'_>,
        missing_tx_is_empty: bool,
    ) -> Result<Vec<u8>, StateError> {
        // Expand each macro from the original RHS independently. In particular,
        // bytes supplied by the revision are data, not another macro template.
        let mut output = Vec::with_capacity(input.len());
        let mut rest = input;
        while let Some(start) = rest.windows(2).position(|w| w == b"%{") {
            output.extend_from_slice(&rest[..start]);
            let macro_bytes = &rest[start..];
            let after = &macro_bytes[2..];
            let Some(end) = after.iter().position(|b| *b == b'}') else {
                return Err(StateError::InvalidMacro(
                    String::from_utf8_lossy(macro_bytes).into_owned(),
                ));
            };
            let selector = &after[..end];
            let ordinary_member = macro_context
                .ordinary_rule
                .then(|| rule_metadata_member(selector))
                .flatten();
            if ordinary_member == Some(b"severity") {
                if let Some(severity) = macro_context.rule_severity {
                    let value = match severity {
                        crate::Severity::Emergency => 0,
                        crate::Severity::Alert => 1,
                        crate::Severity::Critical => 2,
                        crate::Severity::Error => 3,
                        crate::Severity::Warning => 4,
                        crate::Severity::Notice => 5,
                        crate::Severity::Info => 6,
                        crate::Severity::Debug => 7,
                        crate::Severity::Numeric(value) => *value,
                    };
                    output.extend_from_slice(value.to_string().as_bytes());
                }
            } else if ordinary_member == Some(b"id") || selector == b"RULE:id" {
                if let Some(id) = macro_context.rule_id {
                    output.extend_from_slice(id.to_string().as_bytes());
                }
            } else if selector.eq_ignore_ascii_case(b"RULE:id") {
                // Current-rule metadata selectors are case-sensitive.
            } else if ordinary_member == Some(b"rev")
                || selector == b"RULE:rev"
                || selector == b"RULE.rev"
                || selector == b"rule.rev"
            {
                output.extend_from_slice(macro_context.rule_revision.unwrap_or_default());
            } else if selector.eq_ignore_ascii_case(b"RULE:rev")
                || selector.eq_ignore_ascii_case(b"RULE.rev")
            {
                // The native macro names are case-sensitive: recognized spellings above
                // read the current rule, while case variants expand to empty.
            } else if selector == b"RULE:msg"
                || selector == b"RULE.msg"
                || selector == b"rule:msg"
                || selector == b"rule.msg"
                || is_rule_logdata_selector(selector)
                || selector == b"rule:logdata"
                || selector == b"rule.logdata"
            {
                let is_message = selector == b"RULE:msg"
                    || selector == b"RULE.msg"
                    || selector == b"rule:msg"
                    || selector == b"rule.msg";
                let template = if is_message {
                    macro_context.rule_message
                } else {
                    macro_context.rule_logdata
                };
                if let Some(template) = template {
                    let expanded = if is_message {
                        // A missing TX member in a declared rule message is an
                        // empty interpolation (message-format semantics), not
                        // a missing variable error from the assignment RHS.
                        self.expand_bytes_with_context_inner(
                            template,
                            matched,
                            request_method,
                            request,
                            (true, true),
                            None,
                            None,
                        )?
                    } else {
                        // Ordinary SecRule logdata metadata is interpolated using
                        // message semantics for both documented spellings. SecAction
                        // has no declaration-time RULE metadata in this context.
                        if macro_context.ordinary_rule
                            && (selector.ends_with(b".logdata") || selector.ends_with(b":logdata"))
                        {
                            self.expand_bytes_with_context_inner(
                                template,
                                matched,
                                request_method,
                                request,
                                (true, false),
                                None,
                                None,
                            )?
                        } else {
                            self.expand_bytes_with_request(
                                template,
                                matched,
                                request_method,
                                request,
                            )?
                        }
                    };
                    output.extend_from_slice(&expanded);
                }
            } else if selector.eq_ignore_ascii_case(b"RULE:msg")
                || selector.eq_ignore_ascii_case(b"RULE.msg")
                || selector.eq_ignore_ascii_case(b"RULE:logdata")
                || selector.eq_ignore_ascii_case(b"RULE.logdata")
            {
                // Current-rule metadata selectors are case-sensitive.
            } else if selector == b"RULE.MSG" || selector == b"RULE:MSG" {
                // RULE's family name is recognized, but member names remain
                // case-sensitive; native expands these known members as empty.
            } else if selector == b"rule.MSG" || selector == b"rule:MSG" {
                // The lowercase family spelling is also accepted only with
                // the lowercase member spelling above.
            } else if (selector
                .get(..5)
                .is_some_and(|family| family.eq_ignore_ascii_case(b"RULE:"))
                || selector
                    .get(..5)
                    .is_some_and(|family| family.eq_ignore_ascii_case(b"RULE.")))
                && selector.len() > b"RULE:".len()
            {
                // ModSecurity expands an unrecognized member of the RULE
                // family as an empty value. Keep this scoped to that family:
                // unknown macro families (and malformed references) remain
                // errors through the ordinary expansion path below.
            } else if selector == b"DURATION" {
                let macro_text =
                    String::from_utf8_lossy(&rest[start..start + 2 + end + 1]).into_owned();
                let start_time = macro_context
                    .duration_start
                    .ok_or(StateError::InvalidMacro(macro_text))?
                    .map_err(StateError::ProcessClock)?;
                let now = crate::process_clock::process_cpu_seconds()
                    .map_err(StateError::ProcessClock)?;
                output.extend_from_slice(format!("{:.6}", now - start_time).as_bytes());
            } else {
                let macro_end = start + 2 + end + 1;
                let macro_bytes = &rest[start..macro_end];
                let expanded = if missing_tx_is_empty {
                    self.expand_bytes_with_context_inner(
                        macro_bytes,
                        matched,
                        request_method,
                        request,
                        (true, missing_tx_is_empty),
                        None,
                        None,
                    )?
                } else {
                    self.expand_bytes_with_request(macro_bytes, matched, request_method, request)?
                };
                output.extend_from_slice(&expanded);
            }
            rest = &after[end + 1..];
        }
        output.extend_from_slice(rest);
        Ok(output)
    }
}

fn parse_integer_prefix(bytes: &[u8]) -> Option<i64> {
    let start = bytes.iter().position(|byte| !byte.is_ascii_whitespace())?;
    let rest = &bytes[start..];
    let sign_len = usize::from(matches!(rest.first(), Some(b'+') | Some(b'-')));
    let digits = rest.get(sign_len..)?;
    let digit_count = digits
        .iter()
        .take_while(|byte| byte.is_ascii_digit())
        .count();
    if digit_count == 0 {
        return None;
    }
    std::str::from_utf8(&rest[..sign_len + digit_count])
        .ok()?
        .parse()
        .ok()
}

fn is_integer_syntax(bytes: &[u8]) -> bool {
    let digits = bytes
        .strip_prefix(b"-")
        .or_else(|| bytes.strip_prefix(b"+"))
        .unwrap_or(bytes);
    !digits.is_empty() && digits.iter().all(u8::is_ascii_digit)
}

fn normalize_name(name: &str) -> Result<String, StateError> {
    let name = name
        .get(..3)
        .filter(|prefix| prefix.eq_ignore_ascii_case("TX."))
        .map_or(name, |_| &name[3..]);
    if name.is_empty()
        || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            && !name.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(StateError::InvalidName(name.to_owned()));
    }
    Ok(name.to_ascii_lowercase())
}

// Rule-language references may address ordinary printable expanded names.
// Literal assignment admission and the public host API stay separately validated.
fn normalize_rule_name(name: &str) -> Result<String, StateError> {
    let name = name
        .get(..3)
        .filter(|p| p.eq_ignore_ascii_case("TX."))
        .map_or(name, |_| &name[3..]);
    normalize_resolved_rule_name(name)
}

// A macro-expanded destination is data rather than a literal rule identifier.
// Preserve its byte content (once valid UTF-8) instead of applying the stricter
// static-name grammar; host API and statically authored names remain validated.
fn normalize_expanded_rule_name(name: &str) -> Result<String, StateError> {
    let name = name
        .get(..3)
        .filter(|prefix| prefix.eq_ignore_ascii_case("TX."))
        .map_or(name, |_| &name[3..]);
    if name.is_empty() {
        return Err(StateError::InvalidName(name.to_owned()));
    }
    Ok(name.to_lowercase())
}

fn normalize_assignment_name(name: &str, allow_rule_hyphen: bool) -> Result<String, StateError> {
    if allow_rule_hyphen {
        // Rule-language assignments address named collections as
        // COLLECTION.member. The collection prefix is a namespace, not part
        // of the stored member key (TX is simply the most common example).
        let member = name.split_once('.').map_or(name, |(_, member)| member);
        normalize_rule_name_unprefixed(member)
    } else {
        normalize_name(name)
    }
}

// Resolved member names are data, not assignment syntax. In particular an
// equals supplied by a macro must not be parsed again as an operation.
// Keep the public host API and literal assignment admission separate.
fn normalize_resolved_rule_name(name: &str) -> Result<String, StateError> {
    // Expanded members are data (so punctuation such as `=` is retained),
    // but they still obey the native printable-name boundary. In particular,
    // macro values must not smuggle controls or non-ASCII bytes into TX keys.
    if name.is_empty()
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_graphic() || byte == b' ')
    {
        return Err(StateError::InvalidName(name.to_owned()));
    }
    Ok(name.to_ascii_lowercase())
}

fn normalize_static_rule_name(name: &str) -> Result<String, StateError> {
    if name.is_empty()
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_graphic() || byte == b' ')
    {
        return Err(StateError::InvalidName(name.to_owned()));
    }
    Ok(name.to_ascii_lowercase())
}

fn normalize_rule_name_unprefixed(name: &str) -> Result<String, StateError> {
    if name.is_empty()
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'+' | b'=' | b'\\'))
        || !crate::action_list::assignment_equals_are_escaped(name)
        || name.starts_with('-')
        || name.ends_with('-')
    {
        return Err(StateError::InvalidName(name.to_owned()));
    }
    Ok(name.to_ascii_lowercase())
}

pub(crate) fn normalize_name_for_observer(name: &str) -> Result<String, StateError> {
    normalize_name(name)
}

#[cfg(test)]
mod tests {
    #[test]
    fn resolved_tx_member_accepts_printable_synthetic_label() {
        let label = "paramcounter_ARGS_NAMES.synthetic";
        let mut state = super::TransactionState::default();
        state.set_resolved_rule_bytes(label, b"1".to_vec()).unwrap();
        assert_eq!(state.values.get(&label.to_ascii_lowercase()).unwrap(), b"1");
    }

    #[test]
    fn resolved_tx_member_rejects_control_bytes() {
        let mut state = super::TransactionState::default();
        assert!(matches!(
            state.set_resolved_rule_bytes("synthetic\u{1}label", b"1".to_vec()),
            Err(super::StateError::InvalidName(_))
        ));
        assert!(state.values.is_empty());
    }

    #[test]
    fn pcre_failure_markers_are_sticky_and_transaction_local() {
        let mut first = super::TransactionState::default();
        let second = super::TransactionState::default();
        assert!(!first.pcre_error());
        assert!(!first.pcre_limits_exceeded());
        first.record_pcre_failure(super::PcreFailure::Limit);
        assert!(first.pcre_limits_exceeded());
        assert!(!first.pcre_error());
        first.record_pcre_failure(super::PcreFailure::Error);
        assert!(first.pcre_limits_exceeded());
        assert!(first.pcre_error());
        assert!(!second.pcre_limits_exceeded());
        assert!(!second.pcre_error());
    }

    #[test]
    fn processor_error_state_is_independent_and_transaction_local() {
        let mut first = super::TransactionState::default();
        let second = super::TransactionState::default();
        assert_eq!(first.request_body_processor_error(), None);
        first.set_request_body_processor_error(false);
        assert_eq!(first.request_body_processor_error(), Some(false));
        assert_eq!(second.request_body_processor_error(), None);
        first.set_request_body_processor_error(true);
        assert_eq!(first.request_body_processor_error(), Some(true));
    }

    use super::*;

    #[test]
    fn macro_variable_resolution_error_retains_typed_source_and_context() {
        use std::error::Error as _;

        let error = StateError::VariableResolution {
            reference: "TIME_EPOCH".to_owned(),
            source: std::sync::Arc::new(crate::VariableResolutionError::ClockBeforeUnixEpoch),
        };
        assert!(matches!(
            &error,
            StateError::VariableResolution { reference, source }
                if reference == "TIME_EPOCH"
                    && matches!(source.as_ref(), crate::VariableResolutionError::ClockBeforeUnixEpoch)
        ));
        assert!(error.to_string().contains("TIME_EPOCH"));
        assert!(matches!(
            error.source(),
            Some(source) if matches!(source.downcast_ref::<crate::VariableResolutionError>(),
                Some(crate::VariableResolutionError::ClockBeforeUnixEpoch))
        ));
    }

    #[test]
    fn duration_assignment_preserves_typed_clock_error_without_mutation() {
        let mut state = TransactionState::default();
        let error = state
            .apply_setvar_bytes_with_rule_revision(
                b"setvar:TX.fruit=%{DURATION}",
                None,
                None,
                None,
                AssignmentMacroContext {
                    allow_rule_hyphen: true,
                    ordinary_rule: false,
                    rule_message: None,
                    rule_logdata: None,
                    rule_revision: None,
                    rule_id: None,
                    rule_severity: None,
                    duration_start: Some(Err(nix::errno::Errno::EINVAL)),
                },
            )
            .unwrap_err();
        assert_eq!(error, StateError::ProcessClock(nix::errno::Errno::EINVAL));
        assert!(std::error::Error::source(&error).is_some());
        assert!(state.get("fruit").unwrap().is_none());
    }

    #[test]
    fn typed_lookup_distinguishes_missing_empty_and_present_and_retains_name() {
        let mut state = TransactionState::default();
        let missing = TxReference::parse("&TX:Missing").unwrap();
        assert!(missing.is_count());
        let result = state.lookup(missing).unwrap();
        assert_eq!(result.name, "Missing");
        assert_eq!(result.value, TxValue::Missing);
        assert_eq!(result.count, 0);

        state.set("tx.Empty", "").unwrap();
        let empty = state
            .lookup(TxReference::parse("TX:Empty").unwrap())
            .unwrap();
        assert_eq!(empty.value, TxValue::Present(b""));
        assert_eq!(empty.count, 1);
        let pre_set = state
            .lookup(TxReference::parse("&tX:eMpTy").unwrap())
            .unwrap();
        assert_eq!(pre_set.value, TxValue::Present(b""));
        assert_eq!(pre_set.count, 1);
        assert_eq!(pre_set.name, "eMpTy");
    }

    #[test]
    fn rule_tx_names_allow_hyphens_without_relaxing_host_state_api() {
        let mut state = TransactionState::default();
        assert!(matches!(
            state.set("fruit-label", "bad"),
            Err(StateError::InvalidName(_))
        ));
        for action in [
            "setvar:TX.fruit-label=apple",
            "setvar:!TX.fruit-label",
            "setvar:TX.fruit-label=+1",
        ] {
            assert!(matches!(
                state.apply_setvar(action),
                Err(StateError::InvalidName(_))
            ));
        }
        state
            .apply_setvar_bytes_with_rule_revision(
                b"setvar:TX.fruit-label=apple",
                None,
                None,
                None,
                AssignmentMacroContext {
                    allow_rule_hyphen: true,
                    ordinary_rule: false,
                    rule_message: None,
                    rule_logdata: None,
                    rule_revision: None,
                    rule_id: None,
                    rule_severity: None,
                    duration_start: None,
                },
            )
            .unwrap();
        assert_eq!(
            state
                .lookup(TxReference::parse_rule("TX:FRUIT-LABEL").unwrap())
                .unwrap()
                .value,
            TxValue::Present(b"apple")
        );
        state
            .apply_setvar_bytes_with_rule_revision(
                b"setvar:TX.Fruit-Label=pear",
                None,
                None,
                None,
                AssignmentMacroContext {
                    allow_rule_hyphen: true,
                    ordinary_rule: false,
                    rule_message: None,
                    rule_logdata: None,
                    rule_revision: None,
                    rule_id: None,
                    rule_severity: None,
                    duration_start: Some(Err(nix::errno::Errno::EINVAL)),
                },
            )
            .unwrap();
        assert_eq!(
            state
                .lookup(TxReference::parse_rule("TX:fruit-label").unwrap())
                .unwrap()
                .value,
            TxValue::Present(b"pear")
        );
        assert!(TxReference::parse_rule("TX:fruit--label").is_ok());
        for resolved in [
            "-fruit-label",
            "fruit-label-",
            "fruit=peach",
            "fruit.branch:ripe/+",
        ] {
            assert!(TxReference::parse_rule(&format!("TX:{resolved}")).is_ok());
        }
        for malformed in ["", "fruit\nlabel", "fruit\0label"] {
            assert!(matches!(
                TxReference::parse_rule(&format!("TX:{malformed}")),
                Err(StateError::InvalidName(_))
            ));
        }
        assert!(matches!(
            TxReference::parse("TX:fruit-label"),
            Err(StateError::InvalidName(_))
        ));
    }

    #[test]
    fn lookup_observes_assignment_order_and_macro_assignment() {
        let mut state = TransactionState::default();
        let reference = TxReference::parse("TX:blocking_paranoia_level").unwrap();
        assert_eq!(state.lookup(reference).unwrap().value, TxValue::Missing);
        state.set("TX.blocking_paranoia_level", "1").unwrap();
        state
            .apply_setvar("setvar:TX.detection_paranoia_level=%{TX.blocking_paranoia_level}")
            .unwrap();
        assert_eq!(
            state.lookup(reference).unwrap().value,
            TxValue::Present(b"1")
        );
        assert_eq!(
            state.get("detection_paranoia_level").unwrap(),
            Some(b"1".as_slice())
        );
    }

    #[test]
    fn regex_selected_tx_macros_expand_case_insensitively_and_reject_bad_patterns() {
        let mut state = TransactionState::default();
        state.set("TX.header_name_1", "name1").unwrap();
        state.set("TX.HEADER_NAME_2", "restricted").unwrap();
        state.set("TX.other", "ignored").unwrap();
        assert_eq!(
            state.expand("%{TX:/^header_name_/}").unwrap(),
            "name1restricted"
        );
        assert_eq!(
            state.expand("%{tx:/^HEADER_NAME_/}").unwrap(),
            "name1restricted"
        );
        assert_eq!(state.expand("%{TX:/not_present/}").unwrap(), "");
        assert!(matches!(
            state.expand("%{TX:/[/}"),
            Err(StateError::InvalidMacro(_))
        ));
    }

    #[test]
    fn assignment_macro_and_removal_are_transaction_local() {
        let mut first = TransactionState::default();
        let second = TransactionState::default();
        first.set("TX.score", "5").unwrap();
        first.apply_setvar("setvar:TX.copy=%{TX.SCORE}").unwrap();
        assert_eq!(first.expand("score=%{TX.copy}").unwrap(), "score=5");
        assert_eq!(second.get("score").unwrap(), None);
        first.apply_setvar("setvar:!TX.copy").unwrap();
        assert_eq!(first.get("copy").unwrap(), None);
    }

    #[test]
    fn rejects_unknown_macros_and_malformed_actions() {
        let mut state = TransactionState::default();
        assert!(matches!(
            state.expand("%{REQUEST_METHOD}"),
            Err(StateError::InvalidMacro(_))
        ));
        assert!(matches!(
            state.expand("%{TX.absent}"),
            Err(StateError::MissingVariable(_))
        ));
        state.apply_setvar("setvar:TX.x").unwrap();
        assert_eq!(state.get("x").unwrap(), Some(b"1".as_slice()));
        assert!(matches!(
            state.apply_setvar("setvar:TX."),
            Err(StateError::InvalidName(_))
        ));
        assert!(matches!(
            state.apply_setvar("setvar:TX.=apple"),
            Err(StateError::InvalidName(_))
        ));
        assert!(matches!(
            state.set("bad-name", "x"),
            Err(StateError::InvalidName(_))
        ));
    }

    #[test]
    fn mixed_case_prefixes_and_names_are_case_insensitive() {
        let mut state = TransactionState::default();
        state.set("tX.Score", "5").unwrap();
        state.apply_setvar("SETVAR:Tx.Copy=%{tX.sCoRe}").unwrap();
        assert_eq!(state.get("TX.COPY").unwrap(), Some(b"5".as_slice()));
        assert_eq!(state.expand("%{tx.COPY}").unwrap(), "5");
    }

    #[test]
    fn relative_setvar_expands_macro_and_coerces_nonnumeric_operand() {
        let mut state = TransactionState::default();
        state.set("critical_anomaly_score", "5").unwrap();
        state
            .apply_setvar("setvar:tx.score=+%{TX.CRITICAL_ANOMALY_SCORE}")
            .unwrap();
        state.apply_setvar("setvar:TX.score=-2").unwrap();
        assert_eq!(state.get("score").unwrap(), Some(b"3".as_slice()));
        state.apply_setvar("setvar:TX.new=+2").unwrap();
        assert_eq!(state.get("new").unwrap(), Some(b"2".as_slice()));
        state.set("TX.fruit", "pear").unwrap();
        state.apply_setvar("setvar:TX.fruit=+2").unwrap();
        assert_eq!(state.get("TX.fruit").unwrap(), Some(b"2".as_slice()));
        state.set("TX.signed_fruit", "pear").unwrap();
        state.apply_setvar("setvar:TX.signed_fruit=-3").unwrap();
        assert_eq!(
            state.get("TX.signed_fruit").unwrap(),
            Some(b"-3".as_slice())
        );
        state.apply_setvar("setvar:TX.score=+not-a-number").unwrap();
        assert_eq!(state.get("score").unwrap(), Some(b"3".as_slice()));
        assert!(state.apply_setvar("setvar:TX.score=+1").is_ok());
        state.set("large", i64::MAX.to_string()).unwrap();
        assert!(matches!(
            state.apply_setvar("setvar:TX.large=+1"),
            Err(StateError::InvalidSetVar(_))
        ));
        state.set("TX.too_large", "9223372036854775808").unwrap();
        assert!(matches!(
            state.apply_setvar("setvar:TX.too_large=+1"),
            Err(StateError::InvalidSetVar(_))
        ));
    }

    #[test]
    fn relative_setvar_converts_existing_value_by_decimal_prefix() {
        let mut state = TransactionState::default();
        state.set("TX.value", "12pear").unwrap();
        state.apply_setvar("setvar:TX.value=+2").unwrap();
        assert_eq!(state.get("TX.value").unwrap(), Some(b"14".as_slice()));
        state.set("TX.value", " -3fruit").unwrap();
        state.apply_setvar("setvar:TX.value=+2").unwrap();
        assert_eq!(state.get("TX.value").unwrap(), Some(b"-1".as_slice()));
        state.set("TX.value", "fruit").unwrap();
        state.apply_setvar("setvar:TX.value=-2").unwrap();
        assert_eq!(state.get("TX.value").unwrap(), Some(b"-2".as_slice()));
    }

    #[test]
    fn arbitrary_bytes_round_trip_through_lookup_and_macro_expansion() {
        let mut first = TransactionState::default();
        let second = TransactionState::default();
        let value = [0, 0xff, b'a', 0x80];
        first.set_bytes("TX.binary", value).unwrap();
        let borrowed = first.get_bytes("binary").unwrap().unwrap();
        assert_eq!(borrowed, value);
        let lookup = first
            .lookup(TxReference::parse("TX:binary").unwrap())
            .unwrap();
        assert_eq!(lookup.value, TxValue::Present(value.as_slice()));
        let mut expected = b"x".to_vec();
        expected.extend_from_slice(&value);
        expected.extend_from_slice(b"\0y");
        assert_eq!(first.expand_bytes(b"x%{TX.BINARY}\0y").unwrap(), expected);
        first.apply_setvar("setvar:TX.copy=%{TX.binary}").unwrap();
        assert_eq!(first.get_bytes("copy").unwrap(), Some(value.as_slice()));
        assert_eq!(second.get_bytes("binary").unwrap(), None);
        assert!(matches!(
            first.expand("%{TX.binary}"),
            Err(StateError::InvalidMacro(_))
        ));
        assert!(matches!(
            first.expand_bytes(b"%{TX.absent}"),
            Err(StateError::MissingVariable(_))
        ));
    }

    #[test]
    fn byte_setvar_expands_arbitrary_byte_values_and_preserves_empty() {
        let mut state = TransactionState::default();
        let value = [0, 0xff, 0x80];
        state.set_bytes("source", value).unwrap();
        let mut action = b"setvar:TX.copy=%{TX.source}".to_vec();
        state.apply_setvar_bytes(&action).unwrap();
        assert_eq!(state.get_bytes("copy").unwrap(), Some(value.as_slice()));
        action = b"setvar:TX.empty=".to_vec();
        state.apply_setvar_bytes(&action).unwrap();
        assert_eq!(state.get_bytes("empty").unwrap(), Some(b"".as_slice()));
        state.apply_setvar_bytes(b"setvar:TX.x=+oops\xff").unwrap();
        assert_eq!(state.get_bytes("x").unwrap(), Some(b"0".as_slice()));
        assert!(matches!(
            state.apply_setvar_bytes(b"bad\xff"),
            Err(StateError::InvalidSetVar(_))
        ));
    }

    /// Exercises the actual TX setvar forms used by CRS 901 initialization.
    /// The assignments are copied verbatim from REQUEST-901-INITIALIZATION.conf.
    #[test]
    fn crs_901_initialization_sequence_is_ordered_present_aware_and_local() {
        let mut transaction = TransactionState::default();
        let isolated = TransactionState::default();

        // CRS assigns lowercase tx.* destinations, then reads the assigned
        // value back through an uppercase TX macro in the next operation.
        transaction
            .apply_setvar("setvar:tx.blocking_paranoia_level=1")
            .unwrap();
        transaction
            .apply_setvar("setvar:tx.detection_paranoia_level=%{TX.blocking_paranoia_level}")
            .unwrap();
        assert_eq!(
            transaction.get("TX.DETECTION_PARANOIA_LEVEL").unwrap(),
            Some(b"1".as_slice())
        );

        // A missing TX key and a CRS-style explicit empty assignment remain
        // distinguishable; reassignment takes effect for later macros.
        assert_eq!(transaction.get("tx.not_initialized").unwrap(), None);
        transaction
            .apply_setvar("setvar:tx.restricted_extensions=")
            .unwrap();
        assert_eq!(
            transaction.get("tx.restricted_extensions").unwrap(),
            Some(b"".as_slice())
        );
        transaction
            .apply_setvar("setvar:tx.restricted_extensions=|.example/|")
            .unwrap();
        transaction
            .apply_setvar("setvar:tx.restricted_copy=%{TX.RESTRICTED_EXTENSIONS}")
            .unwrap();
        assert_eq!(
            transaction.get("tx.restricted_copy").unwrap(),
            Some(b"|.example/|".as_slice())
        );
        assert_eq!(isolated.get("tx.restricted_copy").unwrap(), None);
        assert_eq!(isolated.get("tx.blocking_paranoia_level").unwrap(), None);
    }

    #[test]
    fn retained_logdata_projects_ip_members_for_colon_and_dot_syntax() {
        let collections = crate::collections::CollectionStore::default();
        let request = crate::Request::with_uri(b"GET", b"/read");
        let globals = crate::collections::GlobalCollection::new();
        let state = TransactionState::default();
        let expand = |input: &[u8]| {
            state.expand_logdata_for_rule(
                input,
                None,
                None,
                Some(b"GET"),
                &request,
                (
                    &globals.bind(),
                    "",
                    None,
                    &collections,
                    &crate::collections::ResourceCollection::from_store(collections.clone()),
                    Some("melon"),
                    None,
                ),
            )
        };
        assert_eq!(expand(b"%{IP:color}").unwrap(), b"");
        collections
            .store(
                crate::collections::Collection::Ip,
                "melon:color",
                b"ripe".to_vec(),
            )
            .unwrap();
        assert_eq!(expand(b"%{IP:color}/%{IP.color}").unwrap(), b"ripe/ripe");
        assert_eq!(expand(b"%{IP:absent}").unwrap(), b"");
        assert!(matches!(
            expand(b"%{IP:bad-name}"),
            Err(StateError::InvalidMacro(_))
        ));
        assert_eq!(
            collections
                .get(crate::collections::Collection::Ip, "melon:color")
                .unwrap(),
            Some(b"ripe".to_vec())
        );
    }

    #[test]
    fn retained_logdata_resource_projection_rejects_invalid_member_and_preserves_other_macro() {
        let collections = crate::collections::CollectionStore::default();
        let request = crate::Request::with_uri(b"GET", b"/read");
        let globals = crate::collections::GlobalCollection::new();
        let state = TransactionState::default();
        let expand = |input: &[u8]| {
            state.expand_logdata_for_rule(
                input,
                None,
                None,
                Some(b"GET"),
                &request,
                (
                    &globals.bind(),
                    "",
                    None,
                    &collections,
                    &crate::collections::ResourceCollection::from_store(collections.clone()),
                    None,
                    Some("fruit"),
                ),
            )
        };
        assert_eq!(expand(b"%{RESOURCE:plum}").unwrap(), b"");
        let resources = crate::collections::ResourceCollection::from_store(collections.clone());
        for value in [
            b"%{REQUEST_METHOD}".as_slice(),
            b"%{UNKNOWN}",
            b"%{",
            b"\xff\0",
        ] {
            resources.bind("fruit").unwrap().set("plum", value).unwrap();
            let mut expected = value.to_vec();
            expected.extend_from_slice(b"/GET");
            assert_eq!(
                expand(b"%{RESOURCE:plum}/%{REQUEST_METHOD}").unwrap(),
                expected
            );
        }
        assert_eq!(expand(b"%{REQUEST_METHOD}").unwrap(), b"GET");
        assert!(matches!(
            expand(b"%{RESOURCE:bad-name}"),
            Err(StateError::InvalidMacro(_))
        ));
    }

    #[test]
    fn retained_logdata_treats_nested_collection_selector_as_literal_missing_member() {
        let collections = crate::collections::CollectionStore::default();
        let request = crate::Request::with_uri(b"GET", b"/read");
        let globals = crate::collections::GlobalCollection::new();
        let state = TransactionState::default();
        let expand = |input: &[u8]| {
            state.expand_logdata_for_rule(
                input,
                None,
                None,
                Some(b"GET"),
                &request,
                (
                    &globals.bind(),
                    "",
                    None,
                    &collections,
                    &crate::collections::ResourceCollection::from_store(collections.clone()),
                    Some("mango"),
                    None,
                ),
            )
        };
        for template in [
            b"%{IP.%{TX.key}}".as_slice(),
            b"%{IP:%{TX.key}}",
            b"%{TX.%{TX.key}}",
            b"%{TX:%{TX.key}}",
        ] {
            assert_eq!(expand(template).unwrap(), b"}");
        }
        assert_eq!(expand(b"peach%{IP.%{TX.key}}plum").unwrap(), b"peach}plum");
        assert_eq!(expand(b"%{IP.%{TX.key}}/%{TX.key}").unwrap(), b"}/");
        assert_eq!(expand(b"%{IP.mango}").unwrap(), b"");
        assert!(matches!(
            expand(b"%{IP.bad-name}"),
            Err(StateError::InvalidMacro(_))
        ));
    }

    #[test]
    fn empty_keyed_argument_macros_are_invalid() {
        let request = crate::Request::with_uri(b"GET", b"/");
        for reference in [b"%{ARGS:}".as_slice(), b"%{ARGS.}".as_slice()] {
            let mut state = TransactionState::default();
            let mut action = b"setvar:TX.value=".to_vec();
            action.extend_from_slice(reference);
            assert!(matches!(
                state.apply_setvar_bytes_with_request(&action, None, None, Some(&request)),
                Err(StateError::InvalidMacro(_))
            ));
        }
    }

    #[test]
    fn singular_logdata_context_does_not_replace_plural_macro_fallback() {
        let mut state = TransactionState::default();
        let selected = (b"final".as_slice(), b"RESPONSE_HEADERS:X-Basket".as_slice());
        let baseline = (
            b"baseline".as_slice(),
            b"RESPONSE_HEADERS:X-Basket".as_slice(),
        );
        let expand = |state: &TransactionState| {
            state.expand_bytes_with_context_inner_and_plural_fallback(
                b"%{MATCHED_VAR}|%{MATCHED_VARS}|%{MATCHED_VARS_NAMES}",
                (Some(selected), Some(baseline)),
                None,
                None,
                (true, true),
                None,
                None,
            )
        };

        assert_eq!(
            expand(&state).unwrap(),
            b"final|baseline|RESPONSE_HEADERS:X-Basket"
        );
        state.set_plural_matched(Some((b"projected".to_vec(), b"plural-name".to_vec())));
        assert_eq!(expand(&state).unwrap(), b"final|projected|plural-name");
        state.set_plural_matched(None);
        assert_eq!(
            expand(&state).unwrap(),
            b"final|baseline|RESPONSE_HEADERS:X-Basket"
        );

        assert_eq!(
            state
                .expand_bytes_with_context_inner_and_plural_fallback(
                    b"%{MATCHED_VAR}|%{MATCHED_VARS}|%{MATCHED_VARS_NAMES}",
                    (None, None),
                    None,
                    None,
                    (true, true),
                    None,
                    None,
                )
                .unwrap(),
            b"||"
        );
    }
}
