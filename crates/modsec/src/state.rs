//! Safe, per-transaction storage and basic SecLang TX macro expansion.
//!
//! This component handles transaction-local `TX` names and references.

use std::collections::BTreeMap;

/// Mutable transaction-local string variables. Create one per request; values
/// never share storage with another transaction.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct TransactionState {
    values: BTreeMap<String, String>,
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
        normalize_name(name)?;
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
    Present(&'a str),
}

/// Failures in supported TX reference or action syntax.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StateError {
    InvalidName(String),
    InvalidMacro(String),
    MissingVariable(String),
    InvalidSetVar(String),
}

impl std::fmt::Display for StateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidName(name) => write!(f, "invalid TX variable name `{name}`"),
            Self::InvalidMacro(macro_text) => write!(f, "invalid macro `{macro_text}`"),
            Self::MissingVariable(name) => write!(f, "missing TX variable `{name}`"),
            Self::InvalidSetVar(action) => write!(f, "invalid setvar action `{action}`"),
        }
    }
}
impl std::error::Error for StateError {}

impl TransactionState {
    /// Resolve a parsed TX key or count reference without conflating missing
    /// variables with assigned empty values.
    pub fn lookup<'a>(&'a self, reference: TxReference<'_>) -> Result<TxLookup<'a>, StateError> {
        let value = match self.get(reference.name)? {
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
    pub fn get(&self, name: &str) -> Result<Option<&str>, StateError> {
        let key = normalize_name(name)?;
        Ok(self.values.get(&key).map(String::as_str))
    }

    /// Assign a value to a TX variable.
    pub fn set(&mut self, name: &str, value: impl Into<String>) -> Result<(), StateError> {
        let key = normalize_name(name)?;
        self.values.insert(key, value.into());
        Ok(())
    }

    /// Remove a TX variable, returning its former value if present.
    pub fn remove(&mut self, name: &str) -> Result<Option<String>, StateError> {
        let key = normalize_name(name)?;
        Ok(self.values.remove(&key))
    }

    /// Expand literals and `%{TX.name}` references using this transaction.
    /// Unclosed or unsupported references are explicit errors.
    pub fn expand(&self, input: &str) -> Result<String, StateError> {
        let mut output = String::with_capacity(input.len());
        let mut remaining = input;
        while let Some(start) = remaining.find("%{") {
            output.push_str(&remaining[..start]);
            let after = &remaining[start + 2..];
            let Some(end) = after.find('}') else {
                return Err(StateError::InvalidMacro(remaining[start..].to_owned()));
            };
            let reference = &after[..end];
            let Some(name) = reference
                .get(..3)
                .filter(|prefix| prefix.eq_ignore_ascii_case("TX."))
                .map(|_| &reference[3..])
            else {
                return Err(StateError::InvalidMacro(reference.to_owned()));
            };
            let value = self
                .get(name)?
                .ok_or_else(|| StateError::MissingVariable(name.to_owned()))?;
            output.push_str(value);
            remaining = &after[end + 1..];
        }
        output.push_str(remaining);
        Ok(output)
    }

    /// Apply the supported `setvar:TX.name=value` or `setvar:!TX.name` action.
    /// The right-hand side is expanded before assignment.
    pub fn apply_setvar(&mut self, action: &str) -> Result<(), StateError> {
        let Some(expression) = action
            .get(..7)
            .filter(|prefix| prefix.eq_ignore_ascii_case("setvar:"))
            .map(|_| &action[7..])
        else {
            return Err(StateError::InvalidSetVar(action.to_owned()));
        };
        if let Some(name) = expression.strip_prefix('!') {
            return self.remove(name).map(|_| ());
        }
        let Some((name, value)) = expression.split_once('=') else {
            return Err(StateError::InvalidSetVar(action.to_owned()));
        };
        let (operator, operand) = match value.as_bytes().first() {
            Some(b'+') => (Some(1_i64), &value[1..]),
            Some(b'-') => (Some(-1_i64), &value[1..]),
            _ => (None, value),
        };
        let expanded = self.expand(operand)?;
        if let Some(sign) = operator {
            let amount = expanded
                .parse::<i64>()
                .map_err(|_| StateError::InvalidSetVar(action.to_owned()))?;
            let current = self
                .get(name)?
                .unwrap_or("0")
                .parse::<i64>()
                .map_err(|_| StateError::InvalidSetVar(action.to_owned()))?;
            let value = if sign == 1 {
                current.checked_add(amount)
            } else {
                current.checked_sub(amount)
            }
            .ok_or_else(|| StateError::InvalidSetVar(action.to_owned()))?;
            self.set(name, value.to_string())
        } else {
            self.set(name, expanded)
        }
    }
}

fn normalize_name(name: &str) -> Result<String, StateError> {
    let name = name
        .get(..3)
        .filter(|prefix| prefix.eq_ignore_ascii_case("TX."))
        .map_or(name, |_| &name[3..]);
    if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        return Err(StateError::InvalidName(name.to_owned()));
    }
    Ok(name.to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(empty.value, TxValue::Present(""));
        assert_eq!(empty.count, 1);
        let pre_set = state
            .lookup(TxReference::parse("&tX:eMpTy").unwrap())
            .unwrap();
        assert_eq!(pre_set.value, TxValue::Present(""));
        assert_eq!(pre_set.count, 1);
        assert_eq!(pre_set.name, "eMpTy");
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
            TxValue::Present("1")
        );
        assert_eq!(state.get("detection_paranoia_level").unwrap(), Some("1"));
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
        assert!(matches!(
            state.apply_setvar("setvar:TX.x"),
            Err(StateError::InvalidSetVar(_))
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
        assert_eq!(state.get("TX.COPY").unwrap(), Some("5"));
        assert_eq!(state.expand("%{tx.COPY}").unwrap(), "5");
    }

    #[test]
    fn relative_setvar_expands_macro_and_checks_errors() {
        let mut state = TransactionState::default();
        state.set("critical_anomaly_score", "5").unwrap();
        state
            .apply_setvar("setvar:tx.score=+%{TX.CRITICAL_ANOMALY_SCORE}")
            .unwrap();
        state.apply_setvar("setvar:TX.score=-2").unwrap();
        assert_eq!(state.get("score").unwrap(), Some("3"));
        state.apply_setvar("setvar:TX.new=+2").unwrap();
        assert_eq!(state.get("new").unwrap(), Some("2"));
        assert!(state.apply_setvar("setvar:TX.score=+not-a-number").is_err());
        assert!(state.apply_setvar("setvar:TX.score=+1").is_ok());
        state.set("large", i64::MAX.to_string()).unwrap();
        assert!(state.apply_setvar("setvar:TX.large=+1").is_err());
    }
}
