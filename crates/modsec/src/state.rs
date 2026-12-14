//! Safe, per-transaction storage and basic SecLang TX macro expansion.
//!
//! This component deliberately handles only `TX` names and `%{TX.name}`
//! references. It does not claim to implement collection selectors, arithmetic
//! expressions, defaults, or macro escaping.

use std::collections::BTreeMap;

/// Mutable transaction-local string variables. Create one per request; values
/// never share storage with another transaction.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct TransactionState {
    values: BTreeMap<String, String>,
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
            let Some(name) = reference.strip_prefix("TX.") else {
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
        let Some(expression) = action.strip_prefix("setvar:") else {
            return Err(StateError::InvalidSetVar(action.to_owned()));
        };
        if let Some(name) = expression.strip_prefix('!') {
            return self.remove(name).map(|_| ());
        }
        let Some((name, value)) = expression.split_once('=') else {
            return Err(StateError::InvalidSetVar(action.to_owned()));
        };
        let expanded = self.expand(value)?;
        self.set(name, expanded)
    }
}

fn normalize_name(name: &str) -> Result<String, StateError> {
    let name = name.strip_prefix("TX.").unwrap_or(name);
    if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        return Err(StateError::InvalidName(name.to_owned()));
    }
    Ok(name.to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
